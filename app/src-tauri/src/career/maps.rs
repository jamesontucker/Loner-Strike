//! The maps Career's nights are played on, and the check before a night starts.
//!
//! The year's pools (era.rs) and the World Cyber Gathering's (worlds.rs) are the stock maps plus the 1.6
//! era's competition maps, which are core content: setup's core-funmaps step downloads them
//! from GameBanana with the rest of the fun and popular maps (catalog/funmaps.json), unchanged,
//! and the nav pack (navpack.rs) puts their bot navs next to them. When GameBanana can't send one
//! (down, the file removed or changed), the map store takes the same file from its backup copy on
//! Loner-Strike's download server (gamebanana.rs `Mirrored`), checked by its SHA-256 either way. Condition Zero plays them
//! from cstrike/maps (its fallback_dir); it has its own _cz versions of only dust, dust2,
//! inferno, aztec and cbble (mod.rs `map_for`), and plays nuke and train from cstrike with
//! Valve's own Condition Zero navs.
//!
//! A night never starts on a map that isn't there: `check` says so first, `fetch` downloads it
//! again (the map store's job, with its progress at /api/gb/jobs), and when it can't be had
//! (offline, or neither GameBanana nor the backup copy can send it) `instead` is the stock map the
//! night is played on, said so.

use crate::game::Game;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// One of the era's competition maps: its GameBanana file (the one funmaps.json pins), the map
/// file checked to be whole in it (size and sha256 of the .bsp; every texture is inside it), who
/// made it, and the stock map a night is played on when it can't be had.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EraMap {
    pub name: &'static str,
    pub mod_id: i64,
    pub file_id: i64,
    /// only this map (and the files it names) out of the download: those carry a .nav (or
    /// other files) of their own, and the nav pack's goes in instead
    pub pick: bool,
    pub bsp: u64,
    pub sha256: &'static str,
    pub by: &'static str,
    /// the stock map closest in feel, for a night when this one can't be had
    pub instead: &'static str,
}

/// Every non-stock map in Career's pools (CREDITS.md has the same list with the terms).
pub const ERA_MAPS: &[EraMap] = &[
    EraMap { name: "de_cpl_mill", mod_id: 83491, file_id: 317605, pick: true, bsp: 3683868, sha256: "2e4fa701b75cab18a54e2010a07372a241b9fefdd18ebd071d2b34873d9d6898", by: "Chris \"n@rby\" Auty", instead: "de_train" },
    EraMap { name: "de_clan1_mill", mod_id: 83420, file_id: 310978, pick: false, bsp: 3683868, sha256: "2e4fa701b75cab18a54e2010a07372a241b9fefdd18ebd071d2b34873d9d6898", by: "Chris \"n@rby\" Auty", instead: "de_train" },
    EraMap { name: "de_cpl_fire", mod_id: 83489, file_id: 447685, pick: true, bsp: 5192228, sha256: "6770138414fd0d50a65f30abae56b194a9d154a455dfda2c34998f50eb481660", by: "Chris \"n@rby\" Auty", instead: "de_inferno" },
    EraMap { name: "de_cpl_strike", mod_id: 83493, file_id: 318354, pick: true, bsp: 4913404, sha256: "32dbc6966731724bcba8b9835d3215b377b4b4fed47bbe0ea1b70b315ab64da3", by: "BubkeZ", instead: "de_dust2" },
    EraMap { name: "de_russka", mod_id: 84906, file_id: 316613, pick: false, bsp: 6032868, sha256: "980b2efde08a1d7c8a119a6fd2724e52e0d72f74b699adc340925497b03b3a81", by: "Colin \"Brute\" Volrath", instead: "de_nuke" },
    EraMap { name: "de_forge", mod_id: 84037, file_id: 304560, pick: false, bsp: 7428588, sha256: "7c706f3dcb61f979b3125918f4a09241326731c9e11a7319bce027de46f62f3d", by: "Colin \"Brute\" Volrath", instead: "de_nuke" },
    EraMap { name: "de_tuscan", mod_id: 85281, file_id: 320703, pick: false, bsp: 5317220, sha256: "fb33851413846309c97ea5e42e960fbe19dda24a85babe2e080dd0d00c78d2ff", by: "Colin \"Brute\" Volrath", instead: "de_inferno" },
    EraMap { name: "de_mirage", mod_id: 84487, file_id: 306831, pick: false, bsp: 4773592, sha256: "e6d7c8b1fca8d1a069102a5664ee641afa7564b17668b67de8775f58ed046df4", by: "BubkeZ", instead: "de_dust2" },
];

/// The era map of this name (the same name in both games)
pub fn era(map: &str) -> Option<&'static EraMap> {
    ERA_MAPS.iter().find(|m| m.name.eq_ignore_ascii_case(map))
}

/// A .bsp the game can load: the GoldSrc version (30) and more than a header.
fn loads(p: &std::path::Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 4];
    std::fs::metadata(p).is_ok_and(|m| m.len() > 124) && std::fs::File::open(p).and_then(|mut f| f.read_exact(&mut head)).is_ok() && u32::from_le_bytes(head) == 30
}

/// The night's map file as the game will load it: Condition Zero's own folder or 1.6's (its
/// fallback); 1.6 never loads a Condition Zero one. None: not there, or not a whole map.
pub fn find(g: &Game, map: &str) -> Option<PathBuf> {
    let m = crate::tools::mapinfo::locate(g, map)?;
    if !g.is_czero() && m.game == "czero" {
        return None;
    }
    loads(&m.bsp).then_some(m.bsp)
}

/// What a night needs before it starts
#[derive(Debug, PartialEq)]
pub enum Need {
    Ready,
    /// not there: the era map to download (None: a map nothing can fetch, a stock one gone)
    Missing(Option<&'static EraMap>),
}

pub fn check(g: &Game, map: &str) -> Need {
    if find(g, map).is_some() {
        Need::Ready
    } else {
        Need::Missing(era(map))
    }
}

/// The stock map a night on `map` is played on when `map` can't be had, in the game's own
/// version (mod.rs map_for); de_dust2 for one that isn't an era map.
pub fn instead(game: &str, map: &str) -> String {
    super::map_for(game, era(map).map_or("de_dust2", |m| m.instead))
}

/// The map store's job for this map: one already downloading it, else a new one (the same as
/// setup's core-funmaps step). Empty when the store wouldn't start one.
pub fn fetch(g: &Game, m: &EraMap) -> String {
    if let Some(j) = g.store.job_list().into_iter().find(|j| j.mod_id == m.mod_id && j.state != "done" && j.state != "error") {
        return j.id;
    }
    if m.pick {
        g.store.start_install_picked(m.mod_id, m.file_id, vec![m.name.to_string()])
    } else {
        g.store.start_install(m.mod_id, m.file_id)
    }
}

/// When each map was last asked for in the background (a computer that's offline isn't
/// asked to download the same map every few seconds)
static ASKED: Mutex<Option<HashMap<String, Instant>>> = Mutex::new(None);
const ASK_AGAIN: Duration = Duration::from_secs(15 * 60);

/// In the background: every era map this career's coming nights and this year's pool need that
/// isn't on this computer starts downloading (at most every 15 minutes a map). Returns the maps
/// still missing.
pub fn prefetch(g: &Game, maps: &[String]) -> Vec<String> {
    let mut missing = Vec::new();
    for map in maps {
        let Need::Missing(Some(m)) = check(g, map) else { continue };
        missing.push(map.clone());
        let mut asked = ASKED.lock().unwrap_or_else(|e| e.into_inner());
        let asked = asked.get_or_insert_with(HashMap::new);
        if asked.get(m.name).is_some_and(|t| t.elapsed() < ASK_AGAIN) {
            continue;
        }
        asked.insert(m.name.to_string(), Instant::now());
        fetch(g, m);
    }
    missing
}

/// A map name in the career's game version (mod.rs map_for), from any name it was saved under:
/// an older version gave Condition Zero names like de_cpl_fire_cz that no game has.
pub fn proper(game: &str, map: &str) -> String {
    match map.strip_suffix("_cz") {
        // (only pool maps Condition Zero has no own version of: de_sienna_cz and the like are real)
        Some(base) if era(base).is_some() || base == "de_nuke" || base == "de_train" => super::map_for(game, base),
        _ => map.to_string(),
    }
}

/// Puts right the map names of the nights and fixtures still to play (`proper`). Whether any changed.
pub fn repair_names(c: &mut super::save::Career) -> bool {
    let game = c.game.clone();
    let mut changed = false;
    let mut fix = |m: &mut String| {
        let p = proper(&game, m);
        if *m != p && !m.is_empty() {
            *m = p;
            changed = true;
        }
    };
    for n in c.nights.iter_mut().filter(|n| n.state != "done") {
        fix(&mut n.map);
    }
    if let Some(s) = c.league.as_mut() {
        for f in s.fixtures.iter_mut().filter(|f| f.score.is_none()) {
            fix(&mut f.map);
        }
    }
    changed
}

/// The maps a career will want soon: its nights not played yet, the league's fixtures still to
/// play, and this year's pool.
pub fn wanted(c: &super::save::Career) -> Vec<String> {
    let mut v: Vec<String> = c.nights.iter().filter(|n| n.state != "done").map(|n| n.map.clone()).collect();
    if let Some(s) = c.league.as_ref() {
        v.extend(s.fixtures.iter().filter(|f| f.score.is_none()).map(|f| f.map.clone()));
    }
    v.extend(super::era::pool_of(c).iter().map(|m| super::map_for(&c.game, m)));
    v.sort();
    v.dedup();
    v.retain(|m| !m.is_empty());
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// The same files setup's core-funmaps step downloads, each with its backup copy and the
    /// same author credit
    #[test]
    fn era_maps_are_core_maps() {
        let copies = crate::gamebanana::mirrored_files();
        for m in ERA_MAPS {
            let c = copies.iter().find(|c| c.mod_id == m.mod_id && c.file_id == m.file_id).unwrap_or_else(|| panic!("{} has no backup copy", m.name));
            assert_eq!(c.by, m.by, "{}", m.name);
            assert!(c.url.starts_with("https://dl.lonerstrike.com/maps/era/"), "{}", c.url);
        }
        let fun: Value = serde_json::from_str(include_str!("../../../../catalog/funmaps.json")).unwrap();
        let list = fun["maps"].as_array().unwrap();
        for m in ERA_MAPS {
            let e = list.iter().find(|e| e["maps"].as_array().is_some_and(|n| n.iter().any(|n| n == m.name))).unwrap_or_else(|| panic!("{} isn't in funmaps.json", m.name));
            assert_eq!((e["mod"].as_i64(), e["file"].as_i64()), (Some(m.mod_id), Some(m.file_id)), "{}", m.name);
            assert_eq!(e["pick"].as_bool() == Some(true), m.pick, "{} pick", m.name);
        }
    }

    /// Every map a night can be on is stock in the game, or an era map the app can fetch
    #[test]
    fn every_pool_map_resolves_in_both_games() {
        // 1.6's stock maps; Condition Zero's own _cz ones (the rest it plays from cstrike)
        const CS: &[&str] = &["de_dust2", "de_inferno", "de_nuke", "de_train", "de_aztec", "de_cbble", "de_dust"];
        const CZ: &[&str] = &["de_dust2_cz", "de_inferno_cz", "de_aztec_cz", "de_cbble_cz", "de_dust_cz", "de_nuke", "de_train"];
        let mut maps: Vec<&str> = (2000..2016).flat_map(|y| super::super::era::pool(y).iter().copied()).collect();
        maps.extend(super::super::worlds::POOL);
        for game in ["cstrike", "czero"] {
            for m in &maps {
                let r = super::super::map_for(game, m);
                let stock = if game == "czero" { CZ } else { CS };
                assert!(stock.contains(&r.as_str()) || era(&r).is_some(), "{game}: {m} -> {r}");
                let i = instead(game, &r);
                assert!(stock.contains(&i.as_str()), "{game}: {r} instead {i}");
            }
        }
        assert_eq!(instead("czero", "de_tuscan"), "de_inferno_cz");
        assert_eq!(instead("cstrike", "de_forge"), "de_nuke");
    }

    /// Names an older version made up for Condition Zero (de_cpl_fire_cz) are put right; real
    /// ones stay
    #[test]
    fn made_up_cz_names_are_put_right() {
        assert_eq!(proper("czero", "de_cpl_fire_cz"), "de_cpl_fire");
        assert_eq!(proper("czero", "de_nuke_cz"), "de_nuke");
        assert_eq!(proper("czero", "de_dust2_cz"), "de_dust2_cz");
        assert_eq!(proper("czero", "de_sienna_cz"), "de_sienna_cz");
        assert_eq!(proper("cstrike", "de_forge"), "de_forge");
        let mut c = super::super::new_career("c-names", "czero", 1);
        c.nights[0].map = "de_tuscan_cz".into();
        assert!(repair_names(&mut c));
        assert_eq!(c.nights[0].map, "de_tuscan");
        assert!(!repair_names(&mut c), "once");
    }

    fn bsp(p: &std::path::Path, version: u32) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        let mut b = version.to_le_bytes().to_vec();
        b.resize(4096, 0);
        std::fs::write(p, b).unwrap();
    }

    /// Where the game loads a night's map from, and what isn't one
    #[test]
    fn finds_maps_as_the_game_loads_them() {
        let hl = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "careermaps-").unwrap();
        for g in ["cstrike", "czero", "valve"] {
            std::fs::create_dir_all(hl.join(g).join("maps")).unwrap();
        }
        let cs = Game::new(&hl, "cstrike");
        let cz = Game::new(&hl, "czero");
        assert_eq!(check(&cs, "de_forge"), Need::Missing(era("de_forge")));
        assert_eq!(check(&cs, "de_nuke"), Need::Missing(None), "a stock map gone: nothing fetches it");
        // (in cstrike/maps, as setup puts it: both games play it)
        bsp(&hl.join("cstrike/maps/de_forge.bsp"), 30);
        assert_eq!((check(&cs, "de_forge"), check(&cz, "de_forge")), (Need::Ready, Need::Ready));
        // (only in czero: 1.6 can't load it)
        bsp(&hl.join("czero/maps/de_mirage.bsp"), 30);
        assert_eq!((check(&cs, "de_mirage"), check(&cz, "de_mirage")), (Need::Missing(era("de_mirage")), Need::Ready));
        // (a broken download, or a Source map by that name, isn't one)
        bsp(&hl.join("cstrike/maps/de_tuscan.bsp"), 20);
        assert_eq!(check(&cs, "de_tuscan"), Need::Missing(era("de_tuscan")));
        std::fs::write(hl.join("cstrike/maps/de_russka.bsp"), b"").unwrap();
        assert_eq!(check(&cz, "de_russka"), Need::Missing(era("de_russka")));
        let want = wanted(&super::super::new_career("c-maps", "czero", 1));
        assert!(want.contains(&"de_cpl_mill".to_string()) && want.contains(&"de_dust2_cz".to_string()), "{want:?}");
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// A Career night on an era map, for a real server run (tools/health.rs real_run with
    /// LS_SIM_CAREER=<LS_CAREER_OUT>/<game>_<map>): LS_SIM_HL=<a game folder with the map>,
    /// LS_SIM_GAME=cstrike|czero, LS_CORE_MAP=<pool map name>, LS_CORE_ROUNDS (default 2).
    /// The pre-match check must find the map there first.
    #[test]
    #[ignore]
    fn era_night_files() {
        let var = |k: &str| std::env::var(k).ok();
        let (Some(out), Some(hl)) = (var("LS_CAREER_OUT"), var("LS_SIM_HL")) else { return };
        let game = var("LS_SIM_GAME").unwrap_or_else(|| "cstrike".into());
        let g = Game::new(std::path::Path::new(&hl), &game);
        let map = super::super::map_for(&game, &var("LS_CORE_MAP").expect("LS_CORE_MAP"));
        assert_eq!(check(&g, &map), Need::Ready, "{map} isn't where {game} loads it from");
        let mut c = super::super::new_career(&format!("c-core-{game}"), &game, 1);
        let n = c.night_mut("scrim1").unwrap();
        n.map = map.clone();
        n.how = "skip".into();
        n.starts = 1;
        n.maxrounds = var("LS_CORE_ROUNDS").and_then(|r| r.parse().ok()).unwrap_or(2);
        n.playall = true;
        let n = n.clone();
        let d = std::path::PathBuf::from(out).join(format!("{game}_{map}"));
        let id = super::super::night::write_files(None, &d, &d.join("data"), &c, &n).unwrap();
        let plans = super::super::plan_files(&g, &c, &n.map, "bh", "sr", &n.kind);
        if !plans.is_empty() {
            let ini = d.join("data").join(super::super::night::MATCH_FILE);
            let text = std::fs::read_to_string(&ini).unwrap() + "plans=1\r\n";
            std::fs::write(&ini, text).unwrap();
        }
        for (rel, text) in &plans {
            let p = d.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        println!("MATCH {id} map {map} plans {}", plans.len());
    }
}
