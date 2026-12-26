//! Where a player can walk in the open map, and how long it takes to get somewhere: the map
//! editor's Timings (tools/editor/insights.rs). Built straight from the brushes, so it's right
//! after every edit without compiling or teaching bots: a "walkable floor flood".
//!
//! - Floors: the faces of solid brushes that point up (normal z 0.7 or more, GoldSrc's steepest
//!   walkable slope), sampled on a grid (16 units, coarser on huge maps).
//! - A floor point is a place to stand when a player's box (32 x 32, 72 tall; 36 crouched) fits
//!   over it. The box's bottom is lifted by the step height (18), so steps and curbs under it
//!   don't count: the player steps up onto them, as the game does.
//! - Moves to the 8 neighbors: walking (up or down a step), a jump up (to 54 units with a crouch
//!   jump), a drop down (to 300 units: further hurts too much to be a route), crouching through
//!   low gaps; ladders (func_ladder: bottom to top at the game's climb speed, 200) and
//!   teleports (trigger_teleport to its destination). Doors, triggers and water don't block;
//!   always-on deadly trigger_hurt (no name, 100 damage or more) does.
//! - Times: the shortest route (Dijkstra) at the knife's speed picks the way; the time at any
//!   speed is then read along it, with straight runs pulled tight (a grid path zigzags).
//!
//! Brush entities that stand in the way (func_wall, func_detail, func_breakable, crates...) are
//! solid; the rest (doors, trains, illusionary, triggers, zones) aren't.

use super::doc::{Brush, MapDocument};
use super::geom::{brush_planes, brush_polygons};
use super::math::{Plane, Vec3};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// The step a player walks up without jumping.
pub const STEP: f32 = 18.0;
/// A standing player's height, and a crouching one's.
pub const STAND: f32 = 72.0;
pub const CROUCH: f32 = 36.0;
/// Half a player's width (the box is 32 x 32).
pub const HALF: f32 = 16.0;
/// The highest ledge a crouch jump gets onto.
pub const JUMP: f32 = 54.0;
/// The deepest drop taken as a route (deeper hurts a lot; over 650 kills).
pub const MAX_DROP: f32 = 300.0;
/// GoldSrc's steepest walkable floor (the normal's z).
pub const MIN_NORMAL_Z: f64 = 0.7;
/// Ladder climbing speed (the game's MAX_CLIMB_SPEED), whatever the weapon.
pub const CLIMB_SPEED: f32 = 200.0;
/// Crouched players move at a third of their speed (PLAYER_DUCKING_MULTIPLIER).
pub const DUCK_FACTOR: f32 = 0.333;
/// The game's gravity (sv_gravity 800).
pub const GRAVITY: f32 = 800.0;
/// Run speeds (ReGameDLL weapons.h): knife (and pistols, C4), AK-47, M4A1.
pub const KNIFE_SPEED: f32 = 250.0;
pub const AK47_SPEED: f32 = 221.0;
pub const M4A1_SPEED: f32 = 230.0;
/// Most standing places before the grid gets coarser.
const MAX_NODES: usize = 600_000;
/// Most grid columns before the grid gets coarser.
const MAX_COLUMNS: usize = 1_500_000;
/// Most floor samples a flood looks at (stacked floors count each): past it the grid gets coarser.
const MAX_CANDIDATES: usize = 4_000_000;
/// The biggest grid cell (units): a map that needs a coarser one is too large to time.
const MAX_CELL: f32 = 64.0;
/// Everything is clamped to this (GoldSrc's world is +-4096; the editor's brushes may go further,
/// a map past it can't be played anyway).
pub const WORLD: f32 = 32768.0;
/// Spatial buckets for the solids: 256 units, coarser so there are at most MAX_BUCKETS a side.
const BUCKET: f32 = 256.0;
const MAX_BUCKETS: usize = 512;
/// Why a map can't be timed: too large for the flood.
pub const TOO_LARGE: &str = "This map is too large to time: its floors need more places to stand than Timings works out (it would use too much memory).";
/// TOO_LARGE as a message, so the panel finds its key (i18n::annotate).
#[allow(dead_code)]
const TOO_LARGE_MSG: crate::i18n::Msg = crate::i18n::Msg::new("editor.walk.tooLarge", "This map is too large to time: its floors need more places to stand than Timings works out (it would use too much memory).");

fn clamp_world(v: f32) -> f32 {
    if v.is_finite() { v.clamp(-WORLD, WORLD) } else { 0.0 }
}

/// Brush entities that block players.
const SOLID_CLASSES: [&str; 14] = [
    "func_wall", "func_wall_toggle", "func_detail", "func_breakable", "func_pushable", "func_conveyor", "func_plat", "func_platrot", "func_rotating", "func_button",
    "func_rot_button", "func_guntarget", "func_tank", "func_monsterclip",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contents {
    Solid,
    Ladder,
    Empty,
}

/// What a brush is to a walking player.
pub fn contents(doc: &MapDocument, b: &Brush) -> Contents {
    let class = b.entity.and_then(|e| doc.entities.get(&e)).map(|e| e.classname().to_ascii_lowercase());
    match class.as_deref() {
        None => {}
        Some("func_ladder") => return Contents::Ladder,
        Some(c) if SOLID_CLASSES.contains(&c) => {
            // (func_monsterclip only stops monsters)
            if c == "func_monsterclip" {
                return Contents::Empty;
            }
        }
        Some(_) => return Contents::Empty,
    }
    let names: Vec<String> = b.faces.iter().map(|f| f.texture.to_ascii_lowercase()).collect();
    if names.iter().any(|n| n == "origin") {
        return Contents::Empty;
    }
    if names.iter().all(|n| n == "hint" || n == "skip") {
        return Contents::Empty;
    }
    // liquids (!water, *lava) are swum through
    if names.iter().any(|n| n.starts_with('!') || n.starts_with('*')) {
        return Contents::Empty;
    }
    Contents::Solid
}

/// A convex solid as planes, with its box.
#[derive(Clone, Debug)]
pub struct Hull {
    pub planes: Vec<(f32, f32, f32, f32)>,
    pub lo: [f32; 3],
    pub hi: [f32; 3],
}

impl Hull {
    pub fn of(b: &Brush) -> Option<Hull> {
        let planes = brush_planes(b)?;
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for poly in brush_polygons(b) {
            for p in poly {
                for (i, v) in [p.x, p.y, p.z].into_iter().enumerate() {
                    lo[i] = lo[i].min(v as f32);
                    hi[i] = hi[i].max(v as f32);
                }
            }
        }
        (lo[0] <= hi[0]).then(|| Hull { planes: planes.iter().map(|p: &Plane| (p.normal.x as f32, p.normal.y as f32, p.normal.z as f32, p.dist as f32)).collect(), lo, hi })
    }

    /// Does the box (centre c, half sizes h) overlap the solid? (Touching doesn't count.)
    pub fn hits_box(&self, c: [f32; 3], h: [f32; 3]) -> bool {
        const E: f32 = 0.05;
        for i in 0..3 {
            if c[i] - h[i] >= self.hi[i] - E || c[i] + h[i] <= self.lo[i] + E {
                return false;
            }
        }
        for &(nx, ny, nz, d) in &self.planes {
            let near = nx * c[0] + ny * c[1] + nz * c[2] - (nx.abs() * h[0] + ny.abs() * h[1] + nz.abs() * h[2]);
            if near >= d - E {
                return false;
            }
        }
        true
    }

    pub fn contains(&self, p: [f32; 3]) -> bool {
        (0..3).all(|i| p[i] >= self.lo[i] - 0.5 && p[i] <= self.hi[i] + 0.5) && self.planes.iter().all(|&(nx, ny, nz, d)| nx * p[0] + ny * p[1] + nz * p[2] <= d + 0.5)
    }
}

/// How a move is made (its time at a speed depends on it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Move {
    Walk = 0,
    Crouch = 1,
    Jump = 2,
    Drop = 3,
    Ladder = 4,
    Teleport = 5,
}

#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub to: u32,
    /// horizontal length for walks, jumps and drops; for a ladder the climb
    pub len: f32,
    /// height change
    pub dz: f32,
    pub how: Move,
}

impl Edge {
    /// Seconds at a run speed.
    pub fn time(&self, speed: f32) -> f32 {
        match self.how {
            Move::Walk => self.len / speed,
            Move::Crouch => self.len / (speed * DUCK_FACTOR),
            // (up and over: about the jump's rise and the slowdown when landing)
            Move::Jump => (self.len / speed).max(0.45),
            // (the fall happens while moving on)
            Move::Drop => (self.len / speed).max((2.0 * -self.dz / GRAVITY).sqrt()),
            Move::Ladder => self.dz.abs() / CLIMB_SPEED + self.len / speed,
            Move::Teleport => 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub crouch: bool,
}

/// Where players can stand and how they get between those places.
pub struct WalkGraph {
    pub cell: f32,
    pub x0: f32,
    pub y0: f32,
    pub w: usize,
    pub h: usize,
    pub nodes: Vec<Node>,
    /// nodes of column c: col_start[c]..col_start[c+1] (sorted by height)
    col_start: Vec<u32>,
    /// moves out of node n: edges[out_start[n]..out_start[n+1]]
    out_start: Vec<u32>,
    pub edges: Vec<Edge>,
    /// moves into node n (the forward edges' indices)
    in_start: Vec<u32>,
    in_edges: Vec<u32>,
    in_from: Vec<u32>,
    pub millis: u64,
}

struct Solids {
    hulls: Vec<Hull>,
    /// the buckets' size
    bs: f32,
    bx0: f32,
    by0: f32,
    bw: usize,
    bh: usize,
    buckets: Vec<Vec<u32>>,
}

impl Solids {
    fn new(hulls: Vec<Hull>) -> Solids {
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for h in &hulls {
            lo = [lo[0].min(h.lo[0]), lo[1].min(h.lo[1])];
            hi = [hi[0].max(h.hi[0]), hi[1].max(h.hi[1])];
        }
        if hulls.is_empty() {
            lo = [0.0; 2];
            hi = [0.0; 2];
        }
        let (lo, hi) = (lo.map(clamp_world), hi.map(clamp_world));
        // (at most MAX_BUCKETS a side whatever the map's size)
        let span = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1.0);
        let bs = BUCKET.max((span / MAX_BUCKETS as f32 / BUCKET).ceil() * BUCKET);
        let bx0 = (lo[0] / bs).floor() * bs;
        let by0 = (lo[1] / bs).floor() * bs;
        let bw = (((hi[0] - bx0) / bs).floor() as usize + 1).min(MAX_BUCKETS + 1);
        let bh = (((hi[1] - by0) / bs).floor() as usize + 1).min(MAX_BUCKETS + 1);
        let mut buckets = vec![Vec::new(); bw * bh];
        for (i, h) in hulls.iter().enumerate() {
            let (a, b) = (Self::cell(bs, bx0, h.lo[0], bw), Self::cell(bs, bx0, h.hi[0], bw));
            let (c, d) = (Self::cell(bs, by0, h.lo[1], bh), Self::cell(bs, by0, h.hi[1], bh));
            for y in c..=d {
                for x in a..=b {
                    buckets[y * bw + x].push(i as u32);
                }
            }
        }
        Solids { hulls, bs, bx0, by0, bw, bh, buckets }
    }
    fn cell(bs: f32, o: f32, v: f32, n: usize) -> usize {
        (((clamp_world(v) - o) / bs).floor().max(0.0) as usize).min(n - 1)
    }
    /// Is a box (min, max) free of every solid?
    fn free(&self, lo: [f32; 3], hi: [f32; 3]) -> bool {
        if hi[2] <= lo[2] {
            return true;
        }
        let c = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0];
        let h = [(hi[0] - lo[0]) / 2.0, (hi[1] - lo[1]) / 2.0, (hi[2] - lo[2]) / 2.0];
        let (a, b) = (Self::cell(self.bs, self.bx0, lo[0], self.bw), Self::cell(self.bs, self.bx0, hi[0], self.bw));
        let (cy, d) = (Self::cell(self.bs, self.by0, lo[1], self.bh), Self::cell(self.bs, self.by0, hi[1], self.bh));
        for y in cy..=d {
            for x in a..=b {
                for &i in &self.buckets[y * self.bw + x] {
                    if self.hulls[i as usize].hits_box(c, h) {
                        return false;
                    }
                }
            }
        }
        true
    }
}

const BOX: f32 = HALF - 0.25;

/// A player's box at (x, y) standing on z: from the step height up (curbs under it are stepped over).
fn stand_box(x: f32, y: f32, z: f32, tall: f32) -> ([f32; 3], [f32; 3]) {
    ([x - BOX, y - BOX, z + STEP], [x + BOX, y + BOX, z + tall])
}

/// What a flood needs from the document besides its brushes.
#[derive(Default)]
struct Extras {
    ladders: Vec<Hull>,
    /// (trigger volumes, where they send you)
    teleports: Vec<(Vec<Hull>, [f32; 3])>,
    /// always-on deadly trigger_hurt volumes
    deadly: Vec<Hull>,
}

fn origin_of(doc: &MapDocument, name: &str) -> Option<[f32; 3]> {
    doc.entities.values().find(|e| e.get("targetname").is_some_and(|t| t.eq_ignore_ascii_case(name))).and_then(|e| e.origin()).map(|o| [o.x as f32, o.y as f32, o.z as f32])
}

fn extras(doc: &MapDocument) -> Extras {
    let mut x = Extras::default();
    for (id, e) in &doc.entities {
        let class = e.classname().to_ascii_lowercase();
        let hulls = || doc.brushes_of(Some(*id)).filter_map(|(_, b)| Hull::of(b)).collect::<Vec<_>>();
        match class.as_str() {
            "trigger_teleport" => {
                if let Some(to) = e.get("target").filter(|t| !t.is_empty()).and_then(|t| origin_of(doc, t)) {
                    x.teleports.push((hulls(), to));
                }
            }
            "trigger_hurt" => {
                let dmg: f32 = e.get("dmg").and_then(|d| d.trim().parse().ok()).unwrap_or(10.0);
                let named = e.get("targetname").is_some_and(|t| !t.trim().is_empty());
                let off = e.get("spawnflags").and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(0) & 2 != 0;
                if dmg >= 100.0 && !named && !off {
                    x.deadly.extend(hulls());
                }
            }
            _ => {}
        }
    }
    x
}

#[derive(Copy, Clone, PartialEq)]
struct Item(f32, u32);
impl Eq for Item {}
impl Ord for Item {
    fn cmp(&self, o: &Self) -> Ordering {
        o.0.total_cmp(&self.0).then(o.1.cmp(&self.1))
    }
}
impl PartialOrd for Item {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// Shortest-time results: each node's seconds (at the knife's speed; f32::INFINITY when it can't
/// get there) and the edge it's reached by (forward: the edge into it; backward: its first move
/// on the way to the goal).
pub struct Field {
    pub time: Vec<f32>,
    pub via: Vec<u32>,
    pub backward: bool,
}

pub const NONE: u32 = u32::MAX;

impl WalkGraph {
    /// The flood of a document. `Ok(None)` when it has no solid brushes; Err([`TOO_LARGE`]) when
    /// even the coarsest grid would need too much memory.
    pub fn build(doc: &MapDocument) -> Result<Option<WalkGraph>, &'static str> {
        let started = std::time::Instant::now();
        let mut hulls = Vec::new();
        let mut floors: Vec<(Vec<[f32; 3]>, (f32, f32, f32, f32))> = Vec::new();
        let mut ladders = Vec::new();
        for b in doc.brushes.values() {
            match contents(doc, b) {
                Contents::Solid => {
                    let Some(h) = Hull::of(b) else { continue };
                    let planes = brush_planes(b).unwrap_or_default();
                    for (poly, pl) in brush_polygons(b).into_iter().zip(planes) {
                        if pl.normal.z >= MIN_NORMAL_Z && poly.len() >= 3 {
                            floors.push((poly.iter().map(|p: &Vec3| [p.x as f32, p.y as f32, p.z as f32]).collect(), (pl.normal.x as f32, pl.normal.y as f32, pl.normal.z as f32, pl.dist as f32)));
                        }
                    }
                    hulls.push(h);
                }
                Contents::Ladder => ladders.extend(Hull::of(b)),
                Contents::Empty => {}
            }
        }
        if hulls.is_empty() {
            return Ok(None);
        }
        let mut ex = extras(doc);
        ex.ladders = ladders;
        let solids = Solids::new(hulls);
        // the grid over the floors
        // (floors outside the world are clamped to its edge: nobody plays out there)
        for (poly, _) in floors.iter_mut() {
            for p in poly.iter_mut() {
                *p = p.map(clamp_world);
            }
        }
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for (poly, _) in &floors {
            for p in poly {
                lo = [lo[0].min(p[0]), lo[1].min(p[1])];
                hi = [hi[0].max(p[0]), hi[1].max(p[1])];
            }
        }
        if floors.is_empty() {
            return Ok(Some(WalkGraph::empty(started)));
        }
        let mut cell = 16.0f32;
        loop {
            if columns(lo, hi, cell).is_some_and(|n| n <= MAX_COLUMNS) {
                break;
            }
            if cell >= MAX_CELL {
                return Err(TOO_LARGE);
            }
            cell *= 2.0;
        }
        loop {
            if let Some(g) = Self::flood(&solids, &floors, &ex, lo, hi, cell, started) {
                if g.nodes.len() <= MAX_NODES {
                    return Ok(Some(g));
                }
            }
            if cell >= MAX_CELL {
                return Err(TOO_LARGE);
            }
            cell *= 2.0;
        }
    }

    fn empty(started: std::time::Instant) -> WalkGraph {
        WalkGraph { cell: 16.0, x0: 0.0, y0: 0.0, w: 0, h: 0, nodes: vec![], col_start: vec![0], out_start: vec![0], edges: vec![], in_start: vec![0], in_edges: vec![], in_from: vec![], millis: started.elapsed().as_millis() as u64 }
    }

    /// None when the grid or its floor samples would be too many at this cell size.
    fn flood(solids: &Solids, floors: &[(Vec<[f32; 3]>, (f32, f32, f32, f32))], ex: &Extras, lo: [f32; 2], hi: [f32; 2], cell: f32, started: std::time::Instant) -> Option<WalkGraph> {
        // columns centred on the cells (half a cell in from the grid lines, where walls usually are)
        let x0 = (lo[0] / cell).floor() * cell;
        let y0 = (lo[1] / cell).floor() * cell;
        let w = ((hi[0] - x0) / cell).floor() as usize + 1;
        let h = ((hi[1] - y0) / cell).floor() as usize + 1;
        if !w.checked_mul(h).is_some_and(|n| n <= MAX_COLUMNS) {
            return None;
        }
        let centre = |i: usize, o: f32| o + (i as f32 + 0.5) * cell;
        let mut cand: Vec<(u32, f32)> = Vec::new();
        for (poly, (nx, ny, nz, d)) in floors {
            let (mut a, mut b) = ([f32::MAX; 2], [f32::MIN; 2]);
            for p in poly {
                a = [a[0].min(p[0]), a[1].min(p[1])];
                b = [b[0].max(p[0]), b[1].max(p[1])];
            }
            let first = |v: f32, o: f32| ((v - o) / cell - 0.5).ceil().max(0.0) as isize;
            let last = |v: f32, o: f32, n: usize| (((v - o) / cell - 0.5).floor() as isize).min(n as isize - 1);
            let (i0, i1, j0, j1) = (first(a[0], x0), last(b[0], x0, w), first(a[1], y0), last(b[1], y0, h));
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let (i, j) = (i as usize, j as usize);
                    let (x, y) = (centre(i, x0), centre(j, y0));
                    if !inside_xy(poly, x, y) {
                        continue;
                    }
                    let z = (d - nx * x - ny * y) / nz;
                    if cand.len() >= MAX_CANDIDATES {
                        return None;
                    }
                    cand.push(((j * w + i) as u32, z));
                }
            }
        }
        cand.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        // in a column, of floors within a step of each other the higher is stood on
        let mut kept: Vec<(u32, f32)> = Vec::with_capacity(cand.len());
        for k in 0..cand.len() {
            let (c, z) = cand[k];
            if let Some(&(c2, z2)) = cand.get(k + 1) {
                if c2 == c && z2 - z <= STEP {
                    continue;
                }
            }
            kept.push((c, z));
        }
        let mut nodes = Vec::new();
        let mut col_of = Vec::new();
        for (c, z) in kept {
            let (x, y) = (centre(c as usize % w, x0), centre(c as usize / w, y0));
            let (a, b) = stand_box(x, y, z, STAND);
            let crouch = if solids.free(a, b) {
                false
            } else {
                let (a, b) = stand_box(x, y, z, CROUCH);
                if !solids.free(a, b) {
                    continue;
                }
                true
            };
            let p = [x, y, z + 36.0];
            if ex.deadly.iter().any(|d| d.contains(p)) {
                continue;
            }
            nodes.push(Node { x, y, z, crouch });
            col_of.push(c);
        }
        let mut col_start = vec![0u32; w * h + 1];
        for &c in &col_of {
            col_start[c as usize + 1] += 1;
        }
        for c in 0..w * h {
            col_start[c + 1] += col_start[c];
        }
        let mut g = WalkGraph { cell, x0, y0, w, h, nodes, col_start, out_start: vec![], edges: vec![], in_start: vec![], in_edges: vec![], in_from: vec![], millis: 0 };
        // moves
        let mut out: Vec<Vec<Edge>> = vec![Vec::new(); g.nodes.len()];
        const DIRS: [(isize, isize); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
        for n in 0..g.nodes.len() {
            let a = g.nodes[n];
            let c = col_of[n] as usize;
            let (ci, cj) = ((c % w) as isize, (c / w) as isize);
            for (di, dj) in DIRS {
                let (ni, nj) = (ci + di, cj + dj);
                if ni < 0 || nj < 0 || ni >= w as isize || nj >= h as isize {
                    continue;
                }
                let nc = nj as usize * w + ni as usize;
                let len = cell * if di != 0 && dj != 0 { std::f32::consts::SQRT_2 } else { 1.0 };
                let (mx, my) = ((a.x + centre(ni as usize, x0)) / 2.0, (a.y + centre(nj as usize, y0)) / 2.0);
                let mut walked = false;
                for m in g.col_start[nc] as usize..g.col_start[nc + 1] as usize {
                    let b = g.nodes[m];
                    let dz = b.z - a.z;
                    if dz.abs() <= STEP {
                        let tall = if a.crouch || b.crouch { CROUCH } else { STAND };
                        let (lo, hi) = stand_box(mx, my, a.z.max(b.z), tall);
                        if solids.free(lo, hi) {
                            let how = if tall == CROUCH { Move::Crouch } else { Move::Walk };
                            out[n].push(Edge { to: m as u32, len: (len * len + dz * dz).sqrt(), dz, how });
                            walked = true;
                        }
                    }
                }
                if walked {
                    continue;
                }
                // a jump up or a drop down; a ledge's edge is two columns from the floor beside it when
                // both stand 16 units off it, so the column after is tried too when the next has none
                for reach in [1isize, 2] {
                    let (fi, fj) = (ci + di * reach, cj + dj * reach);
                    if fi < 0 || fj < 0 || fi >= w as isize || fj >= h as isize {
                        break;
                    }
                    let fc = fj as usize * w + fi as usize;
                    let flen = len * reach as f32;
                    let (fx, fy) = ((a.x + centre(fi as usize, x0)) / 2.0, (a.y + centre(fj as usize, y0)) / 2.0);
                    let mut linked = false;
                    for m in g.col_start[fc] as usize..g.col_start[fc + 1] as usize {
                        let b = g.nodes[m];
                        let dz = b.z - a.z;
                        if dz > STEP && dz <= JUMP && !b.crouch && !a.crouch {
                            // room over the start for the jump, and over the ledge on the way
                            let (lo, hi) = stand_box(a.x, a.y, a.z, STAND + dz);
                            let (lo2, hi2) = stand_box(fx, fy, b.z, STAND);
                            if solids.free(lo, hi) && solids.free(lo2, hi2) {
                                out[n].push(Edge { to: m as u32, len: flen, dz, how: Move::Jump });
                                linked = true;
                            }
                        } else if dz < -STEP && dz >= -MAX_DROP {
                            // the way down is clear: over the landing, from the floor up to where the
                            // player was, and the way off the edge at the player's height
                            let tall = if a.crouch { CROUCH } else { STAND };
                            let (lo, hi) = stand_box(b.x, b.y, b.z, tall - dz);
                            let (lo2, hi2) = stand_box(fx, fy, a.z, tall);
                            if solids.free(lo, hi) && solids.free(lo2, hi2) {
                                out[n].push(Edge { to: m as u32, len: flen, dz, how: Move::Drop });
                                linked = true;
                            }
                        } else if reach == 2 && dz.abs() <= STEP {
                            // (a floor at the same height two columns on: not a jump or a drop)
                            linked = true;
                        }
                    }
                    if linked || g.col_start[nc] != g.col_start[nc + 1] && reach == 1 && (g.col_start[nc] as usize..g.col_start[nc + 1] as usize).any(|m| g.nodes[m].z > a.z - MAX_DROP && g.nodes[m].z < a.z + JUMP) {
                        break;
                    }
                }
            }
        }
        // ladders: the floor at the bottom to the floor at the top, both ways
        for l in &ex.ladders {
            let (cx, cy) = ((l.lo[0] + l.hi[0]) / 2.0, (l.lo[1] + l.hi[1]) / 2.0);
            let near = |reach: f32, z0: f32, z1: f32| -> Option<usize> {
                g.within(l.lo[0] - reach, l.lo[1] - reach, l.hi[0] + reach, l.hi[1] + reach)
                    .filter(|&m| g.nodes[m].z >= z0 && g.nodes[m].z <= z1 && !g.nodes[m].crouch)
                    .min_by(|&p, &q| d2(g.nodes[p], cx, cy).total_cmp(&d2(g.nodes[q], cx, cy)))
            };
            let bottom = near(32.0, l.lo[2] - 40.0, l.lo[2] + 40.0);
            let top = near(48.0, l.hi[2] - 72.0, l.hi[2] + 24.0);
            if let (Some(b), Some(t)) = (bottom, top) {
                let (nb, nt) = (g.nodes[b], g.nodes[t]);
                if nt.z - nb.z > STEP {
                    let len = (nt.x - nb.x).hypot(nt.y - nb.y);
                    out[b].push(Edge { to: t as u32, len, dz: nt.z - nb.z, how: Move::Ladder });
                    out[t].push(Edge { to: b as u32, len, dz: nb.z - nt.z, how: Move::Ladder });
                }
            }
        }
        // teleports: every place inside the trigger to the place at its destination
        for (vols, to) in &ex.teleports {
            let dest = g.within(to[0] - 64.0, to[1] - 64.0, to[0] + 64.0, to[1] + 64.0).filter(|&m| g.nodes[m].z <= to[2] + 32.0 && g.nodes[m].z >= to[2] - 160.0).min_by(|&p, &q| d2(g.nodes[p], to[0], to[1]).total_cmp(&d2(g.nodes[q], to[0], to[1])));
            let Some(dest) = dest else { continue };
            for v in vols {
                let inside: Vec<usize> = g.within(v.lo[0], v.lo[1], v.hi[0], v.hi[1]).filter(|&m| {
                    let n = g.nodes[m];
                    v.contains([n.x, n.y, n.z + 1.0]) || v.contains([n.x, n.y, n.z + 36.0])
                }).collect();
                for m in inside {
                    if m != dest {
                        out[m].push(Edge { to: dest as u32, len: 0.0, dz: g.nodes[dest].z - g.nodes[m].z, how: Move::Teleport });
                    }
                }
            }
        }
        // flat arrays, forward and backward
        let mut out_start = Vec::with_capacity(out.len() + 1);
        out_start.push(0u32);
        let mut edges = Vec::new();
        for list in out {
            edges.extend(list);
            out_start.push(edges.len() as u32);
        }
        let mut in_start = vec![0u32; g.nodes.len() + 1];
        for e in &edges {
            in_start[e.to as usize + 1] += 1;
        }
        for n in 0..g.nodes.len() {
            in_start[n + 1] += in_start[n];
        }
        let mut fill = in_start.clone();
        let mut in_edges = vec![0u32; edges.len()];
        let mut in_from = vec![0u32; edges.len()];
        for n in 0..g.nodes.len() {
            for k in out_start[n]..out_start[n + 1] {
                let to = edges[k as usize].to as usize;
                in_edges[fill[to] as usize] = k;
                in_from[fill[to] as usize] = n as u32;
                fill[to] += 1;
            }
        }
        g.out_start = out_start;
        g.edges = edges;
        g.in_start = in_start;
        g.in_edges = in_edges;
        g.in_from = in_from;
        g.millis = started.elapsed().as_millis() as u64;
        Some(g)
    }

    /// Nodes in the columns under a box (x0, y0)..(x1, y1).
    pub fn within(&self, ax: f32, ay: f32, bx: f32, by: f32) -> impl Iterator<Item = usize> + '_ {
        let ci = |v: f32, o: f32, n: usize| (((v - o) / self.cell).floor().max(0.0) as usize).min(n.saturating_sub(1));
        let (i0, i1) = if self.w == 0 { (1, 0) } else { (ci(ax, self.x0, self.w), ci(bx, self.x0, self.w)) };
        let (j0, j1) = if self.h == 0 { (1, 0) } else { (ci(ay, self.y0, self.h), ci(by, self.y0, self.h)) };
        (j0..=j1).flat_map(move |j| (i0..=i1).map(move |i| j * self.w + i)).flat_map(move |c| self.col_start[c] as usize..self.col_start[c + 1] as usize)
    }

    /// The place to stand nearest a point (within `reach` across, at or a little under it).
    pub fn nearest(&self, p: [f32; 3], reach: f32) -> Option<usize> {
        self.within(p[0] - reach, p[1] - reach, p[0] + reach, p[1] + reach)
            .filter(|&m| {
                let n = self.nodes[m];
                n.z <= p[2] + 40.0 && n.z >= p[2] - 200.0 && (n.x - p[0]).hypot(n.y - p[1]) <= reach
            })
            .min_by(|&a, &b| {
                let s = |m: usize| {
                    let n = self.nodes[m];
                    (n.x - p[0]).hypot(n.y - p[1]) + (p[2] - n.z).abs() * 0.5
                };
                s(a).total_cmp(&s(b))
            })
    }

    pub fn out(&self, n: usize) -> &[Edge] {
        &self.edges[self.out_start[n] as usize..self.out_start[n + 1] as usize]
    }

    /// Fastest times from the sources (forward) or to the goals (backward: each node's time to
    /// the nearest goal), at the knife's speed.
    pub fn field(&self, from: &[usize], backward: bool) -> Field {
        let mut time = vec![f32::INFINITY; self.nodes.len()];
        let mut via = vec![NONE; self.nodes.len()];
        let mut heap = BinaryHeap::new();
        for &s in from {
            if s < time.len() && time[s] > 0.0 {
                time[s] = 0.0;
                heap.push(Item(0.0, s as u32));
            }
        }
        while let Some(Item(t, n)) = heap.pop() {
            let n = n as usize;
            if t > time[n] {
                continue;
            }
            if backward {
                for k in self.in_start[n] as usize..self.in_start[n + 1] as usize {
                    let e = self.in_edges[k] as usize;
                    let m = self.in_from[k] as usize;
                    let nt = t + self.edges[e].time(KNIFE_SPEED);
                    if nt < time[m] {
                        time[m] = nt;
                        via[m] = e as u32;
                        heap.push(Item(nt, m as u32));
                    }
                }
            } else {
                for k in self.out_start[n] as usize..self.out_start[n + 1] as usize {
                    let e = self.edges[k];
                    let nt = t + e.time(KNIFE_SPEED);
                    let m = e.to as usize;
                    if nt < time[m] {
                        time[m] = nt;
                        via[m] = k as u32;
                        heap.push(Item(nt, m as u32));
                    }
                }
            }
        }
        Field { time, via, backward }
    }

    /// The edge's start (forward fields record the edge into a node).
    fn from_of(&self, e: usize) -> usize {
        // (out_start is sorted: the node whose range holds e)
        self.out_start.partition_point(|&s| s as usize <= e) - 1
    }

    /// The moves from `start` to the goal of a backward field, in order.
    pub fn path_to_goal(&self, f: &Field, start: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut n = start;
        while f.via[n] != NONE && out.len() < 200_000 {
            let e = f.via[n] as usize;
            out.push(e);
            n = self.edges[e].to as usize;
        }
        out
    }

    /// The moves from the nearest source of a forward field to `end`, in order.
    pub fn path_from_source(&self, f: &Field, end: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut n = end;
        while f.via[n] != NONE && out.len() < 200_000 {
            let e = f.via[n] as usize;
            out.push(e);
            n = self.from_of(e);
        }
        out.reverse();
        out
    }

    /// A route's start node (the first move's).
    pub fn start_of(&self, path: &[usize]) -> Option<usize> {
        path.first().map(|&e| self.from_of(e))
    }

    /// Can a player walk straight from a to b (no drops, jumps or ladders)? The points along it,
    /// one each half cell, when it can.
    fn straight(&self, a: usize, b: usize) -> Option<Vec<[f32; 3]>> {
        let (na, nb) = (self.nodes[a], self.nodes[b]);
        let dist = (nb.x - na.x).hypot(nb.y - na.y);
        let steps = ((dist / (self.cell * 0.5)).ceil() as usize).max(1);
        let mut pts = vec![[na.x, na.y, na.z]];
        let mut z = na.z;
        for s in 1..=steps {
            let t = s as f32 / steps as f32;
            let (x, y) = (na.x + (nb.x - na.x) * t, na.y + (nb.y - na.y) * t);
            let i = ((x - self.x0) / self.cell).floor();
            let j = ((y - self.y0) / self.cell).floor();
            if i < 0.0 || j < 0.0 || i as usize >= self.w || j as usize >= self.h {
                return None;
            }
            let c = j as usize * self.w + i as usize;
            let m = (self.col_start[c] as usize..self.col_start[c + 1] as usize).filter(|&m| (self.nodes[m].z - z).abs() <= STEP && self.nodes[m].crouch == na.crouch).min_by(|&p, &q| (self.nodes[p].z - z).abs().total_cmp(&(self.nodes[q].z - z).abs()))?;
            z = self.nodes[m].z;
            pts.push([x, y, z]);
        }
        ((z - nb.z).abs() <= STEP).then_some(pts)
    }

    /// A route as points and its time at each speed, with straight walks pulled tight.
    pub fn trace(&self, path: &[usize], speeds: &[f32]) -> Traced {
        let mut pts: Vec<[f32; 3]> = Vec::new();
        let mut secs = vec![0.0f32; speeds.len()];
        let mut length = 0.0f32;
        let Some(first) = self.start_of(path) else { return Traced { points: pts, seconds: secs, length } };
        let node = |n: usize| [self.nodes[n].x, self.nodes[n].y, self.nodes[n].z];
        pts.push(node(first));
        // the nodes along it
        let mut along = vec![first];
        along.extend(path.iter().map(|&e| self.edges[e].to as usize));
        let mut k = 0;
        while k < path.len() {
            let e = self.edges[path[k]];
            if matches!(e.how, Move::Walk | Move::Crouch) {
                // the furthest node down a run of walks reached in a straight line
                let mut best = k + 1;
                let mut best_pts: Option<Vec<[f32; 3]>> = None;
                let mut j = k + 1;
                while j <= path.len() && j - k <= 64 && matches!(self.edges[path[j - 1]].how, Move::Walk | Move::Crouch) && self.edges[path[j - 1]].how == e.how {
                    if j - k >= 2 {
                        if let Some(p) = self.straight(along[k], along[j]) {
                            best = j;
                            best_pts = Some(p);
                        }
                    }
                    j += 1;
                }
                let seg: Vec<[f32; 3]> = match best_pts {
                    Some(p) => p,
                    None => vec![node(along[k]), node(along[k + 1])],
                };
                let mut l = 0.0;
                for w in seg.windows(2) {
                    l += ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2) + (w[1][2] - w[0][2]).powi(2)).sqrt();
                }
                length += l;
                for (s, v) in secs.iter_mut().zip(speeds) {
                    *s += if e.how == Move::Crouch { l / (v * DUCK_FACTOR) } else { l / v };
                }
                pts.push(node(along[best]));
                k = best;
            } else {
                length += e.len;
                for (s, v) in secs.iter_mut().zip(speeds) {
                    *s += e.time(*v);
                }
                pts.push(node(along[k + 1]));
                k += 1;
            }
        }
        Traced { points: pts, seconds: secs, length }
    }
}

/// A route drawn and timed.
#[derive(Debug, Clone)]
pub struct Traced {
    pub points: Vec<[f32; 3]>,
    pub seconds: Vec<f32>,
    pub length: f32,
}

fn d2(n: Node, x: f32, y: f32) -> f32 {
    (n.x - x).powi(2) + (n.y - y).powi(2)
}

/// How many grid columns cover lo..hi at this cell size (None: more than a usize holds).
fn columns(lo: [f32; 2], hi: [f32; 2], cell: f32) -> Option<usize> {
    let n = |a: f32, b: f32| -> Option<usize> {
        let v = ((b - a) / cell).ceil();
        (v.is_finite() && v >= 0.0 && v < 1e9).then(|| v as usize + 1)
    };
    n(lo[0], hi[0])?.checked_mul(n(lo[1], hi[1])?)
}

/// Is (x, y) inside a convex polygon's outline seen from above (either winding)?
fn inside_xy(poly: &[[f32; 3]], x: f32, y: f32) -> bool {
    let mut sign = 0i8;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let c = (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
        if c.abs() < 1e-3 {
            continue;
        }
        let s = if c > 0.0 { 1 } else { -1 };
        if sign == 0 {
            sign = s;
        } else if s != sign {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::doc::Entity;
    use crate::editor::math::v3;
    use crate::editor::ops::make_box;

    fn add(doc: &mut MapDocument, a: [f64; 3], b: [f64; 3]) {
        doc.insert_brush(make_box(v3(a[0], a[1], a[2]), v3(b[0], b[1], b[2]), "CRATE01"));
    }

    /// A long hall: floor 0..2048 x 0..256, walls round it, a ceiling at 200.
    fn hall() -> MapDocument {
        let mut d = MapDocument::new();
        add(&mut d, [-16.0, -16.0, -16.0], [2064.0, 272.0, 0.0]);
        add(&mut d, [-16.0, -16.0, 200.0], [2064.0, 272.0, 216.0]);
        add(&mut d, [-16.0, -16.0, 0.0], [0.0, 272.0, 200.0]);
        add(&mut d, [2048.0, -16.0, 0.0], [2064.0, 272.0, 200.0]);
        add(&mut d, [0.0, -16.0, 0.0], [2048.0, 0.0, 200.0]);
        add(&mut d, [0.0, 256.0, 0.0], [2048.0, 272.0, 200.0]);
        d
    }

    fn time_between(g: &WalkGraph, a: [f32; 3], b: [f32; 3], speed: f32) -> f32 {
        let (s, t) = (g.nearest(a, 64.0).unwrap(), g.nearest(b, 64.0).unwrap());
        let f = g.field(&[t], true);
        let p = g.path_to_goal(&f, s);
        g.trace(&p, &[speed]).seconds[0]
    }

    #[test]
    fn a_straight_hall_takes_its_length_over_the_speed() {
        let g = WalkGraph::build(&hall()).unwrap().unwrap();
        // (the roof's top counts too: nothing's over it)
        let inside: Vec<Node> = g.nodes.iter().copied().filter(|n| n.z < 100.0).collect();
        assert!(inside.iter().all(|n| n.z == 0.0 && !n.crouch));
        // the walls keep the centre 16 units off them
        assert!(inside.iter().all(|n| n.x >= 16.0 && n.x <= 2032.0 && n.y >= 16.0 && n.y <= 240.0));
        let t = time_between(&g, [40.0, 128.0, 0.0], [2000.0, 128.0, 0.0], KNIFE_SPEED);
        let want = (2000.0 - 40.0) / 250.0;
        assert!((t - want).abs() < 0.15, "{t} vs {want}");
        // diagonal: pulled tight, not a zigzag (within 2%)
        let t = time_between(&g, [40.0, 24.0, 0.0], [1000.0, 232.0, 0.0], AK47_SPEED);
        let want = (960.0f32.hypot(208.0)) / 221.0;
        assert!((t - want).abs() / want < 0.03, "{t} vs {want}");
    }

    #[test]
    fn a_wall_with_a_door_makes_the_route_go_round() {
        let mut d = hall();
        // a wall across at x 1000 with a gap at y 192..256, and a func_door in the gap (doors don't block)
        add(&mut d, [1000.0, 0.0, 0.0], [1016.0, 192.0, 200.0]);
        let door = d.insert_entity(Entity::new("func_door"));
        let mut b = make_box(v3(1000.0, 192.0, 0.0), v3(1016.0, 256.0, 200.0), "DOOR");
        b.entity = Some(door);
        d.insert_brush(b);
        let g = WalkGraph::build(&d).unwrap().unwrap();
        let t = time_between(&g, [500.0, 40.0, 0.0], [1500.0, 40.0, 0.0], KNIFE_SPEED);
        // straight would be 4 s; round through the gap near y 224 is longer
        let round = (500.0f32.hypot(184.0) + 500.0f32.hypot(184.0)) / 250.0;
        assert!(t > 4.1 && (t - round).abs() < 0.3, "{t} vs {round}");
        // a func_wall in the gap instead: no way through
        let mut d = hall();
        add(&mut d, [1000.0, 0.0, 0.0], [1016.0, 192.0, 200.0]);
        let wall = d.insert_entity(Entity::new("func_wall"));
        let mut b = make_box(v3(1000.0, 192.0, 0.0), v3(1016.0, 256.0, 200.0), "WALL");
        b.entity = Some(wall);
        d.insert_brush(b);
        let g = WalkGraph::build(&d).unwrap().unwrap();
        let (s, t) = (g.nearest([500.0, 40.0, 0.0], 64.0).unwrap(), g.nearest([1500.0, 40.0, 0.0], 64.0).unwrap());
        assert!(g.field(&[t], true).time[s].is_infinite());
    }

    #[test]
    fn steps_walk_ledges_need_a_jump_drops_are_one_way_and_low_gaps_are_crouched() {
        let mut d = hall();
        // a 16-unit step at x 600 (walked), a 48 ledge at x 1200 (jumped up, dropped down)
        add(&mut d, [600.0, 0.0, 0.0], [2048.0, 256.0, 16.0]);
        add(&mut d, [1200.0, 0.0, 16.0], [2048.0, 256.0, 64.0]);
        let g = WalkGraph::build(&d).unwrap().unwrap();
        let up = |a: [f32; 3], b: [f32; 3]| {
            let (s, t) = (g.nearest(a, 64.0).unwrap(), g.nearest(b, 64.0).unwrap());
            let f = g.field(&[t], true);
            g.path_to_goal(&f, s).iter().map(|&e| g.edges[e].how).collect::<Vec<_>>()
        };
        let there = up([300.0, 128.0, 0.0], [1600.0, 128.0, 64.0]);
        assert!(there.contains(&Move::Jump) && !there.contains(&Move::Drop), "{there:?}");
        let back = up([1600.0, 128.0, 64.0], [300.0, 128.0, 0.0]);
        assert!(back.contains(&Move::Drop) && !back.contains(&Move::Jump), "{back:?}");
        // a vent: 48 high, crouched through
        let mut d = hall();
        add(&mut d, [800.0, 0.0, 48.0], [900.0, 256.0, 200.0]);
        let g = WalkGraph::build(&d).unwrap().unwrap();
        assert!(g.nodes.iter().any(|n| n.crouch && n.x > 800.0 && n.x < 900.0));
        let slow = time_between(&g, [500.0, 128.0, 0.0], [1200.0, 128.0, 0.0], KNIFE_SPEED);
        assert!(slow > 700.0 / 250.0 + 0.5, "crouching is slower: {slow}");
    }

    #[test]
    fn ladders_and_teleports_join_floors() {
        let mut d = hall();
        // a platform at z 200..216 above the far end (ceiling raised), reached by a ladder only
        let mut d2 = MapDocument::new();
        add(&mut d2, [-16.0, -16.0, -16.0], [2064.0, 272.0, 0.0]);
        add(&mut d2, [-16.0, -16.0, 400.0], [2064.0, 272.0, 416.0]);
        add(&mut d2, [-16.0, -16.0, 0.0], [0.0, 272.0, 400.0]);
        add(&mut d2, [2048.0, -16.0, 0.0], [2064.0, 272.0, 400.0]);
        add(&mut d2, [0.0, -16.0, 0.0], [2048.0, 0.0, 400.0]);
        add(&mut d2, [0.0, 256.0, 0.0], [2048.0, 272.0, 400.0]);
        add(&mut d2, [1500.0, 0.0, 184.0], [2048.0, 256.0, 200.0]);
        let lad = d2.insert_entity(Entity::new("func_ladder"));
        let mut b = make_box(v3(1484.0, 100.0, 0.0), v3(1500.0, 156.0, 200.0), "LADDER");
        b.entity = Some(lad);
        d2.insert_brush(b);
        let g = WalkGraph::build(&d2).unwrap().unwrap();
        let t = time_between(&g, [800.0, 128.0, 0.0], [1800.0, 128.0, 200.0], KNIFE_SPEED);
        assert!(t.is_finite() && t > 200.0 / CLIMB_SPEED, "{t}");
        // a teleport at the start sends you to the far end at once
        let tp = d.insert_entity({
            let mut e = Entity::new("trigger_teleport");
            e.set("target", "far");
            e
        });
        let mut b = make_box(v3(32.0, 0.0, 0.0), v3(96.0, 256.0, 100.0), "AAATRIGGER");
        b.entity = Some(tp);
        d.insert_brush(b);
        let mut dest = Entity::new("info_teleport_destination");
        dest.set("targetname", "far");
        dest.set("origin", "1900 128 36");
        d.insert_entity(dest);
        let g = WalkGraph::build(&d).unwrap().unwrap();
        let t = time_between(&g, [200.0, 128.0, 0.0], [1950.0, 128.0, 0.0], KNIFE_SPEED);
        assert!(t < 1.5, "through the teleport: {t}");
    }

    #[test]
    fn always_on_deadly_hurt_is_no_route() {
        let mut d = hall();
        let h = d.insert_entity({
            let mut e = Entity::new("trigger_hurt");
            e.set("dmg", "1000");
            e
        });
        let mut b = make_box(v3(900.0, 0.0, 0.0), v3(1000.0, 256.0, 200.0), "AAATRIGGER");
        b.entity = Some(h);
        d.insert_brush(b);
        let g = WalkGraph::build(&d).unwrap().unwrap();
        let (s, t) = (g.nearest([500.0, 40.0, 0.0], 64.0).unwrap(), g.nearest([1500.0, 40.0, 0.0], 64.0).unwrap());
        assert!(g.field(&[t], true).time[s].is_infinite());
        assert!(WalkGraph::build(&MapDocument::new()).unwrap().is_none());
    }

    #[test]
    fn huge_or_bogus_bounds_are_clamped_or_refused_never_allocated() {
        // a floor brush far past the world, and one a million units across: clamped to the world's edge,
        // then refused (even the coarsest grid would be too many columns), without allocating it
        let mut d = MapDocument::new();
        add(&mut d, [-1.0e6, -1.0e6, -16.0], [1.0e6, 1.0e6, 0.0]);
        assert_eq!(WalkGraph::build(&d).err(), Some(TOO_LARGE));
        assert!(columns([-WORLD, -WORLD], [WORLD, WORLD], 16.0).unwrap() > MAX_COLUMNS);
        assert_eq!(columns([0.0, 0.0], [f32::INFINITY, 1.0], 16.0), None);
        assert_eq!(clamp_world(f32::NAN), 0.0);
        assert_eq!(clamp_world(1.0e9), WORLD);
        // a big but real map (16k across) still floods at a coarser grid
        let mut d = MapDocument::new();
        add(&mut d, [-8192.0, -8192.0, -16.0], [8192.0, 8192.0, 0.0]);
        let g = WalkGraph::build(&d).unwrap().unwrap();
        assert!(g.cell >= 16.0 && g.nodes.len() <= MAX_NODES, "{} {}", g.cell, g.nodes.len());
    }
}
