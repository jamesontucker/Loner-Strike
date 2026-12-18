//! 2.0: Triangulate (J.A.C.K.'s command for invalid solids). Vertex editing in J.A.C.K. and
//! Hammer can leave a solid whose faces aren't flat, or that isn't convex any more ("invalid
//! solid structure"); the compilers then build something else than the editor drew, or nothing.
//! Triangulate keeps the shape the mapper made and turns it into valid convex brushes:
//!
//! 1. Every face that isn't flat is cut into triangles (in its own plane, ear by ear; then each
//!    fold is turned the convex way when it can be, so a corner pulled out gives one brush, not
//!    two).
//! 2. The solid is cut up along the planes of its own faces, starting from its convex hull (a
//!    solid BSP, like the compiler's): a piece with no face of the solid through it is all inside
//!    or all outside, and the inside ones are kept.
//! 3. Pieces whose union is convex are joined again, so a simple dent gives a few brushes.
//!
//! Faces keep the texture and alignment of the face they lie on; faces inside the solid (where
//! two pieces meet) take the nearest face's texture (the compiler removes them).
//! A brush whose planes are broken (a face that doesn't touch it, two faces on one plane) is
//! rebuilt from its corners the same way.

use super::doc::{Brush, Face, TexAlign};
use super::geom::{brush_bounds, brush_polygons, brush_vertices, brush_volume, off_flat, polygon_plane, polygons_volume, shape_too_big, FLAT_EPS, MAX_SHAPE_CORNERS, MAX_SHAPE_FACES};
use super::math::{Plane, Vec3};
use super::ops::{brush_from_planes, clip, OpResult};
use super::texture::world_aligned;

/// Tolerance for "on a plane" here (imported 32-bit corners are a hair off).
const EPS: f64 = 0.01;
/// A piece smaller than this (cubic units) is a sliver from rounding, not part of the solid.
const MIN_PIECE: f64 = 0.5;
/// More pieces than this: the shape is a tangle, not something vertex editing made.
const MAX_PIECES: usize = 64;
/// How many cells the cutting may look at in all (a shape within the size limits needs far
/// fewer; a crafted one stops here with a message instead of running on).
const CELL_BUDGET: usize = 4096;
/// Far past the GoldSrc world: a "corner" out here means the brush isn't closed.
const FAR: f64 = 32768.0;

#[derive(Clone, Copy, Debug)]
struct Tri {
    p: [Vec3; 3],
    /// the face of the brush it comes from (its texture)
    face: usize,
}

impl Tri {
    fn normal(&self) -> Vec3 {
        (self.p[1] - self.p[0]).cross(self.p[2] - self.p[0])
    }
    fn plane(&self) -> Option<Plane> {
        let n = self.normal();
        (n.len() > 1e-9).then(|| Plane::from_point_normal(self.p[0], n.normalized()))
    }
    fn area(&self) -> f64 {
        self.normal().len() * 0.5
    }
}

/// Triangles of one face's corners (counter-clockwise seen from outside): ear clipping in the
/// face's own plane, then folds turned the convex way where that keeps the triangles apart.
fn face_triangles(poly: &[Vec3]) -> Vec<[usize; 3]> {
    let n = poly.len();
    if n < 3 {
        return vec![];
    }
    if n == 3 {
        return vec![[0, 1, 2]];
    }
    let Some(pl) = polygon_plane(poly) else { return (1..n - 1).map(|i| [0, i, i + 1]).collect() };
    let u = pl.normal.any_perpendicular().normalized();
    let v = pl.normal.cross(u);
    let p2: Vec<(f64, f64)> = poly.iter().map(|p| (p.dot(u), p.dot(v))).collect();
    let cross2 = |a: usize, b: usize, c: usize| (p2[b].0 - p2[a].0) * (p2[c].1 - p2[a].1) - (p2[b].1 - p2[a].1) * (p2[c].0 - p2[a].0);
    let inside = |a: usize, b: usize, c: usize, q: usize| cross2(a, b, q) > 1e-9 && cross2(b, c, q) > 1e-9 && cross2(c, a, q) > 1e-9;
    let mut ring: Vec<usize> = (0..n).collect();
    let mut out = Vec::with_capacity(n - 2);
    let mut guard = 0;
    while ring.len() > 3 && guard < n * n {
        guard += 1;
        let m = ring.len();
        let mut cut = None;
        for i in 0..m {
            let (a, b, c) = (ring[(i + m - 1) % m], ring[i], ring[(i + 1) % m]);
            if cross2(a, b, c) <= 1e-9 {
                continue;
            }
            if ring.iter().any(|&q| q != a && q != b && q != c && inside(a, b, c, q)) {
                continue;
            }
            cut = Some(i);
            break;
        }
        // (no ear: corners in a line or folded over in this view; a fan from the first)
        let i = cut.unwrap_or(1);
        let m = ring.len();
        out.push([ring[(i + m - 1) % m], ring[i], ring[(i + 1) % m]]);
        ring.remove(i);
    }
    if ring.len() == 3 {
        out.push([ring[0], ring[1], ring[2]]);
    }
    // turn concave folds convex: two triangles sharing an inner edge (a, b), the other's far
    // corner in front of this one's plane, swapped for the edge between the far corners (a flat
    // face has no folds)
    let flips = if off_flat(poly) > FLAT_EPS { n } else { 0 };
    for _ in 0..flips {
        let mut flipped = false;
        'pairs: for i in 0..out.len() {
            for j in i + 1..out.len() {
                let (t1, t2) = (out[i], out[j]);
                for e in 0..3 {
                    let (a, b, c) = (t1[e], t1[(e + 1) % 3], t1[(e + 2) % 3]);
                    // t2 must hold the edge the other way round: (b, a, d)
                    let Some(k) = (0..3).find(|&k| t2[k] == b && t2[(k + 1) % 3] == a) else { continue };
                    let d = t2[(k + 2) % 3];
                    let Some(p1) = (Tri { p: [poly[a], poly[b], poly[c]], face: 0 }).plane() else { continue };
                    if p1.distance(poly[d]) <= EPS {
                        continue; // flat or convex already
                    }
                    // the swap must keep both triangles the right way round in the face's plane
                    if cross2(c, a, d) <= 1e-9 || cross2(d, b, c) <= 1e-9 {
                        continue;
                    }
                    let Some(q1) = (Tri { p: [poly[c], poly[a], poly[d]], face: 0 }).plane() else { continue };
                    if q1.distance(poly[b]) > EPS {
                        continue; // convex neither way
                    }
                    out[i] = [c, a, d];
                    out[j] = [d, b, c];
                    flipped = true;
                    break 'pairs;
                }
            }
        }
        if !flipped {
            break;
        }
    }
    out
}

/// The brush's surface as triangles facing out, and the corners' list.
fn surface(b: &Brush) -> OpResult<Vec<Tri>> {
    let polys = brush_polygons(b);
    // (the size checked before any work: a crafted shape can't make this run on)
    if shape_too_big(&polys) {
        return Err(too_big());
    }
    let mut tris = Vec::new();
    for (i, poly) in polys.iter().enumerate() {
        for t in face_triangles(poly) {
            let tri = Tri { p: [poly[t[0]], poly[t[1]], poly[t[2]]], face: i };
            if tri.area() > 1e-6 {
                tris.push(tri);
            }
        }
    }
    if tris.len() < 4 {
        return Err(crate::i18n::Msg::new("editor.triangulate.nothingToBuildFrom", "There's no closed shape left to build brushes from.").en().into());
    }
    if tris.iter().any(|t| t.p.iter().any(|p| p.abs().max_elem() > FAR)) {
        return Err(crate::i18n::Msg::new("editor.triangulate.notClosed", "Its faces don't close it, so there's no shape to build brushes from.").en().into());
    }
    // facing out: the enclosed volume comes out positive
    let signed: f64 = tris.iter().map(|t| t.p[0].dot(t.p[1].cross(t.p[2])) / 6.0).sum();
    if signed.abs() < MIN_PIECE {
        return Err(crate::i18n::Msg::new("editor.triangulate.nothingToBuildFrom", "There's no closed shape left to build brushes from.").en().into());
    }
    if signed < 0.0 {
        for t in &mut tris {
            t.p.swap(1, 2);
        }
    }
    Ok(tris)
}

fn too_big() -> String {
    crate::i18n::Msg::new("editor.triangulate.tooBig", "This brush has too many faces or corners to be an invalid solid (at most {{faces}} faces, {{corners}} corners).").arg("faces", &MAX_SHAPE_FACES).arg("corners", &MAX_SHAPE_CORNERS).en()
}

fn out_of_time() -> String {
    crate::i18n::Msg::new("editor.triangulate.outOfTime", "There were too many invalid solids to triangulate at once; this one was left as it was.").en()
}

/// A budget shared by many triangulations in one go (r4 U-071: a big Hammer / J.A.C.K. prefab
/// library used to triangulate every invalid solid in it, for minutes, with no way to stop):
/// cells looked at in all, and a deadline, on top of each brush's own `CELL_BUDGET`.
#[derive(Debug, Clone)]
pub struct Budget {
    cells: usize,
    until: Option<std::time::Instant>,
    spent: bool,
}

impl Budget {
    /// About 20,000 cells or 10 seconds, whichever comes first: hundreds of dents (a dent takes
    /// tens of cells), and a library that's mostly broken can't hold the panel for long.
    pub const CELLS: usize = 20_000;
    pub const TIME: std::time::Duration = std::time::Duration::from_secs(10);

    pub fn new(cells: usize, time: std::time::Duration) -> Budget {
        Budget { cells, until: std::time::Instant::now().checked_add(time), spent: false }
    }
    /// One import, copy or prefab save.
    pub fn one_call() -> Budget {
        Budget::new(Self::CELLS, Self::TIME)
    }
    /// No shared limit (one brush on its own: Triangulate in the editor).
    pub fn unlimited() -> Budget {
        Budget { cells: usize::MAX, until: None, spent: false }
    }
    /// Whether it ran out (every triangulation from then on is refused).
    pub fn spent(&self) -> bool {
        self.spent
    }
    /// One cell's worth; false once the cells or the time are gone.
    fn take(&mut self) -> bool {
        if self.spent {
            return false;
        }
        if self.cells == 0 || self.until.is_some_and(|t| std::time::Instant::now() >= t) {
            self.spent = true;
            return false;
        }
        self.cells -= 1;
        true
    }
}

fn tangled() -> String {
    crate::i18n::Msg::new("editor.triangulate.tooTangled", "This shape is too tangled to split into brushes (its faces may cross each other). Undo the last corner moves, or rebuild it.").en()
}

/// How many times the surface winds round a point: about 1 inside, 0 outside (the solid
/// angles of the triangles over 4π; Van Oosterom and Strackee).
fn winding(tris: &[Tri], q: Vec3) -> f64 {
    let mut sum = 0.0;
    for t in tris {
        let (a, b, c) = (t.p[0] - q, t.p[1] - q, t.p[2] - q);
        let (la, lb, lc) = (a.len(), b.len(), c.len());
        let num = a.dot(b.cross(c));
        let den = la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb;
        sum += 2.0 * num.atan2(den);
    }
    sum / (4.0 * std::f64::consts::PI)
}

/// Planes of the surface, each with the triangles lying on it.
fn surface_planes(tris: &[Tri]) -> Vec<(Plane, Vec<usize>)> {
    let mut out: Vec<(Plane, Vec<usize>)> = Vec::new();
    for (i, t) in tris.iter().enumerate() {
        let Some(pl) = t.plane() else { continue };
        match out.iter_mut().find(|(q, _)| q.normal.dot(pl.normal) > 1.0 - 1e-6 && (q.dist - pl.dist).abs() < EPS) {
            Some((_, list)) => list.push(i),
            None => out.push((pl, vec![i])),
        }
    }
    out
}

/// How much of a triangle lies inside a cell (its planes), in square units.
fn area_inside(t: &Tri, cell: &[Plane]) -> f64 {
    let mut poly: Vec<Vec3> = t.p.to_vec();
    for pl in cell {
        // (shrunk a hair, so a triangle lying on the cell's side doesn't count)
        poly = super::geom::clip_polygon_back(&poly, &Plane::new(pl.normal, pl.dist - EPS));
        if poly.len() < 3 {
            return 0.0;
        }
    }
    super::geom::polygon_area(&poly)
}

fn cell_planes(b: &Brush) -> Vec<Plane> {
    b.faces.iter().filter_map(Face::plane).collect()
}

/// Cut `cell` along the surface's planes until no face of the solid runs through a piece; keep
/// the pieces inside. `budget`: cells left to look at, shared by the whole cut; `shared`: what's
/// left of the budget of many triangulations together (an import, a copy).
fn split(cell: Brush, tris: &[Tri], planes: &[(Plane, Vec<usize>)], out: &mut Vec<Brush>, budget: &mut usize, shared: &mut Budget) -> OpResult<()> {
    if *budget == 0 || out.len() > MAX_PIECES {
        return Err(tangled());
    }
    if !shared.take() {
        return Err(out_of_time());
    }
    *budget -= 1;
    let cp = cell_planes(&cell);
    let verts = brush_vertices(&cell);
    // the plane with the most of the solid's faces running through this piece
    let mut best: Option<(f64, &Plane)> = None;
    for (pl, list) in planes {
        let (mut front, mut back) = (false, false);
        for v in &verts {
            let d = pl.distance(*v);
            front |= d > EPS;
            back |= d < -EPS;
        }
        if !(front && back) {
            continue;
        }
        let a: f64 = list.iter().map(|i| area_inside(&tris[*i], &cp)).sum();
        if a > 1e-3 && best.map_or(true, |(b, _)| a > b) {
            best = Some((a, pl));
        }
    }
    match best {
        None => {
            if brush_volume(&cell) < MIN_PIECE {
                return Ok(());
            }
            let mid = verts.iter().fold(Vec3::ZERO, |a, p| a + *p) * (1.0 / verts.len().max(1) as f64);
            if winding(tris, mid) > 0.5 {
                out.push(cell);
            }
            Ok(())
        }
        Some((_, pl)) => {
            let tex = cell.faces.first().map(|f| f.texture.clone()).unwrap_or_default();
            let (back, front) = clip(&cell, pl, &tex);
            for piece in [back, front].into_iter().flatten() {
                split(piece, tris, planes, out, budget, shared)?;
            }
            Ok(())
        }
    }
}

/// Two touching convex pieces as one, when that's still convex: they lie on two sides of one
/// plane, and every corner of each is behind every other plane of the other (then the union is
/// exactly those other planes). None otherwise.
fn join(a: &Brush, b: &Brush) -> Option<Vec<Plane>> {
    let (pa, pb) = (cell_planes(a), cell_planes(b));
    let same = |p: &Plane, q: &Plane| p.normal.dot(q.normal) > 1.0 - 1e-6 && (p.dist - q.dist).abs() < EPS;
    let shared = pa.iter().find(|p| pb.iter().any(|q| same(&q.flipped(), p)))?;
    let (va, vb) = (brush_vertices(a), brush_vertices(b));
    let others_a: Vec<Plane> = pa.iter().filter(|p| !same(p, shared)).copied().collect();
    let others_b: Vec<Plane> = pb.iter().filter(|q| !same(&q.flipped(), shared)).copied().collect();
    if vb.iter().any(|v| others_a.iter().any(|p| p.distance(*v) > EPS)) || va.iter().any(|v| others_b.iter().any(|q| q.distance(*v) > EPS)) {
        return None;
    }
    let mut out = others_a;
    for q in others_b {
        if !out.iter().any(|p| same(p, &q)) {
            out.push(q);
        }
    }
    Some(out)
}

/// The texture and alignment for a face of a piece: the face of the solid it lies on, else
/// (a face inside the solid) the one facing most the same way.
fn style(b: &Brush, tris: &[Tri], planes: &[(Plane, Vec<usize>)], pl: &Plane) -> (String, TexAlign) {
    let src = |i: usize| b.faces.get(i);
    if let Some((_, list)) = planes.iter().find(|(q, _)| q.normal.dot(pl.normal) > 1.0 - 1e-5 && (q.dist - pl.dist).abs() < EPS * 5.0) {
        if let Some(f) = list.first().and_then(|i| src(tris[*i].face)) {
            return (f.texture.clone(), f.align.clone());
        }
    }
    let near = planes.iter().max_by(|a, c| a.0.normal.dot(pl.normal).total_cmp(&c.0.normal.dot(pl.normal)));
    match near.and_then(|(_, list)| list.first()).and_then(|i| src(tris[*i].face)) {
        Some(f) => {
            let w = world_aligned(pl.normal);
            (f.texture.clone(), TexAlign { scale_u: f.align.scale_u, scale_v: f.align.scale_v, ..w })
        }
        None => ("NULL".into(), world_aligned(pl.normal)),
    }
}

/// Splits an invalid solid (or a brush with broken planes) into valid convex brushes that fill
/// the same space. They keep its entity and group; one brush when the shape is convex after all.
pub fn triangulate(b: &Brush) -> OpResult<Vec<Brush>> {
    triangulate_within(b, &mut Budget::unlimited())
}

/// `triangulate` drawing from a budget shared by many brushes (a whole prefab library, a copy):
/// once it's spent, this and every later brush stop with an error (`Budget::spent` says why).
pub fn triangulate_within(b: &Brush, shared: &mut Budget) -> OpResult<Vec<Brush>> {
    if !shared.take() {
        return Err(out_of_time());
    }
    let tris = surface(b)?;
    let planes = surface_planes(&tris);
    // the solid's box to start from (cut down to the solid by its own faces' planes)
    let mut bb = crate::editor::math::Bounds::empty();
    for t in &tris {
        for p in t.p {
            bb.add(p);
        }
    }
    let s = bb.size();
    if s.x < EPS || s.y < EPS || s.z < EPS {
        return Err(crate::i18n::Msg::new("editor.triangulate.flat", "It's flat: there's nothing inside to make brushes of.").en());
    }
    let restyle = |pl: &Plane| style(b, &tris, &planes, pl);
    let start = brush_from_planes(&super::geom::box_planes(bb.min, bb.max), restyle)?;
    let mut pieces = Vec::new();
    let mut budget = CELL_BUDGET;
    split(start, &tris, &planes, &mut pieces, &mut budget, shared)?;
    if pieces.is_empty() {
        return Err(crate::i18n::Msg::new("editor.triangulate.nothingToBuildFrom", "There's no closed shape left to build brushes from.").en());
    }
    // join touching pieces whose union is convex, until none can be
    loop {
        let mut joined = false;
        'outer: for i in 0..pieces.len() {
            for j in i + 1..pieces.len() {
                let Some(pl) = join(&pieces[i], &pieces[j]) else { continue };
                let Ok(h) = brush_from_planes(&pl, restyle) else { continue };
                pieces[i] = h;
                pieces.remove(j);
                joined = true;
                break 'outer;
            }
        }
        if !joined {
            break;
        }
    }
    // the pieces fill what the solid did (its surface as cut into triangles here: a bent face's
    // two ways of folding enclose different volumes)
    let want: f64 = tris.iter().map(|t| t.p[0].dot(t.p[1].cross(t.p[2])) / 6.0).sum();
    let got: f64 = pieces.iter().map(brush_volume).sum();
    if want > 0.0 && (got - want).abs() > 0.01 * want + 1.0 {
        return Err(tangled());
    }
    let mut out = Vec::with_capacity(pieces.len());
    for p in pieces {
        // every face from the solid it lies on (the box's and the cuts' faces were placeholders)
        let pl: Vec<Plane> = cell_planes(&p);
        let mut nb = brush_from_planes(&pl, restyle)?;
        nb.entity = b.entity;
        nb.group = b.group;
        out.push(nb);
    }
    // biggest first (the first keeps the brush's id)
    out.sort_by(|a, c| brush_volume(c).total_cmp(&brush_volume(a)));
    Ok(out)
}

/// Whether Triangulate is the fix to offer for this broken brush (the Checks ask it for every
/// broken brush on every run, so it's cheap: the fix itself says when a shape can't be split):
/// an invalid solid within the size limits, or broken planes round a closed shape.
pub fn can_fix(b: &Brush) -> bool {
    let polys = brush_polygons(b);
    if shape_too_big(&polys) {
        return false;
    }
    let real: Vec<&Vec<Vec3>> = polys.iter().filter(|p| p.len() >= 3).collect();
    real.len() >= 4 && real.iter().all(|p| p.iter().all(|q| q.abs().max_elem() < FAR)) && polygons_volume(&polys) >= MIN_PIECE
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::geom::{brush_bounds, is_valid, shape_problem, BrushProblem};
    use crate::editor::math::v3;
    use crate::editor::ops::make_box;

    /// A box's faces as corner lists (counter-clockwise from outside), in `make_box`'s face order.
    pub(crate) fn corners(b: &Brush) -> Vec<Vec<Vec3>> {
        brush_polygons(b)
    }

    /// The cube 0..64 with one top corner moved: an invalid solid, as J.A.C.K. leaves it.
    fn dented(corner: Vec3, to: Vec3) -> Brush {
        let mut b = make_box(Vec3::ZERO, v3(64.0, 64.0, 64.0), "CRATE");
        let mut s = corners(&b);
        for f in &mut s {
            for p in f.iter_mut() {
                if p.approx_eq(corner, 1e-6) {
                    *p = to;
                }
            }
        }
        b.shape = Some(s);
        b
    }

    /// r4 U-071: a budget shared by many brushes stops them once its cells or its time are gone
    /// (with a message), and stays spent; a brush on its own isn't held to it.
    #[test]
    fn a_shared_budget_runs_out_and_says_so() {
        let b = dented(v3(64.0, 64.0, 64.0), v3(40.0, 40.0, 24.0));
        let mut plenty = Budget::one_call();
        assert!(triangulate_within(&b, &mut plenty).is_ok());
        assert!(!plenty.spent());
        // a few cells: enough to start, not to finish
        let mut few = Budget::new(3, std::time::Duration::from_secs(10));
        let e = triangulate_within(&b, &mut few).unwrap_err();
        assert!(few.spent() && e.contains("too many invalid solids"), "{e}");
        assert!(triangulate_within(&b, &mut few).is_err(), "spent stays spent");
        // out of time
        let mut late = Budget::new(usize::MAX, std::time::Duration::ZERO);
        assert!(triangulate_within(&b, &mut late).is_err() && late.spent());
        assert!(triangulate(&b).is_ok());
    }

    #[test]
    fn a_corner_pulled_up_is_one_brush() {
        // the top's corner lifted: the top isn't flat, but the shape is convex
        let b = dented(v3(64.0, 64.0, 64.0), v3(64.0, 64.0, 96.0));
        assert!(matches!(shape_problem(b.shape.as_ref().unwrap()), Some(BrushProblem::NotFlat(_))));
        let out = triangulate(&b).unwrap();
        assert_eq!(out.len(), 1, "{out:?}");
        assert!(is_valid(&out[0]));
        assert!(out[0].shape.is_none());
        // the top became two triangles; the lifted corner is a corner
        assert_eq!(out[0].faces.len(), 7);
        assert!(brush_vertices(&out[0]).iter().any(|p| p.approx_eq(v3(64.0, 64.0, 96.0), 1e-6)));
        assert!(out.iter().all(|p| p.faces.iter().all(|f| f.texture == "CRATE")));
    }

    #[test]
    fn a_corner_pushed_in_splits_into_valid_brushes_filling_the_same_space() {
        // the top corner pushed down into the cube, past the plane of its three neighbors: a dent
        // (not convex), three faces bent. (To (48 48 32), on that plane, the shape is the cube with
        // the corner cut off, one brush.)
        let b = dented(v3(64.0, 64.0, 64.0), v3(40.0, 40.0, 24.0));
        let cut = triangulate(&dented(v3(64.0, 64.0, 64.0), v3(48.0, 48.0, 32.0))).unwrap();
        assert_eq!(cut.len(), 1);
        assert!(is_valid(&cut[0]));
        // (the volume its surface encloses as triangulated: each bent face folded the convex way
        // where it can be)
        let want: f64 = surface(&b).unwrap().iter().map(|t| t.p[0].dot(t.p[1].cross(t.p[2])) / 6.0).sum();
        assert!(want > 0.0 && want < 64.0f64.powi(3));
        assert!(want > 0.9 * polygons_volume(&brush_polygons(&b)));
        let out = triangulate(&b).unwrap();
        assert!(out.len() >= 2 && out.len() <= 8, "{}", out.len());
        assert!(out.iter().all(is_valid));
        let got: f64 = out.iter().map(brush_volume).sum();
        assert!((got - want).abs() < 0.01 * want, "{got} vs {want}");
        // nothing overlaps: each pair meets at most on a face
        for i in 0..out.len() {
            for j in i + 1..out.len() {
                if let Some(x) = crate::editor::ops::intersect(&out[i], &out[j]) {
                    assert!(brush_volume(&x) < 0.01, "pieces {i} and {j} overlap");
                }
            }
        }
        // inside the cube, outside the dent
        for p in &out {
            let bb = brush_bounds(p);
            assert!(bb.min.x >= -1e-6 && bb.max.x <= 64.0 + 1e-6 && bb.max.z <= 64.0 + 1e-6);
        }
    }

    #[test]
    fn entity_group_and_alignment_are_kept() {
        let mut b = dented(v3(0.0, 0.0, 64.0), v3(16.0, 16.0, 40.0));
        b.entity = Some(crate::editor::doc::EntityId(9));
        b.group = Some(crate::editor::doc::GroupId(3));
        // the bottom face has its own texture and offset: the piece on it keeps them
        let bottom = b.faces.iter().position(|f| f.plane().is_some_and(|p| p.normal.z < -0.9)).unwrap();
        b.faces[bottom].texture = "FLOOR".into();
        b.faces[bottom].align.u_offset = 13.0;
        let out = triangulate(&b).unwrap();
        assert!(out.iter().all(|p| p.entity == b.entity && p.group == b.group));
        let on_bottom: Vec<&Face> = out.iter().flat_map(|p| &p.faces).filter(|f| f.plane().is_some_and(|p| p.normal.z < -0.9 && p.dist.abs() < 1e-6)).collect();
        assert!(!on_bottom.is_empty());
        assert!(on_bottom.iter().all(|f| f.texture == "FLOOR" && f.align.u_offset == 13.0));
    }

    #[test]
    fn broken_planes_are_rebuilt_from_the_corners() {
        // a box with an extra face that doesn't touch it, and the same face twice
        let mut b = make_box(Vec3::ZERO, v3(32.0, 32.0, 32.0), "W");
        b.faces.push(crate::editor::ops::face_on_plane(&Plane::new(v3(1.0, 0.0, 0.0), 100.0), None, "W"));
        b.faces.push(b.faces[0].clone());
        assert!(!is_valid(&b));
        let out = triangulate(&b).unwrap();
        assert_eq!(out.len(), 1);
        assert!(is_valid(&out[0]));
        assert_eq!(out[0].faces.len(), 6);
        // an open brush can't be fixed
        let mut open = make_box(Vec3::ZERO, v3(32.0, 32.0, 32.0), "W");
        open.faces.pop();
        assert!(triangulate(&open).is_err());
        assert!(!can_fix(&open));
    }

    /// Security: a crafted invalid solid (too many faces or corners) is refused at once with a
    /// message, never worked on; a tangle stops at the cell budget.
    #[test]
    fn oversized_and_tangled_shapes_are_refused_quickly() {
        let start = std::time::Instant::now();
        // 200 faces
        let mut b = make_box(Vec3::ZERO, v3(64.0, 64.0, 64.0), "X");
        let tri = vec![v3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0)];
        b.faces = (0..200).map(|_| b.faces[0].clone()).collect();
        b.shape = Some(vec![tri.clone(); 200]);
        assert!(triangulate(&b).unwrap_err().contains("too many"));
        assert!(!can_fix(&b));
        // one face of 100 corners
        let ring: Vec<Vec3> = (0..100).map(|i| v3((i as f64 * 0.0628).cos() * 64.0, (i as f64 * 0.0628).sin() * 64.0, 0.0)).collect();
        let mut c = make_box(Vec3::ZERO, v3(64.0, 64.0, 64.0), "X");
        c.shape = Some(vec![ring.clone(), tri.clone(), tri.clone(), tri.clone(), tri.clone(), tri.clone()]);
        assert!(triangulate(&c).unwrap_err().contains("too many"));
        // crossing faces (a self-intersecting tangle within the limits): refused, not hung
        let mut d = make_box(Vec3::ZERO, v3(64.0, 64.0, 64.0), "X");
        let mut s = brush_polygons(&d);
        for (k, l) in s.iter_mut().enumerate() {
            for p in l.iter_mut() {
                *p = *p + v3(((k * 37) % 11) as f64 * 9.0, ((k * 53) % 7) as f64 * 13.0, -(((k * 29) % 5) as f64) * 17.0);
            }
        }
        d.shape = Some(s);
        let _ = triangulate(&d);
        assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
    }

    #[test]
    fn an_l_shape_with_flat_faces_is_two_brushes() {
        // an L (flat faces, not convex) as J.A.C.K. can leave it: corners of the outline, extruded
        let outline = [v3(0.0, 0.0, 0.0), v3(64.0, 0.0, 0.0), v3(64.0, 32.0, 0.0), v3(32.0, 32.0, 0.0), v3(32.0, 64.0, 0.0), v3(0.0, 64.0, 0.0)];
        let top: Vec<Vec3> = outline.iter().map(|p| *p + v3(0.0, 0.0, 16.0)).collect();
        let mut faces: Vec<Vec<Vec3>> = vec![top.clone(), outline.iter().rev().copied().collect()];
        for i in 0..6 {
            let (a, c) = (outline[i], outline[(i + 1) % 6]);
            faces.push(vec![a, c, c + v3(0.0, 0.0, 16.0), a + v3(0.0, 0.0, 16.0)]);
        }
        let mut b = make_box(Vec3::ZERO, v3(64.0, 64.0, 16.0), "W");
        b.faces = faces.iter().map(|f| crate::editor::ops::face_on_plane(&polygon_plane(f).unwrap(), Some(f), "W")).collect();
        b.shape = Some(faces);
        assert_eq!(shape_problem(b.shape.as_ref().unwrap()), Some(BrushProblem::NotConvex));
        let out = triangulate(&b).unwrap();
        assert_eq!(out.len(), 2, "{out:?}");
        let got: f64 = out.iter().map(brush_volume).sum();
        assert!((got - 3.0 * 32.0 * 32.0 * 16.0).abs() < 1e-3);
    }
}
