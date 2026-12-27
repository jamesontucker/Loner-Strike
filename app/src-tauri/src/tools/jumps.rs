//! A map's jump links (`maps/<map>.jmp`) for the map viewer's Jumps layer, and keeping them right
//! when the Nav Fixer saves a nav.
//!
//! - `GET /api/tools/map/:name/jumps`  the links as JSON: each one's areas, kind, takeoff and
//!   landing, speed, run-up, how many of 10 tries landed and how far a miss falls; where the
//!   file came from (the nav pack, found in the game, or someone's own) and whether it fits the
//!   map's nav.
//!
//! The file: one link a line, `from to kind x y z yaw speed duck runup wins/10 worstmissfall lx
//! ly lz` (`from`/`to` nav area ids; kind 1 running, 2 duck, 3 long, 4 count jump); `#` lines
//! are comments. gm_botnav reads it (Hide and Seek, Base Builder and the other modes that route
//! with it) and so does the bot brain (bot_ls_jumps), which flies each link again over the map
//! when it loads and leaves out the ones that don't land. Both read it through the game's file
//! system: the mod's maps folder, then (Condition Zero) cstrike/maps.

use super::mapinfo::MapFile;
use super::{blocking, find_map, json_answer, locate, Done};
use crate::goldsrc::nav;
use axum::extract::{Path, State};
use axum::response::Response;
use axum::routing::get;
use axum::Router;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

/// A miss that falls this far kills, or near enough (gm_botnav's DEADLY_DROP, the brain's DEADLY)
pub const DEADLY_DROP: f32 = 400.0;
/// gm_botnav reads this many links at most (MAX_JUMPS)
pub const MAX_LINKS: usize = 1024;
/// A .jmp bigger than this isn't one (the pack's biggest is ~60 KB)
pub const MAX_JMP: u64 = 4 << 20;
/// The first line of a file gm_botnav's in-game finder wrote
pub const FOUND_IN_GAME: &str = "# found in game";
/// The line the app writes into a file someone changed (the Nav Fixer): theirs from then on - the nav pack
/// never writes over it, and taking Loner-Strike out of the game leaves it
pub const OWN_MARK: &str = "# edited in Loner-Strike";

#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    pub from: u32,
    pub to: u32,
    pub kind: u8,
    /// the standing origin at the takeoff (a unit over a body standing there)
    pub takeoff: [f32; 3],
    pub yaw: f32,
    pub speed: f32,
    pub duck: bool,
    pub runup: f32,
    /// tries of 10 that landed
    pub wins: u8,
    /// how far down the worst miss falls (9999: onto deadly ground)
    pub miss: f32,
    pub landing: [f32; 3],
    /// the most gravity the jump allows, as a factor (the 16th column; 1 when it's not there): 0.75 or 0.5 is a jump
    /// only light zombie classes make (gm_botnav's finder and the pack's zombie pass write it)
    pub gravity: f32,
}

impl Link {
    pub fn line(&self) -> String {
        let f = |v: f32| {
            let s = format!("{:.1}", v);
            s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
        };
        format!(
            "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {:.2}",
            self.from, self.to, self.kind, f(self.takeoff[0]), f(self.takeoff[1]), f(self.takeoff[2]), f(self.yaw), f(self.speed),
            u8::from(self.duck), f(self.runup), self.wins, f(self.miss), f(self.landing[0]), f(self.landing[1]), f(self.landing[2]), self.gravity
        )
    }

    /// A miss here falls far enough to kill
    pub fn risky(&self) -> bool {
        self.miss >= DEADLY_DROP
    }
}

#[derive(Debug, Clone, Default)]
pub struct Jmp {
    pub links: Vec<Link>,
    /// non-comment lines that aren't a link
    pub bad_lines: usize,
    /// the `#` lines, as they are
    pub comments: Vec<String>,
    /// gm_botnav's in-game finder wrote it ("# found in game" on the first line)
    pub found_in_game: bool,
    /// someone changed it in the app (OWN_MARK)
    pub own_mark: bool,
    /// the nav it was made for ("# nav sha256 <hex>", the pack's finder writes it)
    pub nav_sha: Option<String>,
}

/// Reads a .jmp the way the game does: `#` lines are comments, a link is 15 numbers (kind clamped to
/// 1-4, speed 100-300, run-up 16-200, as gm_botnav and the brain take them)
pub fn parse(b: &[u8]) -> Jmp {
    let text = String::from_utf8_lossy(b);
    let mut j = Jmp::default();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('#') {
            if i == 0 && line.starts_with(FOUND_IN_GAME) {
                j.found_in_game = true;
            }
            if line.starts_with(OWN_MARK) {
                j.own_mark = true;
            }
            if let Some(h) = line.strip_prefix("# nav sha256 ") {
                let h = h.trim().to_ascii_lowercase();
                if h.len() == 64 && h.bytes().all(|c| c.is_ascii_hexdigit()) {
                    j.nav_sha = Some(h);
                }
            }
            j.comments.push(line.to_string());
            continue;
        }
        let v: Vec<&str> = line.split_whitespace().collect();
        let n = |k: usize| v.get(k).and_then(|s| s.parse::<f32>().ok()).filter(|x| x.is_finite());
        let id = |k: usize| v.get(k).and_then(|s| s.parse::<u32>().ok());
        let parsed = (|| {
            Some(Link {
                from: id(0)?,
                to: id(1)?,
                kind: (n(2)? as i32).clamp(1, 4) as u8,
                takeoff: [n(3)?, n(4)?, n(5)?],
                yaw: n(6)?,
                speed: n(7)?.clamp(100.0, 300.0),
                duck: n(8)? != 0.0,
                runup: n(9)?.clamp(16.0, 200.0),
                wins: (n(10)? as i32).clamp(0, 10) as u8,
                miss: n(11)?,
                landing: [n(12)?, n(13)?, n(14)?],
                gravity: n(15).map(|g| g.clamp(0.1, 1.0)).unwrap_or(1.0),
            })
        })();
        match parsed {
            Some(l) if v.len() >= 15 => j.links.push(l),
            _ => j.bad_lines += 1,
        }
    }
    j
}

/// Writes the links back with the comment lines given first
pub fn write(comments: &[String], links: &[Link]) -> Vec<u8> {
    let mut s = String::new();
    for c in comments {
        s.push_str(c);
        s.push('\n');
    }
    for l in links {
        s.push_str(&l.line());
        s.push('\n');
    }
    s.into_bytes()
}

fn box_gap(a: &nav::Area, p: [f32; 3]) -> f32 {
    let (x0, x1) = (a.lo[0].min(a.hi[0]), a.lo[0].max(a.hi[0]));
    let (y0, y1) = (a.lo[1].min(a.hi[1]), a.lo[1].max(a.hi[1]));
    let dx = (x0 - p[0]).max(p[0] - x1).max(0.0);
    let dy = (y0 - p[1]).max(p[1] - y1).max(0.0);
    dx.hypot(dy)
}

/// Why a link doesn't belong to this nav (None: it does) - the brain's test when it reads the file
/// (cs_bot_ls_jumps.cpp Load): both areas there, the takeoff on its area at its floor, the landing by
/// the other, and no walk between them already
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Misfit {
    /// an area id the nav doesn't have
    NoArea,
    /// the takeoff or landing isn't on its area (the nav changed under it, or was another)
    OffArea,
    /// the nav walks between the two areas now: the game ignores the jump
    Walkable,
}

pub fn misfit(n: &nav::Nav, index: &std::collections::HashMap<u32, usize>, l: &Link) -> Option<Misfit> {
    let (Some(&a), Some(&b)) = (index.get(&l.from), index.get(&l.to)) else { return Some(Misfit::NoArea) };
    if a == b {
        return Some(Misfit::NoArea);
    }
    let (a, b) = (&n.areas[a], &n.areas[b]);
    if box_gap(a, l.takeoff) > 24.0 || box_gap(b, l.landing) > 24.0 || (a.z_at(l.takeoff[0], l.takeoff[1]) + 37.0 - l.takeoff[2]).abs() > 30.0 {
        return Some(Misfit::OffArea);
    }
    if a.conns.iter().any(|c| c.contains(&l.to)) {
        return Some(Misfit::Walkable);
    }
    None
}

pub fn sha_hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// Where a .jmp came from
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// a file the nav pack published (its sha256 is on the pack's list)
    Pack,
    /// gm_botnav's in-game finder made it
    Game,
    /// anything else: made or changed by someone
    Own,
}

impl Source {
    pub fn id(self) -> &'static str {
        match self {
            Source::Pack => "pack",
            Source::Game => "game",
            Source::Own => "own",
        }
    }
}

pub fn source_of(bytes: &[u8], j: &Jmp, shipped: impl Fn(&str) -> bool) -> Source {
    if j.own_mark {
        Source::Own
    } else if shipped(&sha_hex(bytes)) {
        Source::Pack
    } else if j.found_in_game {
        Source::Game
    } else {
        Source::Own
    }
}

/// The map's .jmp where the game reads it: beside the map, else (Condition Zero) cstrike/maps, the
/// game's fallback folder
pub fn find_file(m: &MapFile) -> Option<PathBuf> {
    if let Some(p) = m.sibling("jmp") {
        return Some(p);
    }
    if m.czero {
        let finder = crate::mapcopy::Finder::default();
        return finder.find(&m.hl.join("cstrike").join("maps"), &format!("{}.jmp", m.name));
    }
    None
}

/// The links as the layer draws them, each with why it doesn't fit `nav` (null: it does), and the counts
pub fn links_json(links: &[Link], nav: Option<&nav::Nav>) -> Value {
    let (mut no_area, mut off_area, mut walkable) = (0, 0, 0);
    let index = nav.map(|n| n.index_of());
    let out: Vec<Value> = links
        .iter()
        .take(MAX_LINKS)
        .map(|l| {
            let fit = match (nav, &index) {
                (Some(n), Some(ix)) => misfit(n, ix, l),
                _ => None,
            };
            match fit {
                Some(Misfit::NoArea) => no_area += 1,
                Some(Misfit::OffArea) => off_area += 1,
                Some(Misfit::Walkable) => walkable += 1,
                None => {}
            }
            json!({
                "from": l.from, "to": l.to, "kind": l.kind, "takeoff": l.takeoff, "landing": l.landing, "yaw": l.yaw,
                "speed": l.speed, "duck": l.duck, "runup": l.runup, "wins": l.wins, "miss": l.miss, "risky": l.risky(), "gravity": l.gravity,
                "fits": fit.map(|f| match f { Misfit::NoArea => "noArea", Misfit::OffArea => "offArea", Misfit::Walkable => "walkable" }),
            })
        })
        .collect();
    json!({"links": out, "noArea": no_area, "offArea": off_area, "walkable": walkable, "extra": links.len().saturating_sub(MAX_LINKS), "deadlyDrop": DEADLY_DROP})
}

/// The answer for the viewer (`nav` None: the map has no nav to check against)
pub fn jumps_json(bytes: &[u8], file: &str, folder: &str, nav: Option<(&nav::Nav, &[u8])>, shipped: impl Fn(&str) -> bool) -> Value {
    let j = parse(bytes);
    let source = source_of(bytes, &j, shipped);
    let mut v = links_json(&j.links, nav.map(|(n, _)| n));
    let nav_sha = nav.map(|(_, b)| sha_hex(b));
    let checked = j.comments.iter().find_map(|c| c.strip_prefix("# checked in game: ").map(str::to_string));
    if let Value::Object(o) = &mut v {
        for (k, x) in [
            ("found", json!(true)),
            ("file", json!(file)),
            ("folder", json!(folder)),
            ("source", json!(source.id())),
            ("badLines", json!(j.bad_lines)),
            ("hasNav", json!(nav.is_some())),
            ("navSha", json!(j.nav_sha)),
            ("navMatches", json!(match (&j.nav_sha, &nav_sha) { (Some(a), Some(b)) => Some(a == b), _ => None })),
            ("checked", json!(checked)),
        ] {
            o.insert(k.into(), x);
        }
    }
    v
}

fn jumps_for(m: &MapFile) -> Done<Value> {
    let Some(p) = find_file(m) else { return Ok(json!({"found": false, "hasNav": m.sibling("nav").is_some()})) };
    let bytes = crate::goldsrc::read_capped(&p, "jump links file", MAX_JMP)?;
    let file = p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
    let folder = p.parent().and_then(|d| d.parent()).and_then(|g| g.file_name()).map(|g| g.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let nav_bytes = m.sibling("nav").and_then(|n| crate::goldsrc::read_capped(&n, "navigation file", nav::MAX_NAV).ok());
    let parsed = nav_bytes.as_ref().and_then(|b| nav::Nav::parse(b).ok().map(|n| (n, b)));
    Ok(jumps_json(&bytes, &file, &folder, parsed.as_ref().map(|(n, b)| (n, b.as_slice())), crate::navpack::is_shipped))
}

async fn api_jumps(State(st): State<crate::server::Shared>, Path(name): Path<String>) -> Response {
    let r = match find_map(&st, &name) {
        Err(f) => Err(f),
        Ok((game, name)) => blocking(move || jumps_for(&locate(&game, &name)?)).await,
    };
    json_answer(r)
}

pub fn routes() -> Router<crate::server::Shared> {
    Router::new().route("/api/tools/map/:name/jumps", get(api_jumps))
}

// ---- the Nav Fixer's save -------------------------------------------------------------------

/// What saving a nav did to the map's jump links
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Kept {
    /// links in the file before
    pub had: usize,
    /// links still on their areas in the saved nav
    pub kept: usize,
    /// the file was taken away (nothing in it fits the saved nav): kept as <map>.jmp.bak
    pub removed: bool,
}

/// The links of `bytes` that still fit `saved`, and the file to write (None: none fit). Their area ids
/// stay: the Nav Fixer never renumbers an area (a new one takes the next free id, a deleted one's
/// links go with it, a reshaped one keeps its links only if the takeoff or landing is still on it)
pub fn refit(bytes: &[u8], saved: &nav::Nav, saved_nav_bytes: &[u8]) -> (Kept, Option<Vec<u8>>) {
    let j = parse(bytes);
    let (mut k, out) = refit_links(&j.comments, &j.links, saved, saved_nav_bytes);
    k.removed = out.is_none() && (!j.links.is_empty() || j.bad_lines > 0);
    (k, out)
}

/// [`refit`] for links already read (the Nav Fixer's edited ones): the file to write, None when none fit
pub fn refit_links(comments: &[String], links: &[Link], saved: &nav::Nav, saved_nav_bytes: &[u8]) -> (Kept, Option<Vec<u8>>) {
    let index = saved.index_of();
    let keep: Vec<Link> = links.iter().filter(|l| misfit(saved, &index, l).is_none()).cloned().collect();
    let mut kept = Kept { had: links.len(), kept: keep.len(), removed: false };
    if keep.is_empty() {
        kept.removed = !links.is_empty();
        return (kept, None);
    }
    let mut comments: Vec<String> = comments.iter().filter(|c| !c.starts_with("# nav sha256 ") && !c.starts_with(OWN_MARK)).cloned().collect();
    // (gm_botnav's finder keeps its own file up to date by its first line: the edited one is the person's now)
    if comments.first().is_some_and(|c| c.starts_with(FOUND_IN_GAME)) {
        let c = comments.remove(0);
        comments.push(format!("# (was {})", c.trim_start_matches("# ")));
    }
    comments.insert(0, format!("{OWN_MARK}: {} links for the nav saved with them", keep.len()));
    comments.push(format!("# nav sha256 {}", sha_hex(saved_nav_bytes)));
    (kept, Some(write(&comments, &keep)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goldsrc::nav::{Area, Nav};

    fn area(id: u32, x: [f32; 2], y: [f32; 2], z: f32) -> Area {
        Area { id, attr: 0, lo: [x[0], y[0], z], hi: [x[1], y[1], z], ne_z: z, sw_z: z, conns: Default::default(), hiding: vec![], approach: vec![], encounters: vec![], place: 0 }
    }
    fn two() -> Nav {
        Nav { version: 5, bsp_size: 100, places: vec![], areas: vec![area(1, [0.0, 100.0], [0.0, 100.0], 0.0), area(2, [200.0, 300.0], [0.0, 100.0], 0.0)] }
    }
    const FILE: &str = "# jump links: from to kind x y z yaw speed duck runup wins/10 worstmissfall lx ly lz\n\
        # nav sha256 0000000000000000000000000000000000000000000000000000000000000000\n\
        1 2 1 96 50 37 0 250 0 40 10 120.5 210 50 37\n\
        2 1 3 204 50 37 180 275 1 120 8 9999 50 50 37\n\
        not a link\n";

    #[test]
    fn reads_like_the_game() {
        let j = parse(FILE.as_bytes());
        assert_eq!((j.links.len(), j.bad_lines, j.comments.len()), (2, 1, 2));
        assert_eq!(j.links[1].kind, 3);
        assert!(j.links[1].duck && j.links[1].risky() && !j.links[0].risky());
        assert_eq!(j.nav_sha.as_deref(), Some("0000000000000000000000000000000000000000000000000000000000000000"));
        // (numbers out of a player's reach are clamped as the game clamps them)
        let k = parse(b"1 2 9 0 0 37 0 999 0 1 30 0 1 1 37\n");
        assert_eq!((k.links[0].kind, k.links[0].speed, k.links[0].runup, k.links[0].wins), (4, 300.0, 16.0, 10));
        // (a line round trip)
        assert_eq!(parse(write(&[], &j.links).as_slice()).links, j.links);
        assert_eq!(j.links[0].line(), "1 2 1 96 50 37 0 250 0 40 10 120.5 210 50 37 1.00");
        // (a 16th column: the most gravity the jump allows - zombie classes; 15 columns are full gravity)
        let z = parse(b"1 2 1 96 50 37 0 190 0 40 9 30 210 50 37 0.75\n");
        assert_eq!((z.links.len(), z.links[0].gravity, j.links[0].gravity), (1, 0.75, 1.0));
    }

    #[test]
    fn where_a_file_came_from() {
        let j = parse(FILE.as_bytes());
        assert_eq!(source_of(FILE.as_bytes(), &j, |_| true), Source::Pack);
        assert_eq!(source_of(FILE.as_bytes(), &j, |_| false), Source::Own);
        let g = format!("{FOUND_IN_GAME} on de_x\n1 2 1 96 50 37 0 250 0 40 10 0 210 50 37\n");
        assert_eq!(source_of(g.as_bytes(), &parse(g.as_bytes()), |_| false), Source::Game);
        let o = format!("{OWN_MARK}\n1 2 1 96 50 37 0 250 0 40 10 0 210 50 37\n");
        assert_eq!(source_of(o.as_bytes(), &parse(o.as_bytes()), |_| true), Source::Own, "someone's edit of a pack file is theirs");
    }

    #[test]
    fn fits_the_nav_or_says_why() {
        let n = two();
        let ix = n.index_of();
        let j = parse(FILE.as_bytes());
        assert_eq!(misfit(&n, &ix, &j.links[0]), None);
        let mut far = j.links[0].clone();
        far.takeoff = [500.0, 50.0, 37.0];
        assert_eq!(misfit(&n, &ix, &far), Some(Misfit::OffArea));
        let mut gone = j.links[0].clone();
        gone.to = 77;
        assert_eq!(misfit(&n, &ix, &gone), Some(Misfit::NoArea));
        let mut walk = two();
        walk.areas[0].conns[1].push(2);
        assert_eq!(misfit(&walk, &walk.index_of(), &j.links[0]), Some(Misfit::Walkable));
        let v = jumps_json(FILE.as_bytes(), "de_x.jmp", "cstrike", Some((&n, b"navbytes")), |_| false);
        assert_eq!((v["links"].as_array().unwrap().len(), v["badLines"].as_u64(), v["noArea"].as_u64()), (2, Some(1), Some(0)));
        assert_eq!(v["navMatches"], json!(false), "made for another nav");
        assert_eq!(v["links"][1]["risky"], json!(true));
    }

    #[test]
    fn saving_a_nav_keeps_only_links_that_still_fit() {
        let mut n = two();
        let nb = b"saved nav";
        // (nothing changed: all stay, marked as the person's, for the saved nav)
        let (k, out) = refit(FILE.as_bytes(), &n, nb);
        assert_eq!((k.had, k.kept, k.removed), (2, 2, false));
        let out = parse(&out.unwrap());
        assert!(out.own_mark && out.nav_sha.as_deref() == Some(sha_hex(nb).as_str()) && out.links.len() == 2);
        // (area 2 deleted, and a new area takes its id somewhere else: both links go)
        n.areas[1] = area(2, [2000.0, 2100.0], [0.0, 100.0], 0.0);
        let (k, out) = refit(FILE.as_bytes(), &n, nb);
        assert_eq!((k.kept, k.removed, out.is_none()), (0, true, true));
        // (area 1 reshaped away from the first takeoff: that one goes, the landing on it of the second stays)
        let mut r = two();
        r.areas[0] = area(1, [0.0, 100.0], [40.0, 60.0], 0.0);
        let (k, out) = refit(FILE.as_bytes(), &r, nb);
        assert_eq!(k.kept, 2, "takeoff (96, 50) still on it");
        r.areas[0] = area(1, [0.0, 60.0], [0.0, 100.0], 0.0);
        let (k, out2) = refit(FILE.as_bytes(), &r, nb);
        assert_eq!((k.kept, parse(&out2.unwrap()).links[0].from), (1, 2));
        drop(out);
    }
}
