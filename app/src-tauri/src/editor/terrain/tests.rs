//! Terrain: geometry validity, the sculpt math, undo/redo, and the .map and project round trips.

use super::*;
use crate::editor::doc::MapDocument;
use crate::editor::geom::{brush_polygons, validate};
use crate::editor::history::{History, Tx};
use crate::editor::mapfile::{read_map, write_map, WriteOptions};

fn spec(cols: f64, rows: f64, cell: f64, detail: bool) -> CreateSpec {
    CreateSpec { min: [-cols * cell / 2.0, -rows * cell / 2.0], max: [cols * cell / 2.0, rows * cell / 2.0], cell, height: 0.0, depth: 128.0, detail, name: Some("Hills".into()), rules: None, side: None, heights: None }
}

fn make(d: &mut MapDocument, h: &mut History, s: &CreateSpec) -> GroupId {
    let mut tx = Tx::new(d, "Create terrain");
    let g = create(&mut tx, s).unwrap();
    assert!(tx.commit(h));
    g
}

fn sculpt(d: &mut MapDocument, h: &mut History, g: GroupId, s: &Stroke, key: Option<&str>, state: Option<StrokeState>) -> (StrokeState, EditReport) {
    let mut st = state.unwrap_or_else(|| StrokeState::new(read(d, g).unwrap()));
    st.apply(s);
    let mut tx = Tx::new(d, "Sculpt");
    if let Some(k) = key {
        tx = tx.merge_key(k);
    }
    let rep = write_stroke(&mut tx, &st);
    tx.commit(h);
    (st, rep)
}

fn stroke(tool: Tool, dabs: &[[f64; 2]], radius: f64, strength: f64) -> Stroke {
    Stroke { tool, dabs: dabs.to_vec(), radius, strength, falloff: 0.5, height: None, seed: 7, whole: false }
}

/// Every piece is a valid convex prism, and every edge two pieces share has the same two ends
/// in both (no cracks).
fn assert_sound(d: &MapDocument, g: GroupId) {
    let t = read(d, g).unwrap();
    assert!(t.changed.is_empty(), "changed {:?}", t.changed);
    assert!(t.out_of_step.is_empty());
    let mut edges: HashMap<((i64, i64), (i64, i64)), Vec<(i64, i64)>> = HashMap::new();
    for id in t.tris.iter().flatten().chain(t.seal.iter()) {
        let b = &d.brushes[id];
        assert!(validate(b).is_empty(), "brush {id:?}: {:?}", validate(b));
        // convex: every corner is on or behind every face's plane
        let vs = brush_vertices(b);
        for f in &b.faces {
            let p = f.plane().unwrap();
            assert!(vs.iter().all(|v| p.distance(*v) < 1e-6), "not convex");
        }
        // no face bent: each face is one polygon on its plane (by construction), and a top is a triangle
        assert!(brush_polygons(b).iter().all(|poly| poly.len() >= 3));
    }
    for i in 0..t.tris.len() {
        if t.tris[i].is_none() {
            continue;
        }
        let (c, r, tri) = t.tri_at(i);
        let p = t.tri_points(&t.heights, c, r, tri);
        for k in 0..3 {
            let (a, b) = (p[k], p[(k + 1) % 3]);
            let ka = (key(a.x), key(a.y));
            let kb = (key(b.x), key(b.y));
            let (lo, hi) = if ka < kb { ((ka, key(a.z)), (kb, key(b.z))) } else { ((kb, key(b.z)), (ka, key(a.z))) };
            edges.entry((lo.0, hi.0)).or_default().push((lo.1, hi.1));
        }
    }
    for (e, zs) in edges {
        assert!(zs.windows(2).all(|w| w[0] == w[1]), "crack at {e:?}: {zs:?}");
    }
    // and the brushes' own top corners say the same as the grid
    for id in t.tris.iter().flatten() {
        let (_, top) = prism_corners(&d.brushes[id]).unwrap();
        for v in top {
            let c = ((v.x - t.origin.0) / t.meta.cell).round() as usize;
            let r = ((v.y - t.origin.1) / t.meta.cell).round() as usize;
            assert_eq!(v.z, t.heights[t.vidx(c, r)]);
        }
    }
}

#[test]
fn a_new_terrain_is_whole_valid_prisms() {
    for detail in [false, true] {
        let mut d = MapDocument::new();
        let mut h = History::default();
        let g = make(&mut d, &mut h, &spec(6.0, 4.0, 64.0, detail));
        let t = read(&d, g).unwrap();
        assert_eq!((t.cols(), t.rows()), (6, 4));
        assert_eq!(t.tris.iter().flatten().count(), 48);
        assert_eq!(t.seal.is_some(), detail);
        assert_eq!(t.entity.is_some(), detail);
        assert_eq!(d.brushes.len(), 48 + detail as usize);
        // the default textures' stock WADs came into the map's list, once each
        assert_eq!(d.world.wad_names(), vec!["de_aztec.wad", "de_airstrip.wad"]);
        assert_eq!(t.origin, (-192.0, -128.0));
        assert_eq!(t.bottom, -128.0);
        assert!(t.heights.iter().all(|z| *z == 0.0));
        // one terrain: every piece in its group, detail ones in the func_detail
        assert!(d.brushes.values().all(|b| b.group == Some(g)));
        if detail {
            let e = &d.entities[&t.entity.unwrap()];
            assert_eq!(e.classname(), "func_detail");
            assert_eq!(e.get("zhlt_chopdown"), Some("1"));
            assert!(d.brushes[&t.seal.unwrap()].entity.is_none(), "the floor under it is world (it seals)");
        }
        assert_sound(&d, g);
        // flat ground: grass everywhere, aligned from above (one alignment for every top)
        for id in t.tris.iter().flatten() {
            let top = &d.brushes[id].faces[0];
            assert_eq!(top.texture, "AzGrass");
            assert_eq!((top.align.u_axis, top.align.v_axis, top.align.u_offset, top.align.v_offset), (Vec3::X, -Vec3::Y, 0.0, 0.0));
        }
    }
}

#[test]
fn bad_specs_are_refused_with_reasons() {
    let mut d = MapDocument::new();
    let mut tx = Tx::new(&mut d, "x");
    let mut s = spec(4.0, 4.0, 64.0, true);
    s.cell = 10.0;
    assert!(create(&mut tx, &s).unwrap_err().contains("cell size"));
    let mut s = spec(4.0, 4.0, 64.0, true);
    s.max = [5000.0, 0.0];
    assert!(create(&mut tx, &s).unwrap_err().contains("edge of the world"));
    let mut s = spec(4.0, 4.0, 64.0, true);
    s.rules = Some(vec![SlopeRule { texture: "two words".into(), up_to: 10.0 }]);
    assert!(create(&mut tx, &s).unwrap_err().contains("texture"));
    let mut s = spec(4.0, 4.0, 16.0, true);
    s.max = [4000.0, 4000.0];
    s.min = [-4000.0, -4000.0];
    s.cell = 16.0;
    assert!(create(&mut tx, &s).is_err(), "500 cells a side");
    tx.rollback();
    assert!(d.brushes.is_empty() && d.groups.is_empty());
}

#[test]
fn falloff_is_full_inside_and_zero_at_the_edge() {
    assert_eq!(falloff_weight(0.0, 100.0, 0.5), 1.0);
    assert_eq!(falloff_weight(49.0, 100.0, 0.5), 1.0);
    assert!((falloff_weight(75.0, 100.0, 0.5) - 0.5).abs() < 1e-9);
    assert_eq!(falloff_weight(100.0, 100.0, 0.5), 0.0);
    assert_eq!(falloff_weight(99.0, 100.0, 0.0), 1.0, "hard edge");
    let soft: Vec<f64> = (0..10).map(|i| falloff_weight(i as f64 * 10.0, 100.0, 1.0)).collect();
    assert!(soft.windows(2).all(|w| w[0] >= w[1]), "never grows outward");
}

#[test]
fn raise_and_lower_are_round_hills_without_cracks() {
    let mut d = MapDocument::new();
    let mut h = History::default();
    let g = make(&mut d, &mut h, &spec(16.0, 16.0, 64.0, true));
    let s = stroke(Tool::Raise, &[[0.0, 0.0]; 12], 300.0, 1.0);
    let (_, rep) = sculpt(&mut d, &mut h, g, &s, None, None);
    let t = read(&d, g).unwrap();
    let mid = t.heights[t.vidx(8, 8)];
    assert_eq!(mid, 12.0 * RAISE_STEP, "full strength in the middle, 12 dabs");
    assert!(rep.pieces > 0 && rep.clamped == 0);
    // round: the same distance out gives the same height, and it falls off outward
    assert_eq!(t.heights[t.vidx(10, 8)], t.heights[t.vidx(8, 10)]);
    assert_eq!(t.heights[t.vidx(6, 8)], t.heights[t.vidx(8, 6)]);
    assert!(t.heights[t.vidx(11, 8)] < t.heights[t.vidx(10, 8)]);
    assert_eq!(t.heights[t.vidx(0, 0)], 0.0, "outside the brush");
    assert!(t.heights.iter().all(|z| z.fract() == 0.0), "whole units");
    assert_sound(&d, g);
    // lower past the bottom: held at the bottom + 8
    let s = stroke(Tool::Lower, &[[400.0, 400.0]; 200], 200.0, 1.0);
    let (_, rep) = sculpt(&mut d, &mut h, g, &s, None, None);
    let t = read(&d, g).unwrap();
    assert_eq!(t.heights[t.vidx(14, 14)], t.bottom + MIN_THICKNESS);
    assert!(rep.clamped > 0 || t.heights.iter().any(|z| *z == t.bottom + MIN_THICKNESS));
    assert_sound(&d, g);
}

#[test]
fn flatten_smooth_noise_and_walkable() {
    let mut d = MapDocument::new();
    let mut h = History::default();
    let g = make(&mut d, &mut h, &spec(16.0, 16.0, 64.0, false));
    // a sharp spike
    sculpt(&mut d, &mut h, g, &stroke(Tool::Raise, &[[0.0, 0.0]; 30], 100.0, 1.0), None, None);
    let t = read(&d, g).unwrap();
    assert!(!t.steep(&t.heights).is_empty(), "a spike is too steep to walk");
    let peak = t.heights[t.vidx(8, 8)];
    // smoothing brings the peak down and its foot up, keeping roughly the volume
    let (_, _) = sculpt(&mut d, &mut h, g, &stroke(Tool::Smooth, &[[0.0, 0.0]; 6], 400.0, 1.0), None, None);
    let s1 = read(&d, g).unwrap();
    assert!(s1.heights[s1.vidx(8, 8)] < peak);
    assert!(s1.heights[s1.vidx(10, 8)] >= t.heights[t.vidx(10, 8)]);
    assert_sound(&d, g);
    // walkable: nothing too steep left in reach
    let (_, rep) = sculpt(&mut d, &mut h, g, &Stroke { whole: true, ..stroke(Tool::Walkable, &[], 64.0, 1.0) }, None, None);
    assert_eq!(rep.steep, 0, "every face walkable after the walkable tool");
    let w = read(&d, g).unwrap();
    assert!(w.steep(&w.heights).is_empty());
    assert_sound(&d, g);
    // flatten to a height, at full strength inside the core
    let mut f = stroke(Tool::Flatten, &[[0.0, 0.0], [64.0, 0.0]], 256.0, 1.0);
    f.height = Some(40.0);
    sculpt(&mut d, &mut h, g, &f, None, None);
    let t = read(&d, g).unwrap();
    assert_eq!(t.heights[t.vidx(8, 8)], 40.0);
    assert_eq!(t.heights[t.vidx(9, 8)], 40.0);
    // flatten without a height: to the ground under the first dab
    let f2 = stroke(Tool::Flatten, &[[-320.0, -320.0], [0.0, 0.0]], 128.0, 1.0);
    let mut st = StrokeState::new(read(&d, g).unwrap());
    st.apply(&f2);
    assert_eq!(st.target, Some(t.heights[t.vidx(3, 3)]));
    // noise: the same seed gives the same ground; another seed doesn't
    let n = |seed: u64| {
        let mut st = StrokeState::new(read(&d, g).unwrap());
        st.apply(&Stroke { seed, ..stroke(Tool::Noise, &[[0.0, 0.0]], 400.0, 1.0) });
        st.work
    };
    assert_eq!(n(3), n(3));
    assert_ne!(n(3), n(4));
    assert!(n(3).iter().zip(&read(&d, g).unwrap().heights).any(|(a, b)| (a - b).abs() > 4.0));
}

/// S-018: within one drag a corner can go up and come back to its start height (Smooth and
/// Walkable do). The pieces round it were written with the raised shape by the earlier step; the
/// later step puts them back, so no step is left in the map.
#[test]
fn corners_back_at_their_start_height_put_their_pieces_back() {
    let mut d = MapDocument::new();
    let mut h = History::default();
    let g = make(&mut d, &mut h, &spec(8.0, 8.0, 64.0, false));
    let before = d.clone();
    // step 1 of a drag: a bump in the middle
    let (mut st, rep) = sculpt(&mut d, &mut h, g, &stroke(Tool::Raise, &[[0.0, 0.0]; 4], 100.0, 1.0), Some("drag"), None);
    assert!(rep.pieces > 0);
    let t = read(&d, g).unwrap();
    let mid = t.vidx(4, 4);
    assert!(t.heights[mid] > 0.0);
    // step 2: every corner rounds back to where the stroke started
    st.work = st.start.heights.clone();
    let mut tx = Tx::new(&mut d, "Sculpt").merge_key("drag");
    let rep = write_stroke(&mut tx, &st);
    tx.commit(&mut h);
    assert!(rep.pieces > 0, "the bumped pieces are written back");
    assert_eq!(read(&d, g).unwrap().heights, read(&before, g).unwrap().heights);
    assert_sound(&d, g);
    for (id, b) in &before.brushes {
        assert_eq!(d.brushes.get(id), Some(b), "every piece as it was before the drag");
    }
    // a step that changes nothing writes nothing (reached pieces already right aren't counted)
    let mut tx = Tx::new(&mut d, "Sculpt").merge_key("drag");
    assert_eq!(write_stroke(&mut tx, &st).pieces, 0);
}

#[test]
fn a_stroke_is_one_undo_step_and_undo_redo_are_exact() {
    let mut d = MapDocument::new();
    let mut h = History::default();
    let g = make(&mut d, &mut h, &spec(8.0, 8.0, 64.0, true));
    let before = d.clone();
    // a drag: several requests, the state carried, one merge key
    let mut st = None;
    for k in 0..5 {
        let s = stroke(Tool::Raise, &[[k as f64 * 32.0 - 64.0, 0.0]], 128.0, 0.6);
        let (next, _) = sculpt(&mut d, &mut h, g, &s, Some("stroke-1"), st.take());
        st = Some(next);
    }
    let after = d.clone();
    assert_ne!(before.brushes, after.brushes);
    assert_eq!(h.undo_label().as_deref(), Some("Sculpt"));
    h.undo(&mut d);
    assert_eq!(d.brushes, before.brushes, "the whole stroke undone in one step");
    assert_eq!(h.undo_label().as_deref(), Some("Create terrain"));
    h.redo(&mut d);
    assert_eq!(d.brushes, after.brushes);
    assert_sound(&d, g);
    // undoing the create takes it all away
    h.undo(&mut d);
    h.undo(&mut d);
    assert!(d.brushes.is_empty() && d.groups.is_empty() && d.entities.is_empty());
    h.redo(&mut d);
    assert_eq!(read(&d, g).unwrap().heights, read(&before, g).unwrap().heights);
}

#[test]
fn small_dabs_add_up_within_a_stroke() {
    // a quarter of a unit per dab would round away each time; the stroke keeps the fractions
    let mut d = MapDocument::new();
    let mut h = History::default();
    let g = make(&mut d, &mut h, &spec(4.0, 4.0, 64.0, false));
    let mut st = None;
    for _ in 0..40 {
        let (next, _) = sculpt(&mut d, &mut h, g, &stroke(Tool::Raise, &[[0.0, 0.0]], 64.0, 0.03125), Some("s"), st.take());
        st = Some(next);
    }
    let t = read(&d, g).unwrap();
    assert_eq!(t.heights[t.vidx(2, 2)], 10.0);
}

#[test]
fn painting_by_hand_stays_through_sculpting_and_slope_rules_follow() {
    let mut d = MapDocument::new();
    let mut h = History::default();
    let g = make(&mut d, &mut h, &spec(12.0, 12.0, 64.0, true));
    let t = read(&d, g).unwrap();
    let mut tx = Tx::new(&mut d, "Paint");
    let rep = paint(&mut tx, &t, &[[-256.0, -256.0]], 70.0, Some("CSTRIKE_FT2MUD")).unwrap();
    tx.commit(&mut h);
    assert!(rep.pieces >= 4);
    // a steep hill elsewhere: rock on its sides, the painted mud stays flat-or-not
    sculpt(&mut d, &mut h, g, &stroke(Tool::Raise, &[[128.0, 128.0]; 30], 150.0, 1.0), None, None);
    sculpt(&mut d, &mut h, g, &stroke(Tool::Raise, &[[-256.0, -256.0]; 30], 150.0, 1.0), None, None);
    let t = read(&d, g).unwrap();
    let mut rock = 0;
    let mut mud = 0;
    for i in 0..t.tris.len() {
        let tex = t.top[i].clone().unwrap();
        let (c, r, tri) = t.tri_at(i);
        let deg = slope_deg(tri_normal(t.tri_points(&t.heights, c, r, tri)));
        if t.painted[i] {
            assert_eq!(tex, "CSTRIKE_FT2MUD");
            mud += 1;
        } else {
            assert_eq!(tex, t.meta.rule_texture(deg), "slope rule at {deg}");
            rock += (tex == "-0ikrocka") as usize;
        }
    }
    assert!(rock > 0 && mud >= 4);
    // erase: back to the slope's
    let mut tx = Tx::new(&mut d, "Erase");
    paint(&mut tx, &t, &[[-256.0, -256.0]], 70.0, None).unwrap();
    tx.commit(&mut h);
    assert!(read(&d, g).unwrap().painted.iter().all(|p| !p));
    // new rules over everything
    let t = read(&d, g).unwrap();
    let mut meta = t.meta.clone();
    meta.rules = vec![SlopeRule { texture: "-0SAND".into(), up_to: 30.0 }, SlopeRule { texture: "-0SANDROCK".into(), up_to: 90.0 }];
    let mut tx = Tx::new(&mut d, "Paint by slope");
    paint_by_slope(&mut tx, &t, meta, true).unwrap();
    tx.commit(&mut h);
    let t = read(&d, g).unwrap();
    assert!(t.top.iter().flatten().all(|x| x == "-0SAND" || x == "-0SANDROCK"));
    assert_sound(&d, g);
}

#[test]
fn the_map_round_trip_keeps_the_terrain() {
    for detail in [true, false] {
        let mut d = MapDocument::new();
        d.world.set_wad_key("halflife.wad;cstrike.wad");
        let mut h = History::default();
        let g = make(&mut d, &mut h, &spec(10.0, 6.0, 64.0, detail));
        sculpt(&mut d, &mut h, g, &stroke(Tool::Noise, &[[0.0, 0.0]], 600.0, 1.0), None, None);
        let t = read(&d, g).unwrap();
        let mut tx = Tx::new(&mut d, "Paint");
        paint(&mut tx, &t, &[[100.0, 0.0]], 40.0, Some("CSTRIKE_FT2MUD")).unwrap();
        tx.commit(&mut h);
        // a hole
        let hole = t.tris[5].unwrap();
        crate::editor::history::cmd_delete(&mut d, &mut h, &[hole], &[]);
        let t = read(&d, g).unwrap();
        // File > Export, read back: the same terrain
        let text = write_map(&d, &WriteOptions::export()).unwrap();
        assert!(text.contains("\"_ls_terrain\" \"v1|cell=64|cols=10|rows=6|"));
        let back = read_map(&text).unwrap();
        let bg = list(&back);
        assert_eq!(bg.len(), 1);
        let bt = read(&back, bg[0]).unwrap();
        assert_eq!(bt.heights, t.heights);
        assert_eq!((bt.origin, bt.bottom, &bt.meta), (t.origin, t.bottom, &t.meta));
        assert_eq!(bt.painted, t.painted, "hand-painted faces are known again");
        assert_eq!(bt.tris.iter().filter(|x| x.is_none()).count(), 1, "the hole stays a hole");
        assert_eq!(bt.seal.is_some(), detail);
        assert_eq!(bt.entity.is_some(), detail);
        assert!(bt.changed.is_empty());
        assert_sound(&back, bg[0]);
        // and again: the text is stable
        assert_eq!(write_map(&back, &WriteOptions::export()).unwrap().lines().filter(|l| l.starts_with('(')).count(), text.lines().filter(|l| l.starts_with('(')).count());
        // the compiler: plain brushes, no groups, no terrain key; detail as func_detail
        let c = write_map(&d, &WriteOptions::compile()).unwrap();
        assert!(!c.contains("_ls_terrain") && !c.contains("func_group") && !c.contains("_tb_"));
        assert_eq!(c.contains("\"classname\" \"func_detail\""), detail);
        assert_eq!(read_map(&c).unwrap().brushes.len(), d.brushes.len());
        // the project file too
        let j = MapDocument::from_json(&d.to_json()).unwrap();
        assert_eq!(read(&j, g).unwrap(), t);
    }
}

#[test]
fn a_moved_terrain_is_still_one_and_a_lone_moved_piece_is_left_alone() {
    let mut d = MapDocument::new();
    let mut h = History::default();
    let g = make(&mut d, &mut h, &spec(6.0, 6.0, 64.0, true));
    sculpt(&mut d, &mut h, g, &stroke(Tool::Raise, &[[0.0, 0.0]; 5], 150.0, 1.0), None, None);
    let t0 = read(&d, g).unwrap();
    let all: Vec<BrushId> = d.brushes.keys().copied().collect();
    crate::editor::history::cmd_transform(&mut d, &mut h, &all, &[], &crate::editor::math::Affine::translate(v3(512.0, -64.0, 32.0)), true, "Move", None).unwrap();
    let t = read(&d, g).unwrap();
    assert_eq!(t.origin, (t0.origin.0 + 512.0, t0.origin.1 - 64.0));
    assert_eq!(t.bottom, t0.bottom + 32.0);
    assert_eq!(t.heights, t0.heights.iter().map(|z| z + 32.0).collect::<Vec<_>>());
    assert!(t.changed.is_empty());
    assert_sound(&d, g);
    // one piece moved on its own: the rest is the terrain, that cell a hole, sculpting still works
    let lone = t.tris[10].unwrap();
    crate::editor::history::cmd_transform(&mut d, &mut h, &[lone], &[], &crate::editor::math::Affine::translate(v3(0.0, 0.0, 200.0)), true, "Move", None).unwrap();
    let t = read(&d, g).unwrap();
    assert_eq!(t.changed, vec![lone]);
    assert!(t.tris[10].is_none());
    let lone_before = d.brushes[&lone].clone();
    let (_, rep) = sculpt(&mut d, &mut h, g, &stroke(Tool::Raise, &[[512.0, -64.0]; 3], 200.0, 1.0), None, None);
    assert_eq!(rep.changed, 1);
    assert_eq!(d.brushes[&lone], lone_before, "left as it is");
    // a vertex edit on one piece: put back in line by the next terrain edit
    let p = t.tris[0].unwrap();
    let b = d.brushes[&p].clone();
    let (_, top) = prism_corners(&b).unwrap();
    let nb = crate::editor::vertex::move_vertices(&b, &[top[0]], v3(0.0, 0.0, 16.0)).unwrap();
    let mut tx = Tx::new(&mut d, "Vertex");
    tx.set_brush(p, nb);
    tx.commit(&mut h);
    let t = read(&d, g).unwrap();
    assert_eq!(t.out_of_step.len(), 1);
    let (_, rep) = sculpt(&mut d, &mut h, g, &stroke(Tool::Smooth, &[[2000.0, 2000.0]], 10.0, 0.1), None, None);
    assert_eq!(rep.healed, 1);
    assert!(read(&d, g).unwrap().out_of_step.is_empty());
}

#[test]
fn settings_regrid_keep_the_ground_and_holes() {
    let mut d = MapDocument::new();
    let mut h = History::default();
    let g = make(&mut d, &mut h, &spec(16.0, 16.0, 64.0, true));
    sculpt(&mut d, &mut h, g, &stroke(Tool::Raise, &[[0.0, 0.0]; 20], 400.0, 1.0), None, None);
    let t = read(&d, g).unwrap();
    let peak = t.heights[t.vidx(8, 8)];
    // bigger cells: a quarter of the pieces, the hill still there
    let mut tx = Tx::new(&mut d, "Settings");
    apply_settings(&mut tx, &t, &Settings { cell: Some(128.0), ..Default::default() }).unwrap();
    tx.commit(&mut h);
    let t2 = read(&d, g).unwrap();
    assert_eq!((t2.cols(), t2.rows(), t2.meta.cell), (8, 8, 128.0));
    assert_eq!(t2.tris.iter().flatten().count(), 128);
    assert_eq!(t2.heights[t2.vidx(4, 4)], peak);
    assert_eq!(d.brushes.len(), 129, "old pieces gone");
    assert_sound(&d, g);
    // world brushes instead of detail: the func_detail and its floor go
    let mut tx = Tx::new(&mut d, "Settings");
    apply_settings(&mut tx, &t2, &Settings { detail: Some(false), ..Default::default() }).unwrap();
    tx.commit(&mut h);
    let t3 = read(&d, g).unwrap();
    assert!(t3.entity.is_none() && t3.seal.is_none() && d.entities.is_empty());
    assert!(d.brushes.values().all(|b| b.entity.is_none()));
    // a bottom above the ground is refused
    let mut tx = Tx::new(&mut d, "Settings");
    assert!(apply_settings(&mut tx, &t3, &Settings { bottom: Some(50.0), ..Default::default() }).is_err());
    drop(tx);
    // holes: delete two, regrow the area, fill them
    crate::editor::history::cmd_delete(&mut d, &mut h, &[t3.tris[0].unwrap(), t3.tris[1].unwrap()], &[]);
    let t4 = read(&d, g).unwrap();
    assert_eq!(t4.tris.iter().filter(|x| x.is_none()).count(), 2);
    let mut tx = Tx::new(&mut d, "Settings");
    apply_settings(&mut tx, &t4, &Settings { area: Some([-512.0, -512.0, 768.0, 512.0]), ..Default::default() }).unwrap();
    tx.commit(&mut h);
    let t5 = read(&d, g).unwrap();
    assert_eq!((t5.cols(), t5.rows()), (10, 8));
    assert_eq!(t5.tris.iter().filter(|x| x.is_none()).count(), 2, "holes stay holes");
    let mut tx = Tx::new(&mut d, "Settings");
    apply_settings(&mut tx, &t5, &Settings { refill: true, ..Default::default() }).unwrap();
    tx.commit(&mut h);
    assert!(read(&d, g).unwrap().tris.iter().all(Option::is_some));
    assert_sound(&d, g);
    // all of it undoes back to the sculpted 64-unit terrain
    for _ in 0..5 {
        h.undo(&mut d);
    }
    assert_eq!(read(&d, g).unwrap(), t);
}

#[test]
fn heightmaps_come_in_black_low_white_high_top_north() {
    // a 3x2 picture: west black, east white, a white top row (north)
    let mut img = image::GrayImage::new(3, 2);
    for (x, y, p) in img.enumerate_pixels_mut() {
        p.0 = [if y == 0 { 255 } else { [0u8, 128, 255][x as usize] }];
    }
    let mut png = Vec::new();
    image::DynamicImage::ImageLuma8(img).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
    let (w, h, px) = decode_heightmap(&png).unwrap();
    assert_eq!((w, h), (3, 2));
    let hs = heights_from_image(w, h, &px, 2, 1, 0.0, 255.0);
    // row 0 (south) from the picture's bottom row: 0, 128, 255; the north row all white
    assert_eq!(hs, vec![0.0, 128.0, 255.0, 255.0, 255.0, 255.0]);
    assert!(decode_heightmap(b"not a png").is_err());
    // onto a terrain: the bottom moves down under a low picture
    let mut d = MapDocument::new();
    let mut hi = History::default();
    let g = make(&mut d, &mut hi, &spec(2.0, 1.0, 64.0, true));
    let t = read(&d, g).unwrap();
    let mut tx = Tx::new(&mut d, "Import");
    let (_, note) = import_heights(&mut tx, &t, w, h, &px, -300.0, 100.0).unwrap();
    tx.commit(&mut hi);
    assert!(note.is_some());
    let t = read(&d, g).unwrap();
    assert_eq!(t.heights[0], -300.0);
    assert_eq!(t.bottom, -308.0);
    assert_sound(&d, g);
}

#[test]
fn big_terrains_stay_under_the_brush_limit_and_read_fast() {
    let mut d = MapDocument::new();
    let mut h = History::default();
    let g = make(&mut d, &mut h, &spec(64.0, 64.0, 64.0, true));
    assert_eq!(d.brushes.len(), 8193);
    let t0 = std::time::Instant::now();
    let t = read(&d, g).unwrap();
    let ms = t0.elapsed().as_millis();
    assert_eq!(t.tris.iter().flatten().count(), 8192);
    println!("read 8192 pieces in {ms} ms");
    let t0 = std::time::Instant::now();
    sculpt(&mut d, &mut h, g, &stroke(Tool::Raise, &[[0.0, 0.0]], 512.0, 1.0), None, None);
    println!("one dab (radius 512) in {} ms", t0.elapsed().as_millis());
    // too many for the compiler: refused before anything is made
    let mut tx = Tx::new(&mut d, "x");
    assert!(create(&mut tx, &spec(128.0, 128.0, 32.0, true)).unwrap_err().contains("32,768"));
}

#[test]
fn the_meta_key_round_trips_and_refuses_junk() {
    let mut d = MapDocument::new();
    let mut h = History::default();
    let g = make(&mut d, &mut h, &spec(3.0, 2.0, 128.0, true));
    let t = read(&d, g).unwrap();
    let k = meta_to_key(&t);
    let (m, o, b) = meta_from_key(&k).unwrap();
    assert_eq!((m, o, b), (t.meta.clone(), t.origin, t.bottom));
    assert!(meta_from_key("v2|cell=64").is_none());
    assert!(meta_from_key("v1|cell=7|cols=1|rows=1|ox=0|oy=0|bottom=0|detail=1|side=X|rules=A@90").is_none());
    assert!(!k.contains('"'));
}

#[test]
fn checks_on_a_terrain() {
    let mut d = MapDocument::new();
    let mut h = History::default();
    let g = make(&mut d, &mut h, &spec(32.0, 32.0, 64.0, true));
    sculpt(&mut d, &mut h, g, &stroke(Tool::Raise, &[[0.0, 0.0]; 40], 200.0, 1.0), None, None);
    let t0 = std::time::Instant::now();
    let found = crate::editor::checks::run_with(&d, None, &crate::editor::checks::Options::default());
    println!("checks on {} brushes: {} ms", d.brushes.len(), t0.elapsed().as_millis());
    let mut codes: Vec<(&str, String)> = found.iter().map(|i| (i.code, i.message.clone())).collect();
    codes.sort();
    for (c, m) in &codes {
        println!("CHECK {c}: {m}");
    }
    assert!(found.iter().any(|i| i.code == "terrain-steep"), "the spike is too steep to walk");
}
