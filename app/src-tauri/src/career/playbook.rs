//! Playbooks (CAREER-PLAN.md 2.9, Slice 5): each clan plays its own plans in a Career night.
//!
//! The brain reads one plan file a map, and a book a side, not a team; so a night gets two files
//! beside the map, `maps/<map>.career_a.lsp` (your clan's T plans and book, theirs for CT) and
//! `maps/<map>.career_b.lsp` (the other way round). gm_scrim points the brain at the right one with
//! `bot_ls_plans_file` whenever the sides change (the live start, half-time, overtime halves),
//! only on a Career night; the map's own `maps/<map>.lsp` (the person's Tactics) is never touched.
//!
//! Your clan's plans are your own Tactics plans for the map, copied in (with your saved throws),
//! or, with none, a plain book. The other clans play an era playbook by their style (rushers,
//! AWP-heavy, slow default, fake-happy: SEASON-ERA-RESEARCH.md part 3), made from the Tactics
//! page's templates and put on the map the way the page does it (plans.ts `fromTemplate`, route.ts:
//! the same route search over the map's nav, ported here so the app can do it without the page).

use crate::goldsrc::nav::Nav;
use crate::tools::overview::Mark;
use crate::tools::tactics::format::{self, Book, BookLine, Group, Plan, Stop, Tactics};
use serde_json::Value;
use std::collections::{BinaryHeap, HashMap};

/// The two files' names (bot_ls_plans_file): your clan on T, and your clan on CT
pub const FILE_A: &str = "career_a";
pub const FILE_B: &str = "career_b";

/// The styles and the clans that play them (a clan's `style`, else by its id)
pub const STYLES: &[&str] = &["rush", "awp", "slow", "fakes", "plain"];

pub fn style_of(clan_id: &str, extra: &serde_json::Map<String, Value>) -> String {
    if let Some(s) = extra.get("style").and_then(|v| v.as_str()).filter(|s| STYLES.contains(s)) {
        return s.into();
    }
    match clan_id {
        "ns" | "nsn" => "awp",
        "duh" | "56k" | "pr" => "rush",
        "lb" | "sr" => "slow",
        "cad" => "fakes",
        _ => "plain",
    }
    .into()
}

// ---- the map's nav as the bots walk it (route.ts) ---------------------------------------------

const CELL: f32 = 256.0;
const CROUCH: u8 = 0x01;

pub struct Graph {
    boxes: Vec<[f32; 4]>,
    z: Vec<[f32; 4]>,
    mid: Vec<f32>,
    slow: Vec<bool>,
    next: Vec<Vec<usize>>,
    cells: HashMap<(i32, i32), Vec<usize>>,
    /// areas one can walk to from the spawns (`keep_reachable`): a stop is only ever put on those,
    /// never on a box top or a ledge island the bots can't get to
    reach: Vec<bool>,
}

/// A way from one point to another: its corners and length (`broken`: no way, a straight line)
#[derive(Clone, Debug)]
pub struct Route {
    pub pts: Vec<[f32; 2]>,
    pub len: f32,
    pub broken: bool,
}

#[derive(PartialEq)]
struct Open(f32, usize);
impl Eq for Open {}
impl PartialOrd for Open {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Open {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        // (the least first)
        o.0.total_cmp(&self.0).then(o.1.cmp(&self.1))
    }
}

impl Graph {
    pub fn new(nav: &Nav) -> Graph {
        let index: HashMap<u32, usize> = nav.areas.iter().enumerate().map(|(i, a)| (a.id, i)).collect();
        let mut g = Graph { boxes: vec![], z: vec![], mid: vec![], slow: vec![], next: vec![], cells: HashMap::new(), reach: vec![] };
        for (i, a) in nav.areas.iter().enumerate() {
            let (x0, x1) = (a.lo[0].min(a.hi[0]), a.lo[0].max(a.hi[0]));
            let (y0, y1) = (a.lo[1].min(a.hi[1]), a.lo[1].max(a.hi[1]));
            g.boxes.push([x0, y0, x1, y1]);
            // corners: nw ne sw se
            g.z.push([a.lo[2], a.ne_z, a.sw_z, a.hi[2]]);
            g.mid.push((a.lo[2] + a.ne_z + a.sw_z + a.hi[2]) / 4.0);
            g.slow.push(a.attr & CROUCH != 0);
            for cx in (x0 / CELL).floor() as i32..=(x1 / CELL).floor() as i32 {
                for cy in (y0 / CELL).floor() as i32..=(y1 / CELL).floor() as i32 {
                    g.cells.entry((cx, cy)).or_default().push(i);
                }
            }
            let mut n: Vec<usize> = a.conns.iter().flatten().filter_map(|id| index.get(id).copied()).collect();
            n.sort_unstable();
            n.dedup();
            g.next.push(n);
        }
        g.reach = vec![true; g.boxes.len()];
        g
    }

    /// Only the areas walkable from these points count from now on (the spawns: what isn't joined
    /// to them, a box top or a ledge, is left out)
    pub fn keep_reachable(&mut self, from: &[[f32; 3]]) {
        let n = self.boxes.len();
        let mut seen = vec![false; n];
        let mut todo: Vec<usize> = from.iter().filter_map(|p| self.area_at(p[0], p[1], Some(p[2]))).collect();
        for &i in &todo {
            seen[i] = true;
        }
        while let Some(u) = todo.pop() {
            for &v in &self.next[u] {
                if !seen[v] {
                    seen[v] = true;
                    todo.push(v);
                }
            }
        }
        if seen.iter().any(|&x| x) {
            self.reach = seen;
        }
    }

    fn floor(&self, i: usize, x: f32, y: f32) -> f32 {
        let [x0, y0, x1, y1] = self.boxes[i];
        let u = if x1 > x0 { ((x - x0) / (x1 - x0)).clamp(0.0, 1.0) } else { 0.0 };
        let v = if y1 > y0 { ((y - y0) / (y1 - y0)).clamp(0.0, 1.0) } else { 0.0 };
        let [nw, ne, sw, se] = self.z[i];
        (nw * (1.0 - u) + ne * u) * (1.0 - v) + (sw * (1.0 - u) + se * u) * v
    }

    fn areas_at(&self, x: f32, y: f32) -> Vec<usize> {
        self.cells
            .get(&((x / CELL).floor() as i32, (y / CELL).floor() as i32))
            .map(|l| l.iter().copied().filter(|&i| { let b = self.boxes[i]; self.reach[i] && x >= b[0] && y >= b[1] && x <= b[2] && y <= b[3] }).collect())
            .unwrap_or_default()
    }

    /// The area at a point, or the nearest one (on the floor nearest `z`)
    fn area_at(&self, x: f32, y: f32, z: Option<f32>) -> Option<usize> {
        let mut best = None;
        let mut bd = f32::INFINITY;
        for i in self.areas_at(x, y) {
            let f = self.floor(i, x, y);
            let d = match z {
                Some(z) => (f - z).abs(),
                None => -f,
            };
            if d < bd {
                bd = d;
                best = Some(i);
            }
        }
        if best.is_some() {
            return best;
        }
        for (i, b) in self.boxes.iter().enumerate() {
            if !self.reach[i] {
                continue;
            }
            let dx = (b[0] - x).max(0.0).max(x - b[2]);
            let dy = (b[1] - y).max(0.0).max(y - b[3]);
            let d = dx * dx + dy * dy + z.map_or(0.0, |z| (self.mid[i] - z).abs() * 0.01);
            if d < bd {
                bd = d;
                best = Some(i);
            }
        }
        best
    }

    /// The nearest place to stand
    pub fn snap(&self, x: f32, y: f32, z: Option<f32>) -> [f32; 3] {
        let Some(i) = self.area_at(x, y, z) else { return [x, y, z.unwrap_or(0.0)] };
        let b = self.boxes[i];
        let px = x.clamp(b[0], b[2]);
        let py = y.clamp(b[1], b[3]);
        [px.round(), py.round(), self.floor(i, px, py).round()]
    }

    pub fn route(&self, a: [f32; 3], b: [f32; 3], avoid: Option<&HashMap<usize, f32>>) -> Route {
        let line = |broken: bool| Route { pts: vec![[a[0], a[1]], [b[0], b[1]]], len: (a[0] - b[0]).hypot(a[1] - b[1]), broken };
        let (Some(s), Some(e)) = (self.area_at(a[0], a[1], Some(a[2])), self.area_at(b[0], b[1], Some(b[2]))) else { return line(true) };
        if s == e {
            return line(false);
        }
        let n = self.boxes.len();
        let mut cost = vec![f32::INFINITY; n];
        let mut px = vec![0f32; n];
        let mut py = vec![0f32; n];
        let mut from = vec![usize::MAX; n];
        let mut shut = vec![false; n];
        let guess = |x: f32, y: f32| (x - b[0]).hypot(y - b[1]);
        let mut open = BinaryHeap::new();
        cost[s] = 0.0;
        px[s] = a[0];
        py[s] = a[1];
        open.push(Open(guess(a[0], a[1]), s));
        let mut found = false;
        while let Some(Open(_, u)) = open.pop() {
            if shut[u] {
                continue;
            }
            shut[u] = true;
            if u == e {
                found = true;
                break;
            }
            let ub = self.boxes[u];
            for &v in &self.next[u] {
                if shut[v] {
                    continue;
                }
                let vb = self.boxes[v];
                // through the edge they share, as near to straight as it lets
                let x = clamp_edge(ub[0].max(vb[0]), ub[2].min(vb[2]), px[u]);
                let y = clamp_edge(ub[1].max(vb[1]), ub[3].min(vb[3]), py[u]);
                let step = (x - px[u]).hypot(y - py[u]) + (self.mid[v] - self.mid[u]).max(0.0) * 0.5;
                let d = cost[u] + step * if self.slow[v] { 2.0 } else { 1.0 } * avoid.and_then(|m| m.get(&v)).copied().unwrap_or(1.0);
                if d >= cost[v] {
                    continue;
                }
                cost[v] = d;
                px[v] = x;
                py[v] = y;
                from[v] = u;
                open.push(Open(d + guess(x, y), v));
            }
        }
        if !found {
            return line(true);
        }
        let mut pts = vec![[b[0], b[1]]];
        let mut i = e;
        while i != s {
            pts.push([px[i], py[i]]);
            i = from[i];
        }
        pts.push([a[0], a[1]]);
        pts.reverse();
        let len = length(&pts);
        Route { pts, len, broken: false }
    }

    /// Another way between two points: not through the middle part of the first one
    pub fn other_way(&self, a: [f32; 3], b: [f32; 3], first: &Route) -> Route {
        let mut avoid: HashMap<usize, f32> = HashMap::new();
        let mut d = first.len * 0.25;
        while d < first.len - 250.0 {
            let [x, y] = along(&first.pts, d);
            for i in self.areas_at(x, y) {
                avoid.insert(i, 6.0);
                for &j in &self.next[i] {
                    let e = avoid.entry(j).or_insert(0.0);
                    *e = e.max(4.0);
                }
            }
            d += 40.0;
        }
        self.route(a, b, Some(&avoid))
    }
}

fn clamp_edge(lo: f32, hi: f32, want: f32) -> f32 {
    if lo > hi {
        return (lo + hi) / 2.0;
    }
    let pad = 16f32.min((hi - lo) / 2.0);
    want.clamp(lo + pad, hi - pad)
}

pub fn length(r: &[[f32; 2]]) -> f32 {
    r.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum()
}

/// The point `d` units along a line
pub fn along(r: &[[f32; 2]], mut d: f32) -> [f32; 2] {
    for w in r.windows(2) {
        let l = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        if d <= l {
            let k = if l > 0.0 { d.max(0.0) / l } else { 0.0 };
            return [w[0][0] + (w[1][0] - w[0][0]) * k, w[0][1] + (w[1][1] - w[0][1]) * k];
        }
        d -= l;
    }
    *r.last().unwrap_or(&[0.0, 0.0])
}

// ---- the map's places (plans.ts placesOf) ----------------------------------------------------

#[derive(Clone, Debug)]
pub struct Places {
    pub t: [f32; 3],
    pub ct: [f32; 3],
    /// (A, its middle), (B, ...)
    pub sites: Vec<(String, [f32; 3])>,
    /// The CT mid hold where the map's own is known (`known_ctmid`), else worked out on the route
    pub ctmid: Option<[f32; 3]>,
}

/// A map's CT mid hold as the era held it, where the route's 72% would land somewhere worse:
/// dust2's lands on xbox, out in the open; the era's mid player stood behind the mid doors
/// (A/B by the Tactics agent: T win 70% -> 57.5% over 120 rounds, the holder dying first 51-53% ->
/// 20-32%)
pub fn known_ctmid(map: &str) -> Option<[f32; 3]> {
    // (Condition Zero's own versions: the 1.6 map's hold on the CZ map, era::CZ_MAPS)
    if let Some(c) = crate::tools::tactics::era::cz_map(map) {
        return known_ctmid(c.of).map(|p| crate::tools::tactics::era::cz_point(c, p));
    }
    match map {
        "de_dust2" => Some([-450.0, 1700.0, -128.0]),
        _ => None,
    }
}

fn middle(m: &Mark) -> [f32; 3] {
    [(m.lo[0] + m.hi[0]) / 2.0, (m.lo[1] + m.hi[1]) / 2.0, m.lo[2]]
}

fn mean(l: &[[f32; 3]]) -> Option<[f32; 3]> {
    if l.is_empty() {
        return None;
    }
    let n = l.len() as f32;
    Some(l.iter().fold([0.0; 3], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n, s[2] + p[2] / n]))
}

/// A map's spawns and bomb sites: from its zones, else the names on its nav
pub fn places(g: &Graph, nav: &Nav, marks: &[Mark]) -> Option<Places> {
    let on = |p: [f32; 3]| g.snap(p[0], p[1], Some(p[2]));
    let named = |name: &str| -> Option<[f32; 3]> {
        let pts: Vec<[f32; 3]> = nav.areas.iter().filter(|a| nav.place_name(a).eq_ignore_ascii_case(name)).map(|a| a.center()).collect();
        mean(&pts)
    };
    let all = |kind: &str| -> Vec<[f32; 3]> { marks.iter().filter(|m| m.kind == kind).map(middle).collect() };
    // (a spawn: its spawn points, else the nav's name for it, else that team's buy zone)
    let buy = |team: &str| mean(&marks.iter().filter(|m| m.kind == "buy" && m.label.as_deref() == Some(team)).map(middle).collect::<Vec<_>>());
    let spot = |kind: &str, name: &str, team: &str| mean(&all(kind)).map(on).or_else(|| named(name).map(on)).or_else(|| buy(team).map(on));
    // (a site's zones together: one site can be several bomb zones, prodigy's A is three)
    let mut sites: Vec<(String, [f32; 3])> = Vec::new();
    let mut parts: Vec<(String, Vec<[f32; 3]>)> = Vec::new();
    for (i, m) in marks.iter().filter(|m| m.kind == "bomb").enumerate() {
        let l = m.label.clone().unwrap_or_else(|| ((b'A' + i as u8) as char).to_string());
        match parts.iter_mut().find(|p| p.0 == l) {
            Some(p) => p.1.push(middle(m)),
            None => parts.push((l, vec![middle(m)])),
        }
    }
    parts.sort_by(|a, b| a.0.cmp(&b.0));
    for (l, pts) in parts {
        if let Some(p) = mean(&pts) {
            sites.push((l, on(p)));
        }
    }
    // (the map's sites lettered as people call them: the map knowledge or the targets' own names,
    // overview.rs find_marks. The nav's names only when the zones' letters are just their order:
    // the Condition Zero navs call inferno's and train's B "BombsiteA")
    let sure = marks.iter().any(|m| m.kind == "bomb") && marks.iter().filter(|m| m.kind == "bomb").all(|m| m.sure);
    if let (false, Some(a), Some(b)) = (sure, named("BombsiteA"), named("BombsiteB")) {
        // (the zone nearest the name, when there's one near it and the other site hasn't taken it)
        let flat = |x: [f32; 3], p: [f32; 3]| (x[0] - p[0]).hypot(x[1] - p[1]);
        let nearest = |p: [f32; 3], not: Option<[f32; 3]>| sites.iter().filter(|s| flat(s.1, p) < 1200.0 && Some(s.1) != not).min_by(|x, y| flat(x.1, p).total_cmp(&flat(y.1, p))).map(|s| s.1);
        let sa = nearest(a, None).unwrap_or(on(a));
        let sb = nearest(b, Some(sa)).unwrap_or(on(b));
        sites = vec![("A".into(), sa), ("B".into(), sb)];
    }
    // (a map whose bomb zones don't give two sites: the ones the nav names that aren't one of them
    // already, A, B and C as the game's place list has them)
    if sites.len() < 2 {
        for letter in ["A", "B", "C"] {
            let Some(p) = named(&format!("Bombsite{letter}")).map(on) else { continue };
            if sites.iter().all(|s| (s.1[0] - p[0]).hypot(s.1[1] - p[1]) > 600.0) {
                sites.push((String::new(), p));
            }
        }
        for (i, s) in sites.iter_mut().enumerate() {
            s.0 = ((b'A' + i as u8) as char).to_string();
        }
    }
    if sites.len() < 2 {
        return None;
    }
    Some(Places { t: spot("t", "TSpawn", "T")?, ct: spot("ct", "CTSpawn", "CT")?, sites, ctmid: None })
}

// ---- the templates on the map (plans.ts fromTemplate) ------------------------------------------

/// CT setups of the era that hold up better than the page's site holds (SEASON-ERA-RESEARCH.md
/// part 3: "smokes at small chokes", one floater, retake together): held at the chokes in front of
/// a site (`near`: where Ts come in), not in its middle
const CAREER_TEMPLATES: &str = r#"[
  {"id":"choke311","side":"ct","name":"3-1-1","opts":{},"groups":[
    {"name":"Choke","count":3,"opts":{},"stops":["spawn",{"to":"near","do":"hold","throw":"smoke","on":"contact"}],"post":["site"]},
    {"name":"Mid","count":1,"opts":{"for":"rotator","need":"1"},"stops":["spawn",{"to":"ctmid","do":"hold"}]},
    {"name":"Other site","count":1,"opts":{"for":"anchor","need":"1"},"stops":["spawn",{"to":"othernear","do":"hold","throw":"flash","on":"contact"}]}]},
  {"id":"choke221","side":"ct","name":"2-2-1","opts":{},"groups":[
    {"name":"Choke","count":2,"opts":{},"stops":["spawn",{"to":"near","do":"hold","throw":"smoke","on":"contact"}],"post":["site"]},
    {"name":"Second way","count":1,"opts":{},"stops":["spawn",{"to":"near2","do":"hold","throw":"flash","on":"contact"}],"post":["site"]},
    {"name":"Other site","count":2,"opts":{"for":"anchor"},"stops":["spawn",{"to":"othernear","do":"hold","throw":"smoke","on":"contact"}],"post":["othersite"]}]}
]"#;

fn templates() -> &'static Vec<Value> {
    static T: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut all: Vec<Value> = serde_json::from_str(include_str!("../tools/tactics/templates.json")).unwrap_or_default();
        all.extend(serde_json::from_str::<Vec<Value>>(CAREER_TEMPLATES).unwrap_or_default());
        all
    })
}

/// A template's plan for one site of the map (`site` 0: A, 1: B)
pub fn from_template(g: &Graph, at: &Places, tpl_id: &str, site: usize, name: &str) -> Option<Plan> {
    let tpl = templates().iter().find(|t| t["id"] == tpl_id)?;
    let side = tpl["side"].as_str()?.to_string();
    let here = at.sites.get(site)?.1;
    let other = at.sites.iter().enumerate().find(|(i, _)| *i != site).map(|(_, s)| s.1).unwrap_or(here);
    let back = |r: &Route, d: f32| -> [f32; 3] {
        let [x, y] = along(&r.pts, (r.len * 0.3).max(r.len - d));
        g.snap(x, y, None)
    };
    let way = g.route(at.t, here, None);
    let way2 = g.other_way(at.t, here, &way);
    let near1 = back(&way, 900.0);
    let mut near2 = back(&way2, 900.0);
    if (near1[0] - near2[0]).hypot(near1[1] - near2[1]) < 400.0 {
        near2 = back(&way2, 1500.0);
    }
    let across = g.route(at.t, at.ct, None);
    let [mx, my] = along(&across.pts, across.len * 0.5);
    let spots: HashMap<&str, [f32; 3]> = [
        ("spawn", if side == "t" { at.t } else { at.ct }),
        ("site", here),
        ("othersite", other),
        ("near", near1),
        ("near2", near2),
        ("othernear", back(&g.route(at.t, other, None), 900.0)),
        ("mid", g.snap(mx, my, None)),
        // (the CT side of mid: a CT watching mid from there, not from the middle the T AWPs look
        // down; dust2's mid player held from the CT side of the doors)
        ("ctmid", match at.ctmid {
            Some(p) => g.snap(p[0], p[1], Some(p[2])),
            None => { let [cx, cy] = along(&across.pts, across.len * 0.72); g.snap(cx, cy, None) }
        }),
    ]
    .into_iter()
    .collect();
    let groups = tpl["groups"].as_array()?;
    let place = |to: &str, gi: usize| -> [f32; 3] {
        let p = spots.get(to).copied().unwrap_or(spots["spawn"]);
        let off = gi as f32 * 110.0 - (groups.len() as f32 - 1.0) * 55.0;
        let s = g.snap(p[0] + off, p[1] + if gi % 2 == 1 { 50.0 } else { 0.0 }, Some(p[2]));
        if (s[2] - p[2]).abs() < 80.0 {
            s
        } else {
            p
        }
    };
    let made = |s: &Value, gi: usize| -> Stop {
        match s {
            Value::String(to) => Stop { at: place(to, gi), opts: Default::default() },
            Value::Object(o) => {
                let to = o.get("to").and_then(|v| v.as_str()).unwrap_or("spawn");
                let opts = o.iter().filter(|(k, _)| k.as_str() != "to").map(|(k, v)| (k.clone(), v.as_str().map(String::from).unwrap_or_else(|| v.to_string()))).collect();
                Stop { at: place(to, gi), opts }
            }
            _ => Stop { at: place("spawn", gi), opts: Default::default() },
        }
    };
    let opts = |v: &Value| -> format::Opts { v.as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), v.as_str().map(String::from).unwrap_or_else(|| v.to_string()))).collect()).unwrap_or_default() };
    Some(Plan {
        name: name.into(),
        side,
        opts: opts(&tpl["opts"]),
        groups: groups
            .iter()
            .enumerate()
            .map(|(gi, gr)| Group {
                name: gr["name"].as_str().unwrap_or("").into(),
                count: gr["count"].as_u64().unwrap_or(1) as u32,
                opts: opts(&gr["opts"]),
                who: String::new(),
                stops: gr["stops"].as_array().map(|l| l.iter().map(|s| made(s, gi)).collect()).unwrap_or_default(),
                post: gr["post"].as_array().map(|l| l.iter().map(|s| made(s, gi)).collect()).unwrap_or_default(),
                lines: vec![],
            })
            .collect(),
        ..Default::default()
    })
}

// ---- the era playbooks -------------------------------------------------------------------------

/// A style's plans: (template, site 0/1, name, often), and its book: (slot, plan name)
struct Style {
    plans: &'static [(&'static str, usize, &'static str, &'static str)],
    finish: &'static [(&'static str, &'static [&'static str])],
    book_t: &'static [(&'static str, &'static str)],
    book_ct: &'static [(&'static str, &'static str)],
}

const RUSH: Style = Style {
    plans: &[
        ("rush", 1, "Rush B", "often"),
        ("rush", 0, "Rush A", "often"),
        ("execute", 0, "Execute A", "normal"),
        ("eco", 1, "Eco rush B", ""),
        ("choke221", 1, "2-2-1 B", "often"),
        ("choke311", 0, "3-1-1 A", "normal"),
        ("push", 0, "Push A", "rarely"),
        ("ecostack", 1, "Save B", ""),
    ],
    finish: &[],
    book_t: &[("pistol", "Rush B"), ("won", "Rush B"), ("lost", "Rush A"), ("gun", "Rush A"), ("gun", "Execute A"), ("gun", "Rush B"), ("slump", "Execute A")],
    book_ct: &[("pistol", "2-2-1 B"), ("gun", "2-2-1 B"), ("gun", "3-1-1 A"), ("lost", "3-1-1 A"), ("slump", "Push A")],
};

const AWP: Style = Style {
    plans: &[
        ("pick", 0, "Pick, then A", "often"),
        ("pick", 1, "Pick, then B", "normal"),
        ("split", 0, "Split A", "normal"),
        ("eco", 1, "Eco rush B", ""),
        ("choke311", 0, "3-1-1 A", "often"),
        ("choke221", 1, "2-2-1 B", "normal"),
        ("212", 1, "2-1-2", "rarely"),
        ("ecostack", 0, "Save A", ""),
    ],
    finish: &[],
    book_t: &[("pistol", "Split A"), ("gun", "Pick, then A"), ("gun", "Pick, then B"), ("lost", "Split A"), ("last", "Split A")],
    book_ct: &[("pistol", "3-1-1 A"), ("gun", "3-1-1 A"), ("gun", "2-2-1 B"), ("lost", "3-1-1 A"), ("slump", "2-1-2")],
};

const SLOW: Style = Style {
    plans: &[
        ("default", 0, "Default", "often"),
        ("split", 0, "Split A", "normal"),
        ("split", 1, "Split B", "normal"),
        ("contact", 1, "Contact B", "normal"),
        ("eco", 0, "Eco rush A", ""),
        ("choke311", 0, "3-1-1 A", "often"),
        ("choke221", 1, "2-2-1 B", "normal"),
        ("retake", 0, "Give A, retake", "rarely"),
        ("ecostack", 1, "Save B", ""),
    ],
    finish: &[("Default", &["Split A", "Split B"])],
    book_t: &[("pistol", "Contact B"), ("gun", "Default"), ("gun", "Default"), ("gun", "Split B"), ("lost", "Contact B")],
    book_ct: &[("pistol", "3-1-1 A"), ("gun", "3-1-1 A"), ("gun", "2-2-1 B"), ("slump", "Give A, retake")],
};

const FAKES: Style = Style {
    plans: &[
        ("fake", 0, "Fake B, hit A", "often"),
        ("fake", 1, "Fake A, hit B", "often"),
        ("execute", 0, "Execute A", "normal"),
        ("split", 1, "Split B", "normal"),
        ("eco", 0, "Eco rush A", ""),
        ("choke221", 0, "2-2-1 A", "often"),
        ("choke311", 1, "3-1-1 B", "normal"),
        ("stack", 0, "Stack A", "rarely"),
        ("ecostack", 0, "Save A", ""),
    ],
    finish: &[],
    book_t: &[("pistol", "Execute A"), ("gun", "Fake B, hit A"), ("gun", "Fake A, hit B"), ("gun", "Split B"), ("won", "Fake B, hit A")],
    book_ct: &[("pistol", "2-2-1 A"), ("gun", "2-2-1 A"), ("gun", "3-1-1 B"), ("slump", "Stack A")],
};

const PLAIN: Style = Style {
    plans: &[
        ("execute", 0, "Execute A", "normal"),
        ("split", 1, "Split B", "normal"),
        ("default", 1, "Default", "normal"),
        ("eco", 1, "Eco rush B", ""),
        ("choke311", 0, "3-1-1 A", "often"),
        ("choke221", 1, "2-2-1 B", "normal"),
        ("ecostack", 1, "Save B", ""),
    ],
    finish: &[("Default", &["Split B", "Execute A"])],
    book_t: &[("pistol", "Execute A"), ("gun", "Execute A"), ("gun", "Split B"), ("gun", "Default")],
    book_ct: &[("pistol", "3-1-1 A"), ("gun", "3-1-1 A"), ("gun", "2-2-1 B")],
};

fn style(name: &str) -> &'static Style {
    match name {
        "rush" => &RUSH,
        "awp" => &AWP,
        "slow" => &SLOW,
        "fakes" => &FAKES,
        _ => &PLAIN,
    }
}

/// A clan's era playbook on this map, by its style
pub fn era_playbook(g: &Graph, at: &Places, style_name: &str) -> Tactics {
    let st = style(style_name);
    let mut t = Tactics::default();
    for (tpl, site, name, often) in st.plans {
        let Some(mut p) = from_template(g, at, tpl, *site, name) else { continue };
        if !often.is_empty() {
            p.opts.insert("often".into(), often.to_string());
        }
        if let Some((_, f)) = st.finish.iter().find(|(n, _)| n == name) {
            p.finish = f.iter().map(|s| s.to_string()).collect();
        }
        t.plans.push(p);
    }
    for (side, lines) in [("t", st.book_t), ("ct", st.book_ct)] {
        t.books.push(Book { side: side.into(), order: false, lines: lines.iter().map(|(slot, plan)| BookLine { slot: slot.to_string(), plan: plan.to_string() }).collect() });
    }
    t
}

// ---- the era books: real team plays from the 1.6 research (tools/tactics/era) -------------------

/// The research books (tools/tactics/era/<map>.lsp, made from the CS 1.6 team-tactics research):
/// each plan keeps its source team (`src`), the years it was played (`era`), how well it's sourced
/// (`conf`) and its research row (`id`) as settings the brain leaves alone
const ERA_BOOKS: &[(&str, &str)] = &[
    ("de_dust2", include_str!("../tools/tactics/era/de_dust2.lsp")),
    ("de_inferno", include_str!("../tools/tactics/era/de_inferno.lsp")),
    ("de_nuke", include_str!("../tools/tactics/era/de_nuke.lsp")),
    ("de_train", include_str!("../tools/tactics/era/de_train.lsp")),
    ("de_aztec", include_str!("../tools/tactics/era/de_aztec.lsp")),
    ("de_cbble", include_str!("../tools/tactics/era/de_cbble.lsp")),
    ("de_dust", include_str!("../tools/tactics/era/de_dust.lsp")),
    ("de_cpl_mill", include_str!("../tools/tactics/era/de_cpl_mill.lsp")),
    ("de_clan1_mill", include_str!("../tools/tactics/era/de_clan1_mill.lsp")),
    ("de_cpl_strike", include_str!("../tools/tactics/era/de_cpl_strike.lsp")),
    ("de_cpl_fire", include_str!("../tools/tactics/era/de_cpl_fire.lsp")),
    ("de_tuscan", include_str!("../tools/tactics/era/de_tuscan.lsp")),
    ("de_russka", include_str!("../tools/tactics/era/de_russka.lsp")),
    ("de_forge", include_str!("../tools/tactics/era/de_forge.lsp")),
    ("de_contra", include_str!("../tools/tactics/era/de_contra.lsp")),
    ("de_mirage", include_str!("../tools/tactics/era/de_mirage.lsp")),
    ("de_prodigy", include_str!("../tools/tactics/era/de_prodigy.lsp")),
    ("de_piranesi", include_str!("../tools/tactics/era/de_piranesi.lsp")),
];

/// The maps whose research books are proven not to make bots worse (A/B, each side's book against plain bots, 120
/// rounds: tactics-research HANDOVER-playbook.md). The other maps' clans play the style's template playbook (what
/// Career did before the research books) until their book passes; a map joins this list when it does.
/// (map, T book proven, CT book proven); an unproven side plays the style's template playbook. de_nuke and de_train
/// T books pass (68/59% vs 66/57% plain); train's re-weighted CT book passes (63% vs 72%), nuke's doesn't (77% vs
/// 69%); de_cbble passes both (68% T, 59% CT vs 66%); de_aztec CT (48% vs 73%), not T (50%); de_tuscan T (75% vs 70%),
/// re-tuned CT (71% vs 70%); final nuke CT (69% vs 66-69%) and aztec T (72% vs 73%) pass
/// (2026-12-13, 120 r a side vs plain, T win: dust T 74/CT 52 vs 60; mirage CT 58 vs 58 (T 34: no); prodigy T 42 vs 25
/// (CT 36: no); piranesi T 39 vs 34 (CT 52: no); cpl_mill T 62/CT 49 vs 52 (clan1_mill is the same map); cpl_strike CT 62
/// vs 61 (T 45: no); forge CT 75 vs 80 (T 66: no); russka T 56 vs 58 (CT 65: no); contra CT 63 vs 61 (T 52: no);
/// retune round 2026-12-13: mirage T 64, forge T 85, contra T 60, prodigy CT 27 pass; cpl_strike T 50 (vs 61), piranesi CT 50
/// (vs 34), russka CT 70 (vs 58) stay out; cpl_fire on the live clip-fixed nav: CT 32 vs 48 plain passes, T 39 does not)
/// (round 4, 2026-12-16/17, bench, brain ls-120tac4 + the fixed navs of tactics-research navfix-r4, T win %, plain vs book,
/// rounds pooled over replicate runs: every side of every era map proven) cpl_strike T 59 (480 r) vs 63 (the T walkway nav
/// ran into a player clip), CT re-tuned 59 vs 55 (240); cpl_fire T 51 vs 53 (240/240: a finish sent bots back to their
/// spawn exit - brain fix; lobby nav through a func_wall), CT 52 vs 46; russka CT 45 vs 44 (240/240, CT posts off), T 44 vs
/// 66; piranesi (nav v3: 4 T spawns had no nav way out) CT re-tuned 55 vs 56 (240/240), T 55 vs 59
/// (round 4, part 2, 2026-12-17: every core side re-checked on brain ls-120tac4 d3ea0c4d, 120-480 r an arm, bench + PC, T win
/// plain vs book) dust2 T re-weighted 70.8 vs 67.2 (360/360), CT 70.8 vs 70.0; tuscan CT re-weighted 60.8 vs 59.2; forge CT
/// 58.8 vs 56.7, contra CT, prodigy CT 31.9 vs 25.9 re-weighted (eco stacks rarely); inferno, cbble, nuke, aztec, dust,
/// cpl_mill, prodigy T, forge T, mirage T, contra T, train CT, tuscan T pass as they were. NOT proven any more on this brain,
/// after three re-tune rounds each: train T (61.3 vs 55-56 PC, 64 vs 51-55 bench), mirage CT (PC 56.1 vs 60.8, bench 52 vs
/// 65), contra CT (PC 55.0 vs 61-62, bench 50 vs 64-66) - those sides play as plain bots do
/// (round 5, 2026-12-21, PC, plrun3 protocol, T win plain vs book) train T: the gun book is only the five demo-calibrated
/// plays (the research plays stay in the file, out of the gun book): brain r13c 64.4 vs 65.8 (478/479 r), r14 c1cbb411
/// 61.0 vs 63.1 (477/477); final-brain proof on r15 a27b751b (brain-f5b) 58.7 vs 65.6 (479/479 r, 4 lanes an arm: plain
/// 61.7/67.2/58.3/48.3, book 66.7/71.7/66.4/57.5; SE over 15-round halves 5.0) - proven. mirage CT stays
/// out: no book variant held up on new waves (r13c: mirage CT 7.4 worse, contra CT 5.9 worse; brain-f5b: mirage CT with
/// its holds ending at 0:35 8.2 worse, 477/480 r), and on r13c a CT plan with no stops at all was 15.7 / 10.9 worse than
/// plain bots (239/239 r). contra CT re-done on brain-f5b: its book let Ts plant at A in 43-45% of rounds (plain 32-34%)
/// with the A players forward on the diagonal and at the tunnel exit; each A/B hold now on its site (crossfire spots from
/// there), no CT posts, the eco stack out of the gun book: plain 59.5 vs book 53.7 (479/479 r, plain 58.0/61.7/64.2/53.3,
/// book 55.8/56.7/51.3/50.8, SE over halves 4.4) - proven
pub const PROVEN: &[(&str, bool, bool)] = &[("de_dust2", true, true), ("de_inferno", true, true), ("de_cbble", true, true), ("de_nuke", true, true), ("de_train", true, true), ("de_aztec", true, true), ("de_tuscan", true, true), ("de_dust", true, true), ("de_mirage", true, false), ("de_prodigy", true, true), ("de_piranesi", true, true), ("de_cpl_mill", true, true), ("de_clan1_mill", true, true), ("de_cpl_strike", true, true), ("de_forge", true, true), ("de_russka", true, true), ("de_contra", true, true), ("de_cpl_fire", true, true)];

/// The sources every style plays (map guides, common knowledge, the era's usual setups)
/// (and `era-style`: the maps with no team sources get the era's common shapes, labeled so)
const COMMON_SRC: &[&str] = &["CSS", "era", "era-style", "common", "community", "inferred", "GotFrag", "GameStar", "GSC", "Aztec-RU", "hacks-cs", "FAKE-04", "FORGE-06", "TUSCAN-05", "CONTRA-C", "UK", "GB"];

/// A style's real teams: the clans of that style play those teams' plays (SEASON-ERA-RESEARCH.md
/// part 3 styles, matched to the teams the research has books for)
fn style_teams(style: &str) -> &'static [&'static str] {
    match style {
        // fast, all-in hits and early aggression
        "rush" => &["MiBR", "x3o", "Rival", "Project_kr", "Hacker.GM", "AGaming", "wNv", "wNv.GM", "g3x"],
        // AWP picks first, then hit the weak side
        "awp" => &["NoA", "Verge", "EG", "SK", "SK.swe", "fnatic", "Fnatic", "NiP", "JMC"],
        // slow defaults, map control, late calls
        "slow" => &["compLexity", "SoA", "VP", "Pentagram", "H2k", "PGS", "Lunatic-Hai", "Forze", "ESC"],
        // fakes and splits
        "fakes" => &["3D", "WEW", "mousesports", "mouz", "Bootman", "x6tence", "eoL", "Begrip", "Attax"],
        _ => &[],
    }
}

fn era_start(era: &str) -> Option<u32> {
    era.split(['-', ' ', ',']).next().and_then(|y| y.trim().parse().ok())
}

/// A clan's era book for this map from the research, if the map has one: a `plain` clan plays the
/// whole book; the other styles play the common plays plus their own teams'. Plays a team only
/// came up with later (`era` starting after this year) wait for their year. A book slot left
/// without a line keeps the full book's lines for it, so no round type goes without a plan.
pub fn era_book(map: &str, style_name: &str, year: u32) -> Option<Tactics> {
    era_book_at(map, style_name, year, TIER_PRO)
}

/// The research books are pro play (the CPL/ESL teams, the 2008 league demos): a lower division plays a simpler
/// version of them (`tier`: 0 Open, 1 Main, 2 Premier, 3 Invite and the World Cyber Gathering). Open and Main clans
/// keep the plays that are simple enough for their level - fewer groups, fewer synced waits and calls, no fakes
/// in Open - with defaults and rushes weighted up, less utility (Open: a flash at most; Main: no smokes) and
/// looser timing (no waits on a teammate's time); Premier and up play the whole book.
pub fn era_book_at(map: &str, style_name: &str, year: u32, tier: u8) -> Option<Tactics> {
    // (Condition Zero's own versions: their 1.6 map's proven sides and book, on the CZ map: era::CZ_MAPS)
    let (t, ct) = match crate::tools::tactics::era::cz_map(map) {
        Some(c) => PROVEN.iter().find(|(m, _, _)| *m == c.of).map(|&(_, t, ct)| (t, ct))?,
        None => PROVEN.iter().find(|(m, _, _)| *m == map).map(|&(_, t, ct)| (t, ct))?,
    };
    let all = era_book_any(map, style_name, year, tier)?;
    let ok = |side: &str| (side == "t" && t) || (side == "ct" && ct);
    Some(Tactics { plans: all.plans.iter().filter(|p| ok(&p.side)).cloned().collect(), books: all.books.iter().filter(|b| ok(&b.side)).cloned().collect(), throws: all.throws, lines: vec![] })
}

/// `era_book_at` for any map with a book, proven or not (the tests check every book; the proven list decides play)
pub fn era_book_any(map: &str, style_name: &str, year: u32, tier: u8) -> Option<Tactics> {
    let text: std::borrow::Cow<str> = match crate::tools::tactics::era::cz_map(map) {
        Some(c) => std::borrow::Cow::Owned(crate::tools::tactics::era::cz_text(c, ERA_BOOKS.iter().find(|(m, _)| *m == c.of)?.1)),
        None => std::borrow::Cow::Borrowed(ERA_BOOKS.iter().find(|(m, _)| *m == map)?.1),
    };
    let (all, _) = format::parse(&text).ok()?;
    let teams = style_teams(style_name);
    let src_ok = |p: &Plan| {
        let src = p.opts.get("src").map(String::as_str).unwrap_or("");
        style_name == "plain" || teams.is_empty() || COMMON_SRC.contains(&src) || teams.contains(&src)
    };
    let year_ok = |p: &Plan| p.opts.get("era").and_then(|e| era_start(e)).map(|y| y <= year).unwrap_or(true);
    let simple_ok = |p: &Plan| tier >= 2 || complexity(p) <= if tier == 0 { 3 } else { 5 };
    let mut keep: Vec<bool> = all.plans.iter().map(|p| src_ok(p) && year_ok(p) && simple_ok(p)).collect();
    // (the books' lines pick the plans; a kept plan's follow-ups come along: finish, otherwise,
    // and the calls in its `if` lines)
    let book_ok = |keep: &[bool], b: &Book, l: &BookLine| all.plans.iter().zip(keep).any(|(p, k)| *k && p.side == b.side && p.name == l.plan);
    let mut books: Vec<Book> = vec![];
    for b in &all.books {
        let mut lines: Vec<BookLine> = b.lines.iter().filter(|l| l.plan.is_empty() || book_ok(&keep, b, l)).cloned().collect();
        for l in &b.lines {
            if !lines.iter().any(|x| x.slot == l.slot) {
                let mut more: Vec<BookLine> = b.lines.iter().filter(|x| x.slot == l.slot).cloned().collect();
                for m in &more {
                    if let Some(i) = all.plans.iter().position(|p| p.side == b.side && p.name == m.plan) {
                        keep[i] = true;
                    }
                }
                lines.append(&mut more);
            }
        }
        books.push(Book { side: b.side.clone(), order: b.order, lines });
    }
    loop {
        let mut grew = false;
        for i in 0..all.plans.len() {
            if !keep[i] {
                continue;
            }
            let p = &all.plans[i];
            let named: Vec<&str> = p.finish.iter().map(String::as_str).chain(std::iter::once(p.otherwise.as_str())).collect();
            for (j, q) in all.plans.iter().enumerate() {
                if !keep[j] && (named.contains(&q.name.as_str()) || p.lines.iter().any(|l| l.ends_with(&format!("name={}", q.name)))) {
                    keep[j] = true;
                    grew = true;
                }
            }
        }
        if !grew {
            break;
        }
    }
    let mut plans: Vec<Plan> = all.plans.iter().zip(&keep).filter(|(_, k)| **k).map(|(p, _)| p.clone()).collect();
    if tier < 2 {
        for p in plans.iter_mut() {
            simplify(p, tier);
        }
    }
    Some(Tactics { plans, books, throws: all.throws, lines: vec![] })
}

pub const TIER_PRO: u8 = 3;

/// A Career night's level: its league division (Open 0, Main 1, Premier 2, Invite 3); the World Cyber Gathering (`lan`) are 3
pub fn tier_of(division: &str, kind: &str) -> u8 {
    if kind == "lan" {
        return TIER_PRO;
    }
    super::ladder::DIVISIONS.iter().position(|d| *d == division).unwrap_or(0) as u8
}

/// How much a plan asks of a team: its groups, the waits on a set time, the calls it can switch to, a fake
pub fn complexity(p: &Plan) -> u32 {
    let waits = p.groups.iter().flat_map(|g| g.stops.iter()).filter(|s| s.opts.contains_key("until")).count() as u32;
    let calls = (p.finish.len() + p.lines.iter().filter(|l| l.starts_with("if ")).count() + usize::from(!p.otherwise.is_empty())) as u32;
    let fake = u32::from(p.name.to_lowercase().contains("fake"));
    p.groups.len() as u32 + (waits + 1) / 2 + calls + 2 * fake
}

/// A lower division's version of a plan: less utility, looser timing; defaults and rushes come up more often
pub fn simplify(p: &mut Plan, tier: u8) {
    for g in p.groups.iter_mut() {
        for s in g.stops.iter_mut() {
            if let Some(t) = s.opts.get("throw").cloned() {
                let mut keep: Vec<&str> = t.split(',').filter(|k| if tier == 0 { *k == "flash" } else { *k != "smoke" }).collect();
                // (Open: one flash at most)
                if tier == 0 {
                    keep.truncate(1);
                }
                if keep.is_empty() {
                    s.opts.remove("throw");
                } else {
                    s.opts.insert("throw".into(), keep.join(","));
                }
            }
            // (no waiting for the others at a meeting point: they go on when they get there)
            if s.opts.get("do").is_some_and(|d| d == "wait") {
                s.opts.remove("do");
                s.opts.remove("until");
                s.opts.remove("or");
            }
        }
    }
    let n = p.name.to_lowercase();
    if p.side == "t" && (n.contains("rush") || n.contains("default")) && p.opts.get("often").is_none_or(|o| o != "never") {
        p.opts.insert("often".into(), "often".into());
    }
}

/// A clan's playbook for a Career night: the research book where the map has one (simpler in the lower
/// divisions: `tier`), else the style's template playbook put on the map
pub fn clan_playbook(map: &str, g: &Graph, at: &Places, style_name: &str, year: u32, tier: u8) -> Tactics {
    let Some(mut book) = era_book_at(map, style_name, year, tier) else { return era_playbook(g, at, style_name) };
    // (a side the research book doesn't cover yet: the template playbook's)
    let tpl = era_playbook(g, at, style_name);
    for side in ["t", "ct"] {
        if !book.books.iter().any(|b| b.side == side) {
            book.plans.extend(tpl.plans.iter().filter(|p| p.side == side).cloned());
            book.books.extend(tpl.books.iter().filter(|b| b.side == side).cloned());
        }
    }
    book
}

/// What someone you kicked told them (kick.rs): a stack on the site your T rounds hit most, in
/// their CT book as often as what he knows still holds (`w` 0-1: up to three gun rounds, and the
/// pistol round too when it's fresh)
pub fn with_counter(t: &mut Tactics, g: &Graph, at: &Places, site: usize, w: f32) {
    let name = if site == 0 { "Stack A" } else { "Stack B" };
    if !t.plans.iter().any(|p| p.side == "ct" && p.name == name) {
        let Some(p) = from_template(g, at, "stack", site, name) else { return };
        t.plans.push(p);
    }
    let Some(book) = t.books.iter_mut().find(|b| b.side == "ct") else { return };
    let n = (w * 3.0).round() as usize;
    for _ in 0..n {
        book.lines.push(BookLine { slot: "gun".into(), plan: name.into() });
    }
    if w > 0.6 {
        if let Some(l) = book.lines.iter_mut().find(|l| l.slot == "pistol") {
            l.plan = name.into();
        }
    }
}

/// One side of a clan's playbook (its plans and book for that side; the throws come along)
fn side_of(t: &Tactics, side: &str) -> Tactics {
    Tactics {
        plans: t.plans.iter().filter(|p| p.side == side).cloned().collect(),
        books: t.books.iter().filter(|b| b.side == side).cloned().collect(),
        throws: t.throws.clone(),
        lines: vec![],
    }
}

/// A practice night's drill (knows.rs set_drill): each side's book keeps only the lines that call
/// a drilled plan (normal-play lines go too); a side with none of them drilled keeps its book
pub fn drill(t: &mut Tactics, names: &[String]) {
    for b in t.books.iter_mut() {
        let kept: Vec<_> = b.lines.iter().filter(|l| !l.plan.is_empty() && names.contains(&l.plan)).cloned().collect();
        if !kept.is_empty() {
            b.lines = kept;
            b.order = false;
        }
    }
}

/// The night's two files: (career_a text: `ours` on T, `theirs` on CT; career_b: the other way)
pub fn night_files(ours: &Tactics, theirs: &Tactics) -> (String, String) {
    let join = |t: Tactics, ct: Tactics| -> String {
        let mut all = Tactics { plans: t.plans, books: t.books, throws: t.throws, lines: vec![] };
        all.plans.extend(ct.plans);
        all.books.extend(ct.books);
        // (only the T side's own throws are kept; a CT plan using one of theirs by id would point
        // at the wrong throw, so the CT side's are left out: era playbooks use none)
        format::write(&all)
    };
    (join(side_of(ours, "t"), side_of(theirs, "ct")), join(side_of(theirs, "t"), side_of(ours, "ct")))
}

#[cfg(test)]
mod drill_tests {
    use super::*;

    #[test]
    fn a_drill_keeps_the_drilled_plans_lines() {
        let line = |slot: &str, plan: &str| BookLine { slot: slot.into(), plan: plan.into() };
        let mut t = Tactics {
            books: vec![
                Book { side: "t".into(), order: true, lines: vec![line("pistol", "Rush B"), line("gun", "Split A"), line("gun", ""), line("eco", "Rush B")] },
                Book { side: "ct".into(), order: false, lines: vec![line("gun", "2-1-2"), line("gun", "Stack B")] },
            ],
            ..Default::default()
        };
        drill(&mut t, &["Rush B".into()]);
        assert_eq!(t.books[0].lines.iter().map(|l| l.plan.as_str()).collect::<Vec<_>>(), ["Rush B", "Rush B"]);
        assert!(!t.books[0].order);
        // (no CT plan drilled: CT plays its book)
        assert_eq!(t.books[1].lines.len(), 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goldsrc::nav::Area;

    /// A small map: two lanes from T spawn (west) to the two sites (east), joined in the middle
    fn nav() -> Nav {
        let mut areas = Vec::new();
        let mut id = 1;
        let mut add = |x0: f32, y0: f32, x1: f32, y1: f32| {
            areas.push(Area { id, attr: 0, lo: [x0, y0, 0.0], hi: [x1, y1, 0.0], ne_z: 0.0, sw_z: 0.0, conns: Default::default(), hiding: vec![], approach: vec![], encounters: vec![], place: 0 });
            id += 1;
        };
        // a grid of 400x400 cells, 8 wide, 5 high, with a wall (no cells) on row 2 but at x 6
        for gy in 0..5 {
            for gx in 0..8 {
                if gy == 2 && gx != 0 && gx != 6 {
                    continue;
                }
                add(gx as f32 * 400.0, gy as f32 * 400.0, gx as f32 * 400.0 + 399.0, gy as f32 * 400.0 + 399.0);
            }
        }
        // links between touching cells
        let n = areas.len();
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }
                let (a, b) = (&areas[i], &areas[j]);
                let touch_x = (a.hi[0] + 1.0 - b.lo[0]).abs() < 2.0 && a.lo[1] == b.lo[1];
                let touch_y = (a.hi[1] + 1.0 - b.lo[1]).abs() < 2.0 && a.lo[0] == b.lo[0];
                if touch_x || touch_y {
                    let id = b.id;
                    areas[i].conns[0].push(id);
                    let aid = areas[i].id;
                    areas[j].conns[2].push(aid);
                }
            }
        }
        Nav { version: 5, bsp_size: 0, places: vec![], areas }
    }

    fn marks() -> Vec<Mark> {
        let m = |kind: &'static str, lo: [f32; 3], hi: [f32; 3], label: Option<&str>| Mark { kind, lo, hi, label: label.map(String::from), sure: label.is_some() };
        vec![
            m("bomb", [2800.0, 0.0, 0.0], [3100.0, 300.0, 0.0], Some("A")),
            m("bomb", [2800.0, 1700.0, 0.0], [3100.0, 1990.0, 0.0], Some("B")),
            m("t", [100.0, 1000.0, 0.0], [100.0, 1000.0, 0.0], None),
            m("ct", [3100.0, 1000.0, 0.0], [3100.0, 1000.0, 0.0], None),
        ]
    }

    #[test]
    fn routes_go_round_the_wall_and_another_way_is_another_way() {
        let n = nav();
        let g = Graph::new(&n);
        let r = g.route([100.0, 100.0, 0.0], [100.0, 1900.0, 0.0], None);
        assert!(!r.broken);
        // through the gap at x 0 (straight down): about 1800 long
        assert!((1700.0..2100.0).contains(&r.len), "{}", r.len);
        let r = g.route([1500.0, 100.0, 0.0], [1500.0, 1900.0, 0.0], None);
        assert!(r.len > 2400.0, "round the wall: {}", r.len);
        let first = g.route([100.0, 1000.0, 0.0], [2900.0, 100.0, 0.0], None);
        let second = g.other_way([100.0, 1000.0, 0.0], [2900.0, 100.0, 0.0], &first);
        assert!(!second.broken && second.pts != first.pts);
        assert_eq!(along(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]], 15.0), [10.0, 5.0]);
        // a point off the nav snaps onto it
        assert_eq!(g.snap(-50.0, 100.0, None)[0], 0.0);
        // an island nobody can walk to is never snapped to
        let mut n2 = nav();
        let id = n2.areas.len() as u32 + 100;
        n2.areas.push(Area { id, attr: 0, lo: [1000.0, 900.0, 160.0], hi: [1100.0, 1000.0, 160.0], ne_z: 160.0, sw_z: 160.0, conns: Default::default(), hiding: vec![], approach: vec![], encounters: vec![], place: 0 });
        let mut g2 = Graph::new(&n2);
        assert_eq!(g2.snap(1050.0, 950.0, Some(160.0))[2], 160.0, "before: the island");
        g2.keep_reachable(&[[100.0, 1000.0, 0.0]]);
        let p = g2.snap(1050.0, 950.0, Some(160.0));
        assert!(p[2] == 0.0 && !(p[0] >= 1000.0 && p[0] <= 1100.0 && p[1] >= 900.0 && p[1] <= 1000.0), "{p:?}");
    }

    /// A map without two bomb zones (or spawn points) still has its places from the nav's names
    /// and the buy zones, so its night gets plans and the plan trail
    #[test]
    fn places_without_bomb_zones_come_from_the_navs_names_and_buy_zones() {
        let mut n = nav();
        n.places = vec!["BombsiteA".into(), "BombsiteB".into()];
        for a in n.areas.iter_mut() {
            let (x, y) = (a.lo[0], a.lo[1]);
            a.place = if x >= 2800.0 && y < 400.0 { 1 } else if x >= 2800.0 && y >= 1600.0 { 2 } else { 0 };
        }
        let g = Graph::new(&n);
        let m = |kind: &'static str, lo: [f32; 3], hi: [f32; 3], label: Option<&str>| Mark { kind, lo, hi, label: label.map(String::from), sure: label.is_some() };
        // no bomb zones and no spawn points: the nav's two sites, the buy zones for the spawns
        let only_buy = vec![m("buy", [0.0, 800.0, 0.0], [300.0, 1200.0, 0.0], Some("T")), m("buy", [3000.0, 800.0, 0.0], [3199.0, 1200.0, 0.0], Some("CT"))];
        let at = places(&g, &n, &only_buy).expect("places from the nav and buy zones");
        assert_eq!(at.sites.iter().map(|s| s.0.as_str()).collect::<Vec<_>>(), ["A", "B"]);
        assert!(at.sites[0].1[1] < 400.0 && at.sites[1].1[1] >= 1600.0, "{:?}", at.sites);
        assert!(at.t[0] < 400.0 && at.ct[0] > 2800.0);
        // one bomb zone: the nav names the other
        let mut one = marks();
        one.remove(1);
        let at = places(&g, &n, &one).expect("one zone and the nav's other site");
        assert_eq!(at.sites.len(), 2);
        assert!(at.sites[1].1[1] >= 1600.0, "{:?}", at.sites);
        // nothing to go on: no places
        let mut bare = nav();
        bare.places.clear();
        assert!(places(&Graph::new(&bare), &bare, &one).is_none());
    }

    #[test]
    fn era_playbooks_on_the_map_and_the_nights_two_files() {
        let n = nav();
        let g = Graph::new(&n);
        let at = places(&g, &n, &marks()).unwrap();
        assert_eq!(at.sites.iter().map(|s| s.0.as_str()).collect::<Vec<_>>(), ["A", "B"]);
        for s in STYLES {
            let t = era_playbook(&g, &at, s);
            assert!(t.plans.iter().any(|p| p.side == "t") && t.plans.iter().any(|p| p.side == "ct"), "{s}");
            // every book line names a plan of that side; every stop is on the map
            for b in &t.books {
                for l in &b.lines {
                    assert!(t.plans.iter().any(|p| p.side == b.side && p.name == l.plan), "{s}: {}", l.plan);
                }
            }
            for p in &t.plans {
                for f in &p.finish {
                    assert!(t.plans.iter().any(|q| &q.name == f), "{s}: finish {f}");
                }
                assert!(p.groups.iter().all(|gr| gr.stops.iter().all(|st| st.at[0] >= 0.0 && st.at[0] <= 3200.0)));
            }
            assert!(format::problem(&t).is_none(), "{s}: {:?}", format::problem(&t));
        }
        // the era CT setups hold at the chokes, not the site middles
        let t = era_playbook(&g, &at, "awp");
        let choke = t.plans.iter().find(|p| p.name == "3-1-1 A").unwrap();
        let hold = choke.groups[0].stops.last().unwrap().at;
        assert!((hold[0] - at.sites[0].1[0]).hypot(hold[1] - at.sites[0].1[1]) > 300.0, "{hold:?}");
        // the night: ours on T in a, theirs on T in b; the brain's reader takes both back
        let ours = era_playbook(&g, &at, "plain");
        let theirs = era_playbook(&g, &at, "rush");
        let (a, b) = night_files(&ours, &theirs);
        let (ta, _) = format::parse(&a).unwrap();
        let (tb, _) = format::parse(&b).unwrap();
        assert!(ta.plans.iter().filter(|p| p.side == "t").all(|p| ours.plans.iter().any(|q| q.name == p.name && q.side == "t")));
        assert!(ta.plans.iter().filter(|p| p.side == "ct").all(|p| theirs.plans.iter().any(|q| q.name == p.name && q.side == "ct")));
        assert!(tb.plans.iter().any(|p| p.side == "t" && p.name == "Rush B"));
        assert_eq!(ta.books.len(), 2);
        assert_eq!(style_of("ns", &Default::default()), "awp");
        assert_eq!(style_of("own", &Default::default()), "plain");
    }
    #[test]
    fn the_research_books_by_style_and_year() {
        for (map, _) in ERA_BOOKS {
            let full = era_book_any(map, "plain", 2012, TIER_PRO).unwrap();
            for style in STYLES {
                for year in [2004, 2006, 2008] {
                    let t = era_book_any(map, style, year, TIER_PRO).unwrap();
                    assert!(format::problem(&t).is_none(), "{map} {style} {year}: {:?}", format::problem(&t));
                    for b in &t.books {
                        for l in b.lines.iter().filter(|l| !l.plan.is_empty()) {
                            assert!(t.plans.iter().any(|p| p.side == b.side && p.name == l.plan), "{map} {style} {year}: {}", l.plan);
                        }
                        // every slot the full book has still has a line
                        let fb = full.books.iter().find(|x| x.side == b.side).unwrap();
                        for l in &fb.lines {
                            assert!(b.lines.iter().any(|x| x.slot == l.slot), "{map} {style} {year}: slot {}", l.slot);
                        }
                    }
                    assert!(t.plans.len() <= full.plans.len());
                }
            }
        }
        // a 2004 clan plays fewer of the train plays than a 2008 one (Virtus.pro's 2007 book waits)
        let early = era_book_any("de_train", "slow", 2004, TIER_PRO).unwrap();
        let late = era_book_any("de_train", "slow", 2008, TIER_PRO).unwrap();
        assert!(early.plans.len() < late.plans.len(), "{} {}", early.plans.len(), late.plans.len());
        assert!(era_book_any("de_nomap", "plain", 2004, TIER_PRO).is_none());
        // only the proven maps play their books; the others the template playbook
        assert!(era_book("de_dust2", "plain", 2008).is_some());
        assert!(PROVEN.iter().all(|(m, _, _)| ERA_BOOKS.iter().any(|(b, _)| b == m)));
        // one proven side: the research book has that side only (the template fills the other)
        let nuke = era_book("de_nuke", "plain", 2008).unwrap();
        assert!(nuke.books.iter().any(|b| b.side == "t") && nuke.books.iter().any(|b| b.side == "ct"));
        assert!(era_book("de_nomap", "plain", 2008).is_none());
        assert_eq!(known_ctmid("de_dust2"), Some([-450.0, 1700.0, -128.0]));
        // cz-pass: a Condition Zero career's own maps (map_for: dust2, inferno, aztec, cbble, dust as _cz) play the
        // research books, at every tier, and dust2_cz holds mid where the era did
        for (cz, of) in [("de_dust2_cz", "de_dust2"), ("de_inferno_cz", "de_inferno"), ("de_aztec_cz", "de_aztec"), ("de_cbble_cz", "de_cbble"), ("de_dust_cz", "de_dust")] {
            for tier in [0, 1, 3] {
                let a = era_book_at(of, "plain", 2008, tier).unwrap();
                let b = era_book_at(cz, "plain", 2008, tier).unwrap_or_else(|| panic!("{cz} {tier}"));
                assert_eq!(a.plans.iter().map(|p| &p.name).collect::<Vec<_>>(), b.plans.iter().map(|p| &p.name).collect::<Vec<_>>(), "{cz} {tier}");
            }
        }
        let az = era_book_at("de_aztec_cz", "plain", 2008, 3).unwrap();
        let a16 = era_book_at("de_aztec", "plain", 2008, 3).unwrap();
        assert_eq!(az.plans[0].groups[0].stops[0].at[0], a16.plans[0].groups[0].stops[0].at[0] + 256.0);
        assert_eq!(known_ctmid("de_dust2_cz"), Some([-450.0, 1700.0, -128.0]));
    }

    /// (a tool, not a check: `LS_BOOK_DUMP=<dir> cargo test --bin loner-strike dump_night_books -- --ignored` writes
    /// each research map's night file, a plain clan of 2004 on T against a slow one on CT, at each tier, for the
    /// bench's part-sharing sims and tools/analysis)
    #[test]
    #[ignore]
    fn dump_night_books() {
        let Ok(dir) = std::env::var("LS_BOOK_DUMP") else { return };
        for (map, _) in ERA_BOOKS {
            for tier in 0..=TIER_PRO {
                let (Some(ours), Some(theirs)) = (era_book_any(map, "plain", 2004, tier), era_book_any(map, "slow", 2004, tier)) else { continue };
                let (a, _) = night_files(&ours, &theirs);
                std::fs::write(std::path::Path::new(&dir).join(format!("{map}.t{tier}.lsp")), a).unwrap();
            }
        }
    }

    #[test]
    fn lower_divisions_play_simpler_books() {
        for (map, _) in ERA_BOOKS {
            let pro = era_book_any(map, "plain", 2008, TIER_PRO).unwrap();
            let open = era_book_any(map, "plain", 2008, 0).unwrap();
            let main = era_book_any(map, "plain", 2008, 1).unwrap();
            assert!(format::problem(&open).is_none() && format::problem(&main).is_none(), "{map}");
            assert!(open.plans.len() <= main.plans.len() && main.plans.len() <= pro.plans.len(), "{map}");
            // Open: no smokes or HEs, no waits on the clock; no plan asks more than an Open clan can do
            for p in &open.plans {
                assert!(p.groups.iter().flat_map(|g| g.stops.iter()).all(|s| s.opts.get("throw").is_none_or(|t| t == "flash")), "{map} {}", p.name);
                assert!(p.groups.iter().flat_map(|g| g.stops.iter()).all(|s| s.opts.get("do").is_none_or(|d| d != "wait")), "{map} {}", p.name);
            }
            // every slot the pro book has still has a line
            for b in &open.books {
                let fb = pro.books.iter().find(|x| x.side == b.side).unwrap();
                for l in &fb.lines {
                    assert!(b.lines.iter().any(|x| x.slot == l.slot), "{map} open: slot {}", l.slot);
                }
            }
        }
        assert_eq!(tier_of("open", "match"), 0);
        assert_eq!(tier_of("invite", "match"), 3);
        assert_eq!(tier_of("main", "lan"), 3);
    }

}
