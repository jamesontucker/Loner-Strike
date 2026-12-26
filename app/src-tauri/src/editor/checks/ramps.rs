//! Surf ramp checks: joints between ramp pieces likely to stop a surfer dead (a ramp bug), on
//! any map, hand-built ramps included, and surf ramps (editor/ramp.rs) flat enough to stand on.
//!
//! A surf face is a side too steep to stand on (normal z under 0.7) but not a wall. Where two
//! brushes' surf faces meet, the surfer crosses from one to the other: that's a joint. A good
//! joint is the same edge on both sides, corner for corner. A bad one has a step (one face's
//! edge sits a little above or below the other face), a gap or an overlap: the player's box hits
//! the tiny ledge and loses its speed. Corners between whole units make the compiler round each
//! brush's planes a little differently, which can open such a step after compiling.

use super::scan::{at, pairs, Scan};
use super::{issue, Issue, Level};
use crate::editor::doc::{BrushId, MapDocument};
use crate::editor::math::{Plane, Vec3};
use crate::editor::ramp::WALKABLE_NZ;
use serde::Serialize;

/// Steps under this are rounding noise (the compiler's own plane epsilon is 0.01).
pub const STEP_MIN: f64 = 0.01;
/// Further apart than this isn't a joint (it's two separate ramps).
const NEAR: f64 = 4.0;
const SAME: f64 = 1e-3;
const LIST_MAX: usize = 60;

/// A surf face (brush index in the scan, face index, its plane).
struct SurfFace {
    brush: usize,
    plane: Plane,
    poly: Vec<Vec3>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Seam {
    pub brush: u64,
    pub other: u64,
    pub at: [f64; 3],
    /// How far the two faces are off each other at the joint (units).
    pub step: f64,
    /// "step": a ledge or gap between the faces; "corners": the faces are flush but the
    /// corners don't line up (a T-junction).
    pub kind: &'static str,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// Surf faces on the map.
    pub surf_faces: usize,
    /// Joints where both faces share the edge exactly.
    pub exact_joints: usize,
    pub seams: Vec<Seam>,
    /// Brushes at a surf joint with surf-face corners off whole units.
    pub off_grid: Vec<u64>,
}

fn is_surf(p: &Plane) -> bool {
    p.normal.z > 0.05 && p.normal.z < WALKABLE_NZ
}

/// Distance from a point (on the plane, near enough) to a flat polygon: 0 inside.
fn dist_to_poly(p: Vec3, poly: &[Vec3], n: Vec3) -> f64 {
    let mut inside = true;
    let mut best = f64::INFINITY;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (b - a).cross(p - a).dot(n) < 0.0 {
            inside = false;
        }
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.dot(ab).max(1e-12)).clamp(0.0, 1.0);
        best = best.min((p - (a + ab * t)).len());
    }
    if inside {
        0.0
    } else {
        best
    }
}

fn whole(x: f64) -> bool {
    (x - x.round()).abs() <= 0.01
}

/// Every joint between surf faces of different brushes, good and bad.
pub fn analyze(sc: &Scan) -> Report {
    analyze_only(sc, None)
}

/// The same, only for joints with a brush in `only` (scan indexes) when given.
pub fn analyze_only(sc: &Scan, only: Option<&std::collections::HashSet<usize>>) -> Report {
    let mut faces: Vec<SurfFace> = Vec::new();
    let mut by_brush: Vec<Vec<usize>> = vec![Vec::new(); sc.brushes.len()];
    let mut rep = Report::default();
    for (i, b) in sc.brushes.iter().enumerate() {
        if !b.blocks_players() {
            continue;
        }
        let mut off = false;
        for (f, pl) in b.planes.iter().enumerate() {
            let Some(pl) = pl else { continue };
            if !is_surf(pl) || b.polys[f].len() < 3 {
                continue;
            }
            off |= b.polys[f].iter().any(|v| !whole(v.x) || !whole(v.y) || !whole(v.z));
            by_brush[i].push(faces.len());
            faces.push(SurfFace { brush: i, plane: *pl, poly: b.polys[f].clone() });
        }
        if off {
            rep.off_grid.push(b.id.0);
        }
    }
    rep.surf_faces = faces.len();
    let mut joined = std::collections::HashSet::new();
    let pairs = match only {
        // (only round the given brushes: no need to pair up the whole map)
        Some(set) => {
            let mut v: Vec<(usize, usize)> = Vec::new();
            for &i in set {
                let b = &sc.brushes[i];
                for j in sc.near(b.bounds.min, b.bounds.max, 1.0) {
                    if j != i && !(set.contains(&j) && j < i) {
                        v.push((i.min(j), i.max(j)));
                    }
                }
            }
            v.sort_unstable();
            v.dedup();
            v
        }
        None => pairs(sc, 1.0),
    };
    for (i, j) in pairs {
        if by_brush[i].is_empty() || by_brush[j].is_empty() {
            continue;
        }
        let mut worst: Option<Seam> = None;
        let mut exact = false;
        for (x, y) in [(i, j), (j, i)] {
            for &fa in &by_brush[x] {
                for &fb in &by_brush[y] {
                    let (a, b) = (&faces[fa], &faces[fb]);
                    if a.plane.normal.dot(b.plane.normal) < 0.866 {
                        continue;
                    }
                    for e in 0..a.poly.len() {
                        let (p, q) = (a.poly[e], a.poly[(e + 1) % a.poly.len()]);
                        let (dp, dq) = (b.plane.distance(p), b.plane.distance(q));
                        if dp.abs().max(dq.abs()) > NEAR {
                            continue;
                        }
                        let mid = (p + q) * 0.5;
                        let on = b.plane.project(mid);
                        if dist_to_poly(on, &b.poly, b.plane.normal) > 2.0 {
                            continue;
                        }
                        // the same edge on the other face: an exact joint
                        let shared = (0..b.poly.len()).any(|k| {
                            let (r, s) = (b.poly[k], b.poly[(k + 1) % b.poly.len()]);
                            (r.approx_eq(p, SAME) && s.approx_eq(q, SAME)) || (r.approx_eq(q, SAME) && s.approx_eq(p, SAME))
                        });
                        if shared {
                            exact = true;
                            continue;
                        }
                        let step = dp.abs().max(dq.abs());
                        let kind = if step < STEP_MIN {
                            // flush: a joint only if the edge runs along the other face's edge
                            let along = (0..b.poly.len()).any(|k| {
                                let (r, s) = (b.poly[k], b.poly[(k + 1) % b.poly.len()]);
                                let d = (s - r).normalized();
                                let off = |v: Vec3| ((v - r) - d * (v - r).dot(d)).len();
                                off(p) < 0.05 && off(q) < 0.05
                            });
                            if !along {
                                continue;
                            }
                            "corners"
                        } else {
                            "step"
                        };
                        let s = Seam { brush: sc.brushes[x].id.0, other: sc.brushes[y].id.0, at: at(mid), step: (step * 1000.0).round() / 1000.0, kind };
                        let better = match &worst {
                            None => true,
                            Some(w) => (s.kind == "step" && w.kind != "step") || (s.kind == w.kind && s.step > w.step),
                        };
                        if better {
                            worst = Some(s);
                        }
                    }
                }
            }
        }
        match worst {
            Some(s) => rep.seams.push(s),
            None if exact => rep.exact_joints += 1,
            None => continue,
        }
        joined.insert(sc.brushes[i].id.0);
        joined.insert(sc.brushes[j].id.0);
    }
    rep.off_grid.retain(|b| joined.contains(b));
    rep
}

/// Whether the whole map is checked for surf joints: a surf map (surf_ name, or made for the
/// surf mode). Elsewhere only the Ramp tool's ramps are (steep rock and cliffs on other maps
/// aren't surfed, and their brushes meet any old way).
pub fn surf_map(doc: &MapDocument, map: &str) -> bool {
    let m = map.to_ascii_lowercase();
    m.starts_with("surf") || doc.world.get("ls_modes").is_some_and(|v| v.to_ascii_lowercase().split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|x| x == "surf"))
}

/// The Checks panel's ramp findings.
pub fn ramp_checks(sc: &Scan, map: &str, out: &mut Vec<Issue>) {
    let rep = if surf_map(sc.doc, map) {
        analyze(sc)
    } else {
        // elsewhere: only round the Ramp tool's ramps (nothing to do on a map without one)
        let ramp: std::collections::HashSet<usize> = sc
            .brushes
            .iter()
            .enumerate()
            .filter(|(_, b)| b.b.group.is_some_and(|g| sc.doc.groups.get(&g).is_some_and(|x| x.ramp.is_some())))
            .map(|(i, _)| i)
            .collect();
        if ramp.is_empty() {
            return;
        }
        let mut rep = analyze_only(sc, Some(&ramp));
        let ids: std::collections::HashSet<u64> = ramp.iter().map(|i| sc.brushes[*i].id.0).collect();
        rep.off_grid.retain(|b| ids.contains(b));
        rep
    };
    let steps: Vec<&Seam> = rep.seams.iter().filter(|s| s.kind == "step").collect();
    for s in steps.iter().take(LIST_MAX) {
        out.push(Issue {
            brush: Some(s.brush),
            at: Some(s.at),
            hint: Some(
                crate::i18n::Msg::new("editor.checks.ramps.stepHint", "Surfers crossing from brush {{brush}} to brush {{other}} hit a {{step}}-unit ledge and can stop dead (a ramp bug). Make both pieces share the same corners on whole units: the Ramp tool makes joints exact, or move the corners together with the vertex tool.")
                    .arg("brush", s.brush)
                    .arg("other", s.other)
                    .arg("step", format!("{:.3}", s.step))
                    .en(),
            ),
            ..issue(Level::Warning, "ramp-seam", crate::i18n::Msg::new("editor.checks.ramps.step", "Ramp joint with a {{step}}-unit step: surfers can get stopped here.").arg("step", format!("{:.3}", s.step)).en())
        });
    }
    if steps.len() > LIST_MAX {
        out.push(issue(Level::Warning, "ramp-seam", crate::i18n::Msg::plural("editor.checks.ramps.moreSteps", "{{count}} more ramp joint with a step.", "{{count}} more ramp joints with a step.").count(steps.len() - LIST_MAX).en()));
    }
    for s in rep.seams.iter().filter(|s| s.kind == "corners").take(LIST_MAX) {
        out.push(Issue {
            brush: Some(s.brush),
            at: Some(s.at),
            hint: Some(crate::i18n::Msg::new("editor.checks.ramps.cornersHint", "The faces are flush, so it usually surfs fine, but corners that don't meet can open a small step when the map is compiled. Sharing the corners is safest.").en()),
            ..issue(Level::Info, "ramp-corners", crate::i18n::Msg::new("editor.checks.ramps.corners", "Ramp joint whose corners don't line up.").en())
        });
    }
    for b in rep.off_grid.iter().take(LIST_MAX) {
        out.push(Issue {
            brush: Some(*b),
            hint: Some(crate::i18n::Msg::new("editor.checks.ramps.offGridHint", "The compiler works out each brush's sides from its corners; corners between whole units come out a little different on each piece, which can leave a tiny step at a joint. Snap the ramp's corners to whole units.").en()),
            ..issue(Level::Info, "ramp-off-grid", crate::i18n::Msg::new("editor.checks.ramps.offGrid", "Surf ramp corners between whole units.").en())
        });
    }
    // surf ramps (the Ramp tool's) with a part flat enough to stand on
    for (gid, g) in &sc.doc.groups {
        if g.ramp.is_none() {
            continue;
        }
        let ramp: Vec<BrushId> = sc.doc.brushes.iter().filter(|(_, b)| b.group == Some(*gid)).map(|(i, _)| *i).collect();
        for id in ramp {
            let Some(&i) = sc.index.get(&id) else { continue };
            let b = &sc.brushes[i];
            let walk = b.planes.iter().enumerate().find(|(f, p)| {
                p.is_some_and(|p| p.normal.z >= WALKABLE_NZ && p.normal.z < 0.98) && !b.polys[*f].is_empty() && !b.b.faces[*f].texture.eq_ignore_ascii_case("null")
            });
            if let Some((f, _)) = walk {
                out.push(Issue {
                    brush: Some(id.0),
                    face: Some(f),
                    at: Some(at(b.bounds.center())),
                    hint: Some(crate::i18n::Msg::new("editor.checks.ramps.walkableHint", "At 45.6 degrees or flatter a player can stand, so surfers stop there. Make the ramp steeper or bank it less at this point.").en()),
                    ..issue(Level::Warning, "ramp-walkable", crate::i18n::Msg::new("editor.checks.ramps.walkable", "Part of surf ramp \"{{name}}\" is flat enough to stand on.").arg("name", &g.name).en())
                });
                break;
            }
        }
    }
}

/// The report for a whole map (MCP and tests).
pub fn report(doc: &MapDocument) -> Report {
    analyze(&Scan::new(doc))
}
