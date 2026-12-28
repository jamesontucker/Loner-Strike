//! Ready-made bot navigation (the nav pack). Loner-Strike builds a map's .nav, with place names
//! where it can (the stock maps, named from Condition Zero's own navs), and the bot brain's map
//! knowledge for it (.lsv: sightlines, cover, wallbangs), and publishes them with a list. For
//! every map a person has, in the exact version a pair was made from (the size of the map file,
//! which every nav records), the app puts the pair in the game's maps folder, so the bots know
//! the map the first time it loads instead of learning it first.
//!
//! A nav with place names already there is left alone: one made by hand, or by Valve for
//! Condition Zero, is better than anything generated. A nav without names (one the bots
//! learned) is replaced when the pack has one, and its map knowledge with it: map knowledge is
//! made for one nav. Servers get the files from the game's maps folder with the rest (navs.rs).
//!
//! When (H3, c13 Arch bench): only in a game with Loner-Strike set up (its bots are the ones that
//! use these), and as soon as there is one: when the app finds a game, a game folder is added, or
//! a setup finishes (kick), and a minute's check catches a game set up any other way; then every
//! six hours, or a quarter of an hour after a failed try. A game found after the first run used to
//! wait six hours, so its servers started on maps without a nav. What came in goes to the servers
//! running here at once (servers::send_new_navs), and the plugin loads a map again that had none.
//!
//! A surf map's entry also has the lines its bots ride (<map>.lss: where surfing gets you, flown
//! robustly ahead of time by the bot brain on a test server, for these maps and Surf's physics).
//! Those go in beside the pair, and on their own where the pair is there already; the brain reads
//! them when the map starts (and never writes over them), so its bots surf on lines from the first
//! second instead of after a minute of working them out.
//!
//! Undone (U3): every file the pack puts in a game is noted in the game's addons/loner-strike/
//! navpack.json, and a nav the player had before Loner-Strike is copied aside first; removing
//! Loner-Strike from the game (undo) puts those back and takes the rest away.

use crate::sys;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

const LIST_URL: &str = "https://dl.lonerstrike.com/navs/list.json";
const FILE_BASE: &str = "https://dl.lonerstrike.com/navs/";
/// The most a pack file can be (dust2's nav is about 700 KB, its map knowledge a few MB)
const MAX_FILE: u64 = 64 * 1024 * 1024;
const GAMES: [&str; 2] = ["cstrike", "czero"];

/// One map in the pack list.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct PackMap {
    /// the map's name, lower case
    pub map: String,
    /// the size of the .bsp the pair was made from
    pub bsp: u64,
    pub nav_sha256: String,
    pub lsv_sha256: String,
    /// earlier pack navs for this map (sha256): a player who has one gets this one instead,
    /// though it has place names (ours do, on the stock maps; a hand-made one never matches)
    #[serde(default)]
    pub replaces: Vec<String>,
    /// the surf lines for this map (<map>.lss), on surf maps; empty: none
    #[serde(default)]
    pub lss_sha256: String,
    /// the map's jump links (<map>.jmp: running, duck, long and count jumps the nav has no walk for, flown
    /// over the map's own hulls and tried in the game); empty: none
    #[serde(default)]
    pub jmp_sha256: String,
}

#[derive(Deserialize, Debug)]
pub struct PackList {
    pub maps: Vec<PackMap>,
}

/// What to do for one map in one game.
#[derive(Debug, PartialEq)]
pub enum Step {
    /// no nav there yet: the pack's pair goes in
    Add,
    /// a learned nav (no place names) or an older pack one: the pack's pair replaces it
    Replace,
    /// the pack's nav is there but its map knowledge is missing, unfinished or broken: only that
    /// goes in (the nav keeps its date, so it isn't sent to every server again)
    Knowledge,
    /// the pair's there and whole, but not the pack's surf lines or jump links: only those go in
    Lines,
}

/// A map knowledge file the brain finished (any version: the brain itself rebuilds one written
/// by another version, and a finished one is never replaced - no back and forth with it).
/// ReGameDLL cs_bot_ls.cpp FileHead: magic "LSV2", version, key, count, stage (4: done).
pub fn lsv_done(b: &[u8]) -> bool {
    let word = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]));
    word(0) == Some(0x3256_534C) && word(16) == Some(4)
}

/// The place names in a nav: the count of its place directory, right after the header (version
/// 5 on; ReGameDLL game_shared/bot/nav_file.cpp: magic, version, bsp size, then the places).
pub fn place_count(b: &[u8]) -> Option<u16> {
    let head = crate::navs::parse_head(b)?;
    if head.version < 5 {
        return Some(0);
    }
    let at = 12;
    b.get(at..at + 2).map(|x| u16::from_le_bytes([x[0], x[1]]))
}

fn sha_hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// A file in `dir` named <stem>.<ext>, whatever its case.
fn find(dir: &Path, stem: &str, ext: &str) -> Option<PathBuf> {
    let want = format!("{stem}.{ext}").to_ascii_lowercase();
    std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| {
        p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.to_ascii_lowercase() == want)
    })
}

/// What the pack would do for this map in this maps folder (None: nothing). A surf map's lines go
/// in on their own too wherever the pair doesn't (they're for the map and its physics, not a nav:
/// next to a hand-made nav as well).
pub fn step_for(maps_dir: &Path, m: &PackMap) -> Option<Step> {
    pair_step(maps_dir, m).or_else(|| (bsp_matches(maps_dir, m) && (lines_due(maps_dir, m) || jumps_due(maps_dir, m, false))).then_some(Step::Lines))
}

/// The map's name as its .bsp is written there (the list's names are lower case; a map file can be hnscn_SMario.bsp,
/// and a case-sensitive Linux server looks for maps/hnscn_SMario.nav, never hnscn_smario.nav). The list's name when
/// there's no .bsp to go by
fn stem_as_played(maps_dir: &Path, map: &str) -> String {
    map_bsp(maps_dir, map)
        .and_then(|(p, _)| p.file_stem().and_then(|s| s.to_str()).map(str::to_string))
        .filter(|s| s.eq_ignore_ascii_case(map))
        .unwrap_or_else(|| map.to_string())
}

/// The map file there is the version the pack's files were made from
fn bsp_matches(maps_dir: &Path, m: &PackMap) -> bool {
    map_bsp(maps_dir, &m.map).and_then(|(p, _)| std::fs::metadata(p).ok()).is_some_and(|md| md.len() == m.bsp)
}

/// The maps folder of Condition Zero's fallback game (cstrike/maps beside czero/), for a czero maps folder
fn cz_fallback(maps_dir: &Path) -> Option<PathBuf> {
    let game = maps_dir.parent()?;
    game.file_name()?.to_str()?.eq_ignore_ascii_case("czero").then(|| game.parent().map(|hl| hl.join("cstrike").join("maps")))?
}

/// The map's .bsp as the game plays it: in its own maps folder, else (Condition Zero) the 1.6 map it plays from
/// cstrike/maps (its liblist's fallback_dir). true: from the fallback
fn map_bsp(maps_dir: &Path, map: &str) -> Option<(PathBuf, bool)> {
    find(maps_dir, map, "bsp").map(|p| (p, false)).or_else(|| find(&cz_fallback(maps_dir)?, map, "bsp").map(|p| (p, true)))
}

/// Condition Zero ships navs of its own under the 1.6 maps' names (maps/de_dust2.nav, de_nuke.nav...: Valve's list,
/// stock_czero.txt), and the game reads czero/maps before cstrike/maps, so CZ played every 1.6 map on Valve's nav and
/// not the pack's: on de_nuke and de_cbble one made for another version of the map, and site names the other way
/// round on inferno and train (cz-pass Z-06, 2026-12-19). One of those, beside a 1.6 map played from cstrike, is
/// replaced by the pack's pair like a learned nav (set aside first, put back by undo). CZ's own maps (de_dust2_cz)
/// keep theirs.
fn valve_cz_nav_of_a_16_map(maps_dir: &Path, map: &str, from_fallback: bool) -> bool {
    from_fallback && cz_fallback(maps_dir).is_some() && include_str!("tools/stock_czero.txt").lines().any(|l| l.trim().eq_ignore_ascii_case(&format!("maps/{map}.nav")))
}

/// What the pack would do with the nav and its map knowledge
fn pair_step(maps_dir: &Path, m: &PackMap) -> Option<Step> {
    let (bsp, from_fallback) = map_bsp(maps_dir, &m.map)?;
    // (only the exact version it was made from)
    if std::fs::metadata(&bsp).ok()?.len() != m.bsp {
        return None;
    }
    let Some(nav) = find(maps_dir, &m.map, "nav") else {
        // (Condition Zero, a 1.6 map: cstrike/maps' pack nav reaches it already when 1.6 has the pair)
        if from_fallback {
            let fb = cz_fallback(maps_dir)?;
            let there = find(&fb, &m.map, "nav").and_then(|p| std::fs::read(p).ok()).is_some_and(|b| sha_hex(&b) == m.nav_sha256);
            let lsv = find(&fb, &m.map, "lsv").and_then(|p| std::fs::read(p).ok()).is_some_and(|x| lsv_done(&x) || sha_hex(&x) == m.lsv_sha256);
            if there && lsv {
                return None;
            }
        }
        return Some(Step::Add);
    };
    let b = std::fs::read(&nav).ok()?;
    // (already this one: its map knowledge too, unless that's missing or unfinished)
    if sha_hex(&b) == m.nav_sha256 {
        let lsv_ok = find(maps_dir, &m.map, "lsv").and_then(|p| std::fs::read(p).ok()).is_some_and(|x| lsv_done(&x) || sha_hex(&x) == m.lsv_sha256);
        return if lsv_ok { None } else { Some(Step::Knowledge) };
    }
    // (an earlier pack nav of ours: the new one goes in)
    let have = sha_hex(&b);
    if m.replaces.iter().any(|h| h.eq_ignore_ascii_case(&have)) {
        return Some(Step::Replace);
    }
    // (Valve's Condition Zero nav under a 1.6 map's name: the pack's goes in, see valve_cz_nav_of_a_16_map)
    if valve_cz_nav_of_a_16_map(maps_dir, &m.map, from_fallback) {
        return Some(Step::Replace);
    }
    // (one with place names: made by hand, or by Valve - left alone; a broken one is replaced)
    match place_count(&b) {
        Some(n) if n > 0 => None,
        _ => Some(Step::Replace),
    }
}

/// Whether the pack's surf lines should go in: it has some for this map and the map's .lss isn't
/// them (missing, or lines the brain worked out here itself - the pack's are flown longer and
/// checked; the brain never writes over a file that's there, so this happens once).
fn lines_due(maps_dir: &Path, m: &PackMap) -> bool {
    !m.lss_sha256.is_empty() && !find(maps_dir, &m.map, "lss").and_then(|p| std::fs::read(p).ok()).is_some_and(|x| sha_hex(&x).eq_ignore_ascii_case(&m.lss_sha256))
}

/// The line a .jmp someone changed in Loner-Strike carries (tools/jumps.rs OWN_MARK, the Nav Fixer): theirs
const JMP_OWN_MARK: &str = "# edited in Loner-Strike";
/// The first line of a .jmp gm_botnav's in-game finder wrote
const JMP_FOUND_IN_GAME: &str = "# found in game";

/// Whether the pack's jump links should go in: it has some for this map, the nav there is the pack's (or comes
/// with them: `nav_coming`) - the links name its areas, and on any other nav they'd point at the wrong ones - and
/// the map's .jmp isn't them: missing, an older pack's, or one gm_botnav's in-game finder wrote (unchecked; the
/// pack's are flown in the game first). A .jmp someone made or changed is theirs, like a hand-made nav: left alone.
/// gm_botnav and the bot brain (bot_ls_jumps) both read it
fn jumps_due(maps_dir: &Path, m: &PackMap, nav_coming: bool) -> bool {
    if m.jmp_sha256.is_empty() {
        return false;
    }
    let packs_nav = nav_coming || find(maps_dir, &m.map, "nav").and_then(|p| std::fs::read(p).ok()).is_some_and(|b| sha_hex(&b).eq_ignore_ascii_case(&m.nav_sha256));
    if !packs_nav {
        return false;
    }
    let Some(have) = find(maps_dir, &m.map, "jmp").and_then(|p| std::fs::read(p).ok()) else { return true };
    let sha = sha_hex(&have);
    if sha.eq_ignore_ascii_case(&m.jmp_sha256) {
        return false;
    }
    jmp_replaceable(&have, &sha, &shipped())
}

/// A .jmp the pack may write over or take away: one it published, or one gm_botnav's finder wrote (never one with
/// the app's own mark, or anything else: someone's own)
fn jmp_replaceable(have: &[u8], sha: &str, shipped: &std::collections::HashSet<String>) -> bool {
    let text = String::from_utf8_lossy(have);
    if text.lines().any(|l| l.trim_start().starts_with(JMP_OWN_MARK)) {
        return false;
    }
    shipped.contains(&sha.to_ascii_lowercase()) || text.lines().next().is_some_and(|l| l.trim_start().starts_with(JMP_FOUND_IN_GAME))
}

/// How a pack file comes down: in parts (HTTP ranges), each part asked for with its own wait, so a
/// slow connection gets a 13 MB nav (zm_deko2's) as long as bytes keep coming. A part that brings
/// nothing `idle_tries` times in a row is a stalled download; one that brings some carries on from
/// where it stopped. The whole file may take a minute plus its size at `min_rate`.
#[derive(Clone, Copy, Debug)]
struct Pace {
    part: u64,
    part_wait: Duration,
    idle_tries: u32,
    /// bytes a second
    min_rate: u64,
}

/// 1 MB parts of 30 s each: every connection from about 300 kbit/s up gets each part in one go,
/// a slower one in several; a stall is given up on after about a minute and a half.
const PACE: Pace = Pace { part: 1024 * 1024, part_wait: Duration::from_secs(30), idle_tries: 3, min_rate: 8 * 1024 };

fn get(url: &str) -> Result<Vec<u8>, String> {
    get_paced(url, &PACE)
}

/// The longest a whole file of `size` bytes may take
fn allowed(size: u64, p: &Pace) -> Duration {
    Duration::from_secs(60) + Duration::from_secs(size / p.min_rate.max(1))
}

/// "bytes 0-99/13006320" -> (0, 13006320)
fn content_range(r: &reqwest::blocking::Response) -> Option<(u64, u64)> {
    let v = r.headers().get(reqwest::header::CONTENT_RANGE)?.to_str().ok()?;
    let (span, total) = v.strip_prefix("bytes ")?.split_once('/')?;
    Some((span.split_once('-')?.0.trim().parse().ok()?, total.trim().parse().ok()?))
}

fn get_paced(url: &str, p: &Pace) -> Result<Vec<u8>, String> {
    let started = Instant::now();
    let mut out: Vec<u8> = Vec::new();
    let mut total: Option<u64> = None;
    let mut idle = 0;
    loop {
        if let Some(t) = total {
            if out.len() as u64 >= t {
                return Ok(out);
            }
            if started.elapsed() > allowed(t, p) {
                return Err(format!("the download was too slow ({} of {} KB in {} s)", out.len() / 1024, t / 1024, started.elapsed().as_secs()));
            }
        }
        let from = out.len() as u64;
        let ask = sys::http().get(url).header(reqwest::header::RANGE, format!("bytes={from}-{}", from + p.part - 1)).timeout(p.part_wait).send();
        let r = match ask {
            Ok(r) => r,
            // (unreachable before anything came: offline, or the server's down; tried again later)
            Err(e) if out.is_empty() && idle == 0 => return Err(format!("couldn't reach the download server ({e})")),
            Err(e) => {
                idle += 1;
                if idle >= p.idle_tries {
                    return Err(format!("the download stopped ({e})"));
                }
                continue;
            }
        };
        let status = r.status();
        if status == reqwest::StatusCode::OK {
            // (a server that sends the whole file whatever part is asked for)
            return whole(r, url, p);
        }
        if status != reqwest::StatusCode::PARTIAL_CONTENT {
            return Err(format!("the download server said {status}"));
        }
        let Some((at, size)) = content_range(&r) else {
            return Err("the download server sent a part without saying which".into());
        };
        if at != from || size > MAX_FILE || total.is_some_and(|t| t != size) {
            return Err("the file changed on the download server while it came".into());
        }
        total = Some(size);
        let before = out.len();
        // (what came before a slow part ran out of time is kept: the next part starts after it)
        let read = r.take((size - from).min(p.part)).read_to_end(&mut out);
        if out.len() > before {
            idle = 0;
        } else {
            idle += 1;
            if idle >= p.idle_tries {
                let why = read.err().map(|e| e.to_string()).unwrap_or_else(|| "nothing came".into());
                return Err(format!("the download stalled ({why})"));
            }
        }
    }
}

/// A whole-file answer: read under a wait for its size (asked again with that wait when the part's
/// wait is too short for it).
fn whole(r: reqwest::blocking::Response, url: &str, p: &Pace) -> Result<Vec<u8>, String> {
    let size = r.content_length();
    if size.is_some_and(|n| n > MAX_FILE) {
        return Err("the file is bigger than a pack file can be".into());
    }
    let r = if size.is_some_and(|n| n <= p.part) {
        r
    } else {
        drop(r);
        let wait = allowed(size.unwrap_or(MAX_FILE), p);
        sys::http().get(url).timeout(wait).send().map_err(|e| format!("couldn't reach the download server ({e})"))?
    };
    if !r.status().is_success() {
        return Err(format!("the download server said {}", r.status()));
    }
    let mut out = Vec::new();
    r.take(MAX_FILE).read_to_end(&mut out).map_err(|e| format!("the download stopped ({e})"))?;
    Ok(out)
}

/// Writes `bytes` to `dest` in one step (a running game never reads half a file).
fn write_whole(dest: &Path, bytes: &[u8]) -> std::io::Result<()> {
    // (a read-only file there can't be replaced on Windows; and the rename is retried there
    // while an antivirus scan holds the file)
    if dest.exists() {
        sys::make_writable(dest);
    }
    sys::write_atomic(dest, bytes)
}

/// Puts the pair in: the nav and its map knowledge, both checked against the list. `keep_going`:
/// whether the game still has Loner-Strike (checked again just before writing, under PASS, so a
/// removal running at the same time never leaves a file behind): Ok(false) when it doesn't.
fn install(game_dir: &Path, maps_dir: &Path, m: &PackMap, step: &Step, fetch: &dyn Fn(&str) -> Result<Vec<u8>, String>, keep_going: &dyn Fn(&Path) -> bool) -> Result<bool, String> {
    let pair = matches!(step, Step::Add | Step::Replace);
    let nav = if pair { fetch(&format!("{FILE_BASE}{}.nav", m.map))? } else { Vec::new() };
    if pair && sha_hex(&nav) != m.nav_sha256 {
        return Err(format!("{}.nav didn't download whole", m.map));
    }
    let lsv = if *step == Step::Lines { Vec::new() } else { fetch(&format!("{FILE_BASE}{}.lsv", m.map))? };
    if *step != Step::Lines && sha_hex(&lsv) != m.lsv_sha256 {
        return Err(format!("{}.lsv didn't download whole", m.map));
    }
    // (a surf map's lines, with the pair or on their own. With the pair, lines that didn't come
    // don't hold it up: the brain works lines out in-game meanwhile, and they're tried again next run)
    let lss = if lines_due(maps_dir, m) {
        match fetch(&format!("{FILE_BASE}{}.lss", m.map)) {
            Ok(x) if sha_hex(&x).eq_ignore_ascii_case(&m.lss_sha256) => Some(x),
            Ok(_) if *step == Step::Lines => return Err(format!("{}.lss didn't download whole", m.map)),
            Err(e) if *step == Step::Lines => return Err(e),
            _ => None,
        }
    } else {
        None
    };
    // (the jump links the same way)
    let jmp = if jumps_due(maps_dir, m, pair) {
        match fetch(&format!("{FILE_BASE}{}.jmp", m.map)) {
            Ok(x) if sha_hex(&x).eq_ignore_ascii_case(&m.jmp_sha256) => Some(x),
            Ok(_) if *step == Step::Lines => return Err(format!("{}.jmp didn't download whole", m.map)),
            Err(e) if *step == Step::Lines => return Err(e),
            _ => None,
        }
    } else {
        None
    };
    let _pass = PASS.lock().unwrap_or_else(|p| p.into_inner());
    if !keep_going(game_dir) {
        return Ok(false);
    }
    // (over a differently written name of the same file, not beside it)
    // (a new one named as the map file is, whatever case the list writes it in)
    let stem = stem_as_played(maps_dir, &m.map);
    let nav_dest = find(maps_dir, &m.map, "nav").unwrap_or_else(|| maps_dir.join(format!("{stem}.nav")));
    let lsv_dest = find(maps_dir, &m.map, "lsv").unwrap_or_else(|| maps_dir.join(format!("{stem}.lsv")));
    // (not while a server sync is copying navs: it would send half a pair)
    let _placing = crate::navs::PLACING.lock().unwrap_or_else(|p| p.into_inner());
    let mut ledger = Ledger::open(game_dir);
    // (the lines first: the brain reads them when the map starts, and a nav coming in makes the plugin start it again)
    if let Some(lss) = &lss {
        let lss_dest = find(maps_dir, &m.map, "lss").unwrap_or_else(|| maps_dir.join(format!("{stem}.lss")));
        ledger.note(game_dir, &lss_dest)?;
        write_whole(&lss_dest, lss).map_err(|e| format!("couldn't save {}.lss ({e})", m.map))?;
    }
    if let Some(jmp) = &jmp {
        let jmp_dest = find(maps_dir, &m.map, "jmp").unwrap_or_else(|| maps_dir.join(format!("{stem}.jmp")));
        ledger.note(game_dir, &jmp_dest)?;
        write_whole(&jmp_dest, jmp).map_err(|e| format!("couldn't save {}.jmp ({e})", m.map))?;
    }
    // (map knowledge first: a nav without its own knowledge would have the brain rebuild it)
    if *step != Step::Lines {
        ledger.note(game_dir, &lsv_dest)?;
        write_whole(&lsv_dest, &lsv).map_err(|e| format!("couldn't save {}.lsv ({e})", m.map))?;
    }
    if pair {
        ledger.note(game_dir, &nav_dest)?;
        write_whole(&nav_dest, &nav).map_err(|e| format!("couldn't save {}.nav ({e})", m.map))?;
    }
    Ok(true)
}

// ---- what the pack put in a game, for undoing it (U3) ------------------------------------------

/// One pack run's writes at a time, and a removal (undo) never in the middle of one.
static PASS: Mutex<()> = Mutex::new(());
const LEDGER: &str = "navpack.json";
const SET_ASIDE: &str = "backup-navpack";

/// A game's navpack.json: each file the pack wrote ("maps/de_dust2.nav"), and where the player's
/// own file it replaced was copied (None: there was none, or it was Loner-Strike's own).
#[derive(Default, serde::Serialize, Deserialize)]
struct Ledger {
    #[serde(default)]
    files: BTreeMap<String, Option<String>>,
    #[serde(skip)]
    path: PathBuf,
}

impl Ledger {
    fn open(game_dir: &Path) -> Ledger {
        let path = game_dir.join(crate::setup::record::RECORD_DIR).join(LEDGER);
        let mut l: Ledger = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        l.path = path;
        l
    }

    /// Before the pack writes `dest`: noted (saved at once), and the player's own file there copied
    /// aside the first time (one from before Loner-Strike: crate::setup::record::was_there_before).
    fn note(&mut self, game_dir: &Path, dest: &Path) -> Result<(), String> {
        let rel = dest.strip_prefix(game_dir).map(|r| r.to_string_lossy().replace('\\', "/")).map_err(|_| "a pack file outside the game".to_string())?;
        if self.files.contains_key(&rel) {
            return Ok(());
        }
        // (never makes the game's record folder: a game without one has no Loner-Strike to note
        // the file for, and a removal that just took the folder away would leave it untracked)
        if !self.path.parent().is_some_and(Path::is_dir) {
            return Err(crate::i18n::Msg::new("navs.lonerStrikeIsntSet", "Loner-Strike isn't set up in this game").en().into());
        }
        let mut aside = None;
        if dest.is_file() && crate::setup::record::was_there_before(game_dir, &rel) {
            let to = game_dir.join(crate::setup::record::RECORD_DIR).join(SET_ASIDE).join(&rel);
            if let Some(d) = to.parent() {
                std::fs::create_dir_all(d).map_err(|e| format!("couldn't keep {rel} ({e})"))?;
            }
            crate::setup::record::copy2(dest, &to).map_err(|e| format!("couldn't keep {rel} ({e})"))?;
            aside = Some(format!("{SET_ASIDE}/{rel}"));
        }
        self.files.insert(rel, aside);
        sys::write_atomic(&self.path, serde_json::to_string_pretty(self).unwrap_or_default().as_bytes()).map_err(|e| format!("couldn't note the pack's files ({e})"))
    }
}

/// Loner-Strike removed from a game: the pack's files taken away, and the player's own put back.
/// What couldn't be done, in words (the record keeps the game's record folder until it's all done).
pub fn undo(game_dir: &Path) -> Vec<String> {
    let _pass = PASS.lock().unwrap_or_else(|p| p.into_inner());
    let ledger = Ledger::open(game_dir);
    let mut failed = vec![];
    for (rel, aside) in &ledger.files {
        let Some(full) = crate::setup::record::inside(game_dir, rel) else { continue };
        // (jump links someone changed since the pack wrote them - the app marks them: the Nav Fixer keeps them
        // to the nav it saves - are theirs now)
        if rel.to_ascii_lowercase().ends_with(".jmp") && std::fs::read(&full).is_ok_and(|b| String::from_utf8_lossy(&b).lines().any(|l| l.trim_start().starts_with(JMP_OWN_MARK))) {
            continue;
        }
        let r = match aside {
            Some(a) => crate::setup::record::copy2(&game_dir.join(crate::setup::record::RECORD_DIR).join(a), &full),
            None if full.exists() => std::fs::remove_file(&full),
            None => Ok(()),
        };
        if let Err(e) = r {
            failed.push(format!("{rel} ({e})"));
        }
    }
    if failed.is_empty() {
        let dir = game_dir.join(crate::setup::record::RECORD_DIR);
        let _ = std::fs::remove_file(dir.join(LEDGER));
        let _ = std::fs::remove_dir_all(dir.join(SET_ASIDE));
    }
    failed
}

// ---- the pack files an older version laid without noting them (r63d Windows bench) ------------

/// The sha256 of every file the pack published (.nav, .lsv, .lss: current and earlier lists, and
/// the earlier pack navs their entries replace), never one of the games' own files
/// (scripts/navpack-shipped.py).
const SHIPPED: &str = include_str!("navpack_shipped.txt");
/// The last list a run here read, in the app's folder (its files count as shipped too)
const LAST_LIST: &str = "navpack-list.json";

/// SHIPPED, and the files of the last list read here (only what it publishes: an entry's
/// "replaces" can be Valve's own nav, which a _cz map's pack nav gives way to)
fn shipped() -> std::collections::HashSet<String> {
    let mut set: std::collections::HashSet<String> = SHIPPED.lines().map(str::trim).filter(|l| l.len() == 64 && !l.starts_with('#')).map(str::to_string).collect();
    if let Some(list) = std::fs::read(sys::app_dir().join(LAST_LIST)).ok().and_then(|b| serde_json::from_slice::<PackList>(&b).ok()) {
        for m in list.maps {
            set.extend([m.nav_sha256, m.lsv_sha256, m.lss_sha256, m.jmp_sha256].into_iter().filter(|h| h.len() == 64).map(|h| h.to_ascii_lowercase()));
        }
    }
    set
}

/// A file the nav pack published (SHIPPED or the last list read here), by its sha256 (lower-case hex)
pub fn is_shipped(sha: &str) -> bool {
    static SET: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();
    SET.get_or_init(shipped).contains(&sha.to_ascii_lowercase())
}

fn pack_file(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.ends_with(".nav") || n.ends_with(".lsv") || n.ends_with(".lss") || n.ends_with(".jmp")
}

fn game_id(game_dir: &Path) -> String {
    game_dir.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

/// What the pack files left in a game's maps folder after undo are: those an older version
/// (1.1.0, before the ledger) laid without noting them. Each is one of the pack's files, by its
/// sha256, and only those: the player's own navs, and navs the bots learned, are never matched.
#[derive(Debug, Default, PartialEq)]
pub struct Unnoted {
    /// beside the game's own files: removable ("maps/de_dust2.nav")
    pub extra: Vec<String>,
    /// the game's own files (Steam's) the pack wrote over with no copy kept: only Steam's
    /// Verify integrity of game files can put them back
    pub stock: Vec<String>,
}

pub fn unnoted(game_dir: &Path) -> Unnoted {
    unnoted_in(game_dir, &shipped())
}

fn unnoted_in(game_dir: &Path, set: &std::collections::HashSet<String>) -> Unnoted {
    let game = game_id(game_dir);
    let mut out = Unnoted::default();
    for e in std::fs::read_dir(game_dir.join("maps")).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !pack_file(&name) || !e.file_type().is_ok_and(|t| t.is_file()) {
            continue;
        }
        let Ok(b) = std::fs::read(e.path()) else { continue };
        if !set.contains(&sha_hex(&b)) {
            continue;
        }
        let rel = format!("maps/{name}");
        if crate::tools::doctor::is_stock(&rel, &game) {
            out.stock.push(rel);
        } else {
            out.extra.push(rel);
        }
    }
    out.extra.sort();
    out.stock.sort();
    out
}

/// Removes the pack files an older version laid unnoted (unnoted's extra), and the bot brain's map
/// knowledge for a nav removed with them (made for that nav alone: one the brain rebuilt there
/// since, which no list has). The game's own files it wrote over stay (unnoted's stock): a CZ map
/// keeps a nav until Steam puts Valve's back. What couldn't be removed, in words.
pub fn remove_unnoted(game_dir: &Path) -> Vec<String> {
    remove_unnoted_in(game_dir, &shipped())
}

fn remove_unnoted_in(game_dir: &Path, set: &std::collections::HashSet<String>) -> Vec<String> {
    let _pass = PASS.lock().unwrap_or_else(|p| p.into_inner());
    let found = unnoted_in(game_dir, set);
    let mut failed = vec![];
    let mut navs_gone = vec![];
    for rel in &found.extra {
        match std::fs::remove_file(game_dir.join(rel)) {
            Ok(()) if rel.to_ascii_lowercase().ends_with(".nav") => navs_gone.push(rel[5..rel.len() - 4].to_ascii_lowercase()),
            Ok(()) => {}
            Err(e) => failed.push(format!("{rel} ({e})")),
        }
    }
    let maps = game_dir.join("maps");
    for stem in navs_gone {
        if let Some(lsv) = find(&maps, &stem, "lsv") {
            let ours = std::fs::read(&lsv).is_ok_and(|b| b.get(0..4) == Some(b"LSV2"));
            if ours && !crate::tools::doctor::is_stock(&format!("maps/{stem}.lsv"), &game_id(game_dir)) {
                if let Err(e) = std::fs::remove_file(&lsv) {
                    failed.push(format!("maps/{stem}.lsv ({e})"));
                }
            }
        }
    }
    failed
}

/// The games in `hl` the pack is for: those with Loner-Strike's bots set up.
pub fn set_up_games(hl: &Path) -> Vec<&'static str> {
    GAMES.into_iter().filter(|g| set_up(&hl.join(g))).collect()
}

fn set_up(game_dir: &Path) -> bool {
    let rec = crate::setup::record::Record::open(game_dir);
    !rec.broken && (rec.installed("foundation") || rec.installed("core"))
}

/// What a run did.
#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    pub added: Vec<String>,
    pub replaced: Vec<String>,
    pub failed: Vec<(String, String)>,
}

/// Every map in the list against this game install's maps folders (all of them: tests).
pub fn run_with(hl: &Path, list: &PackList, fetch: &dyn Fn(&str) -> Result<Vec<u8>, String>) -> Outcome {
    run_games(hl, &GAMES, list, fetch, &|_| true)
}

/// The list against `games`' maps folders; `keep_going`: whether a game still wants them.
fn run_games(hl: &Path, games: &[&str], list: &PackList, fetch: &dyn Fn(&str) -> Result<Vec<u8>, String>, keep_going: &dyn Fn(&Path) -> bool) -> Outcome {
    let mut out = Outcome::default();
    for game in games {
        let game_dir = hl.join(game);
        let dir = game_dir.join("maps");
        if !dir.is_dir() {
            continue;
        }
        // (SEC-L3: the list comes from the download site as the files do, so a map name in it goes
        // into a path or a link only when it's a plain one, archive::safe_map)
        for m in list.maps.iter().filter(|m| crate::archive::safe_map(&m.map)) {
            let Some(step) = step_for(&dir, m) else { continue };
            match install(&game_dir, &dir, m, &step, fetch, keep_going) {
                Ok(true) => match step {
                    Step::Add => out.added.push(m.map.clone()),
                    Step::Replace | Step::Knowledge | Step::Lines => out.replaced.push(m.map.clone()),
                },
                // (Loner-Strike was taken out of the game meanwhile: nothing more for it)
                Ok(false) => break,
                Err(e) => out.failed.push((m.map.clone(), e)),
            }
        }
    }
    out
}

/// The published list, then every map this computer's game has (in the background: at setup,
/// at start, and after maps or mods come in).
pub fn run(hl: &Path) -> Result<Outcome, String> {
    let bytes = get(LIST_URL)?;
    let mut list: PackList = serde_json::from_slice(&bytes).map_err(|e| format!("the nav list couldn't be read ({e})"))?;
    // (kept for a removal: a list published after this build names files an older version laid unnoted)
    let _ = sys::write_atomic(&sys::app_dir().join(LAST_LIST), &bytes);
    // (LONER_STRIKE_NAVPACK_SKIP=ze_x,de_y: those maps' own navs stay, to try one before it's published)
    let skip = std::env::var("LONER_STRIKE_NAVPACK_SKIP").unwrap_or_default().to_lowercase();
    list.maps.retain(|m| !skip.split(',').any(|s| s.trim() == m.map));
    Ok(run_games(hl, &set_up_games(hl), &list, &get, &set_up))
}

/// Wakes the background run now: a game was found, a game folder added, a setup finished.
pub fn kick() {
    let (flag, cv) = &WAKE;
    *flag.lock().unwrap_or_else(|p| p.into_inner()) = true;
    cv.notify_all();
}

static WAKE: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

/// Waits up to `most`, or until kick: whether it was kicked.
fn wait(most: Duration) -> bool {
    let (flag, cv) = &WAKE;
    let g = flag.lock().unwrap_or_else(|p| p.into_inner());
    let (mut g, _) = cv.wait_timeout_while(g, most, |kicked| !*kicked).unwrap_or_else(|p| p.into_inner());
    std::mem::take(&mut *g)
}

/// After the app starts, the first run waits this long unless kicked (the start isn't slowed).
const FIRST_AFTER: Duration = Duration::from_secs(180);
const AGAIN_AFTER: Duration = Duration::from_secs(6 * 3600);
const RETRY_AFTER: Duration = Duration::from_secs(15 * 60);
/// How often it looks for a game newly found or set up.
const LOOK_EVERY: Duration = Duration::from_secs(60);

/// After a run: the next one in six hours, or in a quarter of an hour when a file didn't come (a
/// slow or broken connection: tried again soon, not left for six hours).
fn again_after(out: &Outcome) -> Duration {
    if out.failed.is_empty() { AGAIN_AFTER } else { RETRY_AFTER }
}

/// What the pack is for right now: the game and its set-up games (None: no game with Loner-Strike).
type Target = (PathBuf, Vec<&'static str>);

fn target() -> Option<Target> {
    let hl = crate::navs::local_hl()?;
    let games = set_up_games(&hl);
    (!games.is_empty()).then_some((hl, games))
}

/// Whether to run now: kicked, or (past the quiet start) a game the last run didn't cover, or due.
pub fn due(kicked: bool, now: Instant, quiet_until: Instant, next: Instant, target_changed: bool) -> bool {
    kicked || (now >= quiet_until && (target_changed || now >= next))
}

/// In the background: the first run a few minutes after the app starts, or at once when kicked;
/// then whenever a game is found or set up (looked for every minute), every six hours (new maps
/// from a mod or Get maps are picked up then; nothing is written while the game is running a map
/// that's being replaced, as the files go in whole), and a quarter of an hour after a failed try
/// (the list, or any file in it).
/// Quiet when the list can't be reached.
pub fn start_loop() {
    std::thread::spawn(|| {
        let started = Instant::now();
        let (mut quiet_until, mut next) = (started + FIRST_AFTER, started + FIRST_AFTER);
        let mut done_for: Option<Target> = None;
        loop {
            let kicked = wait(LOOK_EVERY);
            let now = Instant::now();
            let t = target();
            if !due(kicked, now, quiet_until, next, t.is_some() && t != done_for) {
                continue;
            }
            let Some((hl, games)) = t else {
                next = now + AGAIN_AFTER;
                continue;
            };
            match run(&hl) {
                Ok(out) => {
                    done_for = Some((hl, games));
                    next = now + again_after(&out);
                    if !out.added.is_empty() || !out.replaced.is_empty() || !out.failed.is_empty() {
                        eprintln!("nav pack: added {:?}, replaced {:?}, failed {:?}", out.added, out.replaced, out.failed);
                        for (map, why) in &out.failed {
                            crate::diagnostics::log_error("navpack", &format!("{map}: {why}"));
                        }
                    }
                    if !out.added.is_empty() || !out.replaced.is_empty() {
                        // to the servers running here, once the files count as settled (navs.rs SETTLE)
                        std::thread::spawn(|| {
                            std::thread::sleep(crate::navs::SETTLE + Duration::from_secs(5));
                            crate::servers::send_new_navs();
                        });
                    }
                }
                Err(_) => {
                    // (offline, or the list couldn't be read: again in a while, not in six hours)
                    quiet_until = now + RETRY_AFTER;
                    next = now + RETRY_AFTER;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nav(version: u32, bsp: u32, places: u16) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&0xFEEDFACEu32.to_le_bytes());
        b.extend_from_slice(&version.to_le_bytes());
        b.extend_from_slice(&bsp.to_le_bytes());
        b.extend_from_slice(&places.to_le_bytes());
        b.resize(2048, 0);
        b
    }

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ls-navpack-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("cstrike/maps")).unwrap();
        d
    }

    /// The real pack against a fake game folder (`LS_PACK_DIR=<pack> LS_MAPS_DIR=<game maps> cargo
    /// test pack_folder -- --ignored`): every map the folder has gets its pair, checked by sha.
    #[test]
    #[ignore]
    fn pack_folder() {
        let (Ok(pack), Ok(game)) = (std::env::var("LS_PACK_DIR"), std::env::var("LS_MAPS_DIR")) else { return };
        let pack = PathBuf::from(pack);
        let list: PackList = serde_json::from_slice(&std::fs::read(pack.join("list.json")).unwrap()).unwrap();
        let hl = dir("packrun");
        let maps = hl.join("cstrike/maps");
        let mut want = 0;
        for m in &list.maps {
            if let Some(src) = find(Path::new(&game), &m.map, "bsp") {
                std::fs::copy(&src, maps.join(format!("{}.bsp", m.map))).unwrap();
                want += 1;
            }
        }
        let fetch = |url: &str| -> Result<Vec<u8>, String> {
            let name = url.rsplit('/').next().unwrap_or_default();
            std::fs::read(pack.join(name)).map_err(|e| e.to_string())
        };
        let out = run_with(&hl, &list, &fetch);
        eprintln!("{out:?} (maps in the folder: {want})");
        for m in &list.maps {
            if maps.join(format!("{}.bsp", m.map)).exists() {
                assert!(find(&maps, &m.map, "nav").is_some() && find(&maps, &m.map, "lsv").is_some(), "{} got its pair", m.map);
            }
        }
        // a second run changes nothing
        let again = run_with(&hl, &list, &fetch);
        eprintln!("again: {again:?}");
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// cz-pass Z-06: Condition Zero's own navs under 1.6 names (Valve's list) give way to the pack's for a 1.6 map
    /// played from cstrike/maps; a 1.6 map whose pack pair is in cstrike already needs nothing in czero; CZ's own maps
    /// (de_dust2_cz) and a hand-made nav keep theirs
    #[test]
    fn condition_zero_gets_the_pack_for_its_16_maps() {
        let hl = dir("czero16");
        let (cs, cz) = (hl.join("cstrike/maps"), hl.join("czero/maps"));
        std::fs::create_dir_all(&cz).unwrap();
        // (Loner-Strike set up in czero, as the pack's runs only go to set-up games (set_up_games): without its
        // record folder the pack's ledger refuses to note a file - "Loner-Strike isn't set up in this game")
        std::fs::create_dir_all(hl.join("czero").join(crate::setup::record::RECORD_DIR)).unwrap();
        let packed = nav(5, 500, 12);
        let m = |name: &str| PackMap { map: name.into(), bsp: 500, nav_sha256: sha_hex(&packed), lsv_sha256: sha_hex(b"lsv"), replaces: vec![], lss_sha256: String::new(), jmp_sha256: String::new() };
        let bsp = vec![0u8; 500];
        // de_nuke: the 1.6 map in cstrike only, Valve's CZ nav (named, another version) in czero: replaced
        std::fs::write(cs.join("de_nuke.bsp"), &bsp).unwrap();
        std::fs::write(cz.join("de_nuke.nav"), nav(5, 499, 17)).unwrap();
        assert_eq!(step_for(&cz, &m("de_nuke")), Some(Step::Replace));
        // the same in cstrike: no nav there yet
        assert_eq!(step_for(&cs, &m("de_nuke")), Some(Step::Add));
        // de_train: no nav in czero, the pack's pair in cstrike already reaches CZ through fallback_dir
        std::fs::write(cs.join("de_train.bsp"), &bsp).unwrap();
        std::fs::write(cs.join("de_train.nav"), &packed).unwrap();
        std::fs::write(cs.join("de_train.lsv"), b"lsv").unwrap();
        assert_eq!(step_for(&cz, &m("de_train")), None);
        // ... but without it there (1.6 not set up), czero gets the pair itself
        std::fs::remove_file(cs.join("de_train.nav")).unwrap();
        assert_eq!(step_for(&cz, &m("de_train")), Some(Step::Add));
        // a named nav that isn't Valve's CZ one (hand-made) beside a 1.6 map: left alone
        std::fs::write(cs.join("de_custom.bsp"), &bsp).unwrap();
        std::fs::write(cz.join("de_custom.nav"), nav(5, 500, 9)).unwrap();
        assert_eq!(step_for(&cz, &m("de_custom")), None);
        // CZ's own map with its own bsp in czero: its named nav stays
        std::fs::write(cz.join("de_dust2_cz.bsp"), &bsp).unwrap();
        std::fs::write(cz.join("de_dust2_cz.nav"), nav(5, 500, 9)).unwrap();
        assert_eq!(step_for(&cz, &m("de_dust2_cz")), None);
        // and the replaced one, once in, is the pack's (only its knowledge would go in again)
        let fetch = |url: &str| -> Result<Vec<u8>, String> { Ok(if url.ends_with(".nav") { packed.clone() } else { b"lsv".to_vec() }) };
        let out = run_games(&hl, &["czero"], &PackList { maps: vec![m("de_nuke")] }, &fetch, &|_| true);
        assert_eq!(out.replaced, ["de_nuke"]);
        assert_eq!(std::fs::read(cz.join("de_nuke.nav")).unwrap(), packed);
        assert_eq!(step_for(&cz, &m("de_nuke")), None);
        let _ = std::fs::remove_dir_all(&hl);
    }

    #[test]
    fn reads_place_counts() {
        assert_eq!(place_count(&nav(5, 100, 23)), Some(23));
        assert_eq!(place_count(&nav(5, 100, 0)), Some(0));
        assert_eq!(place_count(&nav(4, 100, 9)), Some(0), "before version 5 there are no places");
        assert_eq!(place_count(b"not a nav"), None);
    }

    #[test]
    fn decides_by_version_and_names() {
        let hl = dir("steps");
        let maps = hl.join("cstrike/maps");
        std::fs::write(maps.join("de_x.bsp"), vec![0u8; 500]).unwrap();
        let packed = nav(5, 500, 12);
        let m = PackMap { map: "de_x".into(), bsp: 500, nav_sha256: sha_hex(&packed), lsv_sha256: sha_hex(b"lsv"), replaces: vec![], lss_sha256: String::new(), jmp_sha256: String::new() };
        assert_eq!(step_for(&maps, &m), Some(Step::Add), "no nav yet");
        std::fs::write(maps.join("de_x.nav"), nav(5, 500, 0)).unwrap();
        assert_eq!(step_for(&maps, &m), Some(Step::Replace), "a learned nav without names");
        std::fs::write(maps.join("de_x.nav"), nav(5, 500, 7)).unwrap();
        assert_eq!(step_for(&maps, &m), None, "a named nav stays");
        std::fs::write(maps.join("de_x.nav"), &packed).unwrap();
        assert_eq!(step_for(&maps, &m), Some(Step::Knowledge), "the pack's nav but not its map knowledge");
        let mut done = vec![0u8; 64];
        done[0..4].copy_from_slice(&0x3256_534Cu32.to_le_bytes());
        done[16..20].copy_from_slice(&4u32.to_le_bytes());
        std::fs::write(maps.join("de_x.lsv"), &done).unwrap();
        assert_eq!(step_for(&maps, &m), None, "a finished map knowledge of its own (any version) stays");
        done[16..20].copy_from_slice(&2u32.to_le_bytes());
        std::fs::write(maps.join("de_x.lsv"), &done).unwrap();
        assert_eq!(step_for(&maps, &m), Some(Step::Knowledge), "an unfinished one is topped up");
        std::fs::write(maps.join("de_x.lsv"), b"lsv").unwrap();
        assert_eq!(step_for(&maps, &m), None, "already the pack's pair");
        let other = PackMap { bsp: 501, ..m.clone() };
        assert_eq!(step_for(&maps, &other), None, "another version of the map");
        // an update to the pack: our earlier named nav is replaced, a hand-made named one isn't
        let old_ours = nav(5, 500, 9);
        std::fs::write(maps.join("de_x.nav"), &old_ours).unwrap();
        let newer = PackMap { nav_sha256: sha_hex(&nav(5, 500, 10)), replaces: vec![sha_hex(&old_ours).to_uppercase()], ..m.clone() };
        assert_eq!(step_for(&maps, &newer), Some(Step::Replace), "an earlier pack nav of ours");
        std::fs::write(maps.join("de_x.nav"), nav(5, 500, 11)).unwrap();
        assert_eq!(step_for(&maps, &newer), None, "a hand-made named nav still stays");
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// H3 (c13 Arch bench): a game found or set up after the first run is caught within a minute
    /// (not six hours later), a kick runs it at once, and nothing runs in the app's first minutes
    #[test]
    fn runs_when_a_game_turns_up() {
        let t0 = Instant::now();
        let quiet = t0 + FIRST_AFTER;
        let next = quiet;
        assert!(!due(false, t0 + Duration::from_secs(60), quiet, next, true), "the start isn't slowed");
        assert!(due(true, t0 + Duration::from_secs(5), quiet, next, false), "setup finished: at once");
        assert!(due(false, quiet, quiet, next, false), "the first run");
        // the first run found no game: six hours on, but a game set up later is seen a minute after
        let later = t0 + Duration::from_secs(600);
        assert!(!due(false, later, quiet, later + AGAIN_AFTER, false));
        assert!(due(false, later, quiet, later + AGAIN_AFTER, true));
        // a kick wakes the wait straight away
        let woke = std::thread::spawn(|| {
            let at = Instant::now();
            (wait(Duration::from_secs(20)), at.elapsed())
        });
        std::thread::sleep(Duration::from_millis(200));
        kick();
        let (kicked, took) = woke.join().unwrap();
        assert!(kicked && took < Duration::from_secs(5), "{took:?}");
    }

    fn set_up_here(game_dir: &Path) {
        let mut rec = crate::setup::record::Record::open(game_dir);
        rec.begin("foundation");
        rec.done("foundation", serde_json::json!(1)).unwrap();
    }

    /// Only a game with Loner-Strike's bots gets the pack (U3: never one it isn't in)
    #[test]
    fn only_games_with_loner_strike() {
        let hl = dir("setup-only");
        std::fs::create_dir_all(hl.join("czero/maps")).unwrap();
        assert!(set_up_games(&hl).is_empty());
        set_up_here(&hl.join("cstrike"));
        assert_eq!(set_up_games(&hl), vec!["cstrike"]);
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// SEC-L3: a map name in the list that isn't a plain one (archive::safe_map) is passed over:
    /// nothing fetched or written for it, whatever the game folder has
    #[test]
    fn only_plain_map_names_from_the_list() {
        let hl = dir("names");
        let maps = hl.join("cstrike/maps");
        for m in ["de_ok", "de x", "de_ok;y"] {
            std::fs::write(maps.join(format!("{m}.bsp")), vec![0u8; 300]).unwrap();
        }
        let packed = nav(5, 300, 6);
        let pair = |m: &str| PackMap { map: m.into(), bsp: 300, nav_sha256: sha_hex(&packed), lsv_sha256: sha_hex(b"k"), replaces: vec![], lss_sha256: String::new(), jmp_sha256: String::new() };
        let list = PackList { maps: vec![pair("de x"), pair("de_ok;y"), pair("de_ok")] };
        let asked = std::sync::Mutex::new(Vec::<String>::new());
        let p2 = packed.clone();
        let fetch = |url: &str| -> Result<Vec<u8>, String> {
            asked.lock().unwrap().push(url.to_string());
            Ok(if url.ends_with(".nav") { p2.clone() } else { b"k".to_vec() })
        };
        set_up_here(&hl.join("cstrike"));
        let out = run_games(&hl, &["cstrike"], &list, &fetch, &|_| true);
        assert_eq!((out.added, out.failed.len()), (vec!["de_ok".to_string()], 0), "{:?}", out.failed);
        assert!(asked.lock().unwrap().iter().all(|u| u.contains("/de_ok.")), "{:?}", asked.lock().unwrap());
        assert!(!maps.join("de x.nav").exists() && !maps.join("de_ok;y.nav").exists() && maps.join("de_ok.nav").exists());
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// A map file written in mixed case gets its pair under the same name (a case-sensitive Linux server finds
    /// maps/hnscn_SMario.nav for hnscn_SMario.bsp, not the list's lower-case hnscn_smario.nav)
    #[test]
    fn the_pair_is_named_as_the_map_file_is() {
        let hl = dir("mixedcase");
        let maps = hl.join("cstrike/maps");
        std::fs::write(maps.join("hnscn_SMario.bsp"), vec![0u8; 300]).unwrap();
        let packed = nav(5, 300, 6);
        let list = PackList { maps: vec![PackMap { map: "hnscn_smario".into(), bsp: 300, nav_sha256: sha_hex(&packed), lsv_sha256: sha_hex(b"k"), replaces: vec![], lss_sha256: String::new(), jmp_sha256: String::new() }] };
        let p2 = packed.clone();
        let fetch = move |url: &str| -> Result<Vec<u8>, String> { Ok(if url.ends_with(".nav") { p2.clone() } else { b"k".to_vec() }) };
        set_up_here(&hl.join("cstrike"));
        let out = run_games(&hl, &["cstrike"], &list, &fetch, &|_| true);
        assert_eq!(out.added, vec!["hnscn_smario".to_string()], "{:?}", out.failed);
        let names: Vec<String> = std::fs::read_dir(&maps).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert!(names.contains(&"hnscn_SMario.nav".to_string()) && names.contains(&"hnscn_SMario.lsv".to_string()), "{names:?}");
        assert!(!names.iter().any(|n| n == "hnscn_smario.nav"), "{names:?}");
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// U3: removing Loner-Strike takes the pack's files away and puts back the player's own nav
    #[test]
    fn undo_puts_the_game_back() {
        let hl = dir("undo");
        let game = hl.join("cstrike");
        let maps = game.join("maps");
        for m in ["de_y", "de_z"] {
            std::fs::write(maps.join(format!("{m}.bsp")), vec![0u8; 300]).unwrap();
        }
        // the player's own nav (learned before Loner-Strike: no place names), there before setup
        let theirs = nav(5, 300, 0);
        std::fs::write(maps.join("de_z.nav"), &theirs).unwrap();
        set_up_here(&game);
        assert!(crate::setup::record::was_there_before(&game, "maps/de_z.nav"));
        assert!(!crate::setup::record::was_there_before(&game, "maps/de_y.nav"));
        let packed = nav(5, 300, 6);
        let pair = |m: &str| PackMap { map: m.into(), bsp: 300, nav_sha256: sha_hex(&packed), lsv_sha256: sha_hex(b"k"), replaces: vec![], lss_sha256: String::new(), jmp_sha256: String::new() };
        let list = PackList { maps: vec![pair("de_y"), pair("de_z")] };
        let p2 = packed.clone();
        let fetch = move |url: &str| -> Result<Vec<u8>, String> { Ok(if url.ends_with(".nav") { p2.clone() } else { b"k".to_vec() }) };
        let out = run_with(&hl, &list, &fetch);
        assert_eq!((out.added, out.replaced), (vec!["de_y".to_string()], vec!["de_z".to_string()]));
        assert_eq!(std::fs::read(maps.join("de_z.nav")).unwrap(), packed);
        assert!(undo(&game).is_empty());
        assert_eq!(std::fs::read(maps.join("de_z.nav")).unwrap(), theirs, "the player's own back");
        for f in ["de_y.nav", "de_y.lsv", "de_z.lsv"] {
            assert!(!maps.join(f).exists(), "{f} taken away");
        }
        assert!(!game.join("addons/loner-strike/navpack.json").exists());
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// U3: a full removal also takes away what the bots learned for stock maps or maps that are gone,
    /// and Loner-Strike's lines in userconfig.cfg; the player's own files stay
    #[test]
    fn a_full_removal_leaves_only_the_players_files() {
        let hl = dir("full");
        let game = hl.join("cstrike");
        let maps = game.join("maps");
        std::fs::write(maps.join("de_mine.nav"), b"mine").unwrap();
        std::fs::write(game.join("userconfig.cfg"), "bind \"q\" \"lastinv\"\r\n").unwrap();
        set_up_here(&game);
        // learned since: a stock map, a map that's gone, a downloaded map that stays
        std::fs::write(maps.join("de_dust2.bsp"), b"x").unwrap();
        for f in ["de_dust2.nav", "de_dust2.lsv", "aim_gone.nav", "aim_kept.nav"] {
            std::fs::write(maps.join(f), b"learned").unwrap();
        }
        std::fs::write(maps.join("aim_kept.bsp"), b"x").unwrap();
        let cfg = crate::playvoice::with_block_of(&std::fs::read_to_string(game.join("userconfig.cfg")).unwrap(), &["bind \"F9\" \"ls_overlay\"".into()], crate::overlay::KEY_START, crate::overlay::KEY_END);
        // (the jump throw key in both marker styles: the shared one and 1.2 betas')
        let cfg = crate::practice::jumpthrow_text(&cfg, "v");
        let cfg = format!("{cfg}{}\r\nbind \"x\" \"+ls_jt\"\r\n{}\r\n", crate::practice::JT_LEGACY_START, crate::practice::JT_LEGACY_END);
        std::fs::write(game.join("userconfig.cfg"), &cfg).unwrap();
        crate::setup::record::Record::open(&game).uninstall(None).unwrap();
        for f in ["de_dust2.nav", "de_dust2.lsv", "aim_gone.nav"] {
            assert!(!maps.join(f).exists(), "{f} goes");
        }
        assert!(maps.join("de_mine.nav").exists() && maps.join("aim_kept.nav").exists() && maps.join("de_dust2.bsp").exists());
        assert_eq!(std::fs::read_to_string(game.join("userconfig.cfg")).unwrap(), "bind \"q\" \"lastinv\"\r\n");
        // a userconfig.cfg with only our lines goes
        std::fs::write(game.join("userconfig.cfg"), crate::playvoice::with_block_of("", &["bind \"F9\" \"ls_overlay\"".into()], crate::overlay::KEY_START, crate::overlay::KEY_END)).unwrap();
        crate::setup::record::clean_userconfig(&game).unwrap();
        assert!(!game.join("userconfig.cfg").exists());
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// S-012: a pack run waiting on the pack's lock while Loner-Strike is removed from the game
    /// writes nothing once it gets the lock, and nothing makes the record folder again
    #[test]
    fn a_removal_stops_a_waiting_pack_run() {
        let hl = dir("race");
        let game = hl.join("cstrike");
        let maps = game.join("maps");
        std::fs::write(maps.join("de_r.bsp"), vec![0u8; 300]).unwrap();
        set_up_here(&game);
        assert!(set_up(&game));
        let held = PASS.lock().unwrap_or_else(|p| p.into_inner());
        let g2 = game.clone();
        let removal = std::thread::spawn(move || crate::setup::record::Record::open(&g2).uninstall(None));
        // the removal waits on the lock in undo; before it does, the game no longer counts as set up
        let deadline = Instant::now() + Duration::from_secs(20);
        while set_up(&game) {
            assert!(Instant::now() < deadline, "the record wasn't saved before undo");
            std::thread::sleep(Duration::from_millis(20));
        }
        drop(held);
        removal.join().unwrap().unwrap();
        assert!(!game.join(crate::setup::record::RECORD_DIR).exists());
        let packed = nav(5, 300, 6);
        let list = PackList { maps: vec![PackMap { map: "de_r".into(), bsp: 300, nav_sha256: sha_hex(&packed), lsv_sha256: sha_hex(b"k"), replaces: vec![], lss_sha256: String::new(), jmp_sha256: String::new() }] };
        let p2 = packed.clone();
        let fetch = move |url: &str| -> Result<Vec<u8>, String> { Ok(if url.ends_with(".nav") { p2.clone() } else { b"k".to_vec() }) };
        assert_eq!(run_games(&hl, &["cstrike"], &list, &fetch, &set_up), Outcome::default());
        assert!(find(&maps, "de_r", "nav").is_none() && find(&maps, "de_r", "lsv").is_none());
        // (and the ledger never makes the record folder)
        assert!(Ledger::open(&game).note(&game, &maps.join("de_r.nav")).is_err());
        assert!(!game.join(crate::setup::record::RECORD_DIR).exists());
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// How the stand-in download server answers
    #[derive(Clone, Copy)]
    enum Serve {
        /// the parts asked for, `per_tick` bytes every `tick_ms`
        Parts { per_tick: usize, tick_ms: u64 },
        /// the parts asked for, but the first one past `at` stops there and hangs
        StallOnce { at: usize },
        /// the whole file whatever part is asked for
        Whole,
        /// never answers
        Silent,
    }

    /// A stand-in for dl.lonerstrike.com serving `body`; the Range of every request it got
    fn serve(body: Vec<u8>, how: Serve) -> (String, std::sync::Arc<Mutex<Vec<String>>>) {
        use std::io::Write;
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/navs/zm_big.nav", l.local_addr().unwrap());
        let asked = std::sync::Arc::new(Mutex::new(Vec::new()));
        let (a, stalled) = (asked.clone(), std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)));
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                let (body, a, stalled) = (body.clone(), a.clone(), stalled.clone());
                std::thread::spawn(move || {
                    let mut c = c;
                    let mut req = Vec::new();
                    let mut b = [0u8; 1024];
                    while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                        match c.read(&mut b) {
                            Ok(0) | Err(_) => return,
                            Ok(n) => req.extend_from_slice(&b[..n]),
                        }
                    }
                    let text = String::from_utf8_lossy(&req).to_lowercase();
                    let range = text.lines().find_map(|l| l.strip_prefix("range: bytes=")).unwrap_or("").trim().to_string();
                    a.lock().unwrap().push(range.clone());
                    let (from, to) = range.split_once('-').map(|(f, t)| (f.parse::<usize>().unwrap_or(0), t.parse::<usize>().unwrap_or(usize::MAX))).unwrap_or((0, usize::MAX));
                    let to = to.min(body.len() - 1);
                    let part = |c: &mut std::net::TcpStream| {
                        let _ = c.write_all(format!("HTTP/1.1 206 Partial\r\nContent-Range: bytes {from}-{to}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len(), to + 1 - from).as_bytes());
                    };
                    match how {
                        Serve::Silent => std::thread::sleep(Duration::from_secs(5)),
                        Serve::Whole => {
                            let _ = c.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes());
                            let _ = c.write_all(&body);
                        }
                        Serve::Parts { per_tick, tick_ms } => {
                            part(&mut c);
                            for chunk in body[from..=to].chunks(per_tick) {
                                if c.write_all(chunk).is_err() {
                                    return;
                                }
                                std::thread::sleep(Duration::from_millis(tick_ms));
                            }
                        }
                        Serve::StallOnce { at } => {
                            part(&mut c);
                            if from < at && at <= to && !stalled.swap(true, std::sync::atomic::Ordering::SeqCst) {
                                let _ = c.write_all(&body[from..at]);
                                let _ = c.flush();
                                std::thread::sleep(Duration::from_secs(3));
                                return;
                            }
                            let _ = c.write_all(&body[from..=to]);
                        }
                    }
                });
            }
        });
        (url, asked)
    }

    fn big(n: usize) -> Vec<u8> {
        (0..n).map(|i| (i * 7 % 251) as u8).collect()
    }

    const TEST_PACE: Pace = Pace { part: 8192, part_wait: Duration::from_millis(500), idle_tries: 3, min_rate: 1024 };

    /// U-085: a connection too slow for any one request to bring a part still gets the file, a
    /// part at a time, each carrying on where the last stopped
    #[test]
    fn a_slow_connection_gets_the_whole_file() {
        let body = big(40 * 1024);
        // (about 10 KB/s: a part of 8 KB takes 0.8 s, longer than its 0.5 s wait)
        let (url, asked) = serve(body.clone(), Serve::Parts { per_tick: 1024, tick_ms: 100 });
        let started = Instant::now();
        assert_eq!(get_paced(&url, &TEST_PACE).map(|b| b == body), Ok(true));
        assert!(started.elapsed() < Duration::from_secs(30));
        let asked = asked.lock().unwrap().clone();
        assert_eq!(asked[0], "0-8191");
        assert!(asked.len() > 5, "more parts than 40 KB / 8 KB: each slow one carried on where it stopped ({asked:?})");
        assert!(asked.iter().any(|r| !r.starts_with("0-") && r.split('-').next().unwrap().parse::<usize>().unwrap() % 8192 != 0), "{asked:?}");
    }

    #[test]
    fn a_download_that_stalls_carries_on() {
        let body = big(30 * 1024);
        let (url, asked) = serve(body.clone(), Serve::StallOnce { at: 12_000 });
        assert_eq!(get_paced(&url, &TEST_PACE).map(|b| b == body), Ok(true));
        let asked = asked.lock().unwrap().clone();
        assert!(asked.contains(&"12000-20191".to_string()), "after the stall it asks from the byte it got to: {asked:?}");
    }

    #[test]
    fn a_server_without_parts_sends_it_whole() {
        let body = big(30 * 1024);
        let (url, _) = serve(body.clone(), Serve::Whole);
        assert_eq!(get_paced(&url, &TEST_PACE).map(|b| b == body), Ok(true));
        let small = big(1000);
        let (url, _) = serve(small.clone(), Serve::Whole);
        assert_eq!(get_paced(&url, &TEST_PACE).map(|b| b == small), Ok(true));
    }

    #[test]
    fn a_silent_server_fails_soon() {
        let (url, _) = serve(big(1000), Serve::Silent);
        let started = Instant::now();
        assert!(get_paced(&url, &TEST_PACE).is_err());
        assert!(started.elapsed() < Duration::from_secs(4), "{:?}", started.elapsed());
        // (and a file that didn't come is tried again in a quarter of an hour, not six hours)
        assert_eq!(again_after(&Outcome { failed: vec![("zm_deko2".into(), "stalled".into())], ..Default::default() }), RETRY_AFTER);
        assert_eq!(again_after(&Outcome { added: vec!["de_x".into()], ..Default::default() }), AGAIN_AFTER);
    }

    #[test]
    fn installs_checked_pairs_only() {
        let hl = dir("install");
        let maps = hl.join("cstrike/maps");
        std::fs::write(maps.join("DE_Y.bsp"), vec![0u8; 300]).unwrap();
        set_up_here(&hl.join("cstrike"));
        let packed = nav(5, 300, 4);
        let good = PackMap { map: "de_y".into(), bsp: 300, nav_sha256: sha_hex(&packed), lsv_sha256: sha_hex(b"knowledge"), replaces: vec![], lss_sha256: String::new(), jmp_sha256: String::new() };
        let list = PackList { maps: vec![good.clone()] };
        let p2 = packed.clone();
        let fetch = move |url: &str| -> Result<Vec<u8>, String> { Ok(if url.ends_with(".nav") { p2.clone() } else { b"knowledge".to_vec() }) };
        let out = run_with(&hl, &list, &fetch);
        assert_eq!(out.added, vec!["de_y".to_string()]);
        assert_eq!(std::fs::read(maps.join("de_y.nav")).unwrap(), packed);
        assert_eq!(std::fs::read(maps.join("de_y.lsv")).unwrap(), b"knowledge");
        // (a second run: nothing to do)
        assert_eq!(run_with(&hl, &list, &fetch), Outcome::default());
        // (a damaged download is refused and nothing is written)
        std::fs::remove_file(maps.join("de_y.nav")).unwrap();
        std::fs::remove_file(maps.join("de_y.lsv")).unwrap();
        let bad = |_: &str| -> Result<Vec<u8>, String> { Ok(b"garbage".to_vec()) };
        let out = run_with(&hl, &list, &bad);
        assert_eq!(out.failed.len(), 1);
        assert!(find(&maps, "de_y", "nav").is_none() && find(&maps, "de_y", "lsv").is_none());
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// A surf map's lines: with the pair, then on their own (missing, or the brain's own from playing
    /// here), checked like the pair, left alone once they're the pack's, next to a hand-made nav too,
    /// and noted for undoing
    #[test]
    fn a_surf_maps_lines_come_with_it() {
        let hl = dir("lines");
        let maps = hl.join("cstrike/maps");
        std::fs::write(maps.join("surf_y.bsp"), vec![0u8; 300]).unwrap();
        set_up_here(&hl.join("cstrike"));
        let packed = nav(5, 300, 0);
        let m = PackMap { map: "surf_y".into(), bsp: 300, nav_sha256: sha_hex(&packed), lsv_sha256: sha_hex(b"knowledge"), replaces: vec![], lss_sha256: sha_hex(b"lines"), jmp_sha256: String::new() };
        let list = PackList { maps: vec![m.clone()] };
        let p2 = packed.clone();
        let fetch = move |url: &str| -> Result<Vec<u8>, String> {
            Ok(if url.ends_with(".nav") { p2.clone() } else if url.ends_with(".lss") { b"lines".to_vec() } else { b"knowledge".to_vec() })
        };
        assert_eq!(run_with(&hl, &list, &fetch).added, vec!["surf_y".to_string()]);
        assert_eq!(std::fs::read(maps.join("surf_y.lss")).unwrap(), b"lines");
        assert_eq!(step_for(&maps, &m), None, "all there");
        assert_eq!(run_with(&hl, &list, &fetch), Outcome::default());
        // (the brain's own lines from playing here, before the pack had any: the pack's go in, only them)
        std::fs::write(maps.join("surf_y.lss"), b"explored here").unwrap();
        assert_eq!(step_for(&maps, &m), Some(Step::Lines));
        let nav_before = std::fs::metadata(maps.join("surf_y.nav")).unwrap().modified().unwrap();
        let only_lines = |url: &str| -> Result<Vec<u8>, String> { if url.ends_with(".lss") { Ok(b"lines".to_vec()) } else { Err("only the lines".into()) } };
        assert_eq!(run_with(&hl, &list, &only_lines).replaced, vec!["surf_y".to_string()]);
        assert_eq!(std::fs::read(maps.join("surf_y.lss")).unwrap(), b"lines");
        assert_eq!(std::fs::metadata(maps.join("surf_y.nav")).unwrap().modified().unwrap(), nav_before, "the nav isn't touched");
        // (a hand-made nav stays, the lines go in beside it)
        std::fs::write(maps.join("surf_y.nav"), nav(5, 300, 6)).unwrap();
        std::fs::remove_file(maps.join("surf_y.lss")).unwrap();
        assert_eq!(step_for(&maps, &m), Some(Step::Lines));
        // (a damaged download is refused, nothing written; another version of the map gets none)
        let bad = |url: &str| -> Result<Vec<u8>, String> { Ok(if url.ends_with(".lss") { b"garbage".to_vec() } else { b"knowledge".to_vec() }) };
        assert_eq!(run_with(&hl, &list, &bad).failed.len(), 1);
        assert!(find(&maps, "surf_y", "lss").is_none());
        // (with the pair, lines that don't come don't hold the pair up: they're tried again on their own)
        let hl2 = dir("lines-missing");
        let maps2 = hl2.join("cstrike/maps");
        std::fs::write(maps2.join("surf_y.bsp"), vec![0u8; 300]).unwrap();
        set_up_here(&hl2.join("cstrike"));
        let p3 = packed.clone();
        let no_lines = move |url: &str| -> Result<Vec<u8>, String> {
            if url.ends_with(".lss") { Err("404".into()) } else { Ok(if url.ends_with(".nav") { p3.clone() } else { b"knowledge".to_vec() }) }
        };
        assert_eq!(run_with(&hl2, &list, &no_lines).added, vec!["surf_y".to_string()]);
        assert!(find(&maps2, "surf_y", "nav").is_some() && find(&maps2, "surf_y", "lss").is_none());
        assert_eq!(step_for(&maps2, &m), Some(Step::Lines));
        assert_eq!(run_with(&hl2, &list, &no_lines).failed.len(), 1, "on their own, a missing file is a failure (tried again later)");
        let _ = std::fs::remove_dir_all(&hl2);
        assert_eq!(step_for(&maps, &PackMap { bsp: 301, ..m.clone() }), None);
        // (an older list without lines: nothing about them)
        assert_eq!(step_for(&maps, &PackMap { lss_sha256: String::new(), ..m.clone() }), None);
        // (undone with the rest)
        assert_eq!(run_with(&hl, &list, &fetch).replaced, vec!["surf_y".to_string()]);
        assert!(undo(&hl.join("cstrike")).is_empty());
        assert!(find(&maps, "surf_y", "lss").is_none(), "the pack's lines go when Loner-Strike does");
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// A map's jump links: with the pair, then on their own when missing or an older pack's, checked like the
    /// pair, noted for undoing, and named after the map file
    #[test]
    fn a_maps_jump_links_come_with_it() {
        let hl = dir("jumps");
        let maps = hl.join("cstrike/maps");
        std::fs::write(maps.join("hnscn_SMario.bsp"), vec![0u8; 300]).unwrap();
        set_up_here(&hl.join("cstrike"));
        let packed = nav(5, 300, 0);
        let m = PackMap { map: "hnscn_smario".into(), bsp: 300, nav_sha256: sha_hex(&packed), lsv_sha256: sha_hex(b"knowledge"), replaces: vec![], lss_sha256: String::new(), jmp_sha256: sha_hex(b"jumps") };
        let list = PackList { maps: vec![m.clone()] };
        let p2 = packed.clone();
        let fetch = move |url: &str| -> Result<Vec<u8>, String> {
            Ok(if url.ends_with(".nav") { p2.clone() } else if url.ends_with(".jmp") { b"jumps".to_vec() } else { b"knowledge".to_vec() })
        };
        assert_eq!(run_with(&hl, &list, &fetch).added, vec!["hnscn_smario".to_string()]);
        assert_eq!(std::fs::read(maps.join("hnscn_SMario.jmp")).unwrap(), b"jumps");
        assert_eq!(step_for(&maps, &m), None, "all there");
        // (someone's own links - made by hand, or changed in the app - are left alone, like a hand-made nav)
        std::fs::write(maps.join("hnscn_SMario.jmp"), b"mine").unwrap();
        assert_eq!(step_for(&maps, &m), None);
        std::fs::write(maps.join("hnscn_SMario.jmp"), format!("{JMP_OWN_MARK}: the Nav Fixer kept 1 of 2\n")).unwrap();
        assert_eq!(step_for(&maps, &m), None);
        // (gm_botnav's in-game finder's links: the pack's, flown in the game first, go in, only them)
        std::fs::write(maps.join("hnscn_SMario.jmp"), format!("{JMP_FOUND_IN_GAME} on hnscn_SMario\n")).unwrap();
        assert_eq!(step_for(&maps, &m), Some(Step::Lines));
        let only = |url: &str| -> Result<Vec<u8>, String> { if url.ends_with(".jmp") { Ok(b"jumps".to_vec()) } else { Err("only the links".into()) } };
        assert_eq!(run_with(&hl, &list, &only).replaced, vec!["hnscn_smario".to_string()]);
        assert_eq!(std::fs::read(maps.join("hnscn_SMario.jmp")).unwrap(), b"jumps");
        // (a damaged download is refused)
        std::fs::remove_file(maps.join("hnscn_SMario.jmp")).unwrap();
        let bad = |url: &str| -> Result<Vec<u8>, String> { Ok(if url.ends_with(".jmp") { b"garbage".to_vec() } else { b"knowledge".to_vec() }) };
        assert_eq!(run_with(&hl, &list, &bad).failed.len(), 1);
        assert!(find(&maps, "hnscn_smario", "jmp").is_none());
        // (an older list without them: nothing about them)
        assert_eq!(step_for(&maps, &PackMap { jmp_sha256: String::new(), ..m.clone() }), None);
        // (an older pack's links are replaced: a pack sha256)
        assert!(jmp_replaceable(b"older", &sha_hex(b"older"), &[sha_hex(b"older")].into_iter().collect()));
        assert!(!jmp_replaceable(format!("{JMP_OWN_MARK}\n").as_bytes(), "x", &[String::from("x")].into_iter().collect()), "the mark wins");
        // (undone with the rest)
        assert_eq!(run_with(&hl, &list, &fetch).replaced, vec!["hnscn_smario".to_string()]);
        assert!(undo(&hl.join("cstrike")).is_empty());
        assert!(find(&maps, "hnscn_smario", "jmp").is_none(), "the pack's links go when Loner-Strike does");
        // (links someone changed after the pack wrote them stay when Loner-Strike goes)
        assert_eq!(run_with(&hl, &list, &fetch).added, vec!["hnscn_smario".to_string()]);
        let edited = format!("{JMP_OWN_MARK}: the Nav Fixer kept 0 of 0\n");
        std::fs::write(maps.join("hnscn_SMario.jmp"), &edited).unwrap();
        assert!(undo(&hl.join("cstrike")).is_empty());
        assert_eq!(std::fs::read_to_string(maps.join("hnscn_SMario.jmp")).unwrap(), edited);
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// The pack's jump links name its nav's areas: none beside someone else's nav
    #[test]
    fn jump_links_only_beside_the_packs_nav() {
        let hl = dir("jumpsnav");
        let maps = hl.join("cstrike/maps");
        std::fs::write(maps.join("de_j.bsp"), vec![0u8; 300]).unwrap();
        // (a hand-made nav, with place names: the pack leaves it, and so its links too)
        std::fs::write(maps.join("de_j.nav"), nav(5, 300, 3)).unwrap();
        let packed = nav(5, 300, 0);
        let m = PackMap { map: "de_j".into(), bsp: 300, nav_sha256: sha_hex(&packed), lsv_sha256: sha_hex(b"k"), replaces: vec![], lss_sha256: String::new(), jmp_sha256: sha_hex(b"jumps") };
        assert_eq!(step_for(&maps, &m), None);
        assert!(!jumps_due(&maps, &m, false));
        assert!(jumps_due(&maps, &m, true), "with the pack's nav coming in");
        std::fs::write(maps.join("de_j.nav"), &packed).unwrap();
        assert!(jumps_due(&maps, &m, false));
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// The published list's entries read with or without surf lines (an older app reads a newer list too)
    #[test]
    fn reads_lists_with_and_without_lines() {
        let l: PackList = serde_json::from_str(r#"{"maps": [{"map": "de_a", "bsp": 1, "nav_sha256": "a", "lsv_sha256": "b", "replaces": []}, {"map": "surf_b", "bsp": 2, "nav_sha256": "c", "lsv_sha256": "d", "replaces": [], "lss_sha256": "e"}]}"#).unwrap();
        assert_eq!((l.maps[0].lss_sha256.as_str(), l.maps[1].lss_sha256.as_str()), ("", "e"));
    }

    /// The list of every file the pack published (navpack_shipped.txt): sha256s only, the live pack's
    /// in it, and never one of Valve's own files (Condition Zero's _cz navs, which entries "replace")
    #[test]
    fn the_shipped_list_is_the_packs_files_only() {
        let set = shipped();
        assert!(SHIPPED.lines().filter(|l| !l.starts_with('#')).all(|l| l.len() == 64 && l.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())));
        assert!(set.len() >= 440, "{}", set.len());
        // (de_dust2's nav in the live pack, 2026-12-20; and 1.1.0's _cz nav for dust2, laid over Valve's)
        assert!(set.contains("647ace75a7ecd65e7490805a10c2760e8b7ed5b4989b9f449220f8b7e64b41e4"));
        assert!(set.contains("4c7e21b41cd5a64c648a6e0e7652348e9863de2a9f988e73d090e54e09b0c093"));
        // Valve's own de_dust2_cz.nav and de_inferno_cz.nav (Steam's files)
        for valve in ["34b8eaac89d4c7fae848c137c98d62a3894c564927b29e8555d3646bbb1e490d", "aa269a28e20f8ffc5ee645c23070fea8fd9b33d1c6c72e4e5611a71012cfeb08"] {
            assert!(!set.contains(valve), "{valve}");
        }
    }

    /// r63d Windows bench: 1.1.0 laid the pack with no ledger, so an uninstall after an upgrade left 55
    /// navs and map knowledge files beside the stock maps, and 7 of Condition Zero's own navs written
    /// over. A full removal now takes every file that is one of the pack's (by sha256) and the map
    /// knowledge of a nav it takes; the player's own stay; the game's own files written over stay
    /// (a CZ map keeps a nav) and are counted for Steam's Verify integrity of game files.
    #[test]
    fn a_removal_takes_the_pack_files_1_1_0_laid_unnoted() {
        let hl = dir("unnoted");
        let game = hl.join("czero");
        let maps = game.join("maps");
        std::fs::create_dir_all(&maps).unwrap();
        set_up_here(&game);
        // (a record from 1.1.0: no list of the navs there before)
        let mut rec = crate::setup::record::Record::open(&game);
        rec.data.extra.remove(crate::setup::record::NAVS_BEFORE);
        rec.save().unwrap();
        let tag = format!("{}-{:?}", std::process::id(), std::time::SystemTime::now());
        let pack = |what: &str| format!("pack {what} {tag}").into_bytes();
        let files: Vec<(&str, Vec<u8>)> = vec![
            ("de_dust2_cz.nav", pack("cz nav")),
            ("de_dust2_cz.lsv", pack("cz lsv")),
            ("de_x.nav", pack("x nav")),
            ("de_x.lsv", b"LSV2 the brain rebuilt this one for the pack's nav".to_vec()),
            ("de_y.lsv", pack("y lsv")),
            ("surf_z.lss", pack("z lines")),
            ("mine.nav", b"the player's own nav".to_vec()),
            ("mine.lsv", b"LSV2 knowledge for the player's own nav".to_vec()),
            ("de_dust2_cz.bsp", b"the map".to_vec()),
        ];
        for (f, b) in &files {
            std::fs::write(maps.join(f), b).unwrap();
        }
        let set: std::collections::HashSet<String> = ["cz nav", "cz lsv", "x nav", "y lsv", "z lines"].iter().map(|w| sha_hex(&pack(w))).collect();
        let found = unnoted_in(&game, &set);
        assert_eq!(found.extra, ["maps/de_dust2_cz.lsv", "maps/de_x.nav", "maps/de_y.lsv", "maps/surf_z.lss"]);
        assert_eq!(found.stock, ["maps/de_dust2_cz.nav"]);
        // the whole removal, with the pack's files known from the last list read here
        let list = serde_json::json!({"maps": [
            {"map": "de_dust2_cz", "bsp": 1, "nav_sha256": sha_hex(&pack("cz nav")), "lsv_sha256": sha_hex(&pack("cz lsv")), "replaces": ["34b8eaac89d4c7fae848c137c98d62a3894c564927b29e8555d3646bbb1e490d"]},
            {"map": "de_x", "bsp": 1, "nav_sha256": sha_hex(&pack("x nav")), "lsv_sha256": sha_hex(&pack("y lsv"))},
            {"map": "surf_z", "bsp": 1, "nav_sha256": "0", "lsv_sha256": "0", "lss_sha256": sha_hex(&pack("z lines"))}]});
        std::fs::create_dir_all(sys::app_dir()).unwrap();
        std::fs::write(sys::app_dir().join(LAST_LIST), list.to_string()).unwrap();
        crate::setup::record::Record::open(&game).uninstall(None).unwrap();
        for f in ["de_dust2_cz.lsv", "de_x.nav", "de_x.lsv", "de_y.lsv", "surf_z.lss"] {
            assert!(!maps.join(f).exists(), "{f} taken away");
        }
        for (f, b) in files.iter().filter(|(f, _)| ["de_dust2_cz.nav", "mine.nav", "mine.lsv", "de_dust2_cz.bsp"].contains(f)) {
            assert_eq!(&std::fs::read(maps.join(f)).unwrap(), b, "{f} stays");
        }
        assert_eq!(crate::setup::verify_note(&game, "czero").as_deref(), Some("Steam's Verify integrity of game files will put back 1 of Counter-Strike: Condition Zero's own files."));
        // (nothing to say for a game with none)
        assert_eq!(crate::setup::verify_note(&hl.join("cstrike"), "cstrike"), None);
        let _ = std::fs::remove_dir_all(&hl);
    }
}
