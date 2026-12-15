use super::*;
use crate::editor::checks::ramps;
use crate::editor::doc::MapDocument;
use crate::editor::geom::{brush_vertices, is_valid};
use crate::editor::history::History;
use crate::editor::mapfile::{read_map, write_map, WriteOptions};

fn pt(x: f64, y: f64, z: f64) -> RampPoint {
    RampPoint { at: [x, y, z], ..Default::default() }
}

/// Every face's plane keeps the whole brush behind it, and every face has a real polygon. (The
/// pieces are exact convex hulls; what's checked here is the editor's float view of them, which
/// works to its own 0.001-unit tolerance: rounding leaves very flat folds in a curved ramp's
/// faces, as Hammer's vertex tool does when it splits a face that isn't flat.)
fn convex(b: &Brush) -> bool {
    let planes: Vec<_> = b.faces.iter().filter_map(|f| f.plane()).collect();
    let verts = brush_vertices(b);
    planes.len() == b.faces.len() && verts.iter().all(|v| planes.iter().all(|p| p.distance(*v) <= crate::editor::math::POINT_EPS))
}

fn whole(v: Vec3, g: f64) -> bool {
    [v.x, v.y, v.z].iter().all(|c| (c / g - (c / g).round()).abs() < 1e-9)
}

fn check_all(s: &RampSpec) -> Built {
    let b = build(s).unwrap_or_else(|e| panic!("{e}"));
    let g = s.grid as f64;
    for (i, p) in b.pieces.iter().enumerate() {
        assert!(is_valid(&p.brush), "piece {i} isn't valid");
        assert!(convex(&p.brush), "piece {i} isn't convex");
        assert_eq!(p.roles.len(), p.brush.faces.len());
        for f in &p.brush.faces {
            for q in f.points {
                assert!(whole(q, g), "piece {i}: plane point {q:?} off the grid");
            }
        }
        // the corners exactly on the grid; the editor's float view of them within its own tolerance
        for v in &p.corners {
            assert!(whole(*v, g), "piece {i}: corner {v:?} off the grid");
        }
        let fv = brush_vertices(&p.brush);
        assert_eq!(fv.len(), p.corners.len(), "piece {i}");
        assert!(fv.iter().all(|v| p.corners.iter().any(|c| c.approx_eq(*v, crate::editor::math::POINT_EPS))), "piece {i}");
        // the surf faces really are too steep to stand on
        for (f, r) in p.brush.faces.iter().zip(&p.roles) {
            if *r == Role::Surf && p.kind == PieceKind::Ramp {
                let n = f.plane().unwrap().normal;
                assert!(n.z < WALKABLE_NZ && n.z > 0.0, "piece {i}: surf face normal z {}", n.z);
            }
        }
    }
    // joints: each ramp piece shares the whole slice with the next, corner for corner
    let ramp: Vec<&Piece> = b.pieces.iter().filter(|p| p.kind == PieceKind::Ramp).collect();
    let n = section(s).unwrap().corners.len();
    for w in ramp.windows(2) {
        // exactly the same corners on both sides of every joint
        let same = w[0].corners.iter().filter(|c| w[1].corners.contains(c)).count();
        assert_eq!(same, n, "a joint isn't exact");
    }
    assert_eq!(b.joints, ramp.len() - 1);
    b
}

#[test]
fn exact_hull_of_a_cube_and_flat_points() {
    let mut pts = Vec::new();
    for x in [0, 4] {
        for y in [0, 4] {
            for z in [0, 4] {
                pts.push([x, y, z]);
            }
        }
    }
    pts.push([2, 2, 4]); // on the top face, not a corner
    pts.push([1, 2, 3]); // inside
    let f = exact_hull(&pts).unwrap();
    assert_eq!(f.len(), 6);
    for face in &f {
        assert_eq!(face.corners.len(), 4);
        assert!(!face.corners.contains(&8) && !face.corners.contains(&9));
    }
    let top = f.iter().find(|x| x.normal == [0, 0, 1]).unwrap();
    assert!(top.on.contains(&8));
    assert!(exact_hull(&[[0, 0, 0], [1, 0, 0], [0, 1, 0], [1, 1, 0]]).is_none());
}

#[test]
fn a_straight_ramp_is_one_triangular_brush() {
    let s = RampSpec { points: vec![pt(0.0, 0.0, 512.0), pt(1024.0, 0.0, 512.0)], height: 366.0, ..Default::default() };
    let b = check_all(&s);
    assert_eq!(b.pieces.len(), 1);
    let p = &b.pieces[0];
    assert_eq!(p.brush.faces.len(), 5, "a triangular prism");
    assert_eq!(p.roles.iter().filter(|r| **r == Role::Surf).count(), 2);
    assert_eq!(p.roles.iter().filter(|r| **r == Role::Ends).count(), 2);
    let bb = crate::editor::geom::brush_bounds(&p.brush);
    assert_eq!((bb.min.y, bb.max.y, bb.max.z), (-256.0, 256.0, 512.0));
    // 256 across, 366 down: 55.03 degrees after rounding to whole units
    assert!((b.angle_range.0 - 55.03).abs() < 0.01, "{:?}", b.angle_range);
    // even with intermediate points on the line, still one brush
    let s2 = RampSpec { points: vec![pt(0.0, 0.0, 512.0), pt(300.0, 0.0, 512.0), pt(1024.0, 0.0, 512.0)], height: 366.0, ..Default::default() };
    assert_eq!(check_all(&s2).pieces.len(), 1);
    // a straight slope downhill too
    let s3 = RampSpec { points: vec![pt(0.0, 0.0, 512.0), pt(1024.0, 0.0, 0.0)], height: 366.0, ..Default::default() };
    assert_eq!(check_all(&s3).pieces.len(), 1);
}

#[test]
fn curved_ramps_have_exact_joints() {
    // a smooth S-curve with a hill
    let s = RampSpec {
        points: vec![pt(0.0, 0.0, 1024.0), pt(1024.0, 256.0, 900.0), pt(2048.0, -256.0, 960.0), pt(3072.0, 0.0, 700.0)],
        segments: 10,
        ..Default::default()
    };
    let b = check_all(&s);
    assert!(b.pieces.len() >= 20, "{}", b.pieces.len());
    assert!(b.rounding <= 1.25, "{}", b.rounding);
    // a 90-degree arc corner, a lip, straight sides under the faces, banked
    let mut p1 = pt(1024.0, 0.0, 512.0);
    p1.radius = 768.0;
    let s = RampSpec { points: vec![pt(0.0, 0.0, 512.0), p1.clone(), pt(1024.0, 1536.0, 512.0)], curve: Curve::Arcs, lip: 32.0, height: 512.0, segments: 12, ..Default::default() };
    let b = check_all(&s);
    // straight run, 12 pieces round the corner, straight run
    assert_eq!(b.pieces.len(), 14);
    assert!(b.pieces[0].roles.contains(&Role::Lip));
    // banked at the corner: the straight runs twist into it over pieces of their own
    p1.bank = 8.0;
    let s = RampSpec { points: vec![pt(0.0, 0.0, 512.0), p1, pt(1024.0, 1536.0, 512.0)], ..s };
    let b = check_all(&s);
    assert!(b.pieces.len() > 14, "{}", b.pieces.len());
    // arcs on a coarser grid
    check_all(&RampSpec { grid: 8, ..s.clone() });
}

#[test]
fn one_sided_caps_and_clip_layer() {
    let mut p1 = pt(1024.0, 0.0, 512.0);
    p1.radius = 640.0;
    for sides in [Sides::Left, Sides::Right] {
        let s = RampSpec {
            points: vec![pt(0.0, 0.0, 512.0), p1.clone(), pt(1024.0, 1024.0, 400.0)],
            curve: Curve::Arcs,
            sides,
            width: 256.0,
            lip: 16.0,
            segments: 6,
            cap: Cap::Both,
            clip: true,
            ..Default::default()
        };
        let b = check_all(&s);
        let ramp = b.pieces.iter().filter(|p| p.kind == PieceKind::Ramp).count();
        assert_eq!(b.pieces.iter().filter(|p| p.kind == PieceKind::Cap).count(), 2);
        // one clip slab per piece for the face and one for the lip
        assert_eq!(b.pieces.iter().filter(|p| p.kind == PieceKind::Clip).count(), ramp * 2);
        assert!(b.pieces.iter().filter(|p| p.kind == PieceKind::Clip).all(|p| p.brush.faces.iter().all(|f| f.texture == "CLIP")));
        // one surf face per piece (and only one side)
        for p in b.pieces.iter().filter(|p| p.kind == PieceKind::Ramp) {
            let surf: Vec<_> = p.brush.faces.iter().zip(&p.roles).filter(|(_, r)| **r == Role::Surf).map(|(f, _)| f.plane().unwrap().normal).collect();
            assert!(!surf.is_empty());
        }
        // the caps meet the ramp's ends exactly
        let first = b.pieces.iter().find(|p| p.kind == PieceKind::Ramp).unwrap();
        let cap = b.pieces.iter().find(|p| p.kind == PieceKind::Cap).unwrap();
        assert_eq!(first.corners.iter().filter(|c| cap.corners.contains(c)).count(), section(&s).unwrap().corners.len());
        // the end faces under a cap are joints (NULL), not drawn
        assert!(first.brush.faces.iter().zip(&first.roles).any(|(f, r)| *r == Role::Joint && f.texture == "NULL"));
        assert!(!first.roles.contains(&Role::Ends));
    }
}

#[test]
fn settings_that_cant_work_are_refused() {
    let ok = RampSpec { points: vec![pt(0.0, 0.0, 512.0), pt(1024.0, 0.0, 512.0)], ..Default::default() };
    assert!(build(&ok).is_ok());
    // 45 degrees can be stood on
    assert!(build(&RampSpec { angle: 45.0, ..ok.clone() }).unwrap_err().contains("45.6"));
    // too short for its width
    assert!(build(&RampSpec { height: 100.0, ..ok.clone() }).unwrap_err().contains("at least that tall"));
    assert!(build(&RampSpec { points: vec![pt(0.0, 0.0, 0.0)], ..ok.clone() }).is_err());
    assert!(build(&RampSpec { segments: 0, ..ok.clone() }).is_err());
    assert!(build(&RampSpec { grid: 3, ..ok.clone() }).is_err());
    let mut bad = ok.clone();
    bad.textures.surf = "has space".into();
    assert!(build(&bad).is_err());
    // a corner too round for its legs
    let mut p1 = pt(512.0, 0.0, 512.0);
    p1.radius = 4000.0;
    let s = RampSpec { points: vec![pt(0.0, 0.0, 512.0), p1, pt(512.0, 512.0, 512.0)], curve: Curve::Arcs, ..ok.clone() };
    assert!(build(&s).unwrap_err().contains("too round"));
    // a curve tighter than the ramp is wide folds over on the inside
    let mut p1 = pt(1024.0, 0.0, 512.0);
    p1.radius = 128.0;
    let s = RampSpec { points: vec![pt(0.0, 0.0, 512.0), p1, pt(1024.0, 1024.0, 512.0)], curve: Curve::Arcs, ..ok.clone() };
    assert!(build(&s).unwrap_err().contains("folds over"));
    // a sharp corner with no radius
    let s = RampSpec { points: vec![pt(0.0, 0.0, 512.0), pt(1024.0, 0.0, 512.0), pt(1024.0, 1024.0, 512.0)], curve: Curve::Arcs, ..ok.clone() };
    assert!(build(&s).unwrap_err().contains("too sharply"));
    // banked so far one face is walkable: built, but it says so
    let mut a = pt(0.0, 0.0, 512.0);
    a.bank = 12.0;
    let mut b2 = pt(1024.0, 0.0, 512.0);
    b2.bank = 12.0;
    let s = RampSpec { points: vec![a, b2], angle: 50.0, ..ok.clone() };
    let built = build(&s).unwrap();
    assert!(built.steepest_walk >= WALKABLE_NZ);
    assert!(built.notes[0].contains("stand on"));
}

fn sample() -> RampSpec {
    let mut p1 = pt(1024.0, 0.0, 640.0);
    p1.radius = 768.0;
    RampSpec { points: vec![pt(0.0, 0.0, 512.0), p1, pt(1024.0, 1536.0, 512.0)], curve: Curve::Arcs, segments: 8, ..Default::default() }
}

#[test]
fn ramp_object_round_trip_edit_undo_move() {
    let mut d = MapDocument::new();
    let mut h = History::new(100);
    let (gid, ids) = cmd_add_ramp(&mut d, &mut h, &sample(), "").unwrap();
    assert_eq!(d.groups[&gid].name, "Surf ramp");
    assert_eq!(ids.len(), 10);
    assert_eq!(ramp_state(&d, gid).unwrap().1, State::Same);
    // saved and opened again: still the same ramp, still editable
    let mut back = MapDocument::from_json(&d.to_json()).unwrap();
    back.revision = d.revision; // (not saved)
    assert_eq!(back, d);
    assert_eq!(ramp_state(&back, gid).unwrap().0, sample());
    assert_eq!(ramp_state(&back, gid).unwrap().1, State::Same);
    // to the compilers it's plain brushes: the .map has no trace of the ramp object, and reads
    // back as the same corners
    let text = write_map(&d, &WriteOptions::compile()).unwrap();
    assert!(!text.contains("ramp") && !text.contains("func_group"));
    let m = read_map(&text).unwrap();
    assert_eq!(m.brushes.len(), 10);
    for (a, b) in d.brushes.values().zip(m.brushes.values()) {
        let (va, vb) = (brush_vertices(a), brush_vertices(b));
        assert_eq!(va.len(), vb.len());
        assert!(va.iter().all(|p| vb.iter().any(|q| q.approx_eq(*p, 1e-9))));
    }
    // the joints check finds every joint exact and nothing to flag
    let rep = ramps::report(&m);
    assert_eq!(rep.exact_joints, 9, "{rep:?}");
    assert!(rep.seams.is_empty() && rep.off_grid.is_empty(), "{rep:?}");
    // edit: wider, more pieces; one undo step; ids reused
    let s2 = RampSpec { width: 640.0, height: 512.0, segments: 12, ..sample() };
    let ids2 = cmd_edit_ramp(&mut d, &mut h, gid, &s2, false, None).unwrap();
    assert_eq!(ids2.len(), 14);
    assert_eq!(&ids2[..10], &ids[..]);
    assert_eq!(h.undo_label(), Some("Edit surf ramp"));
    assert_eq!(**d.groups[&gid].ramp.as_ref().unwrap(), s2);
    h.undo(&mut d);
    assert_eq!(ramp_state(&d, gid).unwrap(), (sample(), State::Same));
    assert_eq!(ramp_brushes(&d, gid).len(), 10);
    // moved as a whole: the settings follow
    let mv = crate::editor::math::Affine::translate(v3(64.0, -32.0, 16.0));
    crate::editor::history::cmd_transform(&mut d, &mut h, &ids, &[], &mv, true, "Move", None).unwrap();
    let (s, st) = ramp_state(&d, gid).unwrap();
    assert_eq!(st, State::Moved(v3(64.0, -32.0, 16.0)));
    assert_eq!(s.points[0].at, [64.0, -32.0, 528.0]);
    // editing it then starts from where it is now
    cmd_edit_ramp(&mut d, &mut h, gid, &s, false, None).unwrap();
    assert_eq!(ramp_state(&d, gid).unwrap().1, State::Same);
    // changed by hand: editing asks first; keeping the brushes drops the ramp settings
    crate::editor::history::cmd_set_texture(&mut d, &mut h, &[(ids[0], None)], "CRATE").unwrap();
    assert_eq!(ramp_state(&d, gid).unwrap().1, State::Changed);
    assert!(cmd_edit_ramp(&mut d, &mut h, gid, &s, false, None).unwrap_err().contains("by hand"));
    cmd_edit_ramp(&mut d, &mut h, gid, &s, true, None).unwrap();
    assert_eq!(ramp_state(&d, gid).unwrap().1, State::Same);
    cmd_unramp(&mut d, &mut h, gid).unwrap();
    assert!(ramp_state(&d, gid).is_none());
    assert_eq!(ramp_brushes(&d, gid).len(), 10);
    assert!(cmd_edit_ramp(&mut d, &mut h, gid, &s, true, None).is_err());
}

#[test]
fn the_check_finds_badly_jointed_ramps() {
    // the same ramp, every other piece nudged half a unit up: steps at the joints
    let built = build(&sample()).unwrap();
    let mut d = MapDocument::new();
    for (i, p) in built.pieces.iter().enumerate() {
        let b = if i % 2 == 1 { shifted(&p.brush, v3(0.0, 0.0, 0.5)) } else { p.brush.clone() };
        d.insert_brush(b);
    }
    let rep = ramps::report(&d);
    assert_eq!(rep.seams.iter().filter(|s| s.kind == "step").count(), 9, "{rep:?}");
    // half a unit up is 0.29 across a 55-degree face
    assert!(rep.seams.iter().all(|s| (s.step - 0.5 * 55f64.to_radians().cos()).abs() < 0.01), "{rep:?}");
    assert_eq!(rep.off_grid.len(), 5, "the nudged pieces' corners are between whole units");
    let surf = crate::editor::checks::Options { map: "surf_test".into(), ..Default::default() };
    let issues = crate::editor::checks::deeper(&d, &surf);
    assert_eq!(issues.iter().filter(|i| i.code == "ramp-seam").count(), 9);
    // on a map that isn't a surf map only the Ramp tool's ramps are checked (cliffs aren't surfed)
    let issues = crate::editor::checks::deeper(&d, &crate::editor::checks::Options { map: "de_test".into(), ..Default::default() });
    assert!(!issues.iter().any(|i| i.code == "ramp-seam"));
    // the good one: nothing
    let mut good = MapDocument::new();
    for p in &built.pieces {
        good.insert_brush(p.brush.clone());
    }
    let issues = crate::editor::checks::deeper(&good, &surf);
    assert!(!issues.iter().any(|i| i.code.starts_with("ramp-")), "{:?}", issues.iter().map(|i| i.code).collect::<Vec<_>>());
    // two wedges side by side: their slopes meet edge to edge, an exact joint
    let mut t = MapDocument::new();
    t.insert_brush(crate::editor::shapes::make_wedge(v3(0.0, 0.0, 0.0), v3(128.0, 128.0, 256.0), "X").unwrap());
    t.insert_brush(crate::editor::shapes::make_wedge(v3(128.0, 0.0, 0.0), v3(256.0, 128.0, 256.0), "X").unwrap());
    let rep = ramps::report(&t);
    assert_eq!(rep.exact_joints, 1, "{rep:?}");
}

#[test]
fn walkable_parts_of_a_ramp_are_flagged() {
    let mut a = pt(0.0, 0.0, 512.0);
    a.bank = 12.0;
    let mut b = pt(1024.0, 0.0, 512.0);
    b.bank = 12.0;
    let s = RampSpec { points: vec![a, b], angle: 50.0, ..Default::default() };
    let mut d = MapDocument::new();
    let mut h = History::new(10);
    cmd_add_ramp(&mut d, &mut h, &s, "Flat one").unwrap();
    let issues = crate::editor::checks::deeper(&d, &crate::editor::checks::Options::default());
    assert!(issues.iter().any(|i| i.code == "ramp-walkable" && i.message.contains("Flat one")));
}

#[test]
fn costs_add_up() {
    let b = build(&RampSpec { clip: true, ..sample() }).unwrap();
    let c = cost(&b);
    assert_eq!(c.brushes, b.pieces.len());
    assert!(c.faces > c.drawn_faces);
    assert!(c.clipnodes > c.faces);
}

/// Many ramps of every kind (seeded): each one that's made is sound (valid, convex, on the grid,
/// exact joints), and none is refused for a fold the rounding couldn't avoid.
#[test]
fn random_ramps_are_sound() {
    let mut x: u64 = 0x2545_F491_4F6C_DD1D;
    let mut rnd = |lo: f64, hi: f64| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        lo + (x % 1_000_000) as f64 / 1_000_000.0 * (hi - lo)
    };
    let (mut made, mut refused) = (0, Vec::new());
    for _ in 0..80 {
        let n = rnd(2.0, 5.99) as usize;
        let mut pts = Vec::new();
        let (mut px, mut py, mut a): (f64, f64, f64) = (0.0, 0.0, rnd(0.0, 6.28));
        for _ in 0..n {
            let mut p = pt(px.round(), py.round(), rnd(512.0, 768.0).round());
            p.bank = rnd(-8.0, 8.0).round();
            p.radius = rnd(700.0, 1400.0).round();
            pts.push(p);
            a += rnd(-0.9, 0.9);
            let l = rnd(900.0, 1600.0);
            px += a.cos() * l;
            py += a.sin() * l;
        }
        let width = rnd(256.0, 640.0).round();
        let s = RampSpec {
            points: pts,
            curve: if rnd(0.0, 1.0) < 0.5 { Curve::Spline } else { Curve::Arcs },
            angle: rnd(56.0, 65.0).round(),
            width,
            height: width * 2.0,
            lip: if rnd(0.0, 1.0) < 0.3 { 32.0 } else { 0.0 },
            sides: [Sides::Both, Sides::Left, Sides::Right][rnd(0.0, 2.99) as usize],
            segments: rnd(2.0, 16.99) as usize,
            ..Default::default()
        };
        match build(&s) {
            Ok(_) => {
                check_all(&s);
                made += 1;
            }
            Err(e) => refused.push(e),
        }
    }
    assert!(!refused.iter().any(|e| e.contains("fold too small") || e.contains("got lost")), "{refused:#?}");
    assert!(made >= 50, "only {made} made: {refused:#?}");
}
