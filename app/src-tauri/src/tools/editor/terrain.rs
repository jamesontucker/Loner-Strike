//! The terrain tool's routes (the sculpting itself is `crate::editor::terrain`):
//! - GET  /api/tools/editor/terrain: every terrain in the open map, or one (`?group=`, with its
//!   corner heights when `heights=1`): grid, textures, slopes too steep to walk, and what it costs
//!   the compiler (a live estimate against GoldSrc's limits, with what to change when it's high);
//! - GET  /api/tools/editor/terrain/estimate: the same estimate for a terrain not made yet (the
//!   Create panel's numbers while the area is dragged);
//! - POST /api/tools/editor/terrain/create, /sculpt, /paint, /settings, /import: the edits, the
//!   same commands the page sends through /cmd (each one undo step), for agents.
//!
//! The estimate's numbers come from real compiles of terrains with the app's own SDHLT 1.3.1
//! pipeline (docs/notes/Terrain.md has the runs they were fitted on).

use super::{apply, blocking, wad_dirs, Cmd, Ed, NO_DOC, NOT_UNDERSTOOD};
use crate::editor::doc::{GroupId, MapDocument};
use crate::editor::terrain::{self as tr, Shape, Terrain};
use crate::i18n::Msg;
use crate::server::Shared;
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

/// GoldSrc / SDHLT limits the terrain budget checks (bspfile.h as SDHLT 1.3.1 has them).
pub const MAX_PLANES: f64 = 32768.0;
pub const MAX_CLIPNODES: f64 = 32767.0;
pub const MAX_FACES: f64 = 65535.0;
pub const MAX_MARKSURFACES: f64 = 65535.0;
pub const MAX_LEAVES: f64 = 8192.0; // the engine's visible leaves (SDHLT's "worldleaves")
pub const MAX_BRUSHES: f64 = 32768.0;

/// How a terrain's shape turns into BSP numbers: least-squares fits on real SDHLT 1.3.1 compiles of
/// 24 terrains (16, 32 and 48 cells a side of 64 units; flat, hills, bumpy and rough; detail and world:
/// detail and world came out within 1 % of each other) with the app's own pipeline, docs/notes/Terrain.md.
/// U: distinct top planes, K: creases (edges where two tops bend), D: the creases' angles summed (degrees),
/// S: sloped pieces, P: pieces.
#[derive(Clone, Copy, Debug)]
pub struct Model {
    /// planes = a + b U + c K (hlbsp's own count after it throws unused ones away)
    pub planes: (f64, f64, f64),
    /// clipnodes = a + b S + c D (sharp, rough ground costs the most collision; a 48 x 48 rough terrain
    /// went over SDHLT's 32,767: weighted so the estimate says so, erring high on small hilly ones)
    pub clipnodes: (f64, f64, f64),
    /// faces = a + b P + c U + d K (coplanar tops merge: flat ground is a few faces)
    pub faces: (f64, f64, f64, f64),
    /// marksurfaces = a + b P + c U + d K
    pub marksurfaces: (f64, f64, f64, f64),
    /// world leaves (the engine's 8,192) = a + b P + c U + d K
    pub leaves: (f64, f64, f64, f64),
}

pub const MODEL: Model = Model {
    planes: (26.0, 6.885, -1.473),
    clipnodes: (18.0, 3.6, 0.21),
    faces: (37.3, 0.078, 1.235, 0.273),
    marksurfaces: (82.2, 0.07, 2.178, 0.108),
    leaves: (2.0, 0.013, 0.666, 0.107),
};

/// What goes into the estimate.
#[derive(Clone, Copy, Debug, Default)]
pub struct Features {
    pub pieces: f64,
    pub sloped: f64,
    pub planes: f64,
    pub creases: f64,
    pub crease_deg: f64,
    /// faces each top splits into (the compiler cuts faces over 240 texture pixels)
    pub subdivide: f64,
    pub detail: bool,
}

pub fn features(t: &Terrain, s: &Shape) -> Features {
    Features { pieces: s.pieces as f64, sloped: s.sloped as f64, planes: s.planes as f64, creases: s.creases as f64, crease_deg: s.crease_deg, subdivide: subdivide(t.meta.cell, t.meta.scale), detail: t.meta.detail }
}

/// A terrain not made yet, once it's sculpted into rolling hills like the calibration's "hills"
/// (per piece: 0.74 sloped, 0.64 distinct planes, 1.06 creases, 7.8 degrees of crease).
pub fn features_planned(cols: usize, rows: usize, cell: f64, detail: bool) -> Features {
    let p = (cols * rows * 2) as f64;
    Features { pieces: p, sloped: 0.74 * p, planes: 0.64 * p, creases: 1.06 * p, crease_deg: 7.8 * p, subdivide: subdivide(cell, 1.0), detail }
}

fn subdivide(cell: f64, scale: f64) -> f64 {
    let n = (cell / scale.max(0.05) / 240.0).ceil().max(1.0);
    n * n
}

/// The terrain's estimated BSP numbers: (id, value).
pub fn estimate(f: &Features, m: &Model) -> Vec<(&'static str, f64)> {
    let lin4 = |c: (f64, f64, f64, f64)| (c.0 + c.1 * f.pieces + c.2 * f.planes + c.3 * f.creases).max(c.0);
    let faces = lin4(m.faces) * f.subdivide;
    vec![
        ("brushes", f.pieces + f.detail as u8 as f64),
        ("planes", (m.planes.0 + m.planes.1 * f.planes + m.planes.2 * f.creases).max(m.planes.0)),
        ("clipnodes", m.clipnodes.0 + m.clipnodes.1 * f.sloped + m.clipnodes.2 * f.crease_deg),
        ("faces", faces),
        ("marksurfaces", lin4(m.marksurfaces) * f.subdivide),
        ("leaves", lin4(m.leaves)),
    ]
}

/// The rest of the map, roughly, from its brushes (for the totals): what isn't this terrain.
/// Other terrains are estimated with the terrain model (the generic one would overcount them).
fn rest_of_map(d: &MapDocument, skip: Option<GroupId>) -> Vec<(&'static str, f64)> {
    let (mut brushes, mut faces, mut sloped) = (0.0, 0.0, 0.0);
    for b in d.brushes.values() {
        if b.terrain.is_some() && b.group.is_some_and(|g| d.groups.get(&g).is_some_and(|x| x.terrain.is_some())) {
            continue;
        }
        brushes += 1.0;
        for f in &b.faces {
            faces += 1.0;
            if let Some(p) = f.plane() {
                if [p.normal.x, p.normal.y, p.normal.z].iter().filter(|c| c.abs() > 0.999).count() != 1 {
                    sloped += 1.0;
                }
            }
        }
    }
    // (a box's six faces: about half show, each costs a plane pair and its hull copies)
    let mut v = vec![("brushes", brushes), ("planes", faces * 1.5 + sloped * 4.0), ("clipnodes", faces * 1.2 + sloped * 3.0), ("faces", faces * 0.6), ("marksurfaces", faces * 0.9), ("leaves", brushes * 0.6)];
    for g in tr::list(d).into_iter().filter(|g| Some(*g) != skip) {
        if let Ok(t) = tr::read(d, g) {
            let other = estimate(&features(&t, &tr::shape(&t)), &MODEL);
            for (row, (_, x)) in v.iter_mut().zip(other) {
                row.1 += x;
            }
        }
    }
    v
}

fn limit(id: &str) -> f64 {
    match id {
        "brushes" => MAX_BRUSHES,
        "planes" => MAX_PLANES,
        "clipnodes" => MAX_CLIPNODES,
        "faces" => MAX_FACES,
        "marksurfaces" => MAX_MARKSURFACES,
        _ => MAX_LEAVES,
    }
}

fn name_of(id: &str) -> Msg {
    match id {
        "brushes" => Msg::new("tools.editor.terrain.brushes", "Brushes"),
        "planes" => Msg::new("tools.editor.terrain.planes", "Planes"),
        "clipnodes" => Msg::new("tools.editor.terrain.clipnodes", "Clipnodes (collision)"),
        "faces" => Msg::new("tools.editor.terrain.faces", "Faces"),
        "marksurfaces" => Msg::new("tools.editor.terrain.marksurfaces", "Marksurfaces"),
        _ => Msg::new("tools.editor.terrain.leaves", "Leaves (visibility)"),
    }
}

/// The budget rows for a terrain (its own estimate, the rest of the map, the total against the
/// limit), the worst share, and what to change when it's high.
pub fn budget(d: &MapDocument, skip: Option<GroupId>, f: &Features, cell: f64, area: (f64, f64)) -> Value {
    let mine = estimate(f, &MODEL);
    let rest = rest_of_map(d, skip);
    let mut rows = Vec::new();
    let mut worst: f64 = 0.0;
    for ((id, t), (_, r)) in mine.iter().zip(&rest) {
        let max = limit(id);
        let total = t + r;
        let pct = total / max * 100.0;
        worst = worst.max(pct);
        let mut v = json!({"id": id, "terrain": t.round(), "rest": r.round(), "total": total.round(), "max": max, "pct": (pct * 10.0).round() / 10.0,
            "status": if pct > 90.0 { "red" } else if pct > 75.0 { "yellow" } else { "green" }, "exact": *id == "brushes"});
        name_of(id).put(&mut v, "name");
        rows.push(v);
    }
    let mut out = json!({"rows": rows, "worstPct": (worst * 10.0).round() / 10.0, "status": if worst > 90.0 { "red" } else if worst > 75.0 { "yellow" } else { "green" }});
    Msg::new("tools.editor.terrain.estimateBasis", "An estimate from the terrain's shape, fitted on real compiles; Compile shows the real numbers.").put(&mut out, "basis");
    if worst > 75.0 {
        // what a bigger cell size would give (a quarter of the pieces), and how much area fits
        let bigger = (cell * 2.0).min(tr::MAX_CELL);
        let scale = (cell / bigger).powi(2);
        // (a quarter of the pieces; each keeps about the same bend, so the crease angles add up the same per crease)
        let f2 = Features { pieces: f.pieces * scale, sloped: f.sloped * scale, planes: f.planes * scale, creases: f.creases * scale, crease_deg: f.crease_deg * scale, subdivide: subdivide(bigger, 1.0), detail: f.detail };
        let w2 = estimate(&f2, &MODEL).iter().zip(&rest).map(|((id, t), (_, r))| (t + r) / limit(id) * 100.0).fold(0.0, f64::max);
        // the share of the area that stays under 75 % (each limit, the tightest one)
        let fit = mine
            .iter()
            .zip(&rest)
            .filter(|((_, t), _)| *t > 0.0)
            .map(|((id, t), (_, r))| ((limit(id) * 0.75 - r) / t).clamp(0.0, 1.0))
            .fold(1.0, f64::min);
        let side = fit.sqrt();
        let mut s = json!({"cell": bigger, "cellPct": (w2 * 10.0).round() / 10.0, "areaShare": (fit * 100.0).round(), "area": [(area.0 * side / cell).floor() * cell, (area.1 * side / cell).floor() * cell]});
        Msg::new("tools.editor.terrain.suggest", "Close to what the map can hold. Use {{cell}}-unit cells (about {{pct}}% of the tightest limit) or a smaller area (about {{w}} by {{h}} units fits).")
            .arg("cell", bigger)
            .arg("pct", (w2).round())
            .arg("w", s["area"][0].as_f64().unwrap_or(0.0))
            .arg("h", s["area"][1].as_f64().unwrap_or(0.0))
            .put(&mut s, "text");
        out["suggest"] = s;
    }
    out
}

/// One terrain as data: its settings, place, heights (when asked), walkable slopes and budget.
pub fn terrain_json(d: &MapDocument, t: &Terrain, heights: bool) -> Value {
    let s = tr::shape(t);
    let present: Vec<f64> = (0..t.heights.len()).map(|i| t.heights[i]).collect();
    let (lo, hi) = present.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), h| (a.min(*h), b.max(*h)));
    let steep = t.steep(&t.heights);
    let (w, h) = t.size();
    let f = features(t, &s);
    let mut v = json!({
        "group": t.group.0,
        "name": t.name,
        "cell": t.meta.cell,
        "cols": t.cols(),
        "rows": t.rows(),
        "origin": [t.origin.0, t.origin.1],
        "size": [w, h],
        "bottom": t.bottom,
        "low": lo,
        "high": hi,
        "detail": t.meta.detail,
        "rules": t.meta.rules,
        "side": t.meta.side,
        "autoPaint": t.meta.auto_paint,
        "cliffs": t.meta.cliffs,
        "scale": t.meta.scale,
        "pieces": s.pieces,
        "holes": s.holes,
        "sloped": s.sloped,
        "seal": t.seal.map(|b| b.0),
        "entity": t.entity.map(|e| e.0),
        "changed": t.changed.iter().map(|b| b.0).collect::<Vec<_>>(),
        "outOfStep": t.out_of_step.len(),
        "steep": {"count": steep.len(), "share": if s.pieces > 0 { (steep.len() as f64 / s.pieces as f64 * 1000.0).round() / 10.0 } else { 0.0 },
                  "brushes": steep.iter().filter_map(|i| t.tris[*i].map(|b| b.0)).take(4000).collect::<Vec<_>>(), "limitDeg": tr::walk_limit_deg(), "limitNormalZ": tr::WALK_NZ},
        "budget": budget(d, Some(t.group), &f, t.meta.cell, (w, h)),
    });
    if heights {
        v["heights"] = json!(t.heights);
        v["holeTris"] = json!((0..t.tris.len()).filter(|i| t.tris[*i].is_none()).collect::<Vec<_>>());
    }
    if !t.changed.is_empty() {
        Msg::plural("tools.editor.terrain.changedNote", "{{count}} piece was changed by other tools (moved, turned or reshaped on its own), so the terrain leaves it as it is and treats its cell as a hole.", "{{count}} pieces were changed by other tools (moved, turned or reshaped on their own), so the terrain leaves them as they are and treats their cells as holes.")
            .count(t.changed.len())
            .put(&mut v, "note");
    }
    v
}

#[derive(Deserialize)]
struct ReadQ {
    group: Option<u64>,
    #[serde(default)]
    heights: Option<u8>,
}

async fn api_read(Extension(ed): Extension<Ed>, Query(q): Query<ReadQ>) -> Response {
    blocking(move || {
        let g = ed.lock();
        let s = g.as_ref().ok_or(NO_DOC)?;
        let d = &s.doc;
        match q.group {
            Some(id) => {
                let t = tr::read(d, GroupId(id))?;
                Ok(terrain_json(d, &t, q.heights == Some(1)))
            }
            None => {
                let all: Vec<Value> = tr::list(d).into_iter().filter_map(|g| tr::read(d, g).ok()).map(|t| terrain_json(d, &t, false)).collect();
                let mut v = json!({"terrains": all, "walkLimitDeg": tr::walk_limit_deg(), "defaults": {"rules": tr::default_rules(), "side": tr::DEFAULT_SIDE, "depth": tr::default_depth()}});
                v["cellSizes"] = json!([32, 64, 128, 256]);
                Ok(v)
            }
        }
    })
    .await
}

#[derive(Deserialize)]
struct EstimateQ {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    cell: f64,
    #[serde(default)]
    detail: Option<u8>,
}

async fn api_estimate(Extension(ed): Extension<Ed>, Query(q): Query<EstimateQ>) -> Response {
    blocking(move || {
        let spec = tr::CreateSpec { min: [q.x0, q.y0], max: [q.x1, q.y1], cell: q.cell, height: 0.0, depth: tr::default_depth(), detail: q.detail != Some(0), name: None, rules: None, side: None, heights: None };
        let (origin, cols, rows) = tr::grid_of(&spec)?;
        let g = ed.lock();
        let s = g.as_ref().ok_or(NO_DOC)?;
        let f = features_planned(cols, rows, q.cell, spec.detail);
        let (w, h) = (cols as f64 * q.cell, rows as f64 * q.cell);
        Ok(json!({"origin": [origin.0, origin.1], "cols": cols, "rows": rows, "size": [w, h], "brushes": cols * rows * 2 + spec.detail as usize,
                  "budget": budget(&s.doc, None, &f, q.cell, (w, h))}))
    })
    .await
}

/// An edit for agents: the body is the command's own fields (as /cmd takes them, without `op`).
async fn edit(st: Shared, ed: Ed, h: HeaderMap, op: &'static str, mut body: Value) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return super::forbidden();
    }
    if !body.is_object() {
        return super::bad(NOT_UNDERSTOOD);
    }
    body["op"] = json!(op);
    let cmd: Cmd = match serde_json::from_value(body) {
        Ok(c) => c,
        Err(e) => return super::bad(format!("{NOT_UNDERSTOOD} ({e})")),
    };
    let dirs = wad_dirs(&st);
    blocking(move || {
        let mut g = ed.lock();
        let s = g.as_mut().ok_or(NO_DOC)?;
        Ok(apply(s, cmd, &dirs))
    })
    .await
}

async fn api_create(State(st): State<Shared>, Extension(ed): Extension<Ed>, h: HeaderMap, Json(body): Json<Value>) -> Response {
    edit(st, ed, h, "terrain_create", body).await
}
async fn api_sculpt(State(st): State<Shared>, Extension(ed): Extension<Ed>, h: HeaderMap, Json(body): Json<Value>) -> Response {
    edit(st, ed, h, "terrain_sculpt", body).await
}
async fn api_paint(State(st): State<Shared>, Extension(ed): Extension<Ed>, h: HeaderMap, Json(body): Json<Value>) -> Response {
    edit(st, ed, h, "terrain_paint", body).await
}
async fn api_settings(State(st): State<Shared>, Extension(ed): Extension<Ed>, h: HeaderMap, Json(body): Json<Value>) -> Response {
    edit(st, ed, h, "terrain_settings", body).await
}
async fn api_import(State(st): State<Shared>, Extension(ed): Extension<Ed>, h: HeaderMap, Json(body): Json<Value>) -> Response {
    edit(st, ed, h, "terrain_import", body).await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/editor/terrain", get(api_read))
        .route("/api/tools/editor/terrain/estimate", get(api_estimate))
        .route("/api/tools/editor/terrain/create", post(api_create).layer(axum::extract::DefaultBodyLimit::max(40 << 20)))
        .route("/api/tools/editor/terrain/sculpt", post(api_sculpt))
        .route("/api/tools/editor/terrain/paint", post(api_paint))
        .route("/api/tools/editor/terrain/settings", post(api_settings))
        .route("/api/tools/editor/terrain/import", post(api_import).layer(axum::extract::DefaultBodyLimit::max(40 << 20)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(pieces: f64, sloped: f64, planes: f64, creases: f64, crease_deg: f64) -> Features {
        Features { pieces, sloped, planes, creases, crease_deg, subdivide: 1.0, detail: true }
    }
    fn get(v: &[(&str, f64)], id: &str) -> f64 {
        v.iter().find(|(k, _)| *k == id).unwrap().1
    }

    /// The model against SDHLT's own numbers for some of the compiles it was fitted on
    /// (docs/notes/Terrain.md): never more than 35 % under (it errs high, up to half again on small
    /// hilly terrains' collision, 1.6x on 16 x 16 hills), and a terrain that went over a limit is red.
    #[test]
    fn the_estimate_follows_real_compiles() {
        // (features, planes, clipnodes, faces, marksurfaces, worldleaves) from the calibration run
        for (feat, real) in [
            (f(2048.0, 1507.0, 1316.0, 2163.0, 15945.0), [5442.0, 6730.0, 2517.0, 3443.0, 1149.0]),
            (f(2048.0, 2047.0, 1979.0, 2944.0, 39184.0), [9990.0, 15948.0, 3426.0, 4749.0, 1582.0]),
            (f(4608.0, 4493.0, 2719.0, 5841.0, 14855.0), [10127.0, 21017.0, 5370.0, 6957.0, 2465.0]),
            (f(512.0, 468.0, 436.0, 659.0, 9312.0), [1870.0, 2282.0, 824.0, 1237.0, 360.0]),
        ] {
            let e = estimate(&feat, &MODEL);
            for (id, want) in ["planes", "clipnodes", "faces", "marksurfaces", "leaves"].iter().zip(real) {
                let got = get(&e, id);
                assert!(got / want > 0.65 && got / want < 1.7, "{id}: {got} vs {want}");
            }
        }
        // 48 x 48 rough went over 32,767 clipnodes: the estimate says so
        let rough = estimate(&f(4608.0, 4597.0, 4430.0, 6657.0, 88043.0), &MODEL);
        assert!(get(&rough, "clipnodes") > MAX_CLIPNODES);
        // flat ground costs next to nothing
        let flat = estimate(&f(4608.0, 0.0, 1.0, 0.0, 0.0), &MODEL);
        assert!(get(&flat, "clipnodes") < 100.0 && get(&flat, "planes") < 100.0);
    }

    #[test]
    fn a_too_big_terrain_is_red_with_a_suggestion() {
        let d = MapDocument::new();
        let fp = features_planned(128, 128, 32.0, true);
        let b = budget(&d, None, &fp, 32.0, (4096.0, 4096.0));
        assert_eq!(b["status"], "red");
        let s = &b["suggest"];
        assert_eq!(s["cell"], 64.0);
        assert!(s["text"].as_str().unwrap().contains("64-unit cells"));
        assert!(s["area"][0].as_f64().unwrap() < 4096.0);
        let ok = budget(&d, None, &features_planned(16, 16, 64.0, true), 64.0, (1024.0, 1024.0));
        assert_eq!(ok["status"], "green");
        assert!(ok.get("suggest").is_none());
    }
}
