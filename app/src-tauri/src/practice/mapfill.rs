//! Drills on any map: a drill made for "any map" gets its spots from the map itself when it starts
//! (the map's nav, bomb sites and spawns, and the BSP for line of sight), so classic 1.6 maps from
//! GameBanana just work:
//! - aim: bots in rings at 1.6 ranges (WEAPONS-1.6.md: 250-400, 400-650, 650-900, 900-1300 u)
//!   that you can see from where you start;
//! - prefire: the nav's in-cover hiding spots along the way from the T spawn to a bomb site;
//! - retakes: the bomb on each site's middle, Ts on hiding spots around it, CTs coming from the CT
//!   spawn and the other site at varied distances;
//! - executes: Career's playbook machinery (career/playbook.rs): your own Tactics plans (a side
//!   with none plays a plain era book), the chosen plan drilled, against a sparring style's book.

use super::drill::{Bot, Drill, Plant, Spawn};
use crate::career::playbook;
use crate::goldsrc::nav::Nav;
use crate::tools::tactics::format::Tactics;
use serde_json::{json, Value};

pub struct MapCtx {
    pub nav: Nav,
    pub graph: playbook::Graph,
    pub at: playbook::Places,
    pub hulls: Option<crate::goldsrc::hull::MapHulls>,
}

/// The map's nav, walkable graph, spawns and sites (None: no nav or no bomb sites)
pub fn load(g: &crate::game::Game, map: &str) -> Option<MapCtx> {
    let m = crate::tools::mapinfo::locate(g, map)?;
    let nav = m.sibling("nav").and_then(|p| std::fs::read(p).ok()).and_then(|b| Nav::parse(&b).ok())?;
    let bytes = std::fs::read(&m.bsp).ok()?;
    let bsp = crate::goldsrc::bsp::Bsp::open(&m.bsp, false).ok()?;
    let marks = crate::tools::overview::find_marks(map, &bsp, &crate::goldsrc::entities::parse(&bsp.entities));
    let mut graph = playbook::Graph::new(&nav);
    let first = playbook::places(&graph, &nav, &marks)?;
    graph.keep_reachable(&[first.t, first.ct]);
    let at = playbook::places(&graph, &nav, &marks)?;
    let hulls = crate::goldsrc::hull::MapHulls::parse(&bytes).ok();
    Some(MapCtx { nav, graph, at, hulls })
}

fn d2(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn yaw_to(from: [f32; 3], to: [f32; 3]) -> f32 {
    (to[1] - from[1]).atan2(to[0] - from[0]).to_degrees()
}

/// A standing player's eyes at `a` (a floor point) see a standing player's head at `b`
fn sees(h: &Option<crate::goldsrc::hull::MapHulls>, a: [f32; 3], b: [f32; 3]) -> bool {
    let Some(h) = h else { return true };
    let eye = [a[0], a[1], a[2] + 64.0];
    let head = [b[0], b[1], b[2] + 60.0];
    h.trace(0, eye, head).fraction >= 0.999
}

/// In-cover hiding spots (the nav's), reachable
fn cover_spots(c: &MapCtx) -> Vec<[f32; 3]> {
    c.nav.areas.iter().flat_map(|a| a.hiding.iter()).filter(|h| h.flags & 0x01 != 0).map(|h| h.pos).collect()
}

/// Keeps points at least `gap` apart, in order
fn spread(pts: Vec<[f32; 3]>, gap: f32, max: usize) -> Vec<[f32; 3]> {
    let mut out: Vec<[f32; 3]> = vec![];
    for p in pts {
        if out.len() >= max {
            break;
        }
        if out.iter().all(|q| d2(*q, p) >= gap) {
            out.push(p);
        }
    }
    out
}

/// Fills a drill made for any map with this map's spots (a drill that has spots keeps them).
/// `site`: "a", "b" or "" (prefire: A; retakes: both).
pub fn fill(d: &mut Drill, c: &MapCtx) {
    match d.kind.as_str() {
        "aim" if d.bots.is_empty() => fill_aim(d, c),
        "prefire" if d.bots.is_empty() => fill_prefire(d, c),
        "retake" if d.plants.is_empty() => fill_retake(d, c),
        "grenades" if d.bots.is_empty() && d.tools.iter().any(|t| t == "flashcheck") => fill_flash(d, c),
        _ => {}
    }
}

fn fill_aim(d: &mut Drill, c: &MapCtx) {
    // stand at the CT spawn (more open on most maps), bots around it in 1.6 rings you can see
    let me = c.at.ct;
    let rings: [(f32, f32, &str); 4] = [(250.0, 400.0, "near"), (400.0, 650.0, "mid"), (650.0, 900.0, "far"), (900.0, 1300.0, "xfar")];
    let mut order = 1;
    for (lo, hi, row) in rings {
        let mut pts: Vec<[f32; 3]> = c.nav.areas.iter().map(|a| a.center()).filter(|p| (lo..hi).contains(&d2(me, *p)) && (p[2] - me[2]).abs() < 200.0 && sees(&c.hulls, me, *p)).collect();
        // (spread around: by angle from you)
        pts.sort_by(|a, b| yaw_to(me, *a).partial_cmp(&yaw_to(me, *b)).unwrap_or(std::cmp::Ordering::Equal));
        for p in spread(pts, 160.0, 8) {
            d.bots.push(Bot { x: p[0], y: p[1], z: p[2] + 36.0, yaw: yaw_to(p, me), stance: "stand".into(), moves: "hold".into(), team: "ct".into(), order, name: row.into(), width: 96, armor: -1, helmet: -1, ..Default::default() });
            order += 1;
        }
    }
    d.spawns.push(Spawn { x: me[0], y: me[1], z: me[2] + 36.0, yaw: 0.0, team: "t".into(), ..Default::default() });
    d.rules.humans = "t".into();
}

fn site_of(c: &MapCtx, want: &str) -> Option<(String, [f32; 3])> {
    let want = want.to_ascii_uppercase();
    c.at.sites.iter().find(|(n, _)| want.is_empty() || n.eq_ignore_ascii_case(&want)).cloned()
}

fn fill_prefire(d: &mut Drill, c: &MapCtx) {
    let Some((name, site)) = site_of(c, if d.site.is_empty() { "a" } else { &d.site }) else { return };
    let route = c.graph.route(c.at.t, site, None);
    if route.broken {
        return;
    }
    // hiding spots within 250 u of the way, beyond the first 600 u, ordered along it
    let along = |p: [f32; 3]| -> Option<(f32, f32)> {
        let mut best: Option<(f32, f32)> = None;
        let mut run = 0.0;
        for w in route.pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = dx.hypot(dy).max(0.001);
            let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (len * len)).clamp(0.0, 1.0);
            let off = (p[0] - (a[0] + dx * t)).hypot(p[1] - (a[1] + dy * t));
            if best.is_none_or(|(o, _)| off < o) {
                best = Some((off, run + len * t));
            }
            run += len;
        }
        best
    };
    let mut cand: Vec<(f32, [f32; 3])> = cover_spots(c).into_iter().filter_map(|p| along(p).filter(|(off, at)| *off < 250.0 && *at > 600.0).map(|(_, at)| (at, p))).collect();
    cand.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let pts = spread(cand.into_iter().map(|(_, p)| p).collect(), 180.0, 9);
    for (i, p) in pts.iter().enumerate() {
        // facing back down the way the T comes
        let prev = if i == 0 { c.at.t } else { pts[i - 1] };
        d.bots.push(Bot { x: p[0], y: p[1], z: p[2] + 36.0, yaw: yaw_to(*p, prev), stance: if i % 3 == 1 { "duck".into() } else { "stand".into() }, moves: "hold".into(), team: "ct".into(), order: i as u32 + 1, name: format!("{name} {}", i + 1), width: 64, armor: -1, helmet: -1, ..Default::default() });
    }
    d.spawns.push(Spawn { x: c.at.t[0], y: c.at.t[1], z: c.at.t[2] + 36.0, yaw: yaw_to(c.at.t, site), team: "t".into(), ..Default::default() });
    d.rules.humans = "t".into();
    if d.name.is_empty() || d.builtin {
        d.name = format!("Prefire: T spawn to {name}");
    }
}

fn fill_retake(d: &mut Drill, c: &MapCtx) {
    let cover = cover_spots(c);
    for (name, mid) in &c.at.sites {
        let site = name.to_ascii_lowercase();
        if !d.site.is_empty() && !d.site.eq_ignore_ascii_case(&site) {
            continue;
        }
        d.plants.push(Plant { site: site.clone(), x: mid[0], y: mid[1], z: mid[2] + 8.0 });
        // Ts: hiding spots 200-800 u from the bomb that see it, looking toward where CTs come from
        let mut ts: Vec<[f32; 3]> = cover.iter().copied().filter(|p| (200.0..800.0).contains(&d2(*p, *mid)) && (p[2] - mid[2]).abs() < 160.0 && sees(&c.hulls, *p, *mid)).collect();
        ts.sort_by(|a, b| d2(*a, *mid).partial_cmp(&d2(*b, *mid)).unwrap_or(std::cmp::Ordering::Equal));
        for p in spread(ts, 200.0, 6) {
            d.bots.push(Bot { x: p[0], y: p[1], z: p[2] + 36.0, yaw: yaw_to(p, c.at.ct), stance: "stand".into(), moves: "hold".into(), team: "t".into(), site: site.clone(), name: format!("{name} post"), width: 64, armor: -1, helmet: -1, ..Default::default() });
        }
        // CTs: along the ways from the CT spawn and from the other site, 45-70% of the way
        let mut from = vec![c.at.ct];
        from.extend(c.at.sites.iter().filter(|(n, _)| n != name).map(|(_, p)| *p));
        for f in from {
            let r = c.graph.route(f, *mid, None);
            if r.broken {
                continue;
            }
            for k in [0.45, 0.58, 0.7] {
                let p2 = playbook::along(&r.pts, r.len * k);
                let z = c.nav.areas.iter().filter(|a| p2[0] >= a.lo[0] && p2[0] <= a.hi[0] && p2[1] >= a.lo[1] && p2[1] <= a.hi[1]).map(|a| a.center()[2]).next().unwrap_or(mid[2]);
                d.spawns.push(Spawn { x: p2[0], y: p2[1], z: z + 36.0, yaw: yaw_to([p2[0], p2[1], z], *mid), team: "ct".into(), site: site.clone(), ..Default::default() });
            }
        }
    }
}

/// Flash check on any map: bots where CTs hold near each site (in-cover spots that see the site)
fn fill_flash(d: &mut Drill, c: &MapCtx) {
    let cover = cover_spots(c);
    for (name, mid) in &c.at.sites {
        let mut ps: Vec<[f32; 3]> = cover.iter().copied().filter(|p| (150.0..700.0).contains(&d2(*p, *mid)) && sees(&c.hulls, *p, *mid)).collect();
        ps.sort_by(|a, b| d2(*a, c.at.ct).partial_cmp(&d2(*b, c.at.ct)).unwrap_or(std::cmp::Ordering::Equal));
        for p in spread(ps, 220.0, 3) {
            d.bots.push(Bot { x: p[0], y: p[1], z: p[2] + 36.0, yaw: yaw_to(p, c.at.t), stance: "stand".into(), moves: "hold".into(), team: "ct".into(), name: format!("{name} hold"), width: 32, armor: -1, helmet: -1, ..Default::default() });
        }
    }
}

/// Your plans for a map (your Tactics; a side with none: the plain era book), as Career builds them
pub fn ours(g: &crate::game::Game, map: &str, c: &MapCtx) -> Tactics {
    let era = playbook::era_playbook(&c.graph, &c.at, "plain");
    let mine = std::fs::read_to_string(crate::tools::tactics::read_path(g, map)).ok().and_then(|t| crate::tools::tactics::format::parse(&t).ok()).map(|(t, _)| t).unwrap_or_default();
    let mut out = Tactics { throws: mine.throws.clone(), ..Default::default() };
    for side in ["t", "ct"] {
        let src = if mine.plans.iter().any(|p| p.side == side) { &mine } else { &era };
        out.plans.extend(src.plans.iter().filter(|p| p.side == side).cloned());
        out.books.extend(src.books.iter().filter(|b| b.side == side).cloned());
    }
    out
}

/// The plans an execute drill can run, by side
pub fn plan_names(g: &crate::game::Game, map: &str, c: &MapCtx) -> Value {
    let t = ours(g, map, c);
    let names = |side: &str| t.plans.iter().filter(|p| p.side == side).map(|p| p.name.clone()).collect::<Vec<_>>();
    json!({"t": names("t"), "ct": names("ct"), "styles": playbook::STYLES})
}

/// The plan file for an execute drill (`maps/<map>.practice.lsp`): your side's plans with `plan`
/// drilled, the other side the sparring style's era book (as a Career practice match)
pub fn execute_text(g: &crate::game::Game, map: &str, c: &MapCtx, plan: &str, side: &str, style: &str) -> String {
    let mut mine = ours(g, map, c);
    if !plan.is_empty() {
        playbook::drill(&mut mine, &[plan.to_string()]);
    }
    let style = if playbook::STYLES.contains(&style) { style } else { "plain" };
    let theirs = playbook::era_playbook(&c.graph, &c.at, style);
    let (a, b) = playbook::night_files(&mine, &theirs);
    if side == "ct" { b } else { a }
}
