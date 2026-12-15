//! Surf ramps in the editor (editor/ramp.rs makes them): the Ramp tool's live preview, the
//! ramps on the open map, and making or editing one. A child of tools/editor.rs so it shares
//! the open session; its own routes:
//!   GET  /api/tools/editor/ramps                    every ramp: its settings, whether its
//!                                                   brushes still match them, its cost, joints
//!   GET  /api/tools/editor/ramp/preview?spec=&group= what a ramp with these settings would be
//!                                                   (nothing changes): faces, cost, the map's
//!                                                   budget with it, suggestions
//!   POST /api/tools/editor/ramp                      {op: add|edit|keep_brushes, spec, name,
//!                                                   group, replace_hand_edits}: one undo step

use super::{blocking, forbidden, wad_dirs, Ed, Session, NO_DOC};
use crate::editor::checks::ramps as seams;
use crate::editor::doc::{GroupId, MapDocument};
use crate::editor::geom::brush_polygons;
use crate::editor::ramp::{self, Built, RampSpec, State as RampState};
use crate::i18n::Msg;
use crate::server::Shared;
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

/// The engine's and compilers' limits the budget measures against (bspfile.h; SDHLT's brushes).
pub const LIMIT_BRUSHES: usize = 32768;
pub const LIMIT_FACES: usize = 65535;
pub const LIMIT_CLIPNODES: usize = 32767;
pub const LIMIT_PLANES: usize = 32768;

fn p3(v: crate::editor::math::Vec3) -> Value {
    let r = |x: f64| (x * 1000.0).round() / 1000.0;
    json!([r(v.x), r(v.y), r(v.z)])
}

/// A ramp made, for the page: every piece's faces as polygons, with what each face is.
fn built_json(b: &Built) -> Value {
    let pieces: Vec<Value> = b
        .pieces
        .iter()
        .map(|p| {
            let faces: Vec<Value> = brush_polygons(&p.brush)
                .into_iter()
                .zip(&p.roles)
                .zip(&p.brush.faces)
                .filter(|((poly, _), _)| poly.len() >= 3)
                .map(|((poly, role), f)| json!({"role": role, "texture": f.texture, "points": poly.into_iter().map(p3).collect::<Vec<_>>()}))
                .collect();
            json!({"kind": p.kind, "faces": faces})
        })
        .collect();
    let (lo, hi) = b.angle_range;
    json!({
        "pieces": pieces,
        "joints": b.joints,
        "angle": [(lo * 10.0).round() / 10.0, (hi * 10.0).round() / 10.0],
        "walkable": b.steepest_walk >= ramp::WALKABLE_NZ,
        "rounding": (b.rounding * 100.0).round() / 100.0,
        "notes": b.notes,
        "path": b.path.iter().map(|p| p3(*p)).collect::<Vec<_>>(),
        "length": b.length.round(),
        "cost": ramp::cost(b),
    })
}

/// The map's cost without one ramp (being edited), in the same terms as a ramp's.
fn map_cost(d: &MapDocument, without: Option<GroupId>) -> (usize, usize, usize) {
    let (mut brushes, mut faces, mut clip) = (0, 0, 0);
    for b in d.brushes.values().filter(|b| without.is_none() || b.group != without) {
        brushes += 1;
        faces += b.faces.len();
        let sloped = b.faces.iter().filter_map(|f| f.plane()).filter(|p| [p.normal.x, p.normal.y, p.normal.z].iter().all(|c| c.abs() < 0.999)).count();
        clip += 3 * (b.faces.len() + sloped);
    }
    (brushes, faces, clip)
}

fn bar(name: &str, ramp: usize, rest: usize, max: usize) -> Value {
    let used = ramp + rest;
    let pct = used as f64 / max as f64 * 100.0;
    json!({"name": name, "ramp": ramp, "map": used, "max": max, "percent": (pct * 10.0).round() / 10.0,
        "status": if pct > 90.0 { "red" } else if pct >= 75.0 { "yellow" } else { "green" }})
}

/// The live budget: what the ramp costs and where the map stands with it, plus what to change.
fn budget(d: &MapDocument, spec: &RampSpec, b: &Built, editing: Option<GroupId>) -> Value {
    let c = ramp::cost(b);
    let (mb, mf, mc) = map_cost(d, editing);
    let bars = vec![
        bar("brushes", c.brushes, mb, LIMIT_BRUSHES),
        bar("faces", c.faces, mf, LIMIT_FACES),
        bar("clipnodes", c.clipnodes, mc, LIMIT_CLIPNODES),
    ];
    let mut tips: Vec<String> = Vec::new();
    let ramp_pieces = b.pieces.iter().filter(|p| p.kind == ramp::PieceKind::Ramp).count();
    let total_clip = c.clipnodes + mc;
    if (total_clip as f64) > 0.75 * LIMIT_CLIPNODES as f64 || c.clipnodes > 6000 {
        if spec.segments > 4 {
            let fewer = (spec.segments * 2 / 3).max(2);
            if let Ok(b2) = ramp::build(&RampSpec { segments: fewer, ..spec.clone() }) {
                let saved = c.clipnodes.saturating_sub(ramp::cost(&b2).clipnodes);
                tips.push(Msg::new("tools.editor.ramp.tipFewer", "{{n}} pieces per curve instead of {{now}} saves about {{saved}} clip nodes; curves look a little more angular.").arg("n", fewer).arg("now", spec.segments).arg("saved", saved).en());
            }
        }
    }
    if spec.clip {
        let clips = b.pieces.iter().filter(|p| p.kind == ramp::PieceKind::Clip).count();
        tips.push(Msg::new("tools.editor.ramp.tipClip", "The clip layer adds {{n}} brushes. Players already slide cleanly on this ramp's exact joints; keep the layer for a ramp you'll decorate by hand.").arg("n", clips).en());
    }
    if spec.angle < 50.0 && spec.points.iter().any(|p| p.bank.abs() > 0.0) {
        tips.push(Msg::new("tools.editor.ramp.tipBank", "Banking makes one face flatter: at under 50 degrees a banked ramp gets close to walkable (45.6).").en());
    }
    if ramp_pieces > 48 {
        tips.push(Msg::new("tools.editor.ramp.tipLong", "This ramp is {{n}} pieces. Two shorter ramps with a gap to jump are easier to change later.").arg("n", ramp_pieces).en());
    }
    json!({"bars": bars, "tips": tips, "basis": Msg::new("tools.editor.ramp.budgetBasis", "An estimate from each brush's sides (sloped ones cost more); compile for exact numbers.").en()})
}

/// One ramp on the map, for the list.
fn ramp_json(d: &MapDocument, gid: GroupId, rep: &seams::Report) -> Option<Value> {
    let (spec, state) = ramp::ramp_state(d, gid)?;
    let ids: Vec<u64> = ramp::ramp_brushes(d, gid).into_iter().map(|(i, _)| i.0).collect();
    let state_s = match state {
        RampState::Same => json!("same"),
        RampState::Moved(_) => json!("moved"),
        RampState::Changed => json!("changed"),
    };
    let built = ramp::build(&spec).ok();
    let mine = |b: u64| ids.contains(&b);
    let near: Vec<&seams::Seam> = rep.seams.iter().filter(|s| mine(s.brush) || mine(s.other)).collect();
    let g = &d.groups[&gid];
    Some(json!({
        "group": gid.0,
        "name": g.name,
        "spec": spec,
        "state": state_s,
        "brushes": ids,
        "cost": built.as_ref().map(ramp::cost),
        "angle": built.as_ref().map(|b| [(b.angle_range.0 * 10.0).round() / 10.0, (b.angle_range.1 * 10.0).round() / 10.0]),
        "joints": built.as_ref().map(|b| b.joints),
        "length": built.as_ref().map(|b| b.length.round()),
        "notes": built.as_ref().map(|b| b.notes.clone()).unwrap_or_default(),
        "seams": near,
    }))
}

fn list(s: &Session) -> Value {
    let d = &s.doc;
    let rep = seams::report(d);
    let ramps: Vec<Value> = d.groups.iter().filter(|(_, g)| g.ramp.is_some()).filter_map(|(id, _)| ramp_json(d, *id, &rep)).collect();
    json!({"ramps": ramps, "surfFaces": rep.surf_faces, "exactJoints": rep.exact_joints, "seams": rep.seams, "offGrid": rep.off_grid, "revision": d.revision})
}

async fn api_ramps(Extension(ed): Extension<Ed>) -> Response {
    blocking(move || {
        let g = ed.lock();
        let s = g.as_ref().ok_or(NO_DOC)?;
        Ok(list(s))
    })
    .await
}

#[derive(Deserialize)]
struct PreviewQ {
    spec: String,
    group: Option<u64>,
}

async fn api_preview(Extension(ed): Extension<Ed>, Query(q): Query<PreviewQ>) -> Response {
    blocking(move || {
        let spec: RampSpec = serde_json::from_str(&q.spec).map_err(|_| Msg::new("tools.editor.ramp.badSpec", "Those ramp settings weren't understood.").en())?;
        // (built off the lock: a long ramp takes a moment)
        let built = ramp::build(&spec);
        let g = ed.lock();
        let s = g.as_ref().ok_or(NO_DOC)?;
        let editing = q.group.map(GroupId).filter(|g| s.doc.groups.get(g).is_some_and(|x| x.ramp.is_some()));
        Ok(match built {
            Ok(b) => {
                let mut v = built_json(&b);
                v["budget"] = budget(&s.doc, &spec, &b, editing);
                v
            }
            Err(e) => json!({"error": e}),
        })
    })
    .await
}

#[derive(Deserialize)]
struct RampReq {
    /// add, edit or keep_brushes
    op: String,
    spec: Option<RampSpec>,
    name: Option<String>,
    group: Option<u64>,
    #[serde(default)]
    replace_hand_edits: bool,
}

fn run(s: &mut Session, req: RampReq) -> Result<Value, String> {
    let need_spec = || req.spec.clone().ok_or_else(|| Msg::new("tools.editor.ramp.needSpec", "Give the ramp's settings (spec).").en());
    let need_group = || req.group.map(GroupId).ok_or_else(|| Msg::new("tools.editor.ramp.needGroup", "Say which ramp (its group id, from the ramps list).").en());
    match req.op.as_str() {
        "add" => {
            let (gid, ids) = ramp::cmd_add_ramp(&mut s.doc, &mut s.history, &need_spec()?, req.name.as_deref().unwrap_or(""))?;
            Ok(json!({"group": gid.0, "created": {"brushes": ids.iter().map(|i| i.0).collect::<Vec<_>>(), "entities": []}}))
        }
        "edit" => {
            let gid = need_group()?;
            let ids = ramp::cmd_edit_ramp(&mut s.doc, &mut s.history, gid, &need_spec()?, req.replace_hand_edits, req.name.as_deref())?;
            Ok(json!({"group": gid.0, "created": {"brushes": ids.iter().map(|i| i.0).collect::<Vec<_>>(), "entities": []}}))
        }
        "keep_brushes" => {
            let gid = need_group()?;
            ramp::cmd_unramp(&mut s.doc, &mut s.history, gid)?;
            Ok(json!({"group": gid.0}))
        }
        _ => Err(Msg::new("tools.editor.ramp.badOp", "op is add, edit or keep_brushes.").en()),
    }
}

async fn api_ramp(State(st): State<Shared>, Extension(ed): Extension<Ed>, h: HeaderMap, Json(req): Json<RampReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let dirs = wad_dirs(&st);
    blocking(move || {
        let mut g = ed.lock();
        let s = g.as_mut().ok_or(NO_DOC)?;
        s.drag = None;
        let before = s.doc.revision;
        let r = run(s, req);
        s.learn_textures(&dirs);
        s.track();
        Ok(match r {
            Ok(mut v) => {
                v["changed"] = json!(s.doc.revision != before);
                v["docChanged"] = json!(true);
                v["state"] = s.state();
                if s.doc.revision != before {
                    v["changes"] = super::changes_json(s, before).unwrap_or(Value::Null);
                }
                v
            }
            Err(e) => json!({"error": e, "state": s.state()}),
        })
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/editor/ramps", get(api_ramps))
        .route("/api/tools/editor/ramp/preview", get(api_preview))
        .route("/api/tools/editor/ramp", post(api_ramp))
}
