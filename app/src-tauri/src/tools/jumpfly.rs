//! Test-flying one jump link over a map's hulls, for the Nav Fixer's "add a jump link" and the
//! jump marks of imported waypoint files: the pack's finder (experiments/hns201/jumps/jumpfind.py)
//! for one takeoff and landing, with the same kinds, tries and thresholds, so a link made here
//! is one the pack would have made and the game keeps.
//!
//! - The kinds, cheapest first: a running jump (250), a duck jump (250, ducked in the air from
//!   0.1 s), a long jump (275, ducked, 120 run-up) and a count jump (295, ducked, 160 run-up).
//! - The flight is the bot brain's own check (cs_bot_ls_jumps.cpp Fly): 0.02 s steps, gravity half
//!   before and half after each move, one hull trace a step, sliding along walls; it lands on a
//!   floor (normal z 0.7+, falling) in the far area's box (+-8, feet within 24 of its floor).
//! - A kind is kept when its line lands and 8 or more of 10 tries a little off (yaw +-2.5 degrees,
//!   speed +-6, takeoff +-4 to the side, the duck +-0.05 s) land too, its run-up is clear and
//!   floored behind it, and it lands from 4 units either side of the takeoff as well (what the
//!   brain checks when the map loads).
//! - How far a miss falls: the worst miss's drop, and at least the deepest floor under the line
//!   (the game's jump_under).
//!
//! The map's hulls are goldsrc::hull::MapHulls: the world and its solid brush entities as they
//! stand in the map file (doors shut). Deadly trigger_hurt ground isn't known here, so a miss onto
//! one counts by its drop only; gm_botnav and the brain look under the line again when they load.

use super::jumps::{Link, DEADLY_DROP};
use crate::goldsrc::hull::{MapHulls, DUCKED};
use crate::goldsrc::nav::Nav;

/// The kinds: (kind, speed, ducked, run-up)
pub const KINDS: [(u8, f32, bool, f32); 4] = [(1, 250.0, false, 40.0), (2, 250.0, true, 40.0), (3, 275.0, true, 120.0), (4, 295.0, true, 160.0)];
/// A jump's speed up (pm_shared: sqrt(2 * 800 * 45))
const JUMP_V: f32 = 268.328_16;
/// Tries of 10 that must land
pub const MIN_WINS: u8 = 8;

/// Why a link wasn't made, in the words the Nav Fixer says it
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// the takeoff isn't on a nav area
    NoTakeoffArea,
    /// the landing isn't on a nav area
    NoLandingArea,
    /// both on one area
    SameArea,
    /// the nav walks between the two areas already
    Walkable,
    /// a body doesn't fit at the takeoff (in a wall, or under a low ceiling)
    NoRoom,
    /// nothing in reach: even a count jump comes down short
    TooFar,
    /// the head hits the ceiling on the way
    Ceiling,
    /// it comes down somewhere else (a wall turns it, or it overshoots)
    Elsewhere,
    /// nothing under it to land on within the flight
    NothingUnder,
    /// it lands, but not often enough when the run-up is a little off
    Unreliable,
    /// no clear, floored run-up behind the takeoff
    NoRunUp,
    /// it lands from the line but not from a few units to the side: the gap is too tight
    TooTight,
}

impl Why {
    pub fn id(self) -> &'static str {
        match self {
            Why::NoTakeoffArea => "noTakeoffArea",
            Why::NoLandingArea => "noLandingArea",
            Why::SameArea => "sameArea",
            Why::Walkable => "walkable",
            Why::NoRoom => "noRoom",
            Why::TooFar => "tooFar",
            Why::Ceiling => "ceiling",
            Why::Elsewhere => "elsewhere",
            Why::NothingUnder => "nothingUnder",
            Why::Unreliable => "unreliable",
            Why::NoRunUp => "noRunUp",
            Why::TooTight => "tooTight",
        }
    }

    pub fn msg(self, wins: u8) -> crate::i18n::Msg {
        use crate::i18n::Msg;
        match self {
            Why::NoTakeoffArea => Msg::new("tools.jumps.why.noTakeoffArea", "The takeoff isn't on a nav area. Start a jump link on an area bots walk."),
            Why::NoLandingArea => Msg::new("tools.jumps.why.noLandingArea", "The landing isn't on a nav area. End a jump link on an area bots walk."),
            Why::SameArea => Msg::new("tools.jumps.why.sameArea", "The takeoff and the landing are on the same area: bots walk that already."),
            Why::Walkable => Msg::new("tools.jumps.why.walkable", "The nav already joins those two areas, so the game wouldn't use a jump there."),
            Why::NoRoom => Msg::new("tools.jumps.why.noRoom", "A player doesn't fit at the takeoff (a wall or a low ceiling is in the way)."),
            Why::TooFar => Msg::new("tools.jumps.why.tooFar", "Too far: even a count jump comes down short of the landing."),
            Why::Ceiling => Msg::new("tools.jumps.why.ceiling", "The jump hits the ceiling on the way and drops short."),
            Why::Elsewhere => Msg::new("tools.jumps.why.elsewhere", "The jump comes down somewhere else (a wall turns it, or it goes past the landing)."),
            Why::NothingUnder => Msg::new("tools.jumps.why.nothingUnder", "There's nothing to land on along the way: the jump falls past the landing."),
            Why::Unreliable => Msg::new("tools.jumps.why.unreliable", "It only lands {{wins}} of 10 times when the run-up is a little off (it needs 8)."),
            Why::NoRunUp => Msg::new("tools.jumps.why.noRunUp", "There's no room to run up to the takeoff: something is behind it, or no floor."),
            Why::TooTight => Msg::new("tools.jumps.why.tooTight", "Too tight: it lands from the exact line but not from a few units to the side, so bots would miss it."),
        }
        .arg("wins", wins)
    }
}

/// How one flight ended
#[derive(Debug, Clone, Copy, PartialEq)]
enum Flight {
    /// landed at this origin (feet height)
    Landed { at: [f32; 3], feet: f32, on: bool },
    /// the body didn't fit where it started
    StartSolid,
    /// still in the air after 2 s (nothing under it)
    Fell { at: [f32; 3] },
}

struct Flown {
    end: Flight,
    ceiling: bool,
}

fn area_box_ok(n: &Nav, b: usize, p: [f32; 3], feet: f32) -> bool {
    let a = &n.areas[b];
    let (x0, x1) = (a.lo[0].min(a.hi[0]), a.lo[0].max(a.hi[0]));
    let (y0, y1) = (a.lo[1].min(a.hi[1]), a.lo[1].max(a.hi[1]));
    p[0] > x0 - 8.0 && p[0] < x1 + 8.0 && p[1] > y0 - 8.0 && p[1] < y1 + 8.0 && (feet - a.z_at(p[0], p[1])).abs() < 24.0
}

/// One flight from origin `o0` (the file's takeoff: a unit over a standing body) - the brain's Fly
#[allow(clippy::too_many_arguments)]
fn fly(h: &MapHulls, n: &Nav, b: usize, o0: [f32; 3], yaw: f32, speed: f32, duck_at: Option<f32>, side: f32, land: Option<[f32; 3]>) -> Flown {
    let y = yaw.to_radians();
    let (dx, dy) = (y.cos(), y.sin());
    let mut o = [o0[0] - dy * side, o0[1] + dx * side, o0[2] - 1.0];
    let mut v = [dx * speed, dy * speed, JUMP_V];
    let mut ceiling = false;
    let t0 = h.trace(1, o, o);
    if t0.start_solid || t0.all_solid {
        return Flown { end: Flight::StartSolid, ceiling };
    }
    let mut ducked = false;
    let mut t = 0.0f32;
    for _ in 0..100 {
        if let Some(d) = duck_at {
            if !ducked && t >= d - 1e-6 {
                ducked = true;
            }
        }
        v[2] -= 400.0 * 0.02;
        let e = [o[0] + v[0] * 0.02, o[1] + v[1] * 0.02, o[2] + v[2] * 0.02];
        let tr = h.trace(if ducked { DUCKED } else { 1 }, o, e);
        if tr.all_solid {
            return Flown { end: Flight::StartSolid, ceiling };
        }
        o = tr.end;
        v[2] -= 400.0 * 0.02;
        if tr.fraction < 1.0 {
            let nz = tr.normal[2];
            if nz >= 0.7 && v[2] <= 0.0 {
                let feet = o[2] - if ducked { 18.0 } else { 36.0 };
                let mut on = area_box_ok(n, b, o, feet);
                if !on {
                    if let Some(l) = land {
                        let a = &n.areas[b];
                        on = (o[0] - l[0]).hypot(o[1] - l[1]) < 48.0 && (feet - a.z_at(l[0], l[1])).abs() < 24.0;
                    }
                }
                return Flown { end: Flight::Landed { at: o, feet, on }, ceiling };
            }
            if nz <= -0.7 {
                ceiling = true;
            }
            let back = v[0] * tr.normal[0] + v[1] * tr.normal[1] + v[2] * tr.normal[2];
            v = [v[0] - tr.normal[0] * back, v[1] - tr.normal[1] * back, v[2] - tr.normal[2] * back];
        }
        t += 0.02;
    }
    Flown { end: Flight::Fell { at: o }, ceiling }
}

/// How far down from `p` the first solid is with a point trace (None: nothing within `depth`)
fn down(h: &MapHulls, p: [f32; 3], depth: f32) -> Option<f32> {
    let t = h.trace(0, p, [p[0], p[1], p[2] - depth]);
    if t.start_solid {
        return Some(0.0);
    }
    (t.fraction < 1.0).then(|| t.fraction * depth)
}

/// The game's jump_under: the deepest floor under the line, below the takeoff's feet (2000: none within 1000)
fn under(h: &MapHulls, o: [f32; 3], l: [f32; 3]) -> f32 {
    let mut deep = 0.0f32;
    for k in 1..8 {
        let f = k as f32 / 8.0;
        let p = [o[0] + (l[0] - o[0]) * f, o[1] + (l[1] - o[1]) * f, o[2]];
        deep = deep.max(match down(h, p, 1036.0) {
            None => 2000.0,
            Some(z) => z - 36.0,
        });
    }
    deep
}

/// The finder's run-up: clear (a standing body) and floored (within 20 under the feet, each 16) for
/// `length` behind the takeoff
fn runup_ok(h: &MapHulls, o: [f32; 3], yaw: f32, length: f32) -> bool {
    let (bx, by) = (-yaw.to_radians().cos(), -yaw.to_radians().sin());
    let end = [o[0] + bx * length, o[1] + by * length, o[2]];
    let t = h.trace(1, o, end);
    if t.fraction < 1.0 || t.start_solid {
        return false;
    }
    let mut s = 16.0;
    while s <= length {
        let q = [o[0] + bx * s, o[1] + by * s, o[2]];
        if h.trace(1, q, [q[0], q[1], q[2] - 20.0]).fraction >= 1.0 {
            return false;
        }
        s += 16.0;
    }
    true
}

/// The brain's RunUp at map load: some run-up (8+) clear and floored by point traces
fn brain_runup(h: &MapHulls, o: [f32; 3], yaw: f32, run: f32) -> bool {
    let (dx, dy) = (yaw.to_radians().cos(), yaw.to_radians().sin());
    let mut r = run + 8.0;
    while r >= 16.0 {
        let st = [o[0] - dx * r, o[1] - dy * r, o[2]];
        let t = h.trace(1, o, st);
        if t.fraction >= 1.0 && !t.all_solid {
            let mut s = 16.0;
            let mut floored = true;
            while s <= r && floored {
                let q = [o[0] - dx * s, o[1] - dy * s, o[2] - 34.0];
                floored = down(h, q, 22.0).is_some();
                s += 16.0;
            }
            if floored {
                return r - 8.0 >= 8.0;
            }
        }
        r -= 8.0;
    }
    false
}

/// A small fixed random sequence (the tries are the same each time for the same link)
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / ((1u64 << 24) as f32)
    }
    fn uniform(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
}

/// The link from `takeoff` to `landing` (points on the floor, as picked), or why there's none
pub fn fly_link(h: &MapHulls, n: &Nav, takeoff: [f32; 3], landing: [f32; 3]) -> Result<Link, (Why, u8)> {
    let a = n.area_at([takeoff[0], takeoff[1], takeoff[2] + 2.0], 48.0).ok_or((Why::NoTakeoffArea, 0))?;
    let b = n.area_at([landing[0], landing[1], landing[2] + 2.0], 48.0).ok_or((Why::NoLandingArea, 0))?;
    if a == b {
        return Err((Why::SameArea, 0));
    }
    if n.areas[a].conns.iter().any(|c| c.contains(&n.areas[b].id)) {
        return Err((Why::Walkable, 0));
    }
    fly_pair(h, n, a, b, takeoff, landing)
}

/// [`fly_link`] for two areas already known (by their place in the nav): from `takeoff` on `a` toward `landing` on `b`
pub fn fly_pair(h: &MapHulls, n: &Nav, a: usize, b: usize, takeoff: [f32; 3], landing: [f32; 3]) -> Result<Link, (Why, u8)> {
    let (aa, bb) = (&n.areas[a], &n.areas[b]);
    let az = aa.z_at(takeoff[0], takeoff[1]);
    let o = [takeoff[0], takeoff[1], az + 37.0];
    let yaw = (landing[1] - takeoff[1]).atan2(landing[0] - takeoff[0]).to_degrees();
    let t0 = h.trace(1, o, o);
    if t0.start_solid || t0.all_solid {
        return Err((Why::NoRoom, 0));
    }
    let mut rng = Rng(0x5eed ^ ((takeoff[0] as i64 as u64) << 20) ^ ((landing[1] as i64 as u64) << 3));
    // (the most telling failure so far, and the best tries)
    let mut why = Why::TooFar;
    let mut best_wins = 0u8;
    for (kind, speed, duck, run) in KINDS {
        let duck_at = duck.then_some(0.1f32);
        let c = fly(h, n, b, o, yaw, speed, duck_at, 0.0, None);
        let end = match c.end {
            Flight::Landed { at, on: true, .. } => at,
            Flight::Landed { at, on: false, .. } => {
                // (down short of it, or past it / turned aside)
                let short = (at[0] - takeoff[0]).hypot(at[1] - takeoff[1]) + 24.0 < (landing[0] - takeoff[0]).hypot(landing[1] - takeoff[1]);
                why = if c.ceiling { Why::Ceiling } else if short { Why::TooFar } else { Why::Elsewhere };
                continue;
            }
            Flight::StartSolid => return Err((Why::NoRoom, 0)),
            Flight::Fell { .. } => {
                why = if c.ceiling { Why::Ceiling } else { Why::NothingUnder };
                continue;
            }
        };
        if !runup_ok(h, o, yaw, run) {
            why = Why::NoRunUp;
            continue;
        }
        let mut wins = 0u8;
        let mut worst = 0.0f32;
        for _ in 0..10 {
            let (dyaw, dsp, side, dd) = (rng.uniform(-2.5, 2.5), rng.uniform(-6.0, 6.0), rng.uniform(-4.0, 4.0), rng.uniform(-0.05, 0.05));
            let f = fly(h, n, b, o, yaw + dyaw, speed + dsp, duck_at.map(|d| d + dd), side, None);
            match f.end {
                Flight::Landed { on: true, .. } => wins += 1,
                Flight::Landed { feet, .. } => worst = worst.max(az - feet),
                Flight::Fell { at } => worst = worst.max(az - (at[2] - 36.0)),
                Flight::StartSolid => {}
            }
        }
        best_wins = best_wins.max(wins);
        if wins < MIN_WINS {
            why = Why::Unreliable;
            continue;
        }
        // (what the brain flies when the map loads)
        let land = Some(end);
        if !brain_runup(h, o, yaw, run) {
            why = Why::NoRunUp;
            continue;
        }
        let sides_ok = [-4.0f32, 4.0].iter().all(|&s| matches!(fly(h, n, b, o, yaw, speed, duck_at, s, land).end, Flight::Landed { on: true, .. }));
        if !sides_ok {
            why = Why::TooTight;
            continue;
        }
        let miss = worst.max(under(h, o, end));
        let r1 = |v: f32| (v * 10.0).round() / 10.0;
        return Ok(Link {
            from: aa.id,
            to: bb.id,
            kind,
            takeoff: [r1(o[0]), r1(o[1]), r1(o[2])],
            yaw: r1(yaw),
            speed,
            duck,
            runup: run,
            wins,
            miss: r1(miss.min(9999.0)),
            landing: [r1(end[0]), r1(end[1]), r1(end[2])],
            gravity: 1.0,
        });
    }
    Err((why, best_wins))
}

/// Every jump link the map's nav leaves out (the pack finder, jumpfind.py, run here): for each pair of areas a
/// short hop apart (16-300 across, the far floor up to 60 above and 300 below) with no walk between them nearly
/// as short, a jump from the near area's edge toward the far one (and up to 16 along the edge when the takeoff
/// is too tight), test-flown as [`fly_pair`]. `progress(done, total)` is called now and then; `stop` ends it early.
/// At most `max` links (the cheapest kinds, the surest, the shortest first). Err: the nav is too big or too
/// damaged to search (more grid cells than GRID_BUDGET), or `stop` said so
pub fn find_all(h: &MapHulls, n: &Nav, max: usize, progress: &dyn Fn(usize, usize), stop: &dyn Fn() -> bool) -> Result<Vec<Link>, FindError> {
    find_all_within(h, n, max, progress, stop, PAIR_BUDGET)
}

/// The nav's own walk from `from` toward `to` (middles, along its links), up to `limit`: whether it gets there.
/// `stop` is asked every 1024 areas looked at
fn walk_reaches(areas: &[crate::goldsrc::nav::Area], index: &std::collections::HashMap<u32, usize>, ctr: &[[f32; 3]], from: usize, to: usize, limit: f32, stop: &dyn Fn() -> bool) -> Result<bool, FindError> {
    let mut best: std::collections::HashMap<usize, f32> = std::collections::HashMap::new();
    let mut q = std::collections::BinaryHeap::new();
    best.insert(from, 0.0);
    q.push((std::cmp::Reverse(0u32), from));
    let mut seen = 0usize;
    while let Some((std::cmp::Reverse(dq), i)) = q.pop() {
        seen += 1;
        if seen % 1024 == 0 && stop() {
            return Err(FindError::Stopped);
        }
        let d = dq as f32 / 16.0;
        if i == to {
            return Ok(true);
        }
        if d > *best.get(&i).unwrap_or(&f32::MAX) || d > limit {
            continue;
        }
        for id in areas[i].conns.iter().flatten() {
            let Some(&j) = index.get(id) else { continue };
            let nd = d + (ctr[j][0] - ctr[i][0]).hypot(ctr[j][1] - ctr[i][1]) + (ctr[j][2] - ctr[i][2]).abs() * 0.5;
            if nd < *best.get(&j).unwrap_or(&f32::MAX) && nd <= limit {
                best.insert(j, nd);
                q.push((std::cmp::Reverse((nd * 16.0) as u32), j));
            }
        }
    }
    Ok(false)
}

/// [`find_all`] with its own budget of area pairs to try (more: TooBig)
fn find_all_within(h: &MapHulls, n: &Nav, max: usize, progress: &dyn Fn(usize, usize), stop: &dyn Fn() -> bool, pair_budget: usize) -> Result<Vec<Link>, FindError> {
    let areas = &n.areas;
    let index = n.index_of();
    // (a damaged or made-up nav: areas with corners or heights that aren't numbers, or outside the world,
    // are left out - their grid cells would never end)
    const WORLD: f32 = 32768.0;
    // (and areas bigger than any a nav makes: the learner's are at most a few hundred units a side)
    let sane = |a: &crate::goldsrc::nav::Area| {
        a.lo.iter().chain(a.hi.iter()).chain([a.ne_z, a.sw_z].iter()).all(|v| v.is_finite() && v.abs() <= WORLD)
            && (a.hi[0] - a.lo[0]).abs() <= MAX_SIDE
            && (a.hi[1] - a.lo[1]).abs() <= MAX_SIDE
    };
    let ok_area: Vec<bool> = areas.iter().map(sane).collect();
    let ctr: Vec<[f32; 3]> = areas.iter().map(|a| {
        let c = a.center();
        [c[0], c[1], a.z_at(c[0], c[1])]
    }).collect();
    let bx = |a: &crate::goldsrc::nav::Area| (a.lo[0].min(a.hi[0]), a.lo[1].min(a.hi[1]), a.lo[0].max(a.hi[0]), a.lo[1].max(a.hi[1]));
    let gap = |i: usize, j: usize| {
        let (ax0, ay0, ax1, ay1) = bx(&areas[i]);
        let (bx0, by0, bx1, by1) = bx(&areas[j]);
        let dx = (bx0 - ax1).max(ax0 - bx1).max(0.0);
        let dy = (by0 - ay1).max(ay0 - by1).max(0.0);
        dx.hypot(dy)
    };
    // (the pairs, near ones found through a coarse grid)
    let cell = 400.0f32;
    // (cell numbers clamped to the world's: 32768 / 400 each way)
    let lim = (WORLD / cell).ceil() as i32 + 1;
    let c = |v: f32| ((v / cell).floor() as i32).clamp(-lim, lim);
    let mut grid: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
    let mut put = 0usize;
    for (i, a) in areas.iter().enumerate() {
        if i % 256 == 0 && stop() {
            return Err(FindError::Stopped);
        }
        if !ok_area[i] {
            continue;
        }
        let (x0, y0, x1, y1) = bx(a);
        for gx in c(x0)..=c(x1) {
            for gy in c(y0)..=c(y1) {
                grid.entry((gx, gy)).or_default().push(i);
                put += 1;
            }
        }
        if put > GRID_BUDGET {
            return Err(FindError::TooBig);
        }
    }
    let mut pairs = vec![];
    let mut looked = 0usize;
    for (i, a) in areas.iter().enumerate() {
        if i % 64 == 0 && stop() {
            return Err(FindError::Stopped);
        }
        if !ok_area[i] {
            continue;
        }
        let (x0, y0, x1, y1) = bx(a);
        let mut near: std::collections::BTreeSet<usize> = Default::default();
        for gx in c(x0 - 300.0)..=c(x1 + 300.0) {
            for gy in c(y0 - 300.0)..=c(y1 + 300.0) {
                near.extend(grid.get(&(gx, gy)).into_iter().flatten().copied());
            }
        }
        for j in near {
            looked += 1;
            if looked % 4096 == 0 && stop() {
                return Err(FindError::Stopped);
            }
            if j == i || a.conns.iter().any(|c| c.contains(&areas[j].id)) {
                continue;
            }
            let g = gap(i, j);
            if !(16.0..=300.0).contains(&g) || ctr[j][2] - ctr[i][2] > 60.0 || ctr[i][2] - ctr[j][2] > 300.0 {
                continue;
            }
            if walk_reaches(areas, &index, &ctr, i, j, (3.0 * g).max(400.0), stop)? {
                continue;
            }
            if pairs.len() >= pair_budget {
                return Err(FindError::TooBig);
            }
            pairs.push((i, j));
        }
    }
    let total = pairs.len();
    let mut out: Vec<Link> = vec![];
    for (k, &(i, j)) in pairs.iter().enumerate() {
        if k % 64 == 0 {
            progress(k, total);
            if stop() {
                return Err(FindError::Stopped);
            }
        }
        let (a, b) = (&areas[i], &areas[j]);
        let (ax0, ay0, ax1, ay1) = bx(a);
        let (bx0, by0, bx1, by1) = bx(b);
        // (from a's edge nearest b, toward a point 30% of the way into b)
        let (cx, cy) = (ctr[i][0], ctr[i][1]);
        let px = cx.clamp(bx0, bx1);
        let py = cy.clamp(by0, by1);
        let mut ax = px.clamp(ax0, ax1);
        let mut ay = py.clamp(ay0, ay1);
        let tx = if bx1 - bx0 > 16.0 { (px + (ctr[j][0] - px) * 0.3).clamp(bx0 + 8.0, bx1 - 8.0) } else { ctr[j][0] };
        let ty = if by1 - by0 > 16.0 { (py + (ctr[j][1] - py) * 0.3).clamp(by0 + 8.0, by1 - 8.0) } else { ctr[j][1] };
        let yaw = (ty - ay).atan2(tx - ax);
        ax -= yaw.cos() * 4.0;
        ay -= yaw.sin() * 4.0;
        let landing = [tx, ty, b.z_at(tx, ty)];
        for sh in [0.0f32, 8.0, -8.0, 16.0, -16.0] {
            let (sx, sy) = (ax - yaw.sin() * sh, ay + yaw.cos() * sh);
            if sh != 0.0 && !(ax0..=ax1).contains(&sx) || sh != 0.0 && !(ay0..=ay1).contains(&sy) {
                continue;
            }
            if let Ok(l) = fly_pair(h, n, i, j, [sx, sy, a.z_at(sx, sy)], landing) {
                out.push(l);
                break;
            }
        }
    }
    progress(total, total);
    if out.len() > max {
        out.sort_by(|x, y| (x.kind, std::cmp::Reverse(x.wins)).cmp(&(y.kind, std::cmp::Reverse(y.wins))).then(((x.landing[0] - x.takeoff[0]).hypot(x.landing[1] - x.takeoff[1])).total_cmp(&(y.landing[0] - y.takeoff[0]).hypot(y.landing[1] - y.takeoff[1]))));
        out.truncate(max);
    }
    out.sort_by_key(|l| (l.from, l.to));
    Ok(out)
}

/// The biggest nav area side the finder takes (bigger: left out as damaged)
pub const MAX_SIDE: f32 = 4096.0;
/// The most grid entries the finder makes (a real nav of 10,000 areas makes a few tens of thousands)
pub const GRID_BUDGET: usize = 2_000_000;
/// The most area pairs it tries (the pack's biggest maps have under 30,000)
pub const PAIR_BUDGET: usize = 3_000_000;

/// Why the whole-map finder gave up
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindError {
    /// the nav covers more of the map than any real one (damaged)
    TooBig,
    /// stopped: asked to, or out of time
    Stopped,
}

impl FindError {
    pub fn msg(self) -> crate::i18n::Msg {
        match self {
            FindError::TooBig => crate::i18n::Msg::new("tools.jumps.findTooBig", "This nav is too big or too damaged to search for jumps."),
            FindError::Stopped => crate::i18n::Msg::new("tools.jumps.findStopped", "Finding jumps stopped before it was done (it ran out of time or another job needed the slot)."),
        }
    }
}

/// Whether a made link's miss could kill (the layer's red mark, gm_botnav's careful routes skip it)
pub fn risky(l: &Link) -> bool {
    l.miss >= DEADLY_DROP
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goldsrc::nav::{Area, Nav};

    /// The test room (goldsrc::hull::tests::room_bsp: 256 square, floor 0, ceiling 128, a wall
    /// across it at x 100..120) and two areas on its floor before the wall
    fn room() -> (MapHulls, Nav, [f32; 3], [f32; 3]) {
        let h = MapHulls::parse(&crate::goldsrc::hull::tests::room_bsp()).unwrap();
        let area = |id: u32, x: [f32; 2]| Area { id, attr: 0, lo: [x[0], 100.0, 0.0], hi: [x[1], 156.0, 0.0], ne_z: 0.0, sw_z: 0.0, conns: Default::default(), hiding: vec![], approach: vec![], encounters: vec![], place: 0 };
        let n = Nav { version: 5, bsp_size: 0, places: vec![], areas: vec![area(1, [30.0, 62.0]), area(2, [80.0, 98.0])] };
        (h, n, [60.0, 128.0, 0.0], [90.0, 128.0, 0.0])
    }

    #[test]
    fn a_hop_across_a_flat_floor_flies() {
        let (h, n, a, b) = room();
        let l = fly_link(&h, &n, a, b).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!((l.from, l.to, l.kind), (1, 2, 1), "the cheapest kind that lands");
        assert!(l.wins >= MIN_WINS && l.miss < DEADLY_DROP && !risky(&l));
        assert!((l.takeoff[2] - 37.0).abs() < 0.2 && l.landing[0] > 70.0);
    }

    #[test]
    fn finds_the_hop_by_itself() {
        let (h, n, _, _) = room();
        let found = find_all(&h, &n, 1024, &|_, _| {}, &|| false).unwrap();
        assert!(found.iter().any(|l| l.from == 1 && l.to == 2), "{found:?}");
        // (none where the nav walks already)
        let mut walk = n.clone();
        walk.areas[0].conns[1].push(2);
        assert!(!find_all(&h, &walk, 1024, &|_, _| {}, &|| false).unwrap().iter().any(|l| l.from == 1 && l.to == 2));
    }

    /// A damaged nav (a corner far outside the world, a height that isn't a number) can't make the finder
    /// spin: those areas are left out and it finishes at once
    #[test]
    fn a_damaged_nav_finishes_fast() {
        let (h, mut n, _, _) = room();
        let mut huge = n.areas[0].clone();
        huge.id = 3;
        huge.lo[0] = -1.0e30;
        huge.hi[0] = 1.0e30;
        let mut nan = n.areas[0].clone();
        nan.id = 4;
        nan.ne_z = f32::NAN;
        let mut inf = n.areas[1].clone();
        inf.id = 5;
        inf.hi[1] = f32::INFINITY;
        n.areas.extend([huge, nan, inf]);
        let t = std::time::Instant::now();
        let found = find_all(&h, &n, 1024, &|_, _| {}, &|| false).unwrap();
        assert!(t.elapsed() < std::time::Duration::from_secs(10), "{:?}", t.elapsed());
        assert!(found.iter().all(|l| l.from <= 2 && l.to <= 2), "{found:?}");
        // (and stop() ends it)
        assert_eq!(find_all(&h, &n, 1024, &|_, _| {}, &|| true).unwrap_err(), FindError::Stopped);
        // (many areas as big as they may be, all over the world: a budget, not a hang)
        let (h, mut n, _, _) = room();
        let big = |id: u32, x: f32, y: f32| crate::goldsrc::nav::Area { id, attr: 0, lo: [x, y, 0.0], hi: [x + MAX_SIDE, y + MAX_SIDE, 0.0], ne_z: 0.0, sw_z: 0.0, conns: Default::default(), hiding: vec![], approach: vec![], encounters: vec![], place: 0 };
        for k in 0..20_000u32 {
            n.areas.push(big(10 + k, -16000.0 + (k % 7) as f32 * 4000.0, -16000.0 + (k % 5) as f32 * 4000.0));
        }
        let t = std::time::Instant::now();
        assert_eq!(find_all(&h, &n, 1024, &|_, _| {}, &|| false).unwrap_err(), FindError::TooBig);
        assert!(t.elapsed() < std::time::Duration::from_secs(10), "{:?}", t.elapsed());
    }

    /// More pairs to try than the budget: TooBig, not a long run
    #[test]
    fn a_pair_budget_ends_it() {
        let (h, n, _, _) = room();
        assert_eq!(find_all_within(&h, &n, 1024, &|_, _| {}, &|| false, 0).unwrap_err(), FindError::TooBig);
        assert!(find_all_within(&h, &n, 1024, &|_, _| {}, &|| false, 10).is_ok());
    }

    /// The nav's walk asks stop() as it goes: a long chain of linked areas can't keep it from stopping
    #[test]
    fn stop_is_heard_in_the_middle_of_a_walk() {
        let area = |id: u32, x: f32| crate::goldsrc::nav::Area { id, attr: 0, lo: [x, 0.0, 0.0], hi: [x + 0.1, 1.0, 0.0], ne_z: 0.0, sw_z: 0.0, conns: Default::default(), hiding: vec![], approach: vec![], encounters: vec![], place: 0 };
        let mut areas: Vec<crate::goldsrc::nav::Area> = (0..5000u32).map(|k| area(k + 1, k as f32 * 0.1)).collect();
        for k in 0..5000usize {
            if k > 0 {
                areas[k].conns[3].push(k as u32);
            }
            if k + 1 < 5000 {
                areas[k].conns[1].push(k as u32 + 2);
            }
        }
        let index: std::collections::HashMap<u32, usize> = areas.iter().enumerate().map(|(i, a)| (a.id, i)).collect();
        let ctr: Vec<[f32; 3]> = areas.iter().map(|a| a.center()).collect();
        let calls = std::cell::Cell::new(0);
        let r = walk_reaches(&areas, &index, &ctr, 0, 4999, 10_000.0, &|| {
            calls.set(calls.get() + 1);
            true
        });
        assert_eq!((r, calls.get()), (Err(FindError::Stopped), 1), "stopped at the first check, 1024 areas in");
        assert_eq!(walk_reaches(&areas, &index, &ctr, 0, 4999, 10_000.0, &|| false), Ok(true));
    }

    #[test]
    fn says_why_not() {
        let (h, mut n, a, b) = room();
        assert_eq!(fly_link(&h, &n, a, a).unwrap_err().0, Why::SameArea);
        assert_eq!(fly_link(&h, &n, [a[0], a[1] + 500.0, a[2]], b).unwrap_err().0, Why::NoTakeoffArea);
        n.areas[0].conns[1].push(2);
        assert_eq!(fly_link(&h, &n, a, b).unwrap_err().0, Why::Walkable);
        let (h, mut n, a, b) = room();
        // (a landing area up out of reach: every kind comes down short)
        let up_area = &mut n.areas[1];
        (up_area.lo[2], up_area.hi[2], up_area.ne_z, up_area.sw_z) = (80.0, 80.0, 80.0, 80.0);
        let up = [b[0], b[1], 80.0];
        assert!(matches!(fly_link(&h, &n, a, up).unwrap_err().0, Why::TooFar | Why::Elsewhere | Why::Ceiling), "{:?}", fly_link(&h, &n, a, up));
        // (every reason has words)
        for w in [Why::TooFar, Why::Ceiling, Why::Unreliable, Why::TooTight] {
            assert!(!w.msg(3).en().is_empty());
        }
    }
}
