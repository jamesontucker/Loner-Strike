//! The lineup library: `throw` lines of the Tactics format, from three places.
//! - The library that ships (era lineups fit from the 2008-09 demos and checked by an exact rethrow
//!   on our maps, plus the books' throws): `tools/tactics/lineups/<map>.lineups.lsp`, ids 5000+.
//!   Before a practice game the app writes it into the game as `maps/<map>.lineups.lsp`, where the
//!   brain reads it (read-only) for practice and for plans that name a library throw (#5003).
//! - Yours: /savethrow in a game (and the Practice page's saves) in `maps/<map>.lsp`, the same file
//!   Tactics uses, so a saved lineup is usable by your plans at once.
//! - Community: lineups that came with a drill or a map (kept in the same library file, src=community).

use super::super::tools::tactics::format;
use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(RustEmbed)]
#[folder = "src/tools/tactics/lineups/"]
struct Library;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Record {
    pub tries: u32,
    pub landed: u32,
    /// closest landing, units (-1 none)
    pub best: i32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Lineup {
    pub id: u32,
    pub map: String,
    /// smoke | flash | he
    pub kind: String,
    /// stand | duck | jump | run
    pub how: String,
    pub name: String,
    /// a short how-to ("aim_at_the_antenna" in the file; spaces here)
    pub tip: String,
    pub at: [f32; 3],
    /// pitch, yaw
    pub view: [f32; 2],
    pub land: [f32; 3],
    /// counts as landed within this many units
    pub r: u32,
    /// era: how often 2008-09 pros threw it
    pub n: u32,
    pub from: String,
    pub to: String,
    /// t | ct | ""
    pub side: String,
    /// era | book | mine | community
    pub source: String,
    /// the exact start point is known (a rethrow of it is exact)
    pub exact: bool,
    /// plans in your Tactics file that use it
    pub used_by: Vec<String>,
    pub record: Record,
}

fn vec3(s: Option<&String>) -> Option<[f32; 3]> {
    let v: Vec<f32> = s?.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    (v.len() == 3 && v.iter().all(|x| x.is_finite())).then(|| [v[0], v[1], v[2]])
}

fn default_r(kind: &str) -> u32 {
    match kind {
        "smoke" => 64,
        "flash" => 96,
        _ => 48,
    }
}

fn from_throw(map: &str, t: &format::Throw, source: &str) -> Option<Lineup> {
    let o = &t.opts;
    let id: u32 = o.get("id")?.parse().ok()?;
    let kind = o.get("kind")?.to_lowercase();
    let view: Vec<f32> = o.get("view")?.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if view.len() != 2 {
        return None;
    }
    let src = o.get("lib").cloned().unwrap_or_else(|| source.to_string());
    Some(Lineup {
        id,
        map: map.into(),
        r: o.get("r").and_then(|x| x.parse().ok()).unwrap_or_else(|| default_r(&kind)),
        kind,
        how: o.get("how").cloned().unwrap_or_else(|| "stand".into()),
        name: t.name.clone(),
        tip: o.get("tip").map(|x| x.replace('_', " ")).unwrap_or_default(),
        at: vec3(o.get("at"))?,
        view: [view[0], view[1]],
        land: vec3(o.get("land"))?,
        n: o.get("n").and_then(|x| x.parse().ok()).unwrap_or(0),
        from: o.get("from").map(|x| x.replace('_', " ")).unwrap_or_default(),
        to: o.get("to").map(|x| x.replace('_', " ")).unwrap_or_default(),
        side: o.get("side").cloned().unwrap_or_default(),
        exact: o.contains_key("src"),
        source: if src.is_empty() { source.into() } else { src },
        used_by: vec![],
        record: Record { best: -1, ..Default::default() },
    })
}

/// The shipped library file for a map (text), if there is one
pub fn library_text(map: &str) -> Option<String> {
    Library::get(&format!("{map}.lineups.lsp")).map(|f| String::from_utf8_lossy(&f.data).into_owned())
}

/// Maps the library has lineups for, with counts
pub fn library_maps() -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for f in Library::iter() {
        if let Some(map) = f.strip_suffix(".lineups.lsp") {
            m.insert(map.to_string(), library(map).len());
        }
    }
    m
}

pub fn library(map: &str) -> Vec<Lineup> {
    let Some(text) = library_text(map) else { return vec![] };
    let Ok((t, _)) = format::parse(&text) else { return vec![] };
    t.throws.iter().filter_map(|th| from_throw(map, th, "era")).collect()
}

/// Your throws (the Tactics file in the game), with the plans that use each
pub fn mine(game: &crate::game::Game, map: &str) -> Vec<Lineup> {
    let p = crate::tools::tactics::read_path(game, map);
    let Ok(b) = std::fs::read(&p) else { return vec![] };
    let Ok((t, _)) = format::parse(&String::from_utf8_lossy(&b)) else { return vec![] };
    let mut v: Vec<Lineup> = t.throws.iter().filter_map(|th| from_throw(map, th, "mine")).collect();
    for l in v.iter_mut() {
        let tag = format!("#{}", l.id);
        let name = format::plain(&l.name);
        for p in &t.plans {
            let uses = p.groups.iter().flat_map(|g| g.stops.iter()).any(|s| s.opts.get("throw").is_some_and(|w| w.split(',').any(|x| x == tag || format::plain(x) == name)));
            if uses {
                l.used_by.push(p.name.clone());
            }
        }
    }
    v
}

/// Everything for a map: the library first, then yours; records from the sessions filled in
pub fn for_map(game: &crate::game::Game, map: &str) -> Vec<Lineup> {
    let mut v = library(map);
    v.extend(mine(game, map));
    let rec = super::sessions::lineup_records(game, map);
    for l in v.iter_mut() {
        if let Some(r) = rec.get(&l.id) {
            l.record = r.clone();
        }
    }
    v
}

/// Writes the shipped library into the game (maps/<map>.lineups.lsp) so the brain has it.
/// No library for the map: an old copy is left alone (it may be a community one).
pub fn install(game: &crate::game::Game, map: &str) -> Result<(), String> {
    let Some(text) = library_text(map) else { return Ok(()) };
    let dir = game.dir.join("maps");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let p = dir.join(format!("{map}.lineups.lsp"));
    if std::fs::read_to_string(&p).ok().as_deref() == Some(text.as_str()) {
        return Ok(());
    }
    crate::sys::write_atomic(&p, text.as_bytes()).map_err(|e| e.to_string())
}

/// Changes to your own lineups (the library's can't change): rename, set a tip, delete.
#[derive(Deserialize, Default)]
pub struct Edit {
    /// rename | tip | delete
    pub op: String,
    pub id: u32,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub tip: String,
}

pub fn edit(game: &crate::game::Game, map: &str, e: &Edit) -> Result<(), String> {
    if e.id >= 5000 {
        return Err(crate::i18n::Msg::new("practice.libraryReadOnly", "Lineups from the library can't be changed. Save your own throw to change it.").en());
    }
    let p = crate::tools::tactics::read_path(game, map);
    let b = std::fs::read(&p).map_err(|_| crate::i18n::Msg::new("practice.noLineup", "There's no lineup with that id on this map.").en())?;
    let (mut t, _) = format::parse(&String::from_utf8_lossy(&b))?;
    let idx = t.throws.iter().position(|th| th.opts.get("id").and_then(|x| x.parse::<u32>().ok()) == Some(e.id)).ok_or_else(|| crate::i18n::Msg::new("practice.noLineup", "There's no lineup with that id on this map.").en())?;
    match e.op.as_str() {
        "rename" => {
            let name: String = e.name.chars().filter(|c| !c.is_control()).take(format::MAX_NAME).collect();
            if format::plain(&name).is_empty() {
                return Err(crate::i18n::Msg::new("practice.noName", "Give the drill a name.").en());
            }
            if t.throws.iter().enumerate().any(|(i, th)| i != idx && format::plain(&th.name) == format::plain(&name)) {
                return Err(crate::i18n::Msg::new("practice.nameTaken", "That name is taken.").en());
            }
            t.throws[idx].name = name;
        }
        "tip" => {
            let tip: String = e.tip.chars().filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '-').take(60).collect();
            if tip.trim().is_empty() {
                t.throws[idx].opts.remove("tip");
            } else {
                t.throws[idx].opts.insert("tip".into(), tip.trim().replace(' ', "_"));
            }
        }
        "delete" => {
            t.throws.remove(idx);
        }
        _ => return Err(crate::i18n::Msg::new("practice.badOp", "That isn't something a lineup can do.").en()),
    }
    let own = game.dir.join("maps").join(format!("{map}.lsp"));
    crate::sys::write_atomic(&own, format::write(&t).as_bytes()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_library_lines() {
        let text = "lsp 1\nthrow id=5003 kind=smoke at=1,2,3 view=-10.5,90 vel=1,2,3 pv=0,0,0 land=4,5,6 how=jump src=1,2,60 tip=aim_at_the_antenna r=70 n=412 from=t_spawn to=mid_doors side=t lib=era name=Mid doors smoke\n";
        let (t, _) = format::parse(text).unwrap();
        let l = from_throw("de_dust2", &t.throws[0], "era").unwrap();
        assert_eq!(l.id, 5003);
        assert_eq!(l.how, "jump");
        assert_eq!(l.tip, "aim at the antenna");
        assert_eq!(l.r, 70);
        assert_eq!(l.n, 412);
        assert_eq!(l.from, "t spawn");
        assert!(l.exact);
        assert_eq!(l.name, "Mid doors smoke");
        assert_eq!(l.view, [-10.5, 90.0]);
    }

    /// Every shipped library file parses whole: no throw is dropped, ids are unique, and a map
    /// stays inside the brain's 256 lineups.
    #[test]
    fn shipped_library_reads_every_throw() {
        let maps = library_maps();
        assert!(maps.len() >= 6, "{maps:?}");
        for map in maps.keys() {
            let raw = library_text(map).unwrap().lines().filter(|l| l.starts_with("throw ")).count();
            let got = library(map);
            assert!(raw > 0, "{map}: no throws");
            assert_eq!(got.len(), raw, "{map}: a throw didn't read");
            assert!(got.len() <= 256, "{map}: {} lineups", got.len());
            let ids: std::collections::BTreeSet<u32> = got.iter().map(|l| l.id).collect();
            assert_eq!(ids.len(), got.len(), "{map}: repeated ids");
        }
    }

    #[test]
    fn default_radius_by_kind() {
        let text = "lsp 1\nthrow id=4 kind=he at=1,2,3 view=0,0 vel=1,2,3 land=4,5,6 how=stand name=HE 4\n";
        let (t, _) = format::parse(text).unwrap();
        let l = from_throw("x", &t.throws[0], "mine").unwrap();
        assert_eq!(l.r, 48);
        assert_eq!(l.source, "mine");
        assert!(!l.exact);
    }
}
