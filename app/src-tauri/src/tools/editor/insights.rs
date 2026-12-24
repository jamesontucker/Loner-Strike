//! The map editor's Timings: seconds from each team's spawns to each bomb site, the hostages,
//! the escape or the end, and where the teams first meet, at the knife's speed and with a rifle
//! (CS 1.6's own speeds: knife 250, AK-47 221, M4A1 230). Fair rush times are the classic CS
//! balance check: the panel shows the T-minus-CT difference per site.
//!
//! The routes come from the walkable-floor flood of the open map (editor/walk.rs), not straight
//! lines, so they're right after every edit with no compile and no bot nav. The flood is kept
//! for the document's revision; the page asks again once edits settle.
//!
//!   GET /api/tools/editor/insights/timings[?at=x,y,z]   (at: also time the route to that point)
//!
//! Other modes time their own route: Zombie Escape from the spawns to the escape, Deathrun the
//! runners' start to the end, Base Builder the zombies to the builders' area, climb maps the
//! start button to the end button. When it can't (no spawns, nothing to time, no floors) it
//! says so in plain words.

use super::{blocking, Ed, NO_DOC};
use crate::editor::doc::{EntityId, MapDocument};
use crate::editor::walk::{Field, WalkGraph, AK47_SPEED, KNIFE_SPEED, M4A1_SPEED};
use crate::server::Shared;
use axum::extract::Query;
use axum::response::Response;
use axum::routing::get;
use axum::{Extension, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

/// How a map's mode times its routes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    /// Terrorists and CTs: sites, hostages, zones, where they meet
    Teams,
    /// Zombie Escape: from the spawns to the escape
    Escape,
    /// Deathrun: the runners' start to the end
    Deathrun,
    /// Base Builder: the zombies' start to the builders' area
    Builder,
    /// Kreedz / climb maps: start button to end button
    Climb,
    /// Surf: not walked
    Surf,
}

/// The mode the map is made for (worldspawn ls_modes), else what its name says.
pub fn scheme_of(doc: &MapDocument, map: &str) -> Scheme {
    let modes: Vec<String> = super::kits::made_for(doc).into_iter().map(|m| m.id.to_ascii_lowercase()).collect();
    let has = |ids: &[&str]| modes.iter().any(|m| ids.contains(&m.as_str()));
    let name = map.to_ascii_lowercase();
    let pre = |ps: &[&str]| ps.iter().any(|p| name.starts_with(p));
    if has(&["ze"]) || pre(&["ze_"]) || (name.starts_with("zm_") && name.contains("escape")) {
        Scheme::Escape
    } else if has(&["deathrun"]) || pre(&["dr_", "deathrun_"]) {
        Scheme::Deathrun
    } else if has(&["basebuilder"]) || pre(&["bb_", "basebuilder_"]) {
        Scheme::Builder
    } else if has(&["kreedz"]) || pre(&["kz_", "bkz_", "xc_", "kzro_"]) {
        Scheme::Climb
    } else if has(&["surf"]) || pre(&["surf_"]) {
        Scheme::Surf
    } else {
        Scheme::Teams
    }
}

/// One side that runs the routes: who, from where, and its rifle.
struct Side {
    id: &'static str,
    /// (the page gets its key: side_list)
    label: crate::i18n::Msg,
    /// "the CT spawns": where its routes start, in a sentence
    from_words: &'static str,
    starts: Vec<usize>,
    /// spawns with no floor a player fits on
    off: usize,
    rifle: Option<(&'static str, f32)>,
}

/// Something to time a route to.
struct Target {
    id: String,
    label: String,
    kind: &'static str,
    at: [f32; 3],
    nodes: Vec<usize>,
    /// which sides it's timed from (side ids)
    from: Vec<&'static str>,
    note: Option<String>,
}

fn f3(o: crate::editor::math::Vec3) -> [f32; 3] {
    [o.x as f32, o.y as f32, o.z as f32]
}

fn round1(v: f32) -> f64 {
    ((v as f64) * 10.0).round() / 10.0
}

fn pt(p: [f32; 3]) -> Value {
    json!([p[0].round(), p[1].round(), p[2].round()])
}

/// Spawn points of these classes as places to stand (a spawn's origin is the player's middle:
/// the floor is about 36 under it).
fn spawns(doc: &MapDocument, g: &WalkGraph, classes: &[&str]) -> (Vec<usize>, usize) {
    let (mut on, mut off) = (Vec::new(), 0);
    for e in doc.entities.values().filter(|e| classes.iter().any(|c| e.classname().eq_ignore_ascii_case(c))) {
        let Some(o) = e.origin() else { continue };
        match g.nearest(f3(o), 40.0) {
            Some(n) => on.push(n),
            None => off += 1,
        }
    }
    on.sort_unstable();
    on.dedup();
    (on, off)
}

/// Where a brush entity's volume is stood in (or near), and its middle.
fn volume_nodes(doc: &MapDocument, g: &WalkGraph, id: EntityId) -> (Vec<usize>, Option<[f32; 3]>) {
    let hulls: Vec<crate::editor::walk::Hull> = doc.brushes_of(Some(id)).filter_map(|(_, b)| crate::editor::walk::Hull::of(b)).collect();
    if hulls.is_empty() {
        return (vec![], None);
    }
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for h in &hulls {
        for i in 0..3 {
            lo[i] = lo[i].min(h.lo[i]);
            hi[i] = hi[i].max(h.hi[i]);
        }
    }
    let mid = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, lo[2]];
    let inside: Vec<usize> = g
        .within(lo[0], lo[1], hi[0], hi[1])
        .filter(|&m| {
            let n = g.nodes[m];
            hulls.iter().any(|h| h.contains([n.x, n.y, n.z + 1.0]) || h.contains([n.x, n.y, n.z + 36.0]))
        })
        .collect();
    if !inside.is_empty() {
        return (inside, Some(mid));
    }
    // a zone that hangs over the floor: the floor under it
    let under: Vec<usize> = g.within(lo[0], lo[1], hi[0], hi[1]).filter(|&m| g.nodes[m].z <= hi[2] && g.nodes[m].z >= lo[2] - 160.0).collect();
    (under, Some(mid))
}

/// Places to stand within `r` of a point.
fn around(g: &WalkGraph, p: [f32; 3], r: f32) -> Vec<usize> {
    let mut v: Vec<usize> = g.within(p[0] - r, p[1] - r, p[0] + r, p[1] + r).filter(|&m| {
        let n = g.nodes[m];
        (n.x - p[0]).hypot(n.y - p[1]) <= r && n.z <= p[2] + 40.0 && n.z >= p[2] - 160.0
    }).collect();
    if v.is_empty() {
        v.extend(g.nearest(p, r * 2.0));
    }
    v
}

const SITE_LETTERS: [&str; 6] = ["A", "B", "C", "D", "E", "F"];

/// The floor a player would stand on under a point (a light, a crate, a spot picked high on a
/// wall): the highest place to stand right under it, else the nearest one close by.
fn floor_under(g: &WalkGraph, p: [f32; 3]) -> Option<usize> {
    let under = g
        .within(p[0] - 32.0, p[1] - 32.0, p[0] + 32.0, p[1] + 32.0)
        .filter(|&m| g.nodes[m].z <= p[2] + 40.0 && (g.nodes[m].x - p[0]).hypot(g.nodes[m].y - p[1]) <= 32.0)
        .max_by(|&a, &b| g.nodes[a].z.total_cmp(&g.nodes[b].z));
    under.or_else(|| g.nearest(p, 160.0))
}

/// The objectives of a Terrorists-and-CTs map.
fn team_targets(doc: &MapDocument, g: &WalkGraph) -> Vec<Target> {
    let mut out = Vec::new();
    let both = vec!["t", "ct"];
    let mut site = 0;
    let mut hostages: Vec<[f32; 3]> = Vec::new();
    for (id, e) in &doc.entities {
        let class = e.classname().to_ascii_lowercase();
        let zone = |kind: &'static str, label: String| -> Option<Target> {
            let (nodes, at) = volume_nodes(doc, g, *id);
            Some(Target { id: format!("{kind}-{}", id.0), label, kind, at: at?, nodes, from: both.clone(), note: None })
        };
        match class.as_str() {
            "func_bomb_target" | "info_bomb_target" => {
                // (the game names them in the map's order: the first is A)
                let letter = SITE_LETTERS.get(site).copied().unwrap_or("?");
                site += 1;
                let label = crate::i18n::Msg::new("tools.editor.insights.bombSite", "Bomb site {{letter}}").arg("letter", letter).en();
                let t = if class == "func_bomb_target" {
                    zone("site", label)
                } else {
                    e.origin().map(|o| Target { id: format!("site-{}", id.0), label, kind: "site", at: f3(o), nodes: around(g, f3(o), 128.0), from: both.clone(), note: None })
                };
                out.extend(t);
            }
            "hostage_entity" | "monster_scientist" => hostages.extend(e.origin().map(f3)),
            "func_hostage_rescue" => out.extend(zone("rescue", crate::i18n::Msg::new("tools.editor.insights.rescueZone", "Hostage rescue zone").en())),
            "info_hostage_rescue" => out.extend(e.origin().map(|o| Target { id: format!("rescue-{}", id.0), label: crate::i18n::Msg::new("tools.editor.insights.rescueZone", "Hostage rescue zone").en(), kind: "rescue", at: f3(o), nodes: around(g, f3(o), 128.0), from: both.clone(), note: None })),
            "func_vip_safetyzone" => out.extend(zone("vip", crate::i18n::Msg::new("tools.editor.insights.vipZone", "VIP escape zone").en())),
            "func_escapezone" => out.extend(zone("escape", crate::i18n::Msg::new("tools.editor.insights.escapeZone", "Escape zone").en())),
            _ => {}
        }
    }
    // hostages close together are one spot
    let mut groups: Vec<Vec<[f32; 3]>> = Vec::new();
    for h in hostages {
        match groups.iter_mut().find(|gr| gr.iter().any(|p| (p[0] - h[0]).hypot(p[1] - h[1]) < 384.0 && (p[2] - h[2]).abs() < 160.0)) {
            Some(gr) => gr.push(h),
            None => groups.push(vec![h]),
        }
    }
    let n = groups.len();
    for (i, gr) in groups.into_iter().enumerate() {
        let c = gr.len() as f32;
        let at = [gr.iter().map(|p| p[0]).sum::<f32>() / c, gr.iter().map(|p| p[1]).sum::<f32>() / c, gr.iter().map(|p| p[2]).sum::<f32>() / c];
        let nodes: Vec<usize> = gr.iter().flat_map(|p| around(g, *p, 64.0)).collect();
        let label = if n == 1 { "Hostages".to_string() } else { format!("Hostages {}", i + 1) };
        out.push(Target { id: format!("hostages-{i}"), label, kind: "hostages", at, nodes, from: both.clone(), note: None });
    }
    out
}

/// The farthest place the sides' starts reach.
fn farthest(f: &Field) -> Option<usize> {
    f.time.iter().enumerate().filter(|(_, t)| t.is_finite()).max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| i)
}

/// A route row's numbers for one side: its fastest and slowest spawn, timed along the route.
fn side_times(g: &WalkGraph, back: &Field, side: &Side) -> Option<(Value, Vec<[f32; 3]>, Vec<usize>)> {
    let reach: Vec<(usize, f32)> = side.starts.iter().map(|&s| (s, back.time[s])).filter(|(_, t)| t.is_finite()).collect();
    let fast = reach.iter().min_by(|a, b| a.1.total_cmp(&b.1))?.0;
    let slow = reach.iter().max_by(|a, b| a.1.total_cmp(&b.1))?.0;
    let speeds: Vec<f32> = std::iter::once(KNIFE_SPEED).chain(side.rifle.map(|r| r.1)).collect();
    let path = g.path_to_goal(back, fast);
    let tr = g.trace(&path, &speeds);
    let slow_tr = g.trace(&g.path_to_goal(back, slow), &[KNIFE_SPEED]);
    let n = g.nodes[fast];
    let v = json!({
        "knife": round1(tr.seconds[0]),
        "rifle": side.rifle.map(|_| round1(tr.seconds[1])),
        "slowest": round1(slow_tr.seconds[0]),
        "length": tr.length.round(),
        "spawn": pt([n.x, n.y, n.z]),
        "spawnsReaching": reach.len(),
        "spawns": side.starts.len(),
    });
    let mut along = vec![fast];
    along.extend(path.iter().map(|&e| g.edges[e].to as usize));
    Some((v, tr.points, along))
}

/// Where the cache keeps the last flood: (document, revision), the flood.
type Flood = Result<Option<WalkGraph>, &'static str>;
static GRAPH: Mutex<Option<((u64, u64), Arc<Flood>)>> = Mutex::new(None);

fn graph_for(key: (u64, u64), doc: &MapDocument) -> Arc<Flood> {
    if let Some((k, g)) = GRAPH.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        if *k == key {
            return g.clone();
        }
    }
    let g = Arc::new(WalkGraph::build(doc));
    *GRAPH.lock().unwrap_or_else(|e| e.into_inner()) = Some((key, g.clone()));
    g
}

/// The Timings answer for a document (`map`: its map name, for the mode; `at`: a point to time too).
pub fn timings(doc: &MapDocument, map: &str, g: Option<&WalkGraph>, at: Option<[f32; 3]>) -> Value {
    let scheme = scheme_of(doc, map);
    let speeds = json!({"knife": KNIFE_SPEED, "ak47": AK47_SPEED, "m4a1": M4A1_SPEED});
    let base = |why: String| cant(doc, map, &why);
    if scheme == Scheme::Surf {
        return base(crate::i18n::Msg::new("tools.editor.insights.surf", "Surf maps are ridden, not walked, so there are no run times to show.").en());
    }
    let Some(g) = g else { return base(crate::i18n::Msg::new("tools.editor.insights.noFloors", "Draw some floors first: there's nothing to walk on yet.").en()) };
    if g.nodes.is_empty() {
        return base(crate::i18n::Msg::new("tools.editor.insights.noRoomyFloor", "There's no floor a player fits on yet: floors need 72 units of headroom (36 to crouch).").en());
    }
    let (t, t_off) = spawns(doc, g, &["info_player_deathmatch"]);
    let (ct, ct_off) = spawns(doc, g, &["info_player_start", "info_vip_start"]);
    let mut notes: Vec<String> = Vec::new();
    if t_off + ct_off > 0 {
        notes.push(crate::i18n::Msg::plural("tools.editor.insights.spawnsOffFloor", "{{count}} spawn point isn't on a floor a player fits on, so it isn't timed.", "{{count}} spawn points aren't on a floor a player fits on, so they aren't timed.").count(t_off + ct_off).en());
    }
    let all: Vec<usize> = t.iter().chain(&ct).copied().collect();
    let mut sides: Vec<Side> = Vec::new();
    let mut targets: Vec<Target> = Vec::new();
    match scheme {
        Scheme::Teams => {
            if t.is_empty() && ct.is_empty() {
                return base(crate::i18n::Msg::new("tools.editor.insights.addSpawns", "Add spawn points to time routes: a Terrorist spawn (info_player_deathmatch) and a CT spawn (info_player_start).").en());
            }
            if t.is_empty() {
                notes.push(crate::i18n::Msg::new("tools.editor.insights.noTSpawn", "There's no Terrorist spawn (info_player_deathmatch) on a floor yet, so only CT times show.").en());
            }
            if ct.is_empty() {
                notes.push(crate::i18n::Msg::new("tools.editor.insights.noCtSpawn", "There's no CT spawn (info_player_start) on a floor yet, so only Terrorist times show.").en());
            }
            sides.push(Side { id: "t", label: crate::i18n::Msg::new("tools.editor.insights.side.t", "Terrorists"), from_words: "the Terrorist spawns", starts: t.clone(), off: t_off, rifle: Some(("AK-47", AK47_SPEED)) });
            sides.push(Side { id: "ct", label: crate::i18n::Msg::new("tools.editor.insights.side.ct", "CTs"), from_words: "the CT spawns", starts: ct.clone(), off: ct_off, rifle: Some(("M4A1", M4A1_SPEED)) });
            targets = team_targets(doc, g);
        }
        Scheme::Escape | Scheme::Deathrun | Scheme::Builder | Scheme::Climb => {
            use crate::i18n::Msg;
            let (label, starts): (Msg, Vec<usize>) = match scheme {
                Scheme::Escape => (Msg::new("tools.editor.insights.side.humans", "Humans"), all.clone()),
                Scheme::Deathrun => (Msg::new("tools.editor.insights.side.runners", "Runners"), if ct.is_empty() { all.clone() } else { ct.clone() }),
                Scheme::Builder => (Msg::new("tools.editor.insights.side.zombies", "Zombies"), t.clone()),
                _ => (Msg::new("tools.editor.insights.side.climbers", "Climbers"), all.clone()),
            };
            // a climb map's start and end buttons (the timer's), when it has them
            let button = |words: &[&str]| -> Option<(EntityId, [f32; 3])> {
                doc.entities.iter().find_map(|(id, e)| {
                    let c = e.classname().to_ascii_lowercase();
                    if c != "func_button" && c != "func_rot_button" {
                        return None;
                    }
                    let names = format!("{} {}", e.get("target").unwrap_or(""), e.get("targetname").unwrap_or("")).to_ascii_lowercase();
                    words.iter().any(|w| names.contains(w)).then_some(*id)
                }).and_then(|id| volume_nodes(doc, g, id).1.map(|p| (id, p)))
            };
            let mut starts = starts;
            if scheme == Scheme::Climb {
                if let Some((id, _)) = button(&["counter_start", "clockstartbutton", "timer_start", "climb_start", "start_timer"]) {
                    let (n, _) = volume_nodes(doc, g, id);
                    if !n.is_empty() {
                        starts = n;
                    }
                }
            }
            if starts.is_empty() {
                return base(if scheme == Scheme::Builder {
                    Msg::new("tools.editor.insights.addZombieSpawn", "Add a zombie (Terrorist) spawn, info_player_deathmatch, to time the route.").en()
                } else {
                    Msg::new("tools.editor.insights.addSpawnsRoute", "Add spawn points to time the route.").en()
                });
            }
            sides.push(Side { id: "start", label, from_words: if scheme == Scheme::Climb { "the start" } else { "the spawns" }, starts: starts.clone(), off: 0, rifle: if matches!(scheme, Scheme::Escape) { Some(("M4A1", M4A1_SPEED)) } else { None } });
            let fwd = g.field(&starts, false);
            let far = |why: &str| -> Option<Target> {
                farthest(&fwd).map(|n| {
                    let p = g.nodes[n];
                    Target { id: "end".into(), label: Msg::new("tools.editor.insights.farthest", "The farthest point").en(), kind: "end", at: [p.x, p.y, p.z], nodes: vec![n], from: vec!["start"], note: Some(why.to_string()) }
                })
            };
            let end: Option<Target> = match scheme {
                Scheme::Escape => doc
                    .entities
                    .iter()
                    .find(|(_, e)| matches!(e.classname(), "ls_extraction_zone" | "func_escapezone" | "func_vip_safetyzone"))
                    .and_then(|(id, e)| {
                        let (nodes, at) = match e.origin() {
                            Some(o) => (around(g, f3(o), e.get("radius").and_then(|r| r.parse::<f32>().ok()).unwrap_or(128.0).clamp(32.0, 1024.0)), Some(f3(o))),
                            None => volume_nodes(doc, g, *id),
                        };
                        at.map(|at| Target { id: "escape".into(), label: Msg::new("tools.editor.insights.theEscape", "The escape").en(), kind: "escape", at, nodes, from: vec!["start"], note: None })
                    })
                    .or_else(|| far(Msg::new("tools.editor.insights.noEscapeMarked", "No escape is marked (an Extraction point from Gameplay), so this is the farthest point people can walk to.").en().as_str())),
                Scheme::Deathrun => {
                    let reach: Vec<usize> = t.iter().copied().filter(|&n| fwd.time[n].is_finite() && !starts.contains(&n)).collect();
                    if reach.is_empty() {
                        far(Msg::new("tools.editor.insights.activatorUnreachable", "The activator's room (the Terrorist spawn) can't be walked to, so this is the farthest point runners can walk to.").en().as_str())
                    } else {
                        let p = g.nodes[reach[0]];
                        Some(Target { id: "end".into(), label: Msg::new("tools.editor.insights.activatorRoom", "The end (the activator's room)").en(), kind: "end", at: [p.x, p.y, p.z], nodes: reach, from: vec!["start"], note: None })
                    }
                }
                Scheme::Builder => {
                    if ct.is_empty() {
                        far(Msg::new("tools.editor.insights.noBuilderSpawn", "There's no builders' spawn (CT, info_player_start), so this is the farthest point zombies can walk to.").en().as_str())
                    } else {
                        let p = g.nodes[ct[0]];
                        Some(Target { id: "builders".into(), label: Msg::new("tools.editor.insights.buildersArea", "The builders' area (CT spawns)").en(), kind: "builders", at: [p.x, p.y, p.z], nodes: ct.clone(), from: vec!["start"], note: None })
                    }
                }
                _ => match button(&["counter_off", "clockstopbutton", "timer_stop", "climb_end", "stop_timer"]) {
                    Some((id, at)) => Some(Target { id: "end".into(), label: Msg::new("tools.editor.insights.endButton", "The end button").en(), kind: "end", at, nodes: volume_nodes(doc, g, id).0, from: vec!["start"], note: None }),
                    None => far(Msg::new("tools.editor.insights.noEndButton", "No end button (one that stops the climb timer) was found, so this is the farthest point climbers can walk to.").en().as_str()),
                },
            };
            targets.extend(end);
        }
        Scheme::Surf => unreachable!(),
    }
    // where the teams first meet: on the shortest way between the two spawns, where both arrive together
    let mut fields: Option<(Field, Field)> = None;
    if scheme == Scheme::Teams && !t.is_empty() && !ct.is_empty() {
        let (ft, fct) = (g.field(&t, false), g.field(&ct, false));
        let near_t = t.iter().copied().filter(|&n| fct.time[n].is_finite()).min_by(|&a, &b| fct.time[a].total_cmp(&fct.time[b]));
        match near_t {
            None => notes.push(crate::i18n::Msg::new("tools.editor.insights.spawnsNotJoined", "The Terrorist and CT spawns aren't joined by any walkable way.").en()),
            Some(s) => {
                let path = g.path_from_source(&fct, s);
                let mut along: Vec<usize> = g.start_of(&path).into_iter().collect();
                along.extend(path.iter().map(|&e| g.edges[e].to as usize));
                if let Some(&m) = along.iter().filter(|&&n| ft.time[n].is_finite()).min_by(|&&a, &&b| (ft.time[a] - fct.time[a]).abs().total_cmp(&(ft.time[b] - fct.time[b]).abs())) {
                    let p = g.nodes[m];
                    targets.push(Target { id: "mid".into(), label: crate::i18n::Msg::new("tools.editor.insights.mid", "Mid: where the teams first meet").en(), kind: "mid", at: [p.x, p.y, p.z], nodes: vec![m], from: vec!["t", "ct"], note: None });
                }
            }
        }
        fields = Some((ft, fct));
    }
    if let Some(p) = at {
        match floor_under(g, p) {
            Some(n) => {
                let q = g.nodes[n];
                let from = sides.iter().map(|s| s.id).collect();
                targets.push(Target { id: "selection".into(), label: crate::i18n::Msg::new("tools.editor.insights.picked", "What's picked").en(), kind: "selection", at: [q.x, q.y, q.z], nodes: vec![n], from, note: None });
            }
            None => notes.push(crate::i18n::Msg::new("tools.editor.insights.pickedNoFloor", "What's picked isn't over a floor a player can stand on, so it isn't timed.").en()),
        }
    }
    if targets.is_empty() && scheme == Scheme::Teams {
        notes.push(crate::i18n::Msg::new("tools.editor.insights.nothingToTime", "Nothing to time yet: add bomb sites (func_bomb_target) or hostages, or spawns for both teams.").en());
    }
    let mut rows = Vec::new();
    for tg in &targets {
        let mut row = json!({"id": tg.id, "label": tg.label, "kind": tg.kind, "at": pt(tg.at), "routes": {}, "note": tg.note});
        // (the row's notes, each one message with the target's label as its {{text}}: `notes` for
        // the page, joined in `note` as before)
        let mut row_notes: Vec<String> = tg.note.iter().cloned().collect();
        if tg.nodes.is_empty() {
            row["note"] = json!(crate::i18n::Msg::new("tools.editor.insights.noFloorUnder", "{{text}} has no floor a player fits on, so it can't be reached.").arg("text", &tg.label).en());
            row["notes"] = json!([row["note"].clone()]);
            rows.push(row);
            continue;
        }
        let back = g.field(&tg.nodes, true);
        let mut paths: Vec<(&str, Vec<usize>)> = Vec::new();
        for s in sides.iter().filter(|s| tg.from.contains(&s.id) && !s.starts.is_empty()) {
            match side_times(g, &back, s) {
                Some((v, pts, along)) => {
                    row[s.id] = v;
                    row["routes"][s.id] = json!(pts.iter().map(|p| pt(*p)).collect::<Vec<_>>());
                    paths.push((s.id, along));
                }
                None => {
                    row[s.id] = Value::Null;
                    use crate::i18n::Msg;
                    let n = match s.from_words {
                        "the Terrorist spawns" => Msg::new("tools.editor.insights.unreachableFromT", "{{text}} can't be reached on foot from the Terrorist spawns."),
                        "the CT spawns" => Msg::new("tools.editor.insights.unreachableFromCt", "{{text}} can't be reached on foot from the CT spawns."),
                        "the start" => Msg::new("tools.editor.insights.unreachableFromStart", "{{text}} can't be reached on foot from the start."),
                        _ => Msg::new("tools.editor.insights.unreachableFromSpawns", "{{text}} can't be reached on foot from the spawns."),
                    }
                    .arg("text", &tg.label)
                    .en();
                    row["note"] = json!(row["note"].as_str().map(|o| format!("{o} {n}")).unwrap_or(n.clone()));
                    row_notes.push(n);
                }
            }
        }
        if !row_notes.is_empty() {
            row["notes"] = json!(row_notes);
        }
        if let (Some(a), Some(b)) = (row["t"]["knife"].as_f64(), row["ct"]["knife"].as_f64()) {
            row["diff"] = json!(((a - b) * 10.0).round() / 10.0);
        }
        // where CTs can first meet the Terrorists on their way there
        if let (Some((ft, fct)), true) = (&fields, matches!(tg.kind, "site" | "hostages")) {
            if let Some((_, along)) = paths.iter().find(|(id, _)| *id == "t") {
                if let Some(&m) = along.iter().find(|&&n| fct.time[n] <= ft.time[n]) {
                    let p = g.nodes[m];
                    row["meet"] = json!({"at": pt([p.x, p.y, p.z]), "t": round1(ft.time[m]), "ct": round1(fct.time[m])});
                }
            }
        }
        rows.push(row);
    }
    let side_list: Vec<Value> = sides
        .iter()
        .map(|s| {
            let mut v = json!({"id": s.id, "spawns": s.starts.len(), "offFloor": s.off, "rifle": s.rifle.map(|r| json!({"name": r.0, "speed": r.1}))});
            s.label.put(&mut v, "label");
            v
        })
        .collect();
    json!({
        "ok": true, "why": null, "scheme": format!("{scheme:?}").to_lowercase(), "speeds": speeds, "sides": side_list, "rows": rows, "notes": notes,
        "grid": g.cell, "places": g.nodes.len(), "ms": g.millis,
    })
}

/// The answer when nothing can be timed, saying why.
pub fn cant(doc: &MapDocument, map: &str, why: &str) -> Value {
    let scheme = scheme_of(doc, map);
    json!({"ok": false, "why": why, "scheme": format!("{scheme:?}").to_lowercase(), "speeds": {"knife": KNIFE_SPEED, "ak47": AK47_SPEED, "m4a1": M4A1_SPEED}, "rows": [], "sides": []})
}

#[derive(Deserialize)]
struct TimingsQuery {
    #[serde(default)]
    at: Option<String>,
}

fn parse_at(s: &str) -> Option<[f32; 3]> {
    let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    (v.len() == 3 && v.iter().all(|x| x.is_finite() && x.abs() < 65536.0)).then(|| [v[0], v[1], v[2]])
}

async fn api_timings(Extension(ed): Extension<Ed>, Query(q): Query<TimingsQuery>) -> Response {
    blocking(move || {
        let (key, doc, name) = {
            let g = ed.lock();
            let s = g.as_ref().ok_or(NO_DOC)?;
            ((s.id, s.doc.revision), s.doc.clone(), s.name.clone())
        };
        let map = crate::tools::compile::project_map_name(&doc, &name);
        let started = std::time::Instant::now();
        let g = graph_for(key, &doc);
        let mut v = match &*g {
            Ok(g) => timings(&doc, &map, g.as_ref(), q.at.as_deref().and_then(parse_at)),
            Err(why) => cant(&doc, &map, why),
        };
        v["revision"] = json!(key.1);
        v["docId"] = json!(key.0);
        v["map"] = json!(map);
        v["took"] = json!(started.elapsed().as_millis() as u64);
        // the labels' and notes' keys: the routes can make this more than the panel's middleware reads
        crate::i18n::annotate(&mut v);
        Ok(v)
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/tools/editor/insights/timings", get(api_timings))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::doc::Entity;
    use crate::editor::math::v3;
    use crate::editor::ops::make_box;

    fn add(doc: &mut MapDocument, a: [f64; 3], b: [f64; 3]) {
        doc.insert_brush(make_box(v3(a[0], a[1], a[2]), v3(b[0], b[1], b[2]), "CRATE01"));
    }
    fn point(doc: &mut MapDocument, class: &str, o: [f64; 3]) {
        let mut e = Entity::new(class);
        e.set("origin", &format!("{} {} {}", o[0], o[1], o[2]));
        doc.insert_entity(e);
    }
    fn zone(doc: &mut MapDocument, class: &str, a: [f64; 3], b: [f64; 3]) {
        let id = doc.insert_entity(Entity::new(class));
        let mut br = make_box(v3(a[0], a[1], a[2]), v3(b[0], b[1], b[2]), "AAATRIGGER");
        br.entity = Some(id);
        doc.insert_brush(br);
    }

    /// An L: a hall along x (0..3072) with the T spawn at its west end, the CT spawn at x 2600, a
    /// bomb site A at the east end and B in a room off the hall's middle (north, y 256..1024).
    pub fn l_map() -> MapDocument {
        let mut d = MapDocument::new();
        // floor, ceiling and outer walls of the box round it all
        add(&mut d, [-16.0, -16.0, -16.0], [3088.0, 1040.0, 0.0]);
        add(&mut d, [-16.0, -16.0, 256.0], [3088.0, 1040.0, 272.0]);
        add(&mut d, [-16.0, -16.0, 0.0], [0.0, 1040.0, 256.0]);
        add(&mut d, [3072.0, -16.0, 0.0], [3088.0, 1040.0, 256.0]);
        add(&mut d, [0.0, -16.0, 0.0], [3072.0, 0.0, 256.0]);
        add(&mut d, [0.0, 1024.0, 0.0], [3072.0, 1040.0, 256.0]);
        // the hall's north wall, with a 256-wide doorway at x 1400..1656 into the room
        add(&mut d, [0.0, 256.0, 0.0], [1400.0, 272.0, 256.0]);
        add(&mut d, [1656.0, 256.0, 0.0], [3072.0, 272.0, 256.0]);
        point(&mut d, "info_player_deathmatch", [100.0, 128.0, 36.0]);
        point(&mut d, "info_player_deathmatch", [100.0, 200.0, 36.0]);
        point(&mut d, "info_player_start", [2600.0, 128.0, 36.0]);
        zone(&mut d, "func_bomb_target", [2900.0, 0.0, 0.0], [3072.0, 256.0, 128.0]);
        zone(&mut d, "func_bomb_target", [1300.0, 800.0, 0.0], [1700.0, 1024.0, 128.0]);
        d
    }

    #[test]
    fn sites_are_timed_from_both_spawns_with_the_difference() {
        let d = l_map();
        let g = WalkGraph::build(&d).unwrap().unwrap();
        let v = timings(&d, "de_test", Some(&g), None);
        assert_eq!(v["ok"], true, "{v}");
        let rows = v["rows"].as_array().unwrap();
        let a = rows.iter().find(|r| r["label"] == "Bomb site A").unwrap();
        // T: x 100 -> 2900 (+16 for the player's half): about 2784 units; CT: 2600 -> 2900, about 284
        let tk = a["t"]["knife"].as_f64().unwrap();
        assert!((tk - 2784.0 / 250.0).abs() < 0.4, "{a}");
        assert!((a["t"]["rifle"].as_f64().unwrap() - 2784.0 / 221.0).abs() < 0.5, "{a}");
        let ck = a["ct"]["knife"].as_f64().unwrap();
        assert!(ck < 1.6 && ck > 0.8, "{a}");
        assert!((a["diff"].as_f64().unwrap() - (tk - ck)).abs() < 0.11);
        assert!(a["routes"]["t"].as_array().unwrap().len() >= 2);
        // the CTs reach the T's way to A first, east of the middle
        assert!(a["meet"]["at"][0].as_f64().unwrap() > 1000.0, "{a}");
        let b = rows.iter().find(|r| r["label"] == "Bomb site B").unwrap();
        assert!(b["t"]["knife"].as_f64().unwrap() > 5.0 && b["ct"]["knife"].as_f64().unwrap() > 3.0, "{b}");
        // mid: on the hall between them, where both arrive together
        let mid = rows.iter().find(|r| r["kind"] == "mid").unwrap();
        assert!((mid["t"]["knife"].as_f64().unwrap() - mid["ct"]["knife"].as_f64().unwrap()).abs() < 0.3, "{mid}");
        let mx = mid["at"][0].as_f64().unwrap();
        assert!((mx - 1350.0).abs() < 100.0, "{mid}");
        // a point picked in the room
        for at in [[1500.0, 600.0, 0.0], [1500.0, 600.0, 230.0]] {
            let v = timings(&d, "de_test", Some(&g), Some(at));
            assert!(v["rows"].as_array().unwrap().iter().any(|r| r["kind"] == "selection" && r["t"]["knife"].is_number()), "{at:?}");
        }
    }

    #[test]
    fn it_says_when_it_cant() {
        let mut d = MapDocument::new();
        assert!(timings(&d, "de_x", None, None)["why"].as_str().unwrap().contains("floors"));
        add(&mut d, [0.0, 0.0, -16.0], [512.0, 512.0, 0.0]);
        let g = WalkGraph::build(&d).unwrap().unwrap();
        assert!(timings(&d, "de_x", Some(&g), None)["why"].as_str().unwrap().contains("spawn"));
        assert!(timings(&d, "surf_x", Some(&g), None)["why"].as_str().unwrap().contains("Surf"));
        // a site walled off from the T spawn
        let mut d = l_map();
        add(&mut d, [2800.0, 0.0, 0.0], [2816.0, 256.0, 256.0]);
        let g = WalkGraph::build(&d).unwrap().unwrap();
        let v = timings(&d, "de_test", Some(&g), None);
        let a = v["rows"].as_array().unwrap().iter().find(|r| r["label"] == "Bomb site A").unwrap().clone();
        assert!(a["t"].is_null() && a["note"].as_str().unwrap().contains("can't be reached"), "{a}");
    }

    #[test]
    fn other_modes_time_their_own_route() {
        let mut d = l_map();
        d.world.keys.push(("ls_modes".into(), "deathrun".into()));
        let g = WalkGraph::build(&d).unwrap().unwrap();
        assert_eq!(scheme_of(&d, "de_test"), Scheme::Deathrun);
        let v = timings(&d, "de_test", Some(&g), None);
        let rows = v["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 1, "{v}");
        assert!(rows[0]["start"]["knife"].as_f64().unwrap() > 9.0, "{v}");
        assert_eq!(scheme_of(&MapDocument::new(), "ze_x"), Scheme::Escape);
        assert_eq!(scheme_of(&MapDocument::new(), "bb_x"), Scheme::Builder);
        assert_eq!(scheme_of(&MapDocument::new(), "kz_x"), Scheme::Climb);
        // ze without a marked escape: the farthest point, said so
        let v = timings(&l_map(), "ze_test", Some(&g), None);
        let r = &v["rows"][0];
        assert_eq!(r["kind"], "end");
        assert!(r["note"].as_str().unwrap().contains("farthest"));
    }
}
