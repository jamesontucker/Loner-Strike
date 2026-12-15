//! The surf test map (opt-in proof, not shipped): a start platform with spawns (and T spawns beside
//! the third ramp's start), three ramps made
//! with the Ramp tool (a straight one, a 90° arcs curve with a bank, a smooth S-curve over a
//! hill), a finish platform, a teleport under everything back to the start, a sky box and a sun.
//! `loose` makes the two curved ramps the way a ramp built brush by brush often is (corners at
//! the joints a little off), to show the check catches it and how surfers fare on it.
//!
//! tools/compile.rs `real_compile_of_the_surf_test_map` compiles both with the app's own compile
//! and writes them with a JSON of where each ramp's joints are, for the surf checks
//! (~/loner-strike-sim/surframp_check.py, and bots with bot_ls_surf on a hidden server).

use super::*;
use crate::editor::doc::{Entity, MapDocument};
use crate::editor::history::History;
use crate::editor::ops::make_box;
use serde_json::{json, Value};

fn pt(x: f64, y: f64, z: f64) -> RampPoint {
    RampPoint { at: [x, y, z], ..Default::default() }
}

/// The three ramps (name, settings).
pub fn ramps() -> Vec<(&'static str, RampSpec)> {
    let tex = RampTextures { surf: "OUT_WALL5".into(), lip: "OUT_WALL5".into(), under: "CRETE3_FLR04".into(), ends: "CRETE3_FLR04".into() };
    let base = RampSpec { width: 512.0, height: 448.0, angle: 55.0, textures: tex, ..Default::default() };
    let mut corner = pt(2816.0, 0.0, 1024.0);
    corner.radius = 896.0;
    corner.bank = 6.0;
    vec![
        ("straight", RampSpec { points: vec![pt(-224.0, 0.0, 1440.0), pt(1280.0, 0.0, 1248.0)], ..base.clone() }),
        ("curve", RampSpec { points: vec![pt(1600.0, 0.0, 1120.0), corner, pt(2816.0, 1600.0, 960.0)], curve: Curve::Arcs, segments: 12, ..base.clone() }),
        (
            "scurve",
            RampSpec { points: vec![pt(2816.0, 2048.0, 896.0), pt(2688.0, 2600.0, 860.0), pt(2048.0, 2880.0, 900.0), pt(1280.0, 2944.0, 760.0)], segments: 8, ..base.clone() },
        ),
    ]
}

fn point(d: &mut MapDocument, at: (f64, f64, f64), kv: &[(&str, &str)]) {
    let mut e = Entity::new(kv[0].1);
    e.set("origin", &format!("{} {} {}", at.0, at.1, at.2));
    for (k, v) in &kv[1..] {
        e.set(k, v);
    }
    d.insert_entity(e);
}

/// The test map, and where its ramps' joints are (for the checks).
pub fn surf_test_map(loose: bool) -> (MapDocument, Value) {
    let mut d = MapDocument::new();
    let mut h = History::new(10);
    d.world.wads = vec!["halflife.wad".into(), "cstrike.wad".into()];
    d.world.keys = vec![("skyname".into(), "desert".into())];
    // the sky box: a hollow box round everything
    let (lo, hi) = (v3(-1280.0, -1280.0, -1600.0), v3(3840.0, 3840.0, 2400.0));
    let t = 16.0;
    for (a, b) in [
        (v3(lo.x - t, lo.y - t, lo.z - t), v3(hi.x + t, hi.y + t, lo.z)),
        (v3(lo.x - t, lo.y - t, hi.z), v3(hi.x + t, hi.y + t, hi.z + t)),
        (v3(lo.x - t, lo.y, lo.z), v3(lo.x, hi.y, hi.z)),
        (v3(hi.x, lo.y, lo.z), v3(hi.x + t, hi.y, hi.z)),
        (v3(lo.x - t, lo.y - t, lo.z), v3(hi.x + t, lo.y, hi.z)),
        (v3(lo.x - t, hi.y, lo.z), v3(hi.x + t, hi.y + t, hi.z)),
    ] {
        d.insert_brush(make_box(a, b, "SKY"));
    }
    // the start and finish platforms
    d.insert_brush(make_box(v3(-768.0, -256.0, 1504.0), v3(-256.0, 256.0, 1536.0), "CRETE3_FLR04"));
    d.insert_brush(make_box(v3(128.0, 2688.0, 480.0), v3(640.0, 3200.0, 512.0), "CRETE3_FLR04"));
    // CT spawns on the start platform, facing the first ramp; T spawns on a second platform beside
    // the start of the S-curve (so bots, which explore from their spawns, ride the third ramp too)
    for (x, y) in [(-704.0, -192.0), (-704.0, -64.0), (-704.0, 64.0), (-704.0, 192.0), (-576.0, -192.0), (-576.0, -64.0), (-576.0, 64.0), (-576.0, 192.0)] {
        point(&mut d, (x, y, 1573.0), &[("classname", "info_player_start"), ("angles", "0 0 0")]);
    }
    // (its west edge overhangs the S-curve's east face, so walking off it lands on the ramp)
    d.insert_brush(make_box(v3(2976.0, 1920.0, 928.0), v3(3232.0, 2176.0, 960.0), "CRETE3_FLR04"));
    for (x, y) in [(3040.0, 1984.0), (3040.0, 2112.0), (3168.0, 1984.0), (3168.0, 2112.0), (3104.0, 2048.0)] {
        point(&mut d, (x, y, 997.0), &[("classname", "info_player_deathmatch"), ("angles", "0 180 0")]);
    }
    // the finish: a light over it, and its name for the record
    point(&mut d, (384.0, 2944.0, 700.0), &[("classname", "info_target"), ("targetname", "finish")]);
    // under everything: a teleport back to the start (the surf bots take it as the floor)
    point(&mut d, (-512.0, 0.0, 1540.0), &[("classname", "info_teleport_destination"), ("targetname", "start"), ("angles", "0 0 0")]);
    let tp = d.insert_entity({
        let mut e = Entity::new("trigger_teleport");
        e.set("target", "start");
        e
    });
    let mut tb = make_box(v3(lo.x, lo.y, lo.z), v3(hi.x, hi.y, lo.z + 128.0), "AAATRIGGER");
    tb.entity = Some(tp);
    d.insert_brush(tb);
    point(&mut d, (0.0, 0.0, 2300.0), &[("classname", "light_environment"), ("_light", "255 250 235 300"), ("angles", "-60 30 0"), ("pitch", "-60")]);
    for (x, y, z) in [(-512.0, 0.0, 1800.0), (600.0, 0.0, 1700.0), (2400.0, 600.0, 1500.0), (2000.0, 2600.0, 1300.0), (384.0, 2944.0, 800.0)] {
        point(&mut d, (x, y, z), &[("classname", "light"), ("_light", "255 240 210 400")]);
    }
    let mut info = Vec::new();
    for (name, spec) in ramps() {
        let built = build(&spec).unwrap();
        let is_loose = loose && name != "straight";
        if is_loose {
            for b in build_loose(&spec, 0.75, name.len() as u64 * 7919).unwrap() {
                d.insert_brush(b);
            }
        } else {
            cmd_add_ramp(&mut d, &mut h, &spec, name).unwrap();
        }
        let sec = section(&spec).unwrap();
        info.push(json!({
            "name": name,
            "loose": is_loose,
            "path": built.path.iter().map(|p| [p.x, p.y, p.z]).collect::<Vec<_>>(),
            "width": spec.width, "height": spec.height, "angle": spec.angle, "drop": sec.drop,
            "pieces": built.pieces.len(), "joints": built.joints,
        }));
    }
    (d, json!({"ramps": info, "loose": loose}))
}

#[test]
fn the_surf_test_map_is_sound_and_the_loose_one_is_flagged() {
    let (good, info) = surf_test_map(false);
    let rep = crate::editor::checks::ramps::report(&good);
    assert!(rep.seams.is_empty(), "{rep:?}");
    assert!(rep.exact_joints >= 30, "{rep:?} {info}");
    assert!(good.brushes.values().all(crate::editor::geom::is_valid));
    let (bad, _) = surf_test_map(true);
    let rep = crate::editor::checks::ramps::report(&bad);
    let steps = rep.seams.iter().filter(|s| s.kind == "step").count();
    assert!(steps >= 15, "{steps}: {rep:?}");
    // the straight ramp is the same in both
    assert!(bad.brushes.values().all(crate::editor::geom::is_valid));
}
