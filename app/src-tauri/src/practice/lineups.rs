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
    /// a short label shown as a chip ("needs the vent grate broken"; `tag=` with underscores)
    pub tag: String,
    /// breakables the throw needs broken first (`needs=break:<*N|targetname>[;...]`): brush
    /// models (`*12`) or targetnames
    pub breaks: Vec<String>,
    /// doors the throw needs open (the T way or the CT way) or shut (`needs=open:<what>`,
    /// `open:<what>:ct`, `shut:<what>`; nuke's lobby door): per lineup, set as you go to it
    pub doors: Vec<Door>,
}

/// A door one lineup needs in a state: open from the T side or the CT side, or shut
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Door {
    /// a brush model (`*60`) or a targetname
    pub what: String,
    /// open | shut
    pub state: String,
    /// open: t (the default) or ct, the spawn side it opens from; shut: ""
    pub side: String,
}

/// A breakable a lineup can name: a brush model (`*12`) or a targetname
pub fn valid_break(w: &str) -> bool {
    match w.strip_prefix('*') {
        Some(n) => !n.is_empty() && n.len() <= 5 && n.chars().all(|c| c.is_ascii_digit()),
        None => !w.is_empty() && w.len() <= 31 && w.chars().all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c)),
    }
}

/// `needs=break:*12;break:vent_b` -> ["*12", "vent_b"] (other needs and bad names are left out)
pub fn parse_needs(v: &str) -> Vec<String> {
    parse_needs_of(v, "break:")
}

/// `needs=open:*60;break:*12` -> ["*60"] for "open:" (the same names as breakables)
pub fn parse_needs_of(v: &str, verb: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for n in v.split(';') {
        if let Some(w) = n.trim().strip_prefix(verb) {
            if valid_break(w) && !out.iter().any(|x| x == w) {
                out.push(w.to_string());
            }
        }
    }
    out
}

/// The distinct breakables a set of lineups needs broken, in their order (for drill.ini)
pub fn break_targets(lineups: &[Lineup]) -> Vec<String> {
    targets(lineups.iter().flat_map(|l| l.breaks.iter()))
}

/// `needs=open:*60;open:door2:ct;shut:*61;break:*12` -> the doors (break: and bad names left
/// out; one entry per door, the first wins)
pub fn parse_doors(v: &str) -> Vec<Door> {
    let mut out: Vec<Door> = vec![];
    for n in v.split(';') {
        let n = n.trim();
        let door = if let Some(rest) = n.strip_prefix("open:") {
            let (what, side) = match rest.rsplit_once(':') {
                Some((w, s)) if s == "t" || s == "ct" => (w, s),
                _ => (rest, "t"),
            };
            Door { what: what.into(), state: "open".into(), side: side.into() }
        } else if let Some(what) = n.strip_prefix("shut:") {
            Door { what: what.into(), state: "shut".into(), side: String::new() }
        } else {
            continue;
        };
        if valid_break(&door.what) && !out.iter().any(|d| d.what == door.what) {
            out.push(door);
        }
    }
    out
}

/// drill.ini's door lines for the lineups a drill cycles: `door <id> open <what> t|ct` or
/// `door <id> shut <what>` (gm_practice sets the door as you go to that lineup)
pub fn door_lines(lineups: &[&Lineup]) -> Vec<String> {
    lineups
        .iter()
        .flat_map(|l| {
            l.doors.iter().filter(|d| valid_break(&d.what)).map(move |d| match d.state.as_str() {
                "shut" => format!("door {} shut {}", l.id, d.what),
                _ => format!("door {} open {} {}", l.id, d.what, if d.side == "ct" { "ct" } else { "t" }),
            })
        })
        .collect()
}

fn targets<'a>(it: impl Iterator<Item = &'a String>) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for b in it {
        if !out.contains(b) {
            out.push(b.clone());
        }
    }
    out
}

/// The Grenades page's Throw filter: stand and duck are Standing, run is Running, jump is Jump
pub fn throw_group(how: &str) -> &'static str {
    match how {
        "run" => "running",
        "jump" => "jump",
        _ => "standing",
    }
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
        tag: o.get("tag").map(|x| x.replace('_', " ").chars().filter(|c| !c.is_control()).take(60).collect()).unwrap_or_default(),
        breaks: o.get("needs").map(|x| parse_needs(x)).unwrap_or_default(),
        doors: o.get("needs").map(|x| parse_doors(x)).unwrap_or_default(),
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
    // (in the install record: a full removal takes it, or puts back one that was there)
    crate::setup::record::note_write(&game.dir, &format!("maps/{map}.lineups.lsp"));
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
    fn reads_tag_and_breakables() {
        let text = "lsp 1\nthrow id=5101 kind=smoke at=1,2,3 view=0,0 vel=1,2,3 land=4,5,6 how=run tag=needs_the_vent_grate_broken needs=break:*12;break:vent_b;break:*12;break:bad/name;other:x lib=era name=Vent smoke\nthrow id=5102 kind=flash at=1,2,3 view=0,0 vel=1,2,3 land=4,5,6 how=duck name=Plain\n";
        let (t, _) = format::parse(text).unwrap();
        let a = from_throw("de_nuke", &t.throws[0], "era").unwrap();
        assert_eq!(a.tag, "needs the vent grate broken");
        assert_eq!(a.breaks, vec!["*12".to_string(), "vent_b".to_string()]);
        let b = from_throw("de_nuke", &t.throws[1], "era").unwrap();
        assert!(b.tag.is_empty() && b.breaks.is_empty());
        assert_eq!(break_targets(&[a.clone(), b, a]), vec!["*12".to_string(), "vent_b".to_string()]);
    }

    #[test]
    fn breakable_names() {
        assert!(valid_break("*12") && valid_break("vent_grate-1"));
        assert!(!valid_break("*") && !valid_break("*1a") && !valid_break("a b") && !valid_break("x;y") && !valid_break(""));
        assert_eq!(parse_needs("break:*3; break:*3 ;nav:x"), vec!["*3".to_string()]);
        let door = |what: &str, state: &str, side: &str| Door { what: what.into(), state: state.into(), side: side.into() };
        assert_eq!(parse_doors("open:*60;break:*3;open:bad/x;open:*60:ct;shut:x"), vec![door("*60", "open", "t"), door("x", "shut", "")]);
        assert_eq!(parse_doors("open:*60:ct"), vec![door("*60", "open", "ct")]);
        assert_eq!(parse_doors("shut:*60;open:*60"), vec![door("*60", "shut", "")]);
        assert!(parse_doors("open:*60:sideways").is_empty(), "*60:sideways isn't a door name");
        let text = "lsp 1\nthrow id=5000 kind=smoke at=1,2,3 view=0,0 vel=1,2,3 land=4,5,6 how=run tag=needs_the_lobby_door_open needs=break:*52;open:*60:ct lib=era name=Lobby smoke\n";
        let (t, _) = format::parse(text).unwrap();
        let l = from_throw("de_nuke", &t.throws[0], "era").unwrap();
        assert_eq!(l.doors, vec![door("*60", "open", "ct")]);
        assert_eq!(l.breaks, vec!["*52".to_string()]);
        let shut = Lineup { id: 5001, doors: vec![door("*60", "shut", "")], ..Default::default() };
        assert_eq!(door_lines(&[&l, &shut]), vec!["door 5000 open *60 ct".to_string(), "door 5001 shut *60".to_string()]);
    }

    #[test]
    fn throw_filter_groups() {
        assert_eq!(throw_group("stand"), "standing");
        assert_eq!(throw_group("duck"), "standing");
        assert_eq!(throw_group("run"), "running");
        assert_eq!(throw_group("jump"), "jump");
        assert_eq!(throw_group(""), "standing");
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
