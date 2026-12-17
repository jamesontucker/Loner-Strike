//! import(export(x)) == x for Hammer .rmf and J.A.C.K. .jmf, on hand-built maps and (with
//! LS_TEST_MAPS_DIR) on real map sources.

use super::*;
use crate::editor::doc::{Face, Group, VisSet};
use crate::editor::geom::{brush_polygons, is_valid};
use crate::editor::math::v3;
use crate::editor::ops::make_box;
use crate::editor::rmf::{read_jmf, read_rmf};
use std::collections::BTreeMap;

fn entity_sig(e: &Entity) -> String {
    e.keys.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("\u{1}")
}

fn textures(b: &Brush) -> String {
    let mut t: Vec<String> = b.faces.iter().map(|f| f.texture.to_ascii_lowercase()).collect();
    t.sort();
    t.join(",")
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * (1.0 + a.abs().max(b.abs()) * 1e-3)
}

/// Two faces are the same: texture, plane (32-bit files round corners to about 2e-4 units out at
/// 4096, and a sliver face's plane tilts with them) and alignment.
fn same_face(a: &Face, b: &Face) -> bool {
    let (Some(p), Some(q)) = (a.plane(), b.plane()) else { return false };
    let (x, y) = (&a.align, &b.align);
    a.texture.eq_ignore_ascii_case(&b.texture)
        && p.normal.approx_eq(q.normal, 2e-3)
        && x.u_axis.approx_eq(y.u_axis, 1e-4)
        && x.v_axis.approx_eq(y.v_axis, 1e-4)
        && close(x.u_offset, y.u_offset, 0.01)
        && close(x.v_offset, y.v_offset, 0.01)
        && close(x.rotation, y.rotation, 0.01)
        && close(x.scale_u, y.scale_u, 1e-4)
        && close(x.scale_v, y.scale_v, 1e-4)
}

/// Two brushes are the same: the same faces (texture, facing, alignment) and the same corners
/// (to 0.05 units), and the same invalid-solid corners when they have them.
fn same_brush(a: &Brush, b: &Brush) -> bool {
    if a.faces.len() != b.faces.len() || a.shape.is_some() != b.shape.is_some() {
        return false;
    }
    if !a.faces.iter().all(|f| b.faces.iter().any(|g| same_face(f, g))) {
        return false;
    }
    let (va, vb) = (crate::editor::geom::brush_vertices(a), crate::editor::geom::brush_vertices(b));
    va.len() == vb.len() && va.iter().all(|p| vb.iter().any(|q| p.approx_eq(*q, 0.05)))
}

/// A group by what's in it (ids and names don't matter: the formats have no group names),
/// bottom up, without any number that rounding could move.
fn group_ids(d: &MapDocument) -> BTreeMap<GroupId, String> {
    // what's directly in each group, worked out once
    let mut direct: BTreeMap<GroupId, Vec<String>> = BTreeMap::new();
    for b in d.brushes.values().filter(|b| b.entity.is_none()) {
        if let Some(g) = b.group {
            direct.entry(g).or_default().push(format!("b{}", textures(b)));
        }
    }
    let mut owner_group: BTreeMap<EntityId, GroupId> = BTreeMap::new();
    for b in d.brushes.values() {
        if let (Some(e), Some(g)) = (b.entity, b.group) {
            owner_group.entry(e).or_insert(g);
        }
    }
    for (i, e) in &d.entities {
        if let Some(g) = e.group.or_else(|| owner_group.get(i).copied()) {
            direct.entry(g).or_default().push(format!("e{}", entity_sig(e)));
        }
    }
    let mut gid: BTreeMap<GroupId, String> = BTreeMap::new();
    for _ in 0..70 {
        let mut changed = false;
        for g in d.groups.keys() {
            let mut parts = direct.get(g).cloned().unwrap_or_default();
            parts.extend(d.groups.iter().filter(|(_, x)| x.parent == Some(*g)).map(|(c, _)| format!("g{}", gid.get(c).cloned().unwrap_or_default())));
            parts.sort();
            let s = format!("[{}]", parts.join(","));
            if gid.get(g) != Some(&s) {
                gid.insert(*g, s);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    gid
}

/// What's different between two maps, in words (empty: the same map). `one_vis`: compare
/// visgroups as Hammer keeps them (each thing in its first one only).
fn differences(a: &MapDocument, b: &MapDocument, one_vis: bool) -> Vec<String> {
    let mut out = Vec::new();
    if a.world.keys != b.world.keys {
        out.push(format!("world keys {:?} vs {:?}", a.world.keys, b.world.keys));
    }
    if a.world.wads != b.world.wads {
        out.push(format!("wads {:?} vs {:?}", a.world.wads, b.world.wads));
    }
    let (ga, gb) = (group_ids(a), group_ids(b));
    let mut gl: Vec<&String> = ga.values().collect();
    let mut gm: Vec<&String> = gb.values().collect();
    gl.sort();
    gm.sort();
    if gl != gm {
        out.push(format!("groups differ ({} vs {})", ga.len(), gb.len()));
    }
    let owner = |d: &MapDocument, x: &Brush| x.entity.and_then(|e| d.entities.get(&e)).map(entity_sig).unwrap_or_else(|| "world".into());
    let group = |g: &BTreeMap<GroupId, String>, x: &Brush| if x.entity.is_some() { String::new() } else { x.group.and_then(|i| g.get(&i).cloned()).unwrap_or_default() };
    // brushes matched one to one: same owner, group and textures, nearest first
    let key = |d: &MapDocument, g: &BTreeMap<GroupId, String>, x: &Brush| format!("{}|{}|{}", owner(d, x), group(g, x), textures(x));
    let mut pool: BTreeMap<String, Vec<(Vec3, &Brush)>> = BTreeMap::new();
    for x in b.brushes.values() {
        pool.entry(key(b, &gb, x)).or_default().push((crate::editor::geom::brush_bounds(x).center(), x));
    }
    let mut missing = 0;
    for x in a.brushes.values() {
        let c = crate::editor::geom::brush_bounds(x).center();
        let list = pool.entry(key(a, &ga, x)).or_default();
        let mut order: Vec<usize> = (0..list.len()).collect();
        order.sort_by(|i, j| (list[*i].0 - c).len().total_cmp(&(list[*j].0 - c).len()));
        match order.into_iter().take(8).find(|i| same_brush(x, list[*i].1)) {
            Some(i) => {
                list.swap_remove(i);
            }
            None => {
                missing += 1;
                if missing <= 3 {
                    out.push(format!("brush at {c:?} ({}) has no match", textures(x)));
                }
            }
        }
    }
    let left: usize = pool.values().map(Vec::len).sum();
    if missing > 0 || left > 0 {
        out.push(format!("{missing} brushes not matched, {left} new ones"));
    }
    let ents = |d: &MapDocument, g: &BTreeMap<GroupId, String>| {
        let mut v: Vec<String> = d.entities.iter().map(|(i, e)| format!("{}@{}", entity_sig(e), entity_group(d, *i, e).and_then(|x| g.get(&x).cloned()).unwrap_or_default())).collect();
        v.sort();
        v
    };
    let (ea, eb) = (ents(a, &ga), ents(b, &gb));
    if ea != eb {
        let gone: Vec<&String> = ea.iter().filter(|x| !eb.contains(x)).take(2).collect();
        out.push(format!("entities differ ({} vs {}), e.g. {gone:?}", ea.len(), eb.len()));
    }
    let vis = |d: &MapDocument, first_only: bool| {
        // (Hammer's way: each thing in the first set it's in, by id)
        let mut seen: std::collections::HashSet<(bool, u64)> = std::collections::HashSet::new();
        let mut v: Vec<(String, Vec<String>)> = d
            .editor
            .vis_sets
            .iter()
            .map(|s| {
                let mut m: Vec<String> = Vec::new();
                for i in &s.brushes {
                    if let Some(x) = d.brushes.get(i).filter(|_| !first_only || seen.insert((true, i.0))) {
                        m.push(format!("b{}{:?}", textures(x), crate::editor::geom::brush_bounds(x).center().snapped(8.0)));
                    }
                }
                for i in &s.entities {
                    if let Some(e) = d.entities.get(i).filter(|_| !first_only || seen.insert((false, i.0))) {
                        m.push(entity_sig(e));
                    }
                }
                m.sort();
                (s.name.clone(), m)
            })
            .filter(|(_, m)| !m.is_empty())
            .collect();
        v.sort();
        v
    };
    let (va, vb) = (vis(a, one_vis), vis(b, false));
    if va != vb {
        let first = va.iter().zip(&vb).find(|(x, y)| x != y).map(|(x, y)| format!("{} ({} things) vs {} ({} things)", x.0, x.1.len(), y.0, y.1.len()));
        out.push(format!("visgroups differ ({} vs {}): {}", va.len(), vb.len(), first.unwrap_or_default()));
    }
    out
}

fn both_ways(a: &MapDocument) -> (MapDocument, MapDocument) {
    let rmf = write_rmf(a);
    let jmf = write_jmf(a);
    (read_rmf(&rmf.bytes).unwrap().doc, read_jmf(&jmf.bytes).unwrap().doc)
}

#[test]
fn hand_built_rmf_and_jmf_come_back_the_same() {
    for (what, bytes, jmf) in [("rmf", crate::editor::rmf::tests::sample_rmf(), false), ("jmf 121", crate::editor::rmf::tests::sample_jmf(121), true), ("jmf 122", crate::editor::rmf::tests::sample_jmf(122), true)] {
        let a = if jmf { read_jmf(&bytes).unwrap().doc } else { read_rmf(&bytes).unwrap().doc };
        assert!(!a.brushes.is_empty() && !a.entities.is_empty(), "{what}");
        let (via_rmf, via_jmf) = both_ways(&a);
        assert_eq!(differences(&a, &via_rmf, true), Vec::<String>::new(), "{what} -> rmf -> back");
        assert_eq!(differences(&a, &via_jmf, false), Vec::<String>::new(), "{what} -> jmf -> back");
        // and once more: a second trip changes nothing
        let (again, _) = both_ways(&via_rmf);
        assert_eq!(differences(&a, &again, true), Vec::<String>::new(), "{what} twice");
    }
}

/// A map with what the formats can hold: nested groups, a brush entity in a group, a point
/// entity, visgroups (one thing in two), a slanted brush, an invalid solid, Cyrillic text.
fn rich() -> MapDocument {
    let mut d = MapDocument::new();
    d.world.set_wad_key("\\half-life\\valve\\halflife.wad;cstrike.wad");
    d.world.keys.push(("skyname".into(), "de_storm".into()));
    d.world.keys.push(("message".into(), "Карта".into()));
    let outer = d.insert_group(Group { name: "Outer".into(), ..Default::default() });
    let inner = d.insert_group(Group { name: "Inner".into(), parent: Some(outer), ..Default::default() });
    let mut floor = make_box(v3(-256.0, -256.0, -16.0), v3(256.0, 256.0, 0.0), "CRATE01");
    floor.faces[0].align.u_offset = 12.0;
    floor.faces[0].align.scale_u = 0.5;
    floor.faces[0].align.rotation = 15.0;
    let fl = d.insert_brush(floor);
    let mut wall = make_box(v3(0.0, 0.0, 0.0), v3(16.0, 128.0, 128.0), "WALL");
    wall.group = Some(inner);
    let wall_id = d.insert_brush(wall);
    // a slanted brush (turned 30 degrees)
    let ramp = crate::editor::ops::rotate(&make_box(v3(64.0, 64.0, 0.0), v3(128.0, 96.0, 32.0), "RAMP"), Vec3::Z, 30.0, v3(96.0, 80.0, 0.0), true).unwrap();
    d.insert_brush(ramp);
    // an invalid solid: the cube's top corner pushed in
    let mut bent = make_box(v3(300.0, 0.0, 0.0), v3(364.0, 64.0, 64.0), "BENT");
    let mut s = brush_polygons(&bent);
    for l in &mut s {
        for p in l.iter_mut() {
            if p.approx_eq(v3(364.0, 64.0, 64.0), 1e-6) {
                *p = v3(348.0, 48.0, 32.0);
            }
        }
    }
    bent.shape = Some(s);
    d.insert_brush(bent);
    // a door in the outer group
    let mut door = Entity::new("func_door");
    door.set("targetname", "door1");
    door.set("speed", "100");
    door.set("spawnflags", "256");
    door.group = Some(outer);
    let de = d.insert_entity(door);
    let mut db = make_box(v3(32.0, 0.0, 0.0), v3(40.0, 64.0, 96.0), "DOOR");
    db.entity = Some(de);
    d.insert_brush(db);
    let mut spawn = Entity::new("info_player_start");
    spawn.set("angles", "0 90 0");
    spawn.set("origin", "-64 -64 36");
    let sp = d.insert_entity(spawn);
    d.editor.vis_sets.push(VisSet { name: "Floors".into(), brushes: vec![fl, wall_id], entities: vec![] });
    d.editor.vis_sets.push(VisSet { name: "Спавны".into(), brushes: vec![wall_id], entities: vec![sp] });
    d
}

#[test]
fn groups_visgroups_entities_and_invalid_solids_survive() {
    let a = rich();
    let (via_rmf, via_jmf) = both_ways(&a);
    // J.A.C.K. keeps everything
    assert_eq!(differences(&a, &via_jmf, false), Vec::<String>::new());
    // the invalid solid is still one, corner for corner (for Triangulate in either editor)
    let bent = via_jmf.brushes.values().find(|b| b.faces.iter().any(|f| f.texture == "BENT")).unwrap();
    assert!(bent.shape.is_some());
    assert!(via_rmf.brushes.values().find(|b| b.faces.iter().any(|f| f.texture == "BENT")).unwrap().shape.is_some());
    // Hammer keeps one visgroup per object: the wall is only in the first, and the export says so
    assert_eq!(differences(&a, &via_rmf, true), Vec::<String>::new());
    assert_eq!(via_rmf.editor.vis_sets.iter().find(|v| v.name == "Спавны").map(|v| v.brushes.len()), Some(0));
    assert!(write_rmf(&a).notes.iter().any(|n| n.contains("one visgroup per object")), "{:?}", write_rmf(&a).notes);
    // Cyrillic went out in Windows-1251 and came back
    assert_eq!(via_rmf.world.get("message"), Some("Карта"));
    assert!(write_rmf(&a).notes.iter().all(|n| !n.contains("can't hold")));
    // every plain brush is still valid; nesting kept
    assert!(via_rmf.brushes.values().filter(|b| b.shape.is_none()).all(is_valid));
    assert_eq!(via_rmf.groups.values().filter(|g| g.parent.is_some()).count(), 1);
}

#[test]
fn layers_become_visgroups_and_long_values_are_cut_with_a_note() {
    let mut d = MapDocument::new();
    let layer = d.insert_group(Group { name: "Lights".into(), layer: true, ..Default::default() });
    let mut b = make_box(Vec3::ZERO, v3(32.0, 32.0, 32.0), "X");
    b.group = Some(layer);
    d.insert_brush(b);
    let mut e = Entity::new("game_text");
    e.set("origin", "0 0 64");
    e.set("message", &"a".repeat(400));
    d.insert_entity(e);
    let out = write_rmf(&d);
    let back = read_rmf(&out.bytes).unwrap().doc;
    assert!(back.groups.is_empty());
    assert_eq!(back.editor.vis_sets.len(), 1);
    assert_eq!(back.editor.vis_sets[0].name, "Lights");
    assert_eq!(back.editor.vis_sets[0].brushes.len(), 1);
    assert_eq!(back.entities.values().next().unwrap().get("message").map(str::len), Some(254));
    assert!(out.notes.iter().any(|n| n.contains("254")), "{:?}", out.notes);
    // J.A.C.K. has no such limit
    let j = read_jmf(&write_jmf(&d).bytes).unwrap().doc;
    assert_eq!(j.entities.values().next().unwrap().get("message").map(str::len), Some(400));
}

#[test]
fn an_empty_map_writes_and_reads() {
    let d = MapDocument::new();
    assert!(read_rmf(&write_rmf(&d).bytes).unwrap().doc.brushes.is_empty());
    assert!(read_jmf(&write_jmf(&d).bytes).unwrap().doc.brushes.is_empty());
}

/// Real map sources: every .rmf and .jmf under LS_TEST_MAPS_DIR goes out as .rmf and as .jmf and
/// back, and must be the same map (`LS_TEST_MAPS_DIR=<folder> cargo test real_maps_round_trip --
/// --ignored --nocapture`).
#[test]
#[ignore]
fn real_maps_round_trip() {
    let Ok(dir) = std::env::var("LS_TEST_MAPS_DIR") else { return };
    let mut files = Vec::new();
    fn walk(p: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(p).into_iter().flatten().flatten() {
            let q = e.path();
            if q.is_dir() {
                walk(&q, out);
            } else if q.extension().is_some_and(|x| x.eq_ignore_ascii_case("rmf") || x.eq_ignore_ascii_case("jmf")) {
                out.push(q);
            }
        }
    }
    walk(std::path::Path::new(&dir), &mut files);
    files.sort();
    assert!(!files.is_empty(), "no .rmf or .jmf under {dir}");
    let mut failed = Vec::new();
    for f in &files {
        let bytes = std::fs::read(f).unwrap();
        let rmf = f.extension().is_some_and(|x| x.eq_ignore_ascii_case("rmf"));
        let im = if rmf { read_rmf(&bytes) } else { read_jmf(&bytes) };
        let a = match im {
            Ok(i) => i.doc,
            Err(e) => {
                println!("SKIP {} (can't read: {e})", f.display());
                continue;
            }
        };
        let invalid = a.brushes.values().filter(|b| b.shape.is_some()).count();
        let t = std::time::Instant::now();
        let (via_rmf, via_jmf) = both_ways(&a);
        let (dr, dj) = (differences(&a, &via_rmf, true), differences(&a, &via_jmf, false));
        println!(
            "{} {}: {} brushes ({} invalid solids), {} entities, {} groups, {} visgroups; via .rmf {}, via .jmf {} ({} ms)",
            if dr.is_empty() && dj.is_empty() { "SAME" } else { "DIFF" },
            f.file_name().unwrap().to_string_lossy(),
            a.brushes.len(), invalid, a.entities.len(), a.groups.len(), a.editor.vis_sets.len(),
            if dr.is_empty() { "same" } else { "DIFFERENT" }, if dj.is_empty() { "same" } else { "DIFFERENT" },
            t.elapsed().as_millis()
        );
        for d in dr.iter().map(|x| format!("  rmf: {x}")).chain(dj.iter().map(|x| format!("  jmf: {x}"))) {
            println!("{d}");
        }
        if !(dr.is_empty() && dj.is_empty()) {
            failed.push(f.display().to_string());
        }
    }
    assert!(failed.is_empty(), "not the same after the round trip: {failed:?}");
}
