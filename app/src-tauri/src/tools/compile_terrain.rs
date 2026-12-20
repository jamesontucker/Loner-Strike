//! Terrain through the app's own compile pipeline (opt-in, needs the game and SDHLT):
//! - `real_compile_of_a_terrain_map`: de_ls_hills, a small bomb map on a sculpted terrain
//!   (hills, a valley, flat spawn pads, a bomb site with cover), compiled with the Normal preset;
//!   no leak, no errors, the BSP copied out for the bots;
//! - `terrain_budget_calibration`: terrains of several sizes and shapes, detail and world,
//!   compiled (Fast) to read SDHLT's own numbers for the Budget's estimate.
//!
//! `LS_APP_DIR=<scratch> LS_TEST_GAME=<Half-Life folder> LS_TEST_SDHLT_DIR=<.../tools/sdhlt/v1.3.1>
//! LS_TERRAIN_OUT=<folder> cargo test compile_terrain -- --ignored --nocapture --test-threads 1`

use super::*;
use crate::editor::doc::{Entity, GroupId, MapDocument, WorldSettings};
use crate::editor::history::{History, Tx};
use crate::editor::math::v3;
use crate::editor::terrain::{self as tr, CreateSpec, Stroke, StrokeState, Tool};

fn stroke(tool: Tool, dabs: &[[f64; 2]], radius: f64, strength: f64) -> Stroke {
    Stroke { tool, dabs: dabs.to_vec(), radius, strength, falloff: 0.6, height: None, seed: 11, whole: false }
}

fn sculpt(d: &mut MapDocument, h: &mut History, g: GroupId, s: &Stroke) {
    let mut st = StrokeState::new(tr::read(d, g).unwrap());
    st.apply(s);
    let mut tx = Tx::new(d, "Sculpt");
    tr::write_stroke(&mut tx, &st);
    tx.commit(h);
}

/// A sealed box round a terrain: walls from under its floor up to a sky ceiling.
fn room(d: &mut MapDocument, h: &mut History, half: f64, low: f64, top: f64) {
    let t = 32.0;
    for (a, b, tex) in [
        (v3(-half - t, -half - t, top), v3(half + t, half + t, top + t), "SKY"),
        (v3(-half - t, -half, low), v3(-half, half, top), "OUT_WALL5"),
        (v3(half, -half, low), v3(half + t, half, top), "OUT_WALL5"),
        (v3(-half - t, -half - t, low), v3(half + t, -half, top), "OUT_WALL5"),
        (v3(-half - t, half, low), v3(half + t, half + t, top), "OUT_WALL5"),
    ] {
        crate::editor::history::cmd_add_brush(d, h, crate::editor::ops::make_box(a, b, tex), "Box");
    }
}

/// A terrain map: `cols` x `cols` cells, the shape "flat", "hills" or "rough".
pub fn terrain_map(cols: usize, cell: f64, detail: bool, shape: &str) -> (MapDocument, GroupId) {
    let mut d = MapDocument::new();
    let mut h = History::default();
    d.world = WorldSettings { wads: vec!["halflife.wad".into(), "cstrike.wad".into()], keys: vec![("skyname".into(), "desert".into())] };
    let half = cols as f64 * cell / 2.0;
    let spec = CreateSpec { min: [-half, -half], max: [half, half], cell, height: 0.0, depth: 128.0, detail, name: Some("Hills".into()), rules: None, side: None, heights: None };
    let mut tx = Tx::new(&mut d, "Create terrain");
    let g = tr::create(&mut tx, &spec).unwrap();
    tx.commit(&mut h);
    let q = half / 2.0;
    match shape {
        "hills" => {
            for (x, y, r, n) in [(-q, -q, half * 0.45, 30), (q, q * 0.4, half * 0.5, 36), (0.0, q * 1.2, half * 0.3, 20), (-q * 1.3, q, half * 0.35, 24)] {
                sculpt(&mut d, &mut h, g, &stroke(Tool::Raise, &vec![[x, y]; n], r, 0.8));
            }
            sculpt(&mut d, &mut h, g, &stroke(Tool::Lower, &vec![[q * 0.3, -q]; 10], half * 0.35, 0.7));
            sculpt(&mut d, &mut h, g, &Stroke { whole: true, ..stroke(Tool::Smooth, &[], 64.0, 0.6) });
        }
        "rough" => {
            sculpt(&mut d, &mut h, g, &Stroke { whole: true, seed: 5, ..stroke(Tool::Noise, &[], half, 1.0) });
        }
        "bumpy" => {
            sculpt(&mut d, &mut h, g, &Stroke { whole: true, seed: 9, ..stroke(Tool::Noise, &[], half, 0.6) });
            sculpt(&mut d, &mut h, g, &Stroke { whole: true, ..stroke(Tool::Smooth, &[], 64.0, 0.8) });
        }
        _ => {}
    }
    let t = tr::read(&d, g).unwrap();
    let low = t.bottom - tr::SEAL_THICKNESS - 32.0;
    let top = t.heights.iter().copied().fold(0.0, f64::max) + 512.0;
    room(&mut d, &mut h, half, low, top);
    // something inside (the compiler fills the outside from it) and a sun
    let mut sp = Entity::new("info_player_start");
    sp.set("origin", &format!("0 0 {}", (t.height_at(&t.heights, 0.0, 0.0).unwrap() + 37.0).round()));
    crate::editor::history::cmd_add_entity(&mut d, &mut h, sp);
    let mut sun = Entity::new("light_environment");
    sun.set("origin", &format!("0 0 {}", (top - 64.0).round()));
    sun.set("pitch", "-55");
    sun.set("angle", "40");
    sun.set("_light", "255 244 220 230");
    crate::editor::history::cmd_add_entity(&mut d, &mut h, sun);
    (d, g)
}

/// de_ls_hills: a 2048 x 2048 terrain (64-unit cells) with hills, a valley, flat spawn pads east
/// (CT) and west (T), a bomb site in the north with crates, buy zones and a sun.
pub fn hills_map() -> MapDocument {
    let (mut d, g) = terrain_map(32, 64.0, true, "hills");
    let mut h = History::default();
    // (its own spawns and sun below)
    let extra: Vec<_> = d.entities.iter().filter(|(_, e)| matches!(e.classname(), "info_player_start" | "light_environment")).map(|(id, _)| *id).collect();
    crate::editor::history::cmd_delete(&mut d, &mut h, &[], &extra);
    // flat pads for the spawns and the site, then every slope made walkable for players and bots
    // (a hard-edged core the size of the pad: spawns stand on level ground, the edge eases into the hills)
    for (x, y, r) in [(800.0, 0.0, 300.0), (-800.0, 0.0, 300.0), (0.0, 640.0, 300.0)] {
        let mut s = stroke(Tool::Flatten, &[[x, y]], r, 1.0);
        s.falloff = 0.25;
        sculpt(&mut d, &mut h, g, &s);
    }
    sculpt(&mut d, &mut h, g, &Stroke { whole: true, ..stroke(Tool::Walkable, &[], 64.0, 1.0) });
    let t = tr::read(&d, g).unwrap();
    assert!(t.steep(&t.heights).is_empty(), "the test map is walkable everywhere");
    // the highest ground under a standing player's 32 x 32 box (a spawn any lower starts stuck in the ground)
    let ground = |x: f64, y: f64| [(0.0, 0.0), (-16.0, -16.0), (16.0, -16.0), (-16.0, 16.0), (16.0, 16.0)].iter().map(|(dx, dy)| t.height_at(&t.heights, x + dx, y + dy).unwrap()).fold(f64::NEG_INFINITY, f64::max);
    let mut ent = |class: &str, x: f64, y: f64, z: f64, angle: &str| {
        let mut e = Entity::new(class);
        e.set("origin", &format!("{} {} {}", x.round(), y.round(), z.round()));
        if !angle.is_empty() {
            e.set("angle", angle);
        }
        crate::editor::history::cmd_add_entity(&mut d, &mut h, e);
    };
    for i in 0..5 {
        let y = -192.0 + i as f64 * 96.0;
        ent("info_player_start", 800.0, y, ground(800.0, y) + 37.0, "180");
        ent("info_player_deathmatch", -800.0, y, ground(-800.0, y) + 37.0, "0");
    }
    let mut sun = Entity::new("light_environment");
    sun.set("origin", "0 0 600");
    sun.set("pitch", "-55");
    sun.set("angle", "40");
    sun.set("_light", "255 244 220 230");
    crate::editor::history::cmd_add_entity(&mut d, &mut h, sun);
    // brush entities: a bomb site and two buy zones over the ground, crates on the site
    let site_z = ground(0.0, 640.0);
    for (class, a, b) in [
        ("func_bomb_target", v3(-160.0, 480.0, site_z), v3(160.0, 800.0, site_z + 128.0)),
        ("func_buyzone", v3(640.0, -320.0, ground(800.0, 0.0) - 8.0), v3(960.0, 320.0, ground(800.0, 0.0) + 160.0)),
        ("func_buyzone", v3(-960.0, -320.0, ground(-800.0, 0.0) - 8.0), v3(-640.0, 320.0, ground(-800.0, 0.0) + 160.0)),
    ] {
        let id = crate::editor::history::cmd_add_brush(&mut d, &mut h, crate::editor::ops::make_box(a, b, "AAATRIGGER"), "Box");
        crate::editor::history::cmd_tie_to_entity(&mut d, &mut h, &[id], class).unwrap();
    }
    for (x, y, s) in [(-64.0, 600.0, 64.0), (40.0, 700.0, 48.0), (96.0, 560.0, 64.0)] {
        // sunk 8 into the ground so they sit on it
        crate::editor::history::cmd_add_brush(&mut d, &mut h, crate::editor::ops::make_box(v3(x, y, site_z - 8.0), v3(x + s, y + s, site_z + s), "OUT_BOX2"), "Box");
    }
    d
}

fn env() -> Option<(PathBuf, PathBuf)> {
    let (Ok(hl), Ok(install)) = (std::env::var("LS_TEST_GAME"), std::env::var("LS_TEST_SDHLT_DIR")) else {
        println!("set LS_TEST_GAME and LS_TEST_SDHLT_DIR to run this");
        return None;
    };
    let install = PathBuf::from(install);
    // (SDHLT's release zip, checked and unpacked as the app does, when it isn't there yet)
    if !is_installed(&install) {
        if let Ok(zip) = std::env::var("LS_TEST_SDHLT") {
            install_zip(Path::new(&zip), &install).unwrap();
        }
    }
    Some((PathBuf::from(hl), install))
}

/// Compiles `doc` as `name` with `preset`; (the BSP, the log, seconds per stage, problems).
fn compile(hl: &Path, install: &Path, name: &str, doc: MapDocument, preset: Preset) -> (PathBuf, String, Vec<(String, f64)>, Vec<Problem>) {
    match try_compile(hl, install, name, doc, preset) {
        Ok(x) => x,
        Err((e, log, problems)) => panic!("{e}\n{log}\n{problems:#?}"),
    }
}

#[allow(clippy::type_complexity)]
fn try_compile(hl: &Path, install: &Path, name: &str, doc: MapDocument, preset: Preset) -> Result<(PathBuf, String, Vec<(String, f64)>, Vec<Problem>), (String, String, Vec<Problem>)> {
    assert!(is_installed(install));
    let client = crate::steam::Install { hl: hl.to_path_buf(), kind: "windows".into(), bottle: None, games: vec!["cstrike".into()], dedicated: false };
    let mut layout = layout_for(&client, install, true).unwrap();
    layout.work = layout.work.join(format!("terrain-{}", std::process::id()));
    // a slot's share of the PC: SDHLT below normal priority with 4 threads
    layout.threads = Some(4);
    let dirs = crate::goldsrc::wad::search_dirs(hl, false);
    let p = Plan { layout: layout.clone(), install_from: install.to_path_buf(), name: name.into(), preset, doc, wad_dirs: dirs, maps: None, warnings: vec![], folder: None, assets: None, recipe: None, not_in_game: None };
    begin("compile", "test").unwrap();
    let t0 = std::time::Instant::now();
    let r = run_compile(p);
    let secs = t0.elapsed().as_secs_f64();
    let (log, problems, stages) = with_job(|j| (j.log.join("\n"), j.problems.clone(), j.stages.iter().map(|s| (s.stage.id().to_string(), match (s.started, s.ended) { (Some(a), Some(b)) => (b - a).as_secs_f64(), _ => 0.0 })).collect::<Vec<_>>())).unwrap();
    finish(r.clone());
    let v = match r {
        Ok(v) => v.unwrap(),
        Err(e) => return Err((e, log, problems)),
    };
    let mut stages = stages;
    stages.push(("total".into(), secs));
    Ok((PathBuf::from(v["bsp"].as_str().unwrap()), log, stages, problems))
}

/// SDHLT's final numbers as "name=used/max" (the "*" rows too: worldleaves, worldfaces, AllocBlock).
fn chart_line(log: &str) -> String {
    chart_values(log).into_iter().map(|(n, _, line)| format!("{n}={}", line.split_whitespace().find(|w| w.contains('/')).unwrap_or(""))).collect::<Vec<_>>().join(" ")
}

#[test]
#[ignore]
fn real_compile_of_a_terrain_map() {
    let Some((hl, install)) = env() else { return };
    let doc = hills_map();
    let brushes = doc.brushes.len();
    let g = tr::list(&doc)[0];
    let t = tr::read(&doc, g).unwrap();
    println!("TERRAIN de_ls_hills: {} pieces, {} brushes in the map, ground {}..{}, budget estimate {}", t.tris.iter().flatten().count(), brushes,
        t.heights.iter().copied().fold(f64::INFINITY, f64::min), t.heights.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        crate::tools::editor::terrain::budget(&doc, Some(g), &crate::tools::editor::terrain::features(&t, &tr::shape(&t)), 64.0, t.size()));
    // the editor's own Checks: nothing stuck in the ground, no faces too steep to walk
    let found = crate::editor::checks::run_with(&doc, None, &crate::editor::checks::Options { map: "de_ls_hills".into(), ..Default::default() });
    for i in &found {
        println!("CHECK {} {:?}: {}", i.code, i.level, i.message);
    }
    assert!(!found.iter().any(|i| i.code.contains("stuck") || i.code == "terrain-steep"), "the spawns stand clear and every slope is walkable");
    let out = std::env::var("LS_TERRAIN_OUT").map(PathBuf::from).ok();
    if let Some(o) = &out {
        std::fs::create_dir_all(o).unwrap();
        // the project and its .map, for opening in the editor
        std::fs::write(o.join("de_ls_hills.lsmap"), doc.to_json()).unwrap();
        std::fs::write(o.join("de_ls_hills.map"), crate::editor::mapfile::write_map(&doc, &crate::editor::mapfile::WriteOptions::export()).unwrap()).unwrap();
    }
    let (bsp, log, stages, problems) = compile(&hl, &install, "de_ls_hills", doc, Preset::Normal);
    println!("{log}");
    println!("STAGES {stages:?} {:?}", stage_secs(&log));
    for (name, pct, line) in chart_values(&log) {
        println!("CHART {name} {pct:.1}% {line}");
    }
    println!("CHARTLINE {}", chart_line(&log));
    assert!(!log.to_ascii_lowercase().contains("leak"), "no leak");
    assert!(problems.iter().all(|p| p.level != "error"), "{problems:#?}");
    assert!(crate::goldsrc::bsp::Bsp::open(&bsp, false).is_ok());
    if let Some(o) = &out {
        std::fs::copy(&bsp, o.join("de_ls_hills.bsp")).unwrap();
        std::fs::write(o.join("de_ls_hills.compile.log"), &log).unwrap();
        println!("BSP {}", o.join("de_ls_hills.bsp").display());
    }
}

#[test]
#[ignore]
fn terrain_budget_calibration() {
    let Some((hl, install)) = env() else { return };
    let only = std::env::var("LS_CAL_ONLY").unwrap_or_default();
    for detail in [true, false] {
        for cols in [16usize, 32, 48] {
            for shape in ["flat", "hills", "rough", "bumpy"] {
                let tag = format!("{}{}{}", if detail { "d" } else { "w" }, cols, &shape[..1]);
                if !only.is_empty() && !only.split(',').any(|x| x == tag) {
                    continue;
                }
                let (doc, g) = terrain_map(cols, 64.0, detail, shape);
                let t = tr::read(&doc, g).unwrap();
                let s = tr::shape(&t);
                let head = format!("CAL {tag} pieces={} sloped={} planes={} edges={} creases={} crease_deg={:.0} cols={}", s.pieces, s.sloped, s.planes, s.edge_sides, s.creases, s.crease_deg, cols);
                match try_compile(&hl, &install, &format!("cal_{tag}"), doc, Preset::Fast) {
                    Ok((_, log, stages, problems)) => {
                        assert!(problems.iter().all(|p| p.level != "error"), "{tag}: {problems:#?}");
                        println!("{head} | {} | {:?}", chart_line(&log), stages.last());
                    }
                    Err((e, log, _)) => println!("{head} | FAILED {e} | {}", log.lines().filter(|l| l.contains("Exceeded") || l.starts_with("Error")).collect::<Vec<_>>().join(" / ")),
                }
            }
        }
    }
}

/// The stages' own times from a compile log ("N seconds elapsed" after each "> sdHLxxx" line).
fn stage_secs(log: &str) -> Vec<(String, f64)> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for l in log.lines() {
        if let Some(rest) = l.strip_prefix("> ") {
            cur = rest.split_whitespace().next().unwrap_or("").to_string();
        } else if let Some(n) = l.split_once(" seconds elapsed").and_then(|(n, _)| n.trim().parse::<f64>().ok()) {
            out.push((cur.clone(), n));
        }
    }
    out
}

/// de_ls_hills compiled (Normal) as detail and as world brushes: what detail buys in VIS time.
#[test]
#[ignore]
fn terrain_detail_or_world() {
    let Some((hl, install)) = env() else { return };
    let detail = hills_map();
    let mut world = detail.clone();
    let g = tr::list(&world)[0];
    let t = tr::read(&world, g).unwrap();
    let mut h = History::default();
    let mut tx = Tx::new(&mut world, "Settings");
    tr::apply_settings(&mut tx, &t, &tr::Settings { detail: Some(false), ..Default::default() }).unwrap();
    tx.commit(&mut h);
    for (name, doc) in [("hills_detail", detail), ("hills_world", world)] {
        let (_, log, _, problems) = compile(&hl, &install, name, doc, Preset::Normal);
        assert!(problems.iter().all(|p| p.level != "error"));
        println!("VISCOST {name} {:?} | {}", stage_secs(&log), chart_line(&log));
    }
}
