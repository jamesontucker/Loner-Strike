//! Surf ramps: a path (control points with straight runs and curves, hills, banking) turned
//! into GoldSrc brushes with a triangular (or flat-topped) cross-section whose sides are too
//! steep to stand on (face normal z under 0.7), so players slide on them.
//!
//! A ramp is one object in the editor: a group whose `ramp` holds the settings here. Editing it
//! makes its brushes again from those settings (one undo step). To the compilers it's plain
//! brushes.
//!
//! Ramp bugs (a surfer stopped dead mid-ramp) come from the joints between pieces: corners that
//! don't quite meet, tiny steps, gaps or overlaps, off-grid corners the compiler rounds
//! differently on each side. So the joints here are exact by construction:
//! - the path is cut into slices; every slice's corners are worked out once and rounded to the
//!   grid (whole units), and both pieces on either side of a joint use those same corners;
//! - each piece is the exact convex hull of its two slices, found with whole-number arithmetic,
//!   so its faces pass through those corners exactly (no tolerance can drop or move a corner);
//! - straight stretches stay one brush (no joints at all), curves get the pieces asked for.
//! `seams` below is the editor check that finds joints likely to bug on any map.

use super::doc::{Brush, Face};
use super::geom::{map_points_for_polygon, validate};
use super::math::{v3, Vec3};
use super::texture::world_aligned;
use crate::i18n::Msg;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// The engine's own line between floor and slope: a face whose normal's z is under this can't
/// be stood on (pm_shared.c: `trace.plane.normal[2] < 0.7` means "in the air").
pub const WALKABLE_NZ: f64 = 0.7;
/// The flattest surf angle (degrees from level): acos(0.7) is 45.57°.
pub const MIN_ANGLE: f64 = 46.0;
pub const MAX_ANGLE: f64 = 80.0;
pub const MAX_POINTS: usize = 64;
pub const MAX_SEGMENTS: usize = 64;
/// Most brushes one ramp may make (its pieces, clip overlay and end caps).
pub const MAX_BRUSHES: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Curve {
    /// A smooth curve through every point (Catmull-Rom).
    #[default]
    Spline,
    /// Straight runs between the points, joined by round arcs of each point's radius.
    Arcs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Sides {
    #[default]
    Both,
    /// Only the left face (seen walking along the path) is a surf face; the right is a wall.
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Cap {
    #[default]
    None,
    Start,
    End,
    Both,
}

/// One control point of the path: the top middle of the ramp there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct RampPoint {
    pub at: [f64; 3],
    /// Bank (twist) in degrees: positive leans the ramp to its right (the right face gets
    /// steeper, the left flatter). Blended along the path between points.
    pub bank: f64,
    /// Arcs: how round this corner is (0: a sharp corner). Ignored by a spline.
    pub radius: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RampTextures {
    pub surf: String,
    pub lip: String,
    /// The sides under the surf faces, the bottom and a one-sided ramp's back wall.
    pub under: String,
    /// The two ends (and end caps).
    pub ends: String,
}

impl Default for RampTextures {
    fn default() -> Self {
        let t = || "OUT_WALL5".to_string();
        RampTextures { surf: t(), lip: t(), under: t(), ends: t() }
    }
}

/// Everything a ramp is made from. Saved with the project (in its group), so it can be edited
/// again after a save and reopen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RampSpec {
    pub points: Vec<RampPoint>,
    pub curve: Curve,
    /// The surf faces' slope, degrees from level (46-80; surf maps mostly use 45-60).
    pub angle: f64,
    /// The whole ramp's width across (both faces and the lip).
    pub width: f64,
    /// From the top down to the bottom; taller than the faces adds straight sides under them.
    pub height: f64,
    /// A flat strip along the top (0: a sharp top edge).
    pub lip: f64,
    pub sides: Sides,
    /// Pieces in each curve (a spline: between two points; arcs: in each rounded corner).
    /// Straight stretches are always one piece.
    pub segments: usize,
    /// Corners are rounded to this grid (whole units).
    pub grid: u32,
    /// A thin CLIP layer over the surf faces (and lip): players slide on it.
    pub clip: bool,
    /// How far the clip layer sits above the faces (straight up, whole units).
    pub clip_lift: f64,
    pub cap: Cap,
    /// How far an end cap reaches out (0: as far as keeps it at the surf angle).
    pub cap_length: f64,
    pub textures: RampTextures,
}

impl Default for RampSpec {
    fn default() -> Self {
        RampSpec {
            points: Vec::new(),
            curve: Curve::Spline,
            angle: 55.0,
            width: 512.0,
            height: 384.0,
            lip: 0.0,
            sides: Sides::Both,
            segments: 8,
            grid: 1,
            clip: false,
            clip_lift: 1.0,
            cap: Cap::None,
            cap_length: 0.0,
            textures: RampTextures::default(),
        }
    }
}

type R<T> = Result<T, String>;


/// What a face of a ramp brush is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Surf,
    Lip,
    Under,
    Ends,
    /// A joint between two pieces (inside the ramp: NULL, never drawn).
    Joint,
    Clip,
}

/// One brush the ramp makes, with what each face is.
#[derive(Clone, Debug)]
pub struct Piece {
    pub brush: Brush,
    pub roles: Vec<Role>,
    pub kind: PieceKind,
    /// Its corners exactly (whole grid steps; the brush's faces pass through them). The editor's
    /// float view of the brush works them out again to its own 0.001-unit tolerance.
    pub corners: Vec<Vec3>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PieceKind {
    Ramp,
    Clip,
    Cap,
}

/// A ramp made: its brushes, and what's worth knowing about them.
#[derive(Clone, Debug)]
pub struct Built {
    pub pieces: Vec<Piece>,
    /// Joints between ramp pieces (index of the piece before): every corner shared exactly.
    pub joints: usize,
    /// The surf faces' real angles (after rounding to the grid), lowest and highest.
    pub angle_range: (f64, f64),
    /// The largest z of a surf face's normal (must stay under 0.7).
    pub steepest_walk: f64,
    /// How far rounding to the grid moved any corner, at most (units).
    pub rounding: f64,
    pub notes: Vec<String>,
    /// The slices' corners (grid units × grid), in path order: for the preview's path line.
    pub path: Vec<Vec3>,
    pub length: f64,
}

// ---- checking the settings ---------------------------------------------------------------

pub fn check_spec(s: &RampSpec) -> R<()> {
    let n = s.points.len();
    if n < 2 {
        return Err(Msg::new("editor.ramp.needTwoPoints", "A ramp needs at least two points.").en());
    }
    if n > MAX_POINTS {
        return Err(Msg::new("editor.ramp.tooManyPoints", "A ramp can have at most {{max}} points.").arg("max", &MAX_POINTS).en());
    }
    let finite = |x: f64| x.is_finite() && x.abs() <= 16384.0;
    if !s.points.iter().all(|p| p.at.iter().all(|c| finite(*c)) && finite(p.bank) && finite(p.radius)) {
        return Err(Msg::new("editor.ramp.pointOutsideMap", "A point of the ramp is outside the map.").en());
    }
    if s.points.iter().any(|p| p.bank.abs() > 30.0) {
        return Err(Msg::new("editor.ramp.bankRange", "Bank is between -30 and 30 degrees.").en());
    }
    if s.points.iter().any(|p| p.radius < 0.0) {
        return Err(Msg::new("editor.ramp.radiusRange", "A corner's radius can't be below 0.").en());
    }
    if !(MIN_ANGLE..=MAX_ANGLE).contains(&s.angle) {
        return Err(Msg::new(
            "editor.ramp.angleRange",
            "The surf angle is between {{min}} and {{max}} degrees: at 45.6 degrees or flatter players can stand on it, so they stop instead of surfing.",
        )
        .arg("min", &MIN_ANGLE)
        .arg("max", &MAX_ANGLE)
        .en());
    }
    if !(32.0..=8192.0).contains(&s.width) || !(16.0..=8192.0).contains(&s.height) || !(s.lip >= 0.0) || !s.lip.is_finite() {
        return Err(Msg::new("editor.ramp.sizeRange", "Width is 32 to 8192 units, height 16 to 8192, and the lip 0 or more.").en());
    }
    if !(1..=MAX_SEGMENTS).contains(&s.segments) {
        return Err(Msg::new("editor.ramp.segmentsRange", "Pieces per curve is 1 to {{max}}.").arg("max", &MAX_SEGMENTS).en());
    }
    if ![1, 2, 4, 8, 16].contains(&s.grid) {
        return Err(Msg::new("editor.ramp.gridRange", "The ramp's grid is 1, 2, 4, 8 or 16 units.").en());
    }
    if s.clip && !(1.0..=16.0).contains(&s.clip_lift) {
        return Err(Msg::new("editor.ramp.clipLiftRange", "The clip layer sits 1 to 16 units above the faces.").en());
    }
    if !(0.0..=4096.0).contains(&s.cap_length) {
        return Err(Msg::new("editor.ramp.capRange", "An end cap reaches 0 to 4096 units out.").en());
    }
    for t in [&s.textures.surf, &s.textures.lip, &s.textures.under, &s.textures.ends] {
        if t.trim().is_empty() || t.len() > 15 || !t.bytes().all(|c| c.is_ascii_graphic() && c != b'"') {
            return Err(Msg::new("editor.ramp.badTexture", "One of the ramp's textures isn't a texture name.").en());
        }
    }
    let cs = section(s)?;
    let _ = cs;
    Ok(())
}

// ---- the cross-section --------------------------------------------------------------------

/// The cross-section in the slice's own plane: `s` across (+ to the left of the path), `z` up,
/// (0, 0) the path point (the top middle; a one-sided ramp's top back corner). Corners in order
/// round the outline; `roles[i]` is the edge from corner i to corner i+1.
#[derive(Clone, Debug)]
pub struct Section {
    pub corners: Vec<(f64, f64)>,
    pub roles: Vec<Role>,
    /// How far the surf faces drop (top to foot).
    pub drop: f64,
    pub skirt: f64,
    /// Furthest a corner reaches to either side (for the curve check).
    pub half_extent: f64,
}

pub fn section(s: &RampSpec) -> R<Section> {
    let t = s.angle.to_radians().tan();
    let lip = s.lip;
    let mut corners = Vec::new();
    let mut roles = Vec::new();
    let (run, drop);
    match s.sides {
        Sides::Both => {
            run = (s.width - lip) / 2.0;
            drop = run * t;
        }
        _ => {
            run = s.width - lip;
            drop = run * t;
        }
    }
    if run < 8.0 {
        return Err(Msg::new("editor.ramp.lipTooWide", "The lip leaves no room for the surf faces: make the ramp wider or the lip narrower.").en());
    }
    if drop > s.height + 0.5 {
        return Err(Msg::new(
            "editor.ramp.tooShort",
            "At this width and angle the surf faces drop {{drop}} units: make the ramp at least that tall, narrower, or flatter.",
        )
        .arg("drop", &(drop.ceil() as i64))
        .en());
    }
    let skirt = if s.height - drop >= 1.0 { s.height - drop } else { 0.0 };
    let bottom = -(drop + skirt);
    let mut push = |c: (f64, f64), r: Role| {
        corners.push(c);
        roles.push(r);
    };
    match s.sides {
        Sides::Both => {
            let h = lip / 2.0;
            // round from the top left, going right (clockwise seen from behind)
            if h > 0.0 {
                push((h, 0.0), Role::Lip);
                push((-h, 0.0), Role::Surf);
            } else {
                push((0.0, 0.0), Role::Surf);
            }
            if skirt > 0.0 {
                push((-h - run, -drop), Role::Under);
                push((-h - run, bottom), Role::Under);
                push((h + run, bottom), Role::Under);
            } else {
                push((-h - run, -drop), Role::Under);
            }
            push((h + run, -drop), Role::Surf);
        }
        Sides::Right | Sides::Left => {
            // a right ramp: the wall on the left (s = 0), the face going down to the right; a left
            // one the mirror image (the same corners, so the same edges)
            let k = if s.sides == Sides::Right { 1.0 } else { -1.0 };
            if lip > 0.0 {
                push((0.0, 0.0), Role::Lip);
                push((-k * lip, 0.0), Role::Surf);
            } else {
                push((0.0, 0.0), Role::Surf);
            }
            if skirt > 0.0 {
                push((-k * (lip + run), -drop), Role::Under);
                push((-k * (lip + run), bottom), Role::Under);
            } else {
                push((-k * (lip + run), bottom), Role::Under);
            }
            push((0.0, bottom), Role::Under);
        }
    }
    let half_extent = corners.iter().map(|c| c.0.abs()).fold(0.0, f64::max);
    Ok(Section { corners, roles, drop, skirt, half_extent })
}

// ---- the path -----------------------------------------------------------------------------

/// A place along the path where the ramp is sliced.
#[derive(Clone, Copy, Debug)]
struct Sample {
    p: Vec3,
    bank: f64,
}

fn lerp(a: Vec3, b: Vec3, t: f64) -> Vec3 {
    a + (b - a) * t
}

fn xy(v: Vec3) -> Vec3 {
    v3(v.x, v.y, 0.0)
}

/// Centripetal Catmull-Rom between p1 and p2 at t in 0..1.
fn catmull(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f64) -> Vec3 {
    let knot = |a: Vec3, b: Vec3| (b - a).len().sqrt().max(1e-4);
    let t0 = 0.0;
    let t1 = t0 + knot(p0, p1);
    let t2 = t1 + knot(p1, p2);
    let t3 = t2 + knot(p2, p3);
    let tt = t1 + (t2 - t1) * t;
    let a1 = p0 * ((t1 - tt) / (t1 - t0)) + p1 * ((tt - t0) / (t1 - t0));
    let a2 = p1 * ((t2 - tt) / (t2 - t1)) + p2 * ((tt - t1) / (t2 - t1));
    let a3 = p2 * ((t3 - tt) / (t3 - t2)) + p3 * ((tt - t2) / (t3 - t2));
    let b1 = a1 * ((t2 - tt) / (t2 - t0)) + a2 * ((tt - t0) / (t2 - t0));
    let b2 = a2 * ((t3 - tt) / (t3 - t1)) + a3 * ((tt - t1) / (t3 - t1));
    b1 * ((t2 - tt) / (t2 - t1)) + b2 * ((tt - t1) / (t2 - t1))
}

fn spline_samples(s: &RampSpec) -> Vec<Sample> {
    let pts: Vec<Vec3> = s.points.iter().map(|p| v3(p.at[0], p.at[1], p.at[2])).collect();
    let n = pts.len();
    let get = |i: isize| -> Vec3 {
        if i < 0 {
            pts[0] * 2.0 - pts[1]
        } else if i as usize >= n {
            pts[n - 1] * 2.0 - pts[n - 2]
        } else {
            pts[i as usize]
        }
    };
    let mut out = vec![Sample { p: pts[0], bank: s.points[0].bank }];
    for i in 0..n - 1 {
        let (p0, p1, p2, p3) = (get(i as isize - 1), get(i as isize), get(i as isize + 1), get(i as isize + 2));
        // even pieces by length: the curve measured finely, then cut
        const FINE: usize = 96;
        let fine: Vec<Vec3> = (0..=FINE).map(|k| catmull(p0, p1, p2, p3, k as f64 / FINE as f64)).collect();
        let mut acc = vec![0.0];
        for k in 1..=FINE {
            acc.push(acc[k - 1] + (fine[k] - fine[k - 1]).len());
        }
        let total = acc[FINE];
        let (b0, b1) = (s.points[i].bank, s.points[i + 1].bank);
        for j in 1..=s.segments {
            let want = total * j as f64 / s.segments as f64;
            let k = acc.partition_point(|a| *a < want).clamp(1, FINE);
            let f = if acc[k] > acc[k - 1] { (want - acc[k - 1]) / (acc[k] - acc[k - 1]) } else { 0.0 };
            let p = if j == s.segments { p2 } else { lerp(fine[k - 1], fine[k], f) };
            out.push(Sample { p, bank: b0 + (b1 - b0) * (j as f64 / s.segments as f64) });
        }
    }
    out
}

fn arc_samples(s: &RampSpec) -> R<Vec<Sample>> {
    let pts: Vec<Vec3> = s.points.iter().map(|p| v3(p.at[0], p.at[1], p.at[2])).collect();
    let n = pts.len();
    // each rounded corner: where its arc starts and ends, its centre, radius and turn
    struct Corner {
        a: Vec3,
        b: Vec3,
        centre: Vec3,
        r: f64,
        turn: f64,
    }
    let mut corners: Vec<Option<Corner>> = (0..n).map(|_| None).collect();
    for i in 1..n - 1 {
        let r = s.points[i].radius;
        if r <= 0.0 {
            continue;
        }
        let din = xy(pts[i] - pts[i - 1]);
        let dout = xy(pts[i + 1] - pts[i]);
        if din.len() < 1.0 || dout.len() < 1.0 {
            continue;
        }
        let (din, dout) = (din.normalized(), dout.normalized());
        let cross = din.x * dout.y - din.y * dout.x;
        let turn = cross.atan2(din.dot(dout));
        if turn.abs() < 1e-3 {
            continue;
        }
        let tlen = r * (turn.abs() / 2.0).tan();
        let left = v3(-din.y, din.x, 0.0) * turn.signum();
        let a = xy(pts[i]) - din * tlen;
        let b = xy(pts[i]) + dout * tlen;
        corners[i] = Some(Corner { a, b, centre: a + left * r, r, turn });
    }
    // the fillets must fit on the straight parts
    for i in 0..n - 1 {
        let leg = xy(pts[i + 1] - pts[i]).len();
        let take = |c: &Option<Corner>, at: Vec3| c.as_ref().map(|c| (xy(at) - c.a).len().min((xy(at) - c.b).len())).unwrap_or(0.0);
        let used = take(&corners[i], pts[i]) + take(&corners[i + 1], pts[i + 1]);
        if used > leg + 1e-6 {
            return Err(Msg::new("editor.ramp.radiusTooBig", "The curve at point {{n}} is too round for the straight parts next to it: make its radius smaller or move the points apart.")
                .arg("n", &(if corners[i + 1].is_some() { i + 2 } else { i + 1 }))
                .en());
        }
    }
    // the flat path as samples, with each control point's station (distance along)
    let mut flat: Vec<Vec3> = vec![xy(pts[0])];
    let mut stations = vec![0.0];
    let mut len = 0.0;
    let push = |p: Vec3, flat: &mut Vec<Vec3>, len: &mut f64| {
        let last = *flat.last().unwrap();
        *len += (p - last).len();
        flat.push(p);
    };
    let mut lens: Vec<f64> = vec![0.0];
    // a straight run between two points banked differently gets slices too (`segments`), so it
    // twists smoothly instead of in one fold; one that doesn't twist stays one piece
    let run_to = |to: Vec3, flat: &mut Vec<Vec3>, len: &mut f64, lens: &mut Vec<f64>, twist: bool| {
        if !twist {
            return;
        }
        let from = *flat.last().unwrap();
        for k in 1..s.segments {
            push(lerp(from, to, k as f64 / s.segments as f64), flat, len);
            lens.push(*len);
        }
    };
    for i in 1..n {
        match &corners[i] {
            Some(c) if i < n - 1 => {
                run_to(c.a, &mut flat, &mut len, &mut lens, s.points[i - 1].bank != s.points[i].bank);
                push(c.a, &mut flat, &mut len);
                lens.push(len);
                let start = (c.a - c.centre).normalized();
                for k in 1..=s.segments {
                    let ang = c.turn * k as f64 / s.segments as f64;
                    let (sn, cs) = ang.sin_cos();
                    let d = v3(start.x * cs - start.y * sn, start.x * sn + start.y * cs, 0.0);
                    let p = if k == s.segments { c.b } else { c.centre + d * c.r };
                    push(p, &mut flat, &mut len);
                    lens.push(len);
                }
                // station at the arc's middle (by length)
                let arc = c.r * c.turn.abs();
                stations.push(len - arc / 2.0);
            }
            _ => {
                run_to(xy(pts[i]), &mut flat, &mut len, &mut lens, s.points[i - 1].bank != s.points[i].bank);
                push(xy(pts[i]), &mut flat, &mut len);
                lens.push(len);
                stations.push(len);
            }
        }
    }
    // heights and banks: straight lines between the control points' stations
    let zs: Vec<f64> = pts.iter().map(|p| p.z).collect();
    let banks: Vec<f64> = s.points.iter().map(|p| p.bank).collect();
    let at = |d: f64, vals: &[f64]| -> f64 {
        let k = stations.partition_point(|s| *s < d).clamp(1, n - 1);
        let (s0, s1) = (stations[k - 1], stations[k]);
        let f = if s1 > s0 { ((d - s0) / (s1 - s0)).clamp(0.0, 1.0) } else { 0.0 };
        vals[k - 1] + (vals[k] - vals[k - 1]) * f
    };
    let mut out: Vec<Sample> = Vec::new();
    for (p, d) in flat.iter().zip(&lens) {
        // drop repeats (a fillet that takes a whole leg)
        if out.last().is_some_and(|q: &Sample| xy(q.p).approx_eq(*p, 1e-6)) {
            continue;
        }
        out.push(Sample { p: v3(p.x, p.y, at(*d, &zs)), bank: at(*d, &banks) });
    }
    // (a sharp corner's height change is at a slice already, the corner itself; on a rounded one
    // the height bends at the arc's middle, inside one of its pieces)
    Ok(out)
}

/// A slice: its place, the direction across it (left, horizontal, already scaled for a miter)
/// and its bank.
#[derive(Clone, Copy, Debug)]
struct Frame {
    p: Vec3,
    left: Vec3,
    fwd: Vec3,
    bank: f64,
}

fn frames(samples: &[Sample]) -> R<Vec<Frame>> {
    let n = samples.len();
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let din = if i > 0 { xy(samples[i].p - samples[i - 1].p) } else { xy(samples[1].p - samples[0].p) };
        let dout = if i + 1 < n { xy(samples[i + 1].p - samples[i].p) } else { din };
        if din.len() < 0.5 || dout.len() < 0.5 {
            return Err(Msg::new("editor.ramp.pointsTooClose", "Two points of the ramp are on top of each other (seen from above): move them apart.").en());
        }
        let (din, dout) = (din.normalized(), dout.normalized());
        if din.dot(dout) < 0.5 {
            return Err(Msg::new("editor.ramp.cornerTooSharp", "A corner turns too sharply for one joint: give it a radius (arcs) or more pieces.").en());
        }
        let fwd = (din + dout).normalized();
        // a miter: faces on both sides of the joint stay as wide as the ramp
        let scale = 1.0 / fwd.dot(din).max(0.5);
        out.push(Frame { p: samples[i].p, left: v3(-fwd.y, fwd.x, 0.0) * scale, fwd, bank: samples[i].bank });
    }
    Ok(out)
}

/// A slice's corners before rounding.
fn slice_points(f: &Frame, sec: &Section) -> Vec<Vec3> {
    let (sn, cs) = f.bank.to_radians().sin_cos();
    sec.corners
        .iter()
        .map(|&(s, z)| {
            // bank turns the section round the path point; positive leans right (the left side
            // rises)
            let (s2, z2) = (s * cs - z * sn, s * sn + z * cs);
            f.p + f.left * s2 + v3(0.0, 0.0, z2)
        })
        .collect()
}

fn seg_dist(p: Vec3, a: Vec3, b: Vec3) -> f64 {
    let ab = b - a;
    let l2 = ab.dot(ab);
    let t = if l2 > 0.0 { ((p - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    (p - (a + ab * t)).len()
}

/// Keep only the slices a curve needs: straight stretches (in every corner) are one piece.
fn simplify(ideal: &[Vec<Vec3>], tol: f64) -> Vec<usize> {
    let n = ideal.len();
    let mut keep = vec![0];
    let mut a = 0;
    while a < n - 1 {
        let mut b = a + 1;
        while b + 1 < n {
            let c = b + 1;
            let ok = (a + 1..c).all(|i| (0..ideal[i].len()).all(|k| seg_dist(ideal[i][k], ideal[a][k], ideal[c][k]) <= tol));
            if !ok {
                break;
            }
            b = c;
        }
        keep.push(b);
        a = b;
    }
    keep
}

// ---- exact hulls --------------------------------------------------------------------------

type P = [i64; 3];

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: P, b: P) -> [i128; 3] {
    let (a0, a1, a2, b0, b1, b2) = (a[0] as i128, a[1] as i128, a[2] as i128, b[0] as i128, b[1] as i128, b[2] as i128);
    [a1 * b2 - a2 * b1, a2 * b0 - a0 * b2, a0 * b1 - a1 * b0]
}
fn dot(n: [i128; 3], v: P) -> i128 {
    n[0] * v[0] as i128 + n[1] * v[1] as i128 + n[2] * v[2] as i128
}
fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// A face of an exact hull: outward normal (whole numbers, smallest form) and its corners in
/// order (counter-clockwise seen from outside), as indexes into the points.
#[derive(Clone, Debug)]
pub struct HullFace {
    pub normal: [i128; 3],
    pub corners: Vec<usize>,
    /// Every point on the face (corners and any others lying on it).
    pub on: Vec<usize>,
}

/// The convex hull of whole-number points, exactly. None when the points are flat (no volume).
/// Brute force over triples: fine for a ramp piece's dozen or so points.
pub fn exact_hull(pts: &[P]) -> Option<Vec<HullFace>> {
    let n = pts.len();
    let mut faces: Vec<HullFace> = Vec::new();
    let mut seen: HashMap<([i128; 3], i128), ()> = HashMap::new();
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let nr = cross(sub(pts[j], pts[i]), sub(pts[k], pts[i]));
                if nr == [0, 0, 0] {
                    continue;
                }
                let (mut pos, mut neg) = (false, false);
                for m in 0..n {
                    let d = dot(nr, sub(pts[m], pts[i]));
                    if d > 0 {
                        pos = true;
                    } else if d < 0 {
                        neg = true;
                    }
                    if pos && neg {
                        break;
                    }
                }
                if pos && neg {
                    continue;
                }
                if !pos && !neg {
                    return None; // all flat
                }
                let out = if pos { [-nr[0], -nr[1], -nr[2]] } else { nr };
                let g = gcd(gcd(out[0], out[1]), out[2]).max(1);
                let nrm = [out[0] / g, out[1] / g, out[2] / g];
                let d = dot(nrm, pts[i]);
                if seen.insert((nrm, d), ()).is_some() {
                    continue;
                }
                let on: Vec<usize> = (0..n).filter(|&m| dot(nrm, pts[m]) == d).collect();
                let corners = order_face(pts, &on, nrm);
                faces.push(HullFace { normal: nrm, corners, on });
            }
        }
    }
    if faces.len() < 4 {
        return None;
    }
    Some(faces)
}

/// The corners of a flat set of points in order round their outline, counter-clockwise seen
/// from the side `normal` points to (points between corners left out).
fn order_face(pts: &[P], on: &[usize], normal: [i128; 3]) -> Vec<usize> {
    // drop the axis the normal is longest along
    let ax = (0..3).max_by_key(|&a| normal[a].abs()).unwrap();
    let (u, v) = match ax {
        0 => (1, 2),
        1 => (2, 0),
        _ => (0, 1),
    };
    let mut idx: Vec<usize> = on.to_vec();
    idx.sort_by(|&a, &b| (pts[a][u], pts[a][v]).cmp(&(pts[b][u], pts[b][v])));
    idx.dedup_by(|a, b| pts[*a] == pts[*b]);
    let cr = |o: usize, a: usize, b: usize| -> i128 {
        let (ox, oy) = (pts[o][u] as i128, pts[o][v] as i128);
        (pts[a][u] as i128 - ox) * (pts[b][v] as i128 - oy) - (pts[a][v] as i128 - oy) * (pts[b][u] as i128 - ox)
    };
    let mut lower: Vec<usize> = Vec::new();
    for &p in &idx {
        while lower.len() >= 2 && cr(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<usize> = Vec::new();
    for &p in idx.iter().rev() {
        while upper.len() >= 2 && cr(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    let mut ring = lower;
    ring.extend(upper);
    // counter-clockwise in (u, v) is counter-clockwise seen from +ax; flip when the normal points
    // the other way
    if normal[ax] < 0 {
        ring.reverse();
    }
    ring
}


// ---- rounding without near-flat folds ------------------------------------------------------

/// Faces closer to flat than this (a corner this close to its neighbor face's plane, in grid
/// units, but not on it) are avoided: the compilers' own tolerance is 0.01 units (hlcsg
/// ON_EPSILON), the editor's 0.001, and a fold that small gets merged differently by each.
const FLAT_TOL: f64 = 0.05;
/// Two faces of a piece turned less than this (radians) from each other, but not the same plane:
/// the compiler takes planes this close as one (hlcsg's normal epsilon is 0.00001) and refuses
/// the brush ("brush with coplanar faces").
const FLAT_ANGLE: f64 = 2e-4;

/// How far apart two whole-number normals turn (radians).
fn normal_angle(a: [i128; 3], b: [i128; 3]) -> f64 {
    let f = |v: [i128; 3]| v3(v[0] as f64, v[1] as f64, v[2] as f64);
    let (a, b) = (f(a), f(b));
    a.cross(b).len().atan2(a.dot(b))
}

/// Whether the editor's float view of an exact hull (its faces' planes, clipped against each other
/// as the editor and the compilers do) comes out with the same corners, to the editor's 0.001
/// units. Three planes meeting at almost a line can smear one corner into two; such a piece is
/// avoided like a near-flat fold.
fn float_ok(pts: &[P], faces: &[HullFace]) -> bool {
    let planes: Vec<super::math::Plane> = faces
        .iter()
        .map(|f| {
            let n = v3(f.normal[0] as f64, f.normal[1] as f64, f.normal[2] as f64).normalized();
            super::math::Plane::from_point_normal(v3(pts[f.corners[0]][0] as f64, pts[f.corners[0]][1] as f64, pts[f.corners[0]][2] as f64), n)
        })
        .collect();
    let mut seen: Vec<Vec3> = Vec::new();
    for poly in super::geom::planes_polygons(&planes) {
        for v in poly {
            if !seen.iter().any(|q| q.approx_eq(v, super::math::POINT_EPS)) {
                seen.push(v);
            }
        }
    }
    let corners: Vec<Vec3> = {
        let mut c: Vec<Vec3> = Vec::new();
        for f in faces {
            for &i in &f.corners {
                let v = v3(pts[i][0] as f64, pts[i][1] as f64, pts[i][2] as f64);
                if !c.contains(&v) {
                    c.push(v);
                }
            }
        }
        c
    };
    seen.len() == corners.len() && seen.iter().all(|v| corners.iter().any(|c| c.approx_eq(*v, super::math::POINT_EPS)))
}

/// Faces of an exact hull that are almost (not quite) the same plane.
fn near_parallel(faces: &[HullFace]) -> usize {
    let mut n = 0;
    for i in 0..faces.len() {
        for j in i + 1..faces.len() {
            let a = normal_angle(faces[i].normal, faces[j].normal);
            n += (a > 0.0 && a < FLAT_ANGLE) as usize;
        }
    }
    n
}

/// How far `d` is off the plane through a, b, c (grid units); None when a, b, c are in a line.
fn off_plane(a: P, b: P, c: P, d: P) -> Option<f64> {
    let n = cross(sub(b, a), sub(c, a));
    if n == [0, 0, 0] {
        return None;
    }
    let len = ((n[0] * n[0] + n[1] * n[1] + n[2] * n[2]) as f64).sqrt();
    Some((dot(n, sub(d, a)) as f64).abs() / len)
}

/// How many nearly-but-not-quite flat folds a slice makes: in its own outline (with four or more
/// corners), and in the piece from the slice before (every face of its exact hull against every
/// corner off it; a corner the hull loses counts heavily).
fn near_flat(prev: Option<&[P]>, s: &[P]) -> usize {
    let bad = |x: Option<f64>| x.is_some_and(|d| d > 0.0 && d < FLAT_TOL);
    let n = s.len();
    // the slice's own outline: with four or more corners it may not be flat, and the pieces on
    // its two sides fold it along different diagonals, so every corner against every three others
    let mut count = 0;
    if n >= 4 {
        for a in 0..n {
            for b in a + 1..n {
                for c in b + 1..n {
                    for d in (0..n).filter(|d| ![a, b, c].contains(d)) {
                        count += bad(off_plane(s[a], s[b], s[c], s[d])) as usize;
                    }
                }
            }
        }
    }
    let Some(p) = prev else {
        return count;
    };
    let pts: Vec<P> = p.iter().chain(s.iter()).copied().collect();
    let Some(faces) = exact_hull(&pts) else { return 100 };
    let mut corner = vec![false; pts.len()];
    for f in &faces {
        f.corners.iter().for_each(|&i| corner[i] = true);
        let len = ((f.normal[0] * f.normal[0] + f.normal[1] * f.normal[1] + f.normal[2] * f.normal[2]) as f64).sqrt();
        let a = pts[f.corners[0]];
        for (i, q) in pts.iter().enumerate() {
            if !f.on.contains(&i) {
                let d = (dot(f.normal, sub(*q, a)) as f64).abs() / len;
                count += (d < FLAT_TOL) as usize;
            }
        }
    }
    count + near_parallel(&faces) + (!float_ok(&pts, &faces)) as usize + 10 * corner.iter().filter(|c| !**c).count()
}

/// A slice's corners on the grid: the nearest grid point, or one next to it, so the piece from the
/// slice before has no near-flat folds, as close to the ideal as that allows.
fn choose_slice(prev: Option<&[P]>, ideal: &[Vec3], g: f64) -> Vec<P> {
    let near = |p: Vec3| [(p.x / g).round() as i64, (p.y / g).round() as i64, (p.z / g).round() as i64];
    let mut s: Vec<P> = ideal.iter().map(|p| near(*p)).collect();
    let err = |s: &[P]| s.iter().zip(ideal).map(|(q, p)| (to_vec(*q, g) - *p).len()).sum::<f64>();
    let score = |s: &[P]| near_flat(prev, s) as f64 * 1000.0 + err(s);
    if near_flat(prev, &s) == 0 {
        return s;
    }
    let mut best = score(&s);
    for _ in 0..6 {
        let mut moved = false;
        for i in 0..s.len() {
            let p = ideal[i];
            let r = near(p);
            // the grid points round it, up to 1.25 grid steps from where it should be
            for m in 0..27 {
                let c = [r[0] + (m % 3) as i64 - 1, r[1] + ((m / 3) % 3) as i64 - 1, r[2] + (m / 9) as i64 - 1];
                if c == s[i] || (to_vec(c, g) - p).len() > 1.25 * g {
                    continue;
                }
                let old = s[i];
                s[i] = c;
                let sc = score(&s);
                if sc < best - 1e-9 {
                    best = sc;
                    moved = true;
                } else {
                    s[i] = old;
                }
            }
        }
        if !moved || best < 1000.0 {
            break;
        }
    }
    s
}

/// A second look when going forward left a near-flat fold the slice after couldn't avoid: the
/// corners of both slices of each such piece are tried round again (each change checked against
/// every piece the slice belongs to).
fn repair(slices: &mut [Vec<P>], ideal: &[Vec<Vec3>], g: f64) {
    let n = slices.len();
    let piece_bad = |s: &[Vec<P>], k: usize| -> usize { near_flat(Some(&s[k]), &s[k + 1]) + if k == 0 { near_flat(None, &s[0]) } else { 0 } };
    let near = |p: Vec3| [(p.x / g).round() as i64, (p.y / g).round() as i64, (p.z / g).round() as i64];
    for _ in 0..4 {
        let bad: Vec<usize> = (0..n - 1).filter(|&k| piece_bad(slices, k) > 0).collect();
        if bad.is_empty() {
            return;
        }
        for k in bad {
            for si in [k, k + 1] {
                // the pieces this slice is part of
                let around = |s: &[Vec<P>]| -> f64 {
                    let mut b = 0;
                    if si > 0 {
                        b += piece_bad(s, si - 1);
                    }
                    if si + 1 < n {
                        b += piece_bad(s, si);
                    }
                    let err: f64 = s[si].iter().zip(&ideal[si]).map(|(q, p)| (to_vec(*q, g) - *p).len()).sum();
                    b as f64 * 1000.0 + err
                };
                let mut best = around(slices);
                for i in 0..slices[si].len() {
                    let p = ideal[si][i];
                    let r = near(p);
                    for m in 0..27 {
                        let c = [r[0] + (m % 3) as i64 - 1, r[1] + ((m / 3) % 3) as i64 - 1, r[2] + (m / 9) as i64 - 1];
                        if c == slices[si][i] || (to_vec(c, g) - p).len() > 1.25 * g {
                            continue;
                        }
                        let old = slices[si][i];
                        slices[si][i] = c;
                        let sc = around(slices);
                        if sc < best - 1e-9 {
                            best = sc;
                        } else {
                            slices[si][i] = old;
                        }
                    }
                }
            }
        }
    }
}

// ---- making the ramp ----------------------------------------------------------------------

/// A point's tag: which slice of the piece (0 first, 1 second; 2 a cap's tip, 3 a clip's lifted
/// copy) and which corner of the section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Tag {
    end: u8,
    corner: usize,
}

fn to_vec(p: P, g: f64) -> Vec3 {
    v3(p[0] as f64 * g, p[1] as f64 * g, p[2] as f64 * g)
}

/// A brush from the exact hull of tagged points; `role` names each face from its points' tags.
fn hull_brush(pts: &[P], tags: &[Tag], g: f64, mut role: impl FnMut(&[Tag]) -> Role, tex: &RampTextures, strict: bool) -> R<(Brush, Vec<Role>, Vec<Vec3>)> {
    let faces = exact_hull(pts).ok_or_else(|| Msg::new("editor.ramp.flatPiece", "A piece of the ramp came out flat: make it bigger, or use fewer pieces or a finer grid.").en())?;
    // every point is a corner (a joint's corners are the same on both sides), and no fold is so
    // nearly flat the compiler would see it differently
    let mut corner = vec![false; pts.len()];
    for f in &faces {
        for &i in &f.corners {
            corner[i] = true;
        }
    }
    if let Some(i) = corner.iter().position(|c| !c).filter(|_| strict) {
        let v = to_vec(pts[i], g);
        return Err(Msg::new("editor.ramp.lostCorner", "A corner of the ramp near ({{x}}, {{y}}, {{z}}) got lost in rounding, so a joint wouldn't be exact: use fewer pieces, a finer grid or a wider curve.")
            .arg("x", &(v.x as i64))
            .arg("y", &(v.y as i64))
            .arg("z", &(v.z as i64))
            .en());
    }
    if strict && (near_parallel(&faces) > 0 || !float_ok(pts, &faces)) {
        let v = to_vec(pts[0], g);
        return Err(Msg::new("editor.ramp.nearFlat", "A piece of the ramp near ({{x}}, {{y}}, {{z}}) has a fold too small for the compiler to handle the same way on both sides: try one piece more or less per curve.")
            .arg("x", &(v.x as i64))
            .arg("y", &(v.y as i64))
            .arg("z", &(v.z as i64))
            .en());
    }
    for f in faces.iter().filter(|_| strict) {
        let len = ((f.normal[0] * f.normal[0] + f.normal[1] * f.normal[1] + f.normal[2] * f.normal[2]) as f64).sqrt();
        let a = pts[f.corners[0]];
        for (i, p) in pts.iter().enumerate() {
            if f.on.contains(&i) {
                continue;
            }
            let d = (dot(f.normal, sub(*p, a)) as f64).abs() / len;
            if d < FLAT_TOL {
                let v = to_vec(*p, g);
                return Err(Msg::new("editor.ramp.nearFlat", "A piece of the ramp near ({{x}}, {{y}}, {{z}}) has a fold too small for the compiler to handle the same way on both sides: try one piece more or less per curve.")
                    .arg("x", &(v.x as i64))
                    .arg("y", &(v.y as i64))
                    .arg("z", &(v.z as i64))
                    .en());
            }
        }
    }
    let mut out = Vec::new();
    let mut roles = Vec::new();
    for f in &faces {
        let poly: Vec<Vec3> = f.corners.iter().map(|&i| to_vec(pts[i], g)).collect();
        let Some(points) = map_points_for_polygon(&poly) else { continue };
        let ftags: Vec<Tag> = f.on.iter().map(|&i| tags[i]).collect();
        let r = role(&ftags);
        let name = match r {
            Role::Surf => &tex.surf,
            Role::Lip => &tex.lip,
            Role::Under => &tex.under,
            Role::Ends => &tex.ends,
            Role::Joint => "NULL",
            Role::Clip => "CLIP",
        };
        let n = v3(f.normal[0] as f64, f.normal[1] as f64, f.normal[2] as f64).normalized();
        let mut face = Face { points, texture: name.to_string(), align: world_aligned(n) };
        // (the .map's turning order must give the outward normal; map_points_for_polygon does,
        // but make sure)
        if face.plane().is_some_and(|p| p.normal.dot(n) < 0.0) {
            face.points.swap(1, 2);
        }
        out.push(face);
        roles.push(r);
    }
    let b = Brush { faces: out, entity: None, group: None, terrain: None, shape: None };
    if let Some(p) = validate(&b).first() {
        return Err(Msg::new("editor.ramp.brokenPiece", "A piece of the ramp came out broken ({{why}}): try fewer pieces, a finer grid or a wider curve.").arg("why", &p.message()).en());
    }
    let mut corners: Vec<Vec3> = Vec::new();
    for f in &faces {
        for &i in &f.corners {
            let v = to_vec(pts[i], g);
            if !corners.contains(&v) {
                corners.push(v);
            }
        }
    }
    Ok((b, roles, corners))
}

/// Make a ramp's brushes from its settings (nothing in the map changes).
pub fn build(s: &RampSpec) -> R<Built> {
    check_spec(s)?;
    let sec = section(s)?;
    let g = s.grid as f64;
    let samples = match s.curve {
        Curve::Spline => spline_samples(s),
        Curve::Arcs => arc_samples(s)?,
    };
    if samples.len() < 2 {
        return Err(Msg::new("editor.ramp.needTwoPoints", "A ramp needs at least two points.").en());
    }
    let fr = frames(&samples)?;
    let ideal: Vec<Vec<Vec3>> = fr.iter().map(|f| slice_points(f, &sec)).collect();
    let keep = simplify(&ideal, 0.25 * g);
    // the pieces mustn't fold over each other on the inside of a curve
    for w in keep.windows(2) {
        let (a, b) = (w[0], w[1]);
        let mid = (fr[a].fwd + fr[b].fwd).normalized();
        for k in 0..sec.corners.len() {
            if (ideal[b][k] - ideal[a][k]).dot(mid) < 2.0 * g {
                return Err(Msg::new("editor.ramp.foldsOver", "The ramp folds over itself near ({{x}}, {{y}}): make that curve wider (a radius over {{r}} units), the ramp narrower, or use fewer pieces.")
                    .arg("x", &(fr[a].p.x.round() as i64))
                    .arg("y", &(fr[a].p.y.round() as i64))
                    .arg("r", &((sec.half_extent * 1.2).ceil() as i64))
                    .en());
            }
        }
    }
    // the slices' corners, rounded once: both pieces at a joint use these same numbers. Each
    // slice's rounding is picked (up or down) so no face of a piece comes out almost but not
    // quite flat with its neighbor (see `choose_slice`)
    let mut slices: Vec<Vec<P>> = Vec::with_capacity(keep.len());
    for &i in &keep {
        let s = choose_slice(slices.last().map(|v| v.as_slice()), &ideal[i], g);
        slices.push(s);
    }
    let kept: Vec<Vec<Vec3>> = keep.iter().map(|&i| ideal[i].clone()).collect();
    repair(&mut slices, &kept, g);
    let mut rounding: f64 = 0.0;
    for (s, &i) in slices.iter().zip(&keep) {
        for (q, p) in s.iter().zip(&ideal[i]) {
            rounding = rounding.max((to_vec(*q, g) - *p).len());
        }
    }
    let nsl = slices.len();
    let nc = sec.corners.len();
    let edge_role = |a: usize, b: usize| -> Option<Role> {
        (0..nc).find(|&e| {
            let f = (e + 1) % nc;
            (a == e && b == f) || (a == f && b == e)
        })
        .map(|e| sec.roles[e])
    };
    let face_role = |tags: &[Tag], first: bool, last: bool| -> Role {
        let ends: Vec<u8> = tags.iter().map(|t| t.end).collect();
        let both = ends.contains(&0) && ends.contains(&1);
        if !both {
            let at_start = ends.contains(&0);
            if (at_start && first) || (!at_start && last) {
                return Role::Ends;
            }
            return Role::Joint;
        }
        let mut cs: Vec<usize> = tags.iter().map(|t| t.corner).collect();
        cs.sort();
        cs.dedup();
        if cs.len() == 2 {
            if let Some(r) = edge_role(cs[0], cs[1]) {
                return r;
            }
        }
        if cs.len() == 1 {
            return Role::Under;
        }
        // (a face folded across more than one edge: shouldn't happen; the bottom's fine)
        Role::Under
    };
    let mut pieces = Vec::new();
    let mut length = 0.0;
    for k in 0..nsl - 1 {
        let mut pts = Vec::new();
        let mut tags = Vec::new();
        for (end, sl) in [(0u8, &slices[k]), (1u8, &slices[k + 1])] {
            for (c, p) in sl.iter().enumerate() {
                pts.push(*p);
                tags.push(Tag { end, corner: c });
            }
        }
        length += (to_vec(slices[k + 1][0], g) - to_vec(slices[k][0], g)).len();
        let (first, last) = (k == 0 && !matches!(s.cap, Cap::Start | Cap::Both), k == nsl - 2 && !matches!(s.cap, Cap::End | Cap::Both));
        let (brush, roles, corners) = hull_brush(&pts, &tags, g, |t| face_role(t, first, last), &s.textures, true)?;
        pieces.push(Piece { brush, roles, kind: PieceKind::Ramp, corners });
    }
    let joints = nsl.saturating_sub(2);
    // end caps: the bottom reaches out, so the end slopes down like the faces
    let cap_len = if s.cap_length > 0.0 { s.cap_length } else { (sec.drop + sec.skirt) / s.angle.to_radians().tan() };
    for (at_end, want) in [(false, matches!(s.cap, Cap::Start | Cap::Both)), (true, matches!(s.cap, Cap::End | Cap::Both))] {
        if !want {
            continue;
        }
        let (k, dir) = if at_end { (keep[nsl - 1], fr[keep[nsl - 1]].fwd) } else { (keep[0], -fr[keep[0]].fwd) };
        let sl = if at_end { &slices[nsl - 1] } else { &slices[0] };
        let _ = k;
        let mut pts: Vec<P> = sl.clone();
        let mut tags: Vec<Tag> = (0..nc).map(|c| Tag { end: 0, corner: c }).collect();
        // the corners at the bottom of the section move out; the top ones stay (a hip end). Their
        // rounding is picked like a slice's, so the cap has no near-flat fold either
        let low = sec.corners.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
        let bottom: Vec<usize> = (0..nc).filter(|&c| (sec.corners[c].1 - low).abs() < 1e-6).collect();
        let tips: Vec<Vec3> = bottom.iter().map(|&c| to_vec(sl[c], g) + dir * cap_len).collect();
        for (q, &c) in choose_slice(Some(sl), &tips, g).into_iter().zip(&bottom) {
            pts.push(q);
            tags.push(Tag { end: 2, corner: c });
        }
        let (brush, roles, corners) = hull_brush(&pts, &tags, g, |t| if t.iter().all(|x| x.end == 0) { Role::Joint } else { Role::Ends }, &s.textures, true)?;
        pieces.push(Piece { brush, roles, kind: PieceKind::Cap, corners });
    }
    // the clip layer: over each surf face and the lip, lifted straight up
    if s.clip {
        let lift = (s.clip_lift / g).round().max(1.0) as i64;
        for k in 0..nsl - 1 {
            for e in 0..nc {
                if !matches!(sec.roles[e], Role::Surf | Role::Lip) {
                    continue;
                }
                let f = (e + 1) % nc;
                let base = [slices[k][e], slices[k][f], slices[k + 1][f], slices[k + 1][e]];
                let mut pts: Vec<P> = base.to_vec();
                pts.extend(base.iter().map(|p| [p[0], p[1], p[2] + lift]));
                let tags: Vec<Tag> = (0..8).map(|i| Tag { end: if i < 4 { 0 } else { 3 }, corner: i % 4 }).collect();
                let (brush, roles, corners) = hull_brush(&pts, &tags, g, |_| Role::Clip, &s.textures, true)?;
                pieces.push(Piece { brush, roles, kind: PieceKind::Clip, corners });
            }
        }
    }
    if pieces.len() > MAX_BRUSHES {
        return Err(Msg::new("editor.ramp.tooManyBrushes", "That ramp would be {{n}} brushes: use fewer pieces per curve.").arg("n", &pieces.len()).en());
    }
    // the surf faces as they came out
    let (mut lo, mut hi, mut walk) = (90.0f64, 0.0f64, 0.0f64);
    for p in pieces.iter().filter(|p| p.kind == PieceKind::Ramp) {
        for (f, r) in p.brush.faces.iter().zip(&p.roles) {
            if *r == Role::Surf {
                if let Some(pl) = f.plane() {
                    let a = pl.normal.z.clamp(-1.0, 1.0).acos().to_degrees();
                    lo = lo.min(a);
                    hi = hi.max(a);
                    walk = walk.max(pl.normal.z);
                }
            }
        }
    }
    let mut notes = Vec::new();
    if walk >= WALKABLE_NZ {
        notes.push(
            Msg::new("editor.ramp.walkable", "Part of a surf face is flat enough to stand on (its slope is {{a}} degrees, under 45.6): surfers stop there. Steepen the ramp or bank it less.")
                .arg("a", &format!("{lo:.1}"))
                .en(),
        );
    }
    let path: Vec<Vec3> = keep.iter().map(|&i| fr[i].p).collect();
    Ok(Built { pieces, joints, angle_range: (lo, hi), steepest_walk: walk, rounding, notes, path, length })
}

/// A fingerprint of brushes (their faces' points and textures): tells the editor whether a
/// ramp's brushes are still what it made.
pub fn fingerprint<'a>(brushes: impl Iterator<Item = &'a Brush>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |x: u64| {
        h ^= x;
        h = h.wrapping_mul(0x100_0000_01b3);
    };
    let mut all: Vec<Vec<i64>> = brushes
        .map(|b| {
            let mut v: Vec<i64> = Vec::new();
            for f in &b.faces {
                for p in f.points {
                    v.extend([(p.x * 64.0).round() as i64, (p.y * 64.0).round() as i64, (p.z * 64.0).round() as i64]);
                }
                v.extend(f.texture.bytes().map(|c| c as i64));
            }
            v
        })
        .collect();
    all.sort();
    for v in all {
        for x in v {
            eat(x as u64);
        }
        eat(0xfeed);
    }
    h
}

/// Moves a spec's points (a ramp moved as a whole).
pub fn moved(s: &RampSpec, d: Vec3) -> RampSpec {
    let mut s = s.clone();
    for p in &mut s.points {
        p.at = [p.at[0] + d.x, p.at[1] + d.y, p.at[2] + d.z];
    }
    s
}

// ---- the budget ---------------------------------------------------------------------------

/// What a ramp costs against the engine's limits, roughly (the compile has the real numbers).
#[derive(Clone, Debug, Serialize)]
pub struct Cost {
    pub brushes: usize,
    pub faces: usize,
    /// Faces the game draws (the joints inside and the clip layer aren't).
    pub drawn_faces: usize,
    /// Clip nodes: each brush in each of the three player hulls costs about one per side plus
    /// the bevels the compiler adds round sloped edges.
    pub clipnodes: usize,
    pub planes: usize,
}

pub fn cost(b: &Built) -> Cost {
    let mut faces = 0;
    let mut drawn = 0;
    let mut clip = 0;
    let mut planes: BTreeMap<(i64, i64, i64, i64), ()> = BTreeMap::new();
    for p in &b.pieces {
        faces += p.brush.faces.len();
        drawn += p.roles.iter().filter(|r| !matches!(r, Role::Joint | Role::Clip)).count();
        let sloped = p.brush.faces.iter().filter_map(|f| f.plane()).filter(|pl| [pl.normal.x, pl.normal.y, pl.normal.z].iter().all(|c| c.abs() < 0.999)).count();
        // per hull: the sides, plus a bevel for most sloped sides
        clip += 3 * (p.brush.faces.len() + sloped);
        for f in &p.brush.faces {
            if let Some(pl) = f.plane() {
                let n = if pl.normal.x < 0.0 || (pl.normal.x == 0.0 && (pl.normal.y < 0.0 || (pl.normal.y == 0.0 && pl.normal.z < 0.0))) { pl.flipped() } else { pl };
                planes.insert(((n.normal.x * 1e5).round() as i64, (n.normal.y * 1e5).round() as i64, (n.normal.z * 1e5).round() as i64, (n.dist * 100.0).round() as i64), ());
            }
        }
    }
    Cost { brushes: b.pieces.len(), faces, drawn_faces: drawn, clipnodes: clip, planes: planes.len() }
}

// ---- the ramp as an object in the map ----------------------------------------------------

use super::doc::{BrushId, Group, GroupId, MapDocument};
use super::history::{History, Tx};

/// Where a ramp's brushes stand against its settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// Just as the settings make them.
    Same,
    /// Moved as a whole by this much (the settings follow it).
    Moved(Vec3),
    /// Changed by hand since (moving a corner, a texture, a piece deleted...): making the ramp
    /// again would replace those changes.
    Changed,
}

/// A ramp's brushes, in id order.
pub fn ramp_brushes(doc: &MapDocument, gid: GroupId) -> Vec<(BrushId, &Brush)> {
    doc.brushes.iter().filter(|(_, b)| b.group == Some(gid) && b.entity.is_none()).map(|(i, b)| (*i, b)).collect()
}

fn shifted(b: &Brush, d: Vec3) -> Brush {
    let mut b = b.clone();
    for f in &mut b.faces {
        for p in &mut f.points {
            *p = super::geom::tidy(*p + d);
        }
    }
    b
}

fn bare(b: &Brush) -> Brush {
    Brush { faces: b.faces.clone(), entity: None, group: None, terrain: None, shape: None }
}

/// The ramp's settings as they stand (moved along when the ramp was moved as a whole), and how
/// its brushes compare with them. None when the group isn't a ramp.
pub fn ramp_state(doc: &MapDocument, gid: GroupId) -> Option<(RampSpec, State)> {
    let spec = doc.groups.get(&gid)?.ramp.as_deref()?.clone();
    let have: Vec<Brush> = ramp_brushes(doc, gid).into_iter().map(|(_, b)| bare(b)).collect();
    let Ok(built) = build(&spec) else { return Some((spec, State::Changed)) };
    let want: Vec<Brush> = built.pieces.iter().map(|p| bare(&p.brush)).collect();
    if have.len() != want.len() || have.is_empty() {
        return Some((spec, State::Changed));
    }
    let fp_have = fingerprint(have.iter());
    if fingerprint(want.iter()) == fp_have {
        return Some((spec, State::Same));
    }
    // moved as a whole: the lowest corner tells by how much
    let low = |bs: &[Brush]| {
        let mut m = v3(f64::INFINITY, f64::INFINITY, f64::INFINITY);
        for b in bs {
            let bb = super::geom::brush_bounds(b);
            m = m.min(bb.min);
        }
        m
    };
    let d = low(&have) - low(&want);
    let d = v3(d.x.round(), d.y.round(), d.z.round());
    if d.len() > 0.0 && fingerprint(want.iter().map(|b| shifted(b, d)).collect::<Vec<_>>().iter()) == fp_have {
        return Some((moved(&spec, d), State::Moved(d)));
    }
    Some((spec, State::Changed))
}

/// Put a ramp's new brushes in: the ramp's own brush ids are used again in order, extra ones
/// added, left-over ones removed.
fn place(tx: &mut Tx, gid: GroupId, built: &Built, old: &[BrushId]) -> Vec<BrushId> {
    let mut ids = Vec::new();
    for (i, p) in built.pieces.iter().enumerate() {
        let b = Brush { group: Some(gid), ..p.brush.clone() };
        match old.get(i) {
            Some(id) => {
                tx.set_brush(*id, b);
                ids.push(*id);
            }
            None => ids.push(tx.add_brush(b)),
        }
    }
    for id in old.iter().skip(built.pieces.len()) {
        tx.remove_brush(*id);
    }
    ids
}

/// Make a new ramp (one undo step): a group holding its settings and its brushes.
pub fn cmd_add_ramp(doc: &mut MapDocument, h: &mut History, spec: &RampSpec, name: &str) -> Result<(GroupId, Vec<BrushId>), String> {
    let built = build(spec)?;
    let spec = spec.clone();
    let mut tx = Tx::new(doc, "Add surf ramp");
    let name = if name.trim().is_empty() { "Surf ramp".to_string() } else { name.trim().chars().take(64).collect() };
    let gid = tx.add_group(Group { name, ramp: Some(Box::new(spec)), ..Default::default() });
    let ids = place(&mut tx, gid, &built, &[]);
    tx.commit(h);
    Ok((gid, ids))
}

/// Make a ramp again from new settings (one undo step). Refused when its brushes were changed by
/// hand since, unless `replace_hand_edits`.
pub fn cmd_edit_ramp(doc: &mut MapDocument, h: &mut History, gid: GroupId, spec: &RampSpec, replace_hand_edits: bool, name: Option<&str>) -> Result<Vec<BrushId>, String> {
    let Some((_, state)) = ramp_state(doc, gid) else {
        return Err(Msg::new("editor.ramp.notARamp", "That isn't a surf ramp (any more).").en());
    };
    if state == State::Changed && !replace_hand_edits {
        return Err(Msg::new("editor.ramp.handEdited", "This ramp's brushes were changed by hand since it was made: making it again replaces those changes. Say so to go ahead, or keep them as plain brushes.").en());
    }
    let built = build(spec)?;
    let spec = spec.clone();
    let old: Vec<BrushId> = ramp_brushes(doc, gid).into_iter().map(|(i, _)| i).collect();
    let mut g = doc.groups.get(&gid).cloned().unwrap_or_default();
    g.ramp = Some(Box::new(spec));
    if let Some(n) = name.map(str::trim).filter(|n| !n.is_empty()) {
        g.name = n.chars().take(64).collect();
    }
    let mut tx = Tx::new(doc, "Edit surf ramp");
    tx.set_group(gid, g);
    let ids = place(&mut tx, gid, &built, &old);
    tx.commit(h);
    Ok(ids)
}

/// Keep a ramp's brushes as plain brushes (they stay grouped; the ramp settings go), one undo
/// step.
pub fn cmd_unramp(doc: &mut MapDocument, h: &mut History, gid: GroupId) -> Result<(), String> {
    let Some(mut g) = doc.groups.get(&gid).cloned().filter(|g| g.ramp.is_some()) else {
        return Err(Msg::new("editor.ramp.notARamp", "That isn't a surf ramp (any more).").en());
    };
    g.ramp = None;
    let mut tx = Tx::new(doc, "Keep ramp as brushes");
    tx.set_group(gid, g);
    tx.commit(h);
    Ok(())
}

/// For comparing (tests and the surf test map only): the same ramp built the way a ramp made
/// brush by brush often is, each piece's corners worked out and rounded on their own (here a
/// random nudge of up to `jitter` units before rounding), so the pieces' corners at a joint don't
/// quite meet. What `checks::ramps` is there to catch.
#[cfg(test)]
pub fn build_loose(s: &RampSpec, jitter: f64, seed: u64) -> R<Vec<Brush>> {
    let sec = section(s)?;
    let g = s.grid as f64;
    let samples = match s.curve {
        Curve::Spline => spline_samples(s),
        Curve::Arcs => arc_samples(s)?,
    };
    let fr = frames(&samples)?;
    let ideal: Vec<Vec<Vec3>> = fr.iter().map(|f| slice_points(f, &sec)).collect();
    let keep = simplify(&ideal, 0.25 * g);
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut rnd = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % 10_000) as f64 / 10_000.0 * 2.0 - 1.0
    };
    let mut out = Vec::new();
    for w in keep.windows(2) {
        // each piece's two ends worked out on their own (nudged, then rounded like a slice, so the
        // brush itself is sound and compiles), not shared with the piece next to it
        // (nudged again when a nudge leaves a fold the compiler would refuse)
        let mut made = None;
        for _ in 0..40 {
            let mut nudged = |i: usize| -> Vec<Vec3> { ideal[i].iter().map(|p| *p + v3(rnd(), rnd(), rnd()) * jitter).collect() };
            let (ia, ib) = (nudged(w[0]), nudged(w[1]));
            let a = choose_slice(None, &ia, g);
            let b = choose_slice(Some(&a), &ib, g);
            let mut pts = a.clone();
            pts.extend(b.iter().copied());
            let tags: Vec<Tag> = (0..pts.len()).map(|i| Tag { end: (i >= a.len()) as u8, corner: i % a.len() }).collect();
            if let Ok((br, _, _)) = hull_brush(&pts, &tags, g, |_| Role::Surf, &s.textures, true) {
                made = Some(br);
                break;
            }
        }
        out.push(made.ok_or_else(|| "A loose piece couldn't be made.".to_string())?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub mod surftest;
