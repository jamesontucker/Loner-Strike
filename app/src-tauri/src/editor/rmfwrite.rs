//! 2.0: Hammer `.rmf` (2.2, Hammer 3.4/3.5) and J.A.C.K. `.jmf` (121, J.A.C.K. 1.1) export, the
//! other way of `rmf.rs`, so a map goes back and forth with J.A.C.K. and Hammer. Layouts as
//! `rmf.rs` reads them (sledge-formats' writers, MIT, and the TWHL specs).
//!
//! What goes over: brushes with every face's corners, plane points and Valve 220 texture axes
//! (invalid solids exactly as they are, for Triangulate there or here), entities with their keys
//! and spawnflags, point entity origins, brush entities with their brushes, groups (nested), and
//! visgroups (Hammer: one per object, the first one it's in; J.A.C.K.: all of them).
//! TrenchBroom layers become visgroups (neither editor has layers). Group names, cordons, cameras,
//! background pictures and the editor's own settings stay in the project. Text goes out in the
//! Windows code page the game uses (Western, or Cyrillic when that keeps more of it); Hammer keeps
//! keys and values to 255 bytes, so longer values are cut there (said in the notes).

use super::doc::{Brush, BrushId, Entity, EntityId, GroupId, MapDocument};
use super::geom::brush_polygons;
use super::math::Vec3;
use super::mapfile::CodePage;
use std::collections::{BTreeMap, BTreeSet};

/// What an export made and what didn't fit, in plain words.
pub struct Exported {
    pub bytes: Vec<u8>,
    pub notes: Vec<String>,
}

#[derive(Default)]
struct W {
    b: Vec<u8>,
}

impl W {
    fn u8(&mut self, x: u8) {
        self.b.push(x);
    }
    fn i32(&mut self, x: i32) {
        self.b.extend_from_slice(&x.to_le_bytes());
    }
    fn i16(&mut self, x: i16) {
        self.b.extend_from_slice(&x.to_le_bytes());
    }
    fn f32(&mut self, x: f64) {
        self.b.extend_from_slice(&(x as f32).to_le_bytes());
    }
    fn vec(&mut self, v: Vec3) {
        self.f32(v.x);
        self.f32(v.y);
        self.f32(v.z);
    }
    fn zeros(&mut self, n: usize) {
        self.b.extend(std::iter::repeat_n(0u8, n));
    }
    fn bytes(&mut self, s: &[u8]) {
        self.b.extend_from_slice(s);
    }
}

/// Text in the file's code page, and what had to change on the way.
struct Text {
    cp: CodePage,
    lost: BTreeSet<char>,
    cut: usize,
}

impl Text {
    fn of(doc: &MapDocument) -> Text {
        let mut all = String::new();
        for e in doc.entities.values() {
            for (k, v) in &e.keys {
                all.push_str(k);
                all.push_str(v);
            }
        }
        for (k, v) in &doc.world.keys {
            all.push_str(k);
            all.push_str(v);
        }
        for v in &doc.editor.vis_sets {
            all.push_str(&v.name);
        }
        let (_, cp, _) = super::mapfile::encode_for_game(&all);
        Text { cp, lost: BTreeSet::new(), cut: 0 }
    }
    fn enc(&mut self, s: &str) -> Vec<u8> {
        s.chars()
            .map(|c| {
                self.cp.byte(c).unwrap_or_else(|| {
                    self.lost.insert(c);
                    b'?'
                })
            })
            .filter(|b| *b != 0)
            .collect()
    }
    /// RMF: a byte length (with the zero), the text, a zero; 254 bytes of text at most.
    fn bstr(&mut self, w: &mut W, s: &str) {
        let mut b = self.enc(s);
        if b.len() > 254 {
            b.truncate(254);
            self.cut += 1;
        }
        w.u8(b.len() as u8 + 1);
        w.bytes(&b);
        w.u8(0);
    }
    /// Fixed width, zero padded (always ends in a zero).
    fn fixed(&mut self, w: &mut W, s: &str, n: usize) {
        let mut b = self.enc(s);
        b.truncate(n - 1);
        let pad = n - b.len();
        w.bytes(&b);
        w.zeros(pad);
    }
    /// JMF: an i32 length (with the zero), the text, a zero; empty text is a 0 length alone.
    fn istr(&mut self, w: &mut W, s: &str) {
        if s.is_empty() {
            w.i32(0);
            return;
        }
        let b = self.enc(s);
        w.i32(b.len() as i32 + 1);
        w.bytes(&b);
        w.u8(0);
    }
    fn notes(&self, out: &mut Vec<String>) {
        if !self.lost.is_empty() {
            let shown: String = self.lost.iter().take(12).collect();
            out.push(crate::i18n::Msg::new("editor.rmfwrite.codePageLost", "Some text has characters the {{codePage}} code page can't hold ({{chars}}); they were written as ?.").arg("codePage", self.cp.name()).arg("chars", &shown).en());
        }
        if self.cut > 0 {
            out.push(crate::i18n::Msg::plural("editor.rmfwrite.cut", "{{count}} key or value longer than Hammer's 254 characters was cut there.", "{{count}} keys or values longer than Hammer's 254 characters were cut there.").count(self.cut).en());
        }
    }
}

/// A steady color per object (the editors draw wireframes in it).
fn color(id: u64) -> [u8; 3] {
    let h = id.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let pick = |s: u32| 96 + ((h >> s) & 0x7f) as u8;
    [pick(8), pick(24), pick(40)]
}

/// Which groups are written as groups (TrenchBroom layers aren't: they become visgroups), each
/// group's written parent, and the visgroups: the project's, then one per layer.
struct Plan {
    /// group -> parent (None = the top), for groups that are written
    parent: BTreeMap<GroupId, Option<GroupId>>,
    /// each visgroup's name, id = index + 1
    vis: Vec<String>,
    brush_vis: BTreeMap<BrushId, Vec<i32>>,
    entity_vis: BTreeMap<EntityId, Vec<i32>>,
}

impl Plan {
    fn of(doc: &MapDocument) -> Plan {
        let is_layer = |g: GroupId| doc.groups.get(&g).is_some_and(|x| x.layer);
        // a group's nearest written ancestor (layers are skipped over)
        let written = |mut g: Option<GroupId>| {
            let mut guard = 0;
            while let Some(x) = g {
                if !is_layer(x) || guard > 64 {
                    break;
                }
                g = doc.groups.get(&x).and_then(|y| y.parent);
                guard += 1;
            }
            g.filter(|x| doc.groups.contains_key(x))
        };
        let mut parent = BTreeMap::new();
        for (id, g) in &doc.groups {
            if !g.layer {
                parent.insert(*id, written(g.parent).filter(|p| p != id));
            }
        }
        // (a loop in a hand-edited project: the group goes to the top)
        let ids: Vec<GroupId> = parent.keys().copied().collect();
        for id in ids {
            let mut seen = BTreeSet::new();
            let mut cur = Some(id);
            while let Some(c) = cur {
                if !seen.insert(c) {
                    parent.insert(id, None);
                    break;
                }
                cur = parent.get(&c).copied().flatten();
            }
        }
        let mut vis: Vec<String> = Vec::new();
        let mut brush_vis: BTreeMap<BrushId, Vec<i32>> = BTreeMap::new();
        let mut entity_vis: BTreeMap<EntityId, Vec<i32>> = BTreeMap::new();
        for v in &doc.editor.vis_sets {
            vis.push(v.name.clone());
            let id = vis.len() as i32;
            for b in &v.brushes {
                brush_vis.entry(*b).or_default().push(id);
            }
            for e in &v.entities {
                entity_vis.entry(*e).or_default().push(id);
            }
        }
        // TrenchBroom layers: a visgroup each, with everything inside them
        let in_layer = |g: Option<GroupId>| -> Option<GroupId> {
            let mut cur = g;
            let mut guard = 0;
            while let Some(x) = cur {
                if is_layer(x) {
                    return Some(x);
                }
                cur = doc.groups.get(&x).and_then(|y| y.parent);
                guard += 1;
                if guard > 64 {
                    break;
                }
            }
            None
        };
        let mut layer_vis: BTreeMap<GroupId, i32> = BTreeMap::new();
        for (id, g) in &doc.groups {
            if g.layer {
                vis.push(if g.name.is_empty() { format!("Layer {}", id.0) } else { g.name.clone() });
                layer_vis.insert(*id, vis.len() as i32);
            }
        }
        if !layer_vis.is_empty() {
            for (id, b) in &doc.brushes {
                if let Some(v) = in_layer(b.group).and_then(|l| layer_vis.get(&l)) {
                    brush_vis.entry(*id).or_default().push(*v);
                }
            }
            for (id, e) in &doc.entities {
                if let Some(v) = in_layer(e.group).and_then(|l| layer_vis.get(&l)) {
                    entity_vis.entry(*id).or_default().push(*v);
                }
            }
        }
        Plan { parent, vis, brush_vis, entity_vis }
    }

    /// The written group something in `g` goes into.
    fn group(&self, doc: &MapDocument, mut g: Option<GroupId>) -> Option<GroupId> {
        let mut guard = 0;
        while let Some(x) = g {
            if self.parent.contains_key(&x) || guard > 64 {
                break;
            }
            g = doc.groups.get(&x).and_then(|y| y.parent);
            guard += 1;
        }
        g.filter(|x| self.parent.contains_key(x))
    }
}

/// What goes where: the top level and each group's contents, in id order.
#[derive(Default)]
struct Tree {
    groups: BTreeMap<Option<GroupId>, Vec<GroupId>>,
    brushes: BTreeMap<Option<GroupId>, Vec<BrushId>>,
    entities: BTreeMap<Option<GroupId>, Vec<EntityId>>,
}

/// A brush entity's group: its own, else its first brush's.
fn entity_group(doc: &MapDocument, id: EntityId, e: &Entity) -> Option<GroupId> {
    e.group.or_else(|| doc.brushes_of(Some(id)).find_map(|(_, b)| b.group))
}

fn tree(doc: &MapDocument, plan: &Plan) -> Tree {
    let mut t = Tree::default();
    for (g, p) in &plan.parent {
        t.groups.entry(*p).or_default().push(*g);
    }
    for (id, b) in &doc.brushes {
        if b.entity.is_none() || !b.entity.is_some_and(|e| doc.entities.contains_key(&e)) {
            t.brushes.entry(plan.group(doc, b.group)).or_default().push(*id);
        }
    }
    for (id, e) in &doc.entities {
        t.entities.entry(plan.group(doc, entity_group(doc, *id, e))).or_default().push(*id);
    }
    t
}

/// An entity's keys as the editors keep them: classname and spawnflags have fields of their own,
/// and so does a point entity's origin.
fn entity_parts(e: &Entity, point: bool) -> (i32, Vec<(String, String)>, Vec3) {
    let flags = e.get("spawnflags").and_then(|s| s.trim().parse::<i64>().ok()).unwrap_or(0) as i32;
    let origin = if point { e.origin().unwrap_or(Vec3::ZERO) } else { Vec3::ZERO };
    let keys = e
        .keys
        .iter()
        .filter(|(k, _)| k != "classname" && k != "spawnflags" && !(point && k == "origin") && !k.is_empty())
        .cloned()
        .collect();
    (flags, keys, origin)
}

/// Each face's corners counter-clockwise from outside, with the face (faces with no corners
/// are left out: they don't touch the brush).
fn faces_of(b: &Brush) -> Vec<(usize, Vec<Vec3>)> {
    brush_polygons(b).into_iter().enumerate().filter(|(_, p)| p.len() >= 3).collect()
}

// ---- RMF ---------------------------------------------------------------------------------

/// The open map as a Hammer .rmf (version 2.2: Hammer 3.4 and 3.5, J.A.C.K. opens it too).
pub fn write_rmf(doc: &MapDocument) -> Exported {
    let plan = Plan::of(doc);
    let t = tree(doc, &plan);
    let mut tx = Text::of(doc);
    let mut w = W::default();
    let mut notes = Vec::new();
    w.f32(2.2);
    w.bytes(b"RMF");
    w.i32(plan.vis.len() as i32);
    for (i, name) in plan.vis.iter().enumerate() {
        tx.fixed(&mut w, name, 128);
        let c = color(i as u64 + 1);
        w.bytes(&[c[0], c[1], c[2], 255]);
        w.i32(i as i32 + 1);
        w.u8(1);
        w.zeros(3);
    }
    let mut several = 0usize;
    let first_vis = |v: Option<&Vec<i32>>, several: &mut usize| -> i32 {
        match v {
            Some(l) if !l.is_empty() => {
                if l.len() > 1 {
                    *several += 1;
                }
                l[0]
            }
            _ => 0,
        }
    };
    // the world: its children, its keys, no paths (paths are path_corner entities here)
    tx.bstr(&mut w, "CMapWorld");
    w.i32(0);
    w.bytes(&[255, 255, 255]);
    rmf_children(doc, &plan, &t, None, &mut w, &mut tx, &mut several, &first_vis);
    let mut world_keys: Vec<(String, String)> = Vec::new();
    if !doc.world.wads.is_empty() {
        world_keys.push(("wad".into(), doc.world.wad_key()));
    }
    world_keys.extend(doc.world.keys.iter().filter(|(k, _)| k != "classname" && k != "mapversion" && k != "wad").cloned());
    rmf_entity_data(&mut w, &mut tx, "worldspawn", 0, &world_keys);
    w.i32(0); // paths
    // Hammer's own files end with the cameras (none)
    w.bytes(b"DOCINFO\0");
    w.f32(0.2);
    w.i32(0);
    w.i32(0);
    if several > 0 {
        notes.push(crate::i18n::Msg::plural("editor.rmfwrite.oneVisgroup", "Hammer keeps one visgroup per object: {{count}} thing in several is in the first of them only.", "Hammer keeps one visgroup per object: {{count}} things in several are in the first of them only.").count(several).en());
    }
    tx.notes(&mut notes);
    Exported { bytes: w.b, notes }
}

#[allow(clippy::too_many_arguments)]
fn rmf_children(doc: &MapDocument, plan: &Plan, t: &Tree, at: Option<GroupId>, w: &mut W, tx: &mut Text, several: &mut usize, first_vis: &dyn Fn(Option<&Vec<i32>>, &mut usize) -> i32) {
    let groups = t.groups.get(&at).cloned().unwrap_or_default();
    let brushes = t.brushes.get(&at).cloned().unwrap_or_default();
    let entities = t.entities.get(&at).cloned().unwrap_or_default();
    w.i32((groups.len() + brushes.len() + entities.len()) as i32);
    for id in brushes {
        rmf_solid(&doc.brushes[&id], id.0, first_vis(plan.brush_vis.get(&id), several), w, tx);
    }
    for id in entities {
        let e = &doc.entities[&id];
        let solids: Vec<(BrushId, &Brush)> = doc.brushes_of(Some(id)).collect();
        let point = solids.is_empty();
        tx.bstr(w, "CMapEntity");
        w.i32(first_vis(plan.entity_vis.get(&id), several));
        w.bytes(&color(id.0));
        w.i32(solids.len() as i32);
        for (bid, b) in &solids {
            rmf_solid(b, bid.0, first_vis(plan.brush_vis.get(bid), several), w, tx);
        }
        let (flags, keys, origin) = entity_parts(e, point);
        rmf_entity_data(w, tx, e.classname(), flags, &keys);
        w.zeros(2);
        w.vec(origin);
        w.zeros(4);
    }
    for g in groups {
        tx.bstr(w, "CMapGroup");
        w.i32(0);
        w.bytes(&color(g.0));
        rmf_children(doc, plan, t, Some(g), w, tx, several, first_vis);
    }
}

fn rmf_entity_data(w: &mut W, tx: &mut Text, class: &str, flags: i32, keys: &[(String, String)]) {
    tx.bstr(w, class);
    w.zeros(4);
    w.i32(flags);
    w.i32(keys.len() as i32);
    for (k, v) in keys {
        tx.bstr(w, k);
        tx.bstr(w, v);
    }
    w.zeros(12);
}

fn rmf_solid(b: &Brush, id: u64, vis: i32, w: &mut W, tx: &mut Text) {
    tx.bstr(w, "CMapSolid");
    w.i32(vis);
    w.bytes(&color(id));
    w.i32(0);
    let faces = faces_of(b);
    w.i32(faces.len() as i32);
    for (i, poly) in faces {
        let f = &b.faces[i];
        tx.fixed(w, &f.texture, 260);
        let a = &f.align;
        w.vec(a.u_axis);
        w.f32(a.u_offset);
        w.vec(a.v_axis);
        w.f32(a.v_offset);
        w.f32(a.rotation);
        w.f32(a.scale_u);
        w.f32(a.scale_v);
        w.zeros(16);
        // Hammer keeps corners clockwise seen from outside
        w.i32(poly.len() as i32);
        for p in poly.iter().rev() {
            w.vec(*p);
        }
        // and the three plane points it writes into a .map (ours are in .map order already)
        for p in f.points {
            w.vec(p);
        }
    }
}

// ---- JMF ---------------------------------------------------------------------------------

/// The open map as a J.A.C.K. .jmf (version 121: J.A.C.K. 1.1).
pub fn write_jmf(doc: &MapDocument) -> Exported {
    let plan = Plan::of(doc);
    let mut tx = Text::of(doc);
    let mut w = W::default();
    let mut notes = Vec::new();
    w.bytes(b"JHMF");
    w.i32(121);
    w.i32(0); // .map export paths
    // groups: every written group with a file id (1, 2, ...) and its parent's (0 = the top)
    let gids: BTreeMap<GroupId, i32> = plan.parent.keys().enumerate().map(|(i, g)| (*g, i as i32 + 1)).collect();
    let fid = |g: Option<GroupId>| g.and_then(|x| gids.get(&x).copied()).unwrap_or(0);
    let root = |mut g: Option<GroupId>| {
        let mut guard = 0;
        while let Some(x) = g {
            match plan.parent.get(&x).copied().flatten() {
                Some(p) if guard < 64 => {
                    g = Some(p);
                    guard += 1;
                }
                _ => break,
            }
        }
        g
    };
    // how many objects each group holds (J.A.C.K. counts them; brush entities count once)
    let mut count: BTreeMap<GroupId, i32> = BTreeMap::new();
    for b in doc.brushes.values().filter(|b| b.entity.is_none()) {
        if let Some(g) = plan.group(doc, b.group) {
            *count.entry(g).or_default() += 1;
        }
    }
    for (id, e) in &doc.entities {
        if let Some(g) = plan.group(doc, entity_group(doc, *id, e)) {
            *count.entry(g).or_default() += 1;
        }
    }
    w.i32(gids.len() as i32);
    for (g, id) in &gids {
        w.i32(*id);
        w.i32(fid(plan.parent.get(g).copied().flatten()));
        w.i32(0); // flags
        w.i32(count.get(g).copied().unwrap_or(0));
        let c = color(g.0);
        w.bytes(&[c[0], c[1], c[2], 255]);
    }
    w.i32(plan.vis.len() as i32);
    for (i, name) in plan.vis.iter().enumerate() {
        tx.istr(&mut w, name);
        w.i32(i as i32 + 1);
        let c = color(i as u64 + 1);
        w.bytes(&[c[0], c[1], c[2], 255]);
        w.u8(1);
    }
    // the cordon box (off), no cameras, no paths (paths are path_corner entities here)
    w.vec(Vec3 { x: -4096.0, y: -4096.0, z: -4096.0 });
    w.vec(Vec3 { x: 4096.0, y: 4096.0, z: 4096.0 });
    w.i32(0);
    w.i32(0);
    // the world first, with its brushes, then every entity with its own
    let mut world_keys: Vec<(String, String)> = Vec::new();
    if !doc.world.wads.is_empty() {
        world_keys.push(("wad".into(), doc.world.wad_key()));
    }
    world_keys.extend(doc.world.keys.iter().filter(|(k, _)| k != "classname" && k != "mapversion" && k != "wad").cloned());
    let world_brushes: Vec<(BrushId, &Brush)> = doc.brushes.iter().filter(|(_, b)| b.entity.is_none() || !b.entity.is_some_and(|e| doc.entities.contains_key(&e))).map(|(i, b)| (*i, b)).collect();
    jmf_entity(&mut w, &mut tx, JmfEnt { class: "worldspawn", flags: 0x20, group: 0, root: 0, spawnflags: 0, keys: &world_keys, origin: Vec3::ZERO, vis: &[], color: [255, 255, 255], angles: Vec3::ZERO });
    w.i32(world_brushes.len() as i32);
    for (id, b) in &world_brushes {
        let g = plan.group(doc, b.group);
        jmf_solid(&mut w, &mut tx, doc, b, id.0, fid(g), fid(root(g)), plan.brush_vis.get(id).map(Vec::as_slice).unwrap_or(&[]));
    }
    for (id, e) in &doc.entities {
        let solids: Vec<(BrushId, &Brush)> = doc.brushes_of(Some(*id)).collect();
        let point = solids.is_empty();
        let (spawnflags, keys, origin) = entity_parts(e, point);
        let class = e.classname();
        let mut flags = 0;
        if point {
            flags |= 0x01;
        }
        if e.get("rendermode").and_then(|m| m.trim().parse::<i32>().ok()).unwrap_or(0) != 0 {
            flags |= 0x10;
        }
        if class.starts_with("weapon_") || class.starts_with("item_") {
            flags |= 0x40;
        }
        if class.starts_with("path_") {
            flags |= 0x80;
        }
        let g = plan.group(doc, entity_group(doc, *id, e));
        let angles = e.get("angles").map(|a| {
            let v: Vec<f64> = a.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            if v.len() == 3 { Vec3 { x: v[0], y: v[1], z: v[2] } } else { Vec3::ZERO }
        });
        jmf_entity(&mut w, &mut tx, JmfEnt { class, flags, group: fid(g), root: fid(root(g)), spawnflags, keys: &keys, origin, vis: plan.entity_vis.get(id).map(Vec::as_slice).unwrap_or(&[]), color: color(id.0), angles: angles.unwrap_or(Vec3::ZERO) });
        w.i32(solids.len() as i32);
        for (bid, b) in &solids {
            // (J.A.C.K. keeps a brush entity's brushes in the entity's group)
            jmf_solid(&mut w, &mut tx, doc, b, bid.0, fid(g), fid(root(g)), plan.brush_vis.get(bid).map(Vec::as_slice).unwrap_or(&[]));
        }
    }
    tx.notes(&mut notes);
    Exported { bytes: w.b, notes }
}

struct JmfEnt<'a> {
    class: &'a str,
    flags: i32,
    group: i32,
    root: i32,
    spawnflags: i32,
    keys: &'a [(String, String)],
    origin: Vec3,
    vis: &'a [i32],
    color: [u8; 3],
    angles: Vec3,
}

/// An entity up to its brush count (the caller writes the count and the brushes).
fn jmf_entity(w: &mut W, tx: &mut Text, e: JmfEnt) {
    tx.istr(w, e.class);
    w.vec(e.origin);
    w.i32(e.flags);
    w.i32(e.group);
    w.i32(e.root);
    w.bytes(&[e.color[0], e.color[1], e.color[2], 255]);
    for _ in 0..13 {
        w.i32(0); // (13 empty texts J.A.C.K. keeps)
    }
    w.i32(e.spawnflags);
    w.vec(e.angles);
    let get = |k: &str| e.keys.iter().find(|(x, _)| x == k).map(|(_, v)| v.trim());
    let int = |k: &str| get(k).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
    let mode = int("rendermode") as i32;
    // J.A.C.K.'s rendering kind: normal, color/texture (translucent), glow/additive, solid
    w.i32(match mode {
        1 | 2 => 0x0004_0065,
        3 | 5 => 0x0000_0025,
        4 => 0x0040_0165,
        _ => 0x0000_0100,
    });
    let rc: Vec<u8> = get("rendercolor").map(|v| v.split_whitespace().filter_map(|x| x.parse::<f64>().ok()).map(|x| x.clamp(0.0, 255.0) as u8).collect()).unwrap_or_default();
    if rc.len() == 3 {
        w.bytes(&[rc[0], rc[1], rc[2], 255]);
    } else {
        w.bytes(&[255, 255, 255, 255]);
    }
    w.i32(mode);
    w.i32(int("renderfx") as i32);
    w.i16(int("body") as i16);
    w.i16(int("skin") as i16);
    w.i32(int("sequence") as i32);
    w.f32(int("framerate"));
    w.f32(get("scale").and_then(|v| v.parse::<f64>().ok()).unwrap_or(1.0));
    w.f32(int("radius"));
    w.zeros(28);
    w.i32(e.keys.len() as i32);
    for (k, v) in e.keys {
        tx.istr(w, k);
        tx.istr(w, v);
    }
    w.i32(e.vis.len() as i32);
    for v in e.vis {
        w.i32(*v);
    }
}

#[allow(clippy::too_many_arguments)]
fn jmf_solid(w: &mut W, tx: &mut Text, doc: &MapDocument, b: &Brush, id: u64, group: i32, root: i32, vis: &[i32]) {
    w.i32(0); // patches
    w.i32(0); // flags
    w.i32(group);
    w.i32(root);
    let c = color(id);
    w.bytes(&[c[0], c[1], c[2], 255]);
    w.i32(vis.len() as i32);
    for v in vis {
        w.i32(*v);
    }
    let faces = faces_of(b);
    w.i32(faces.len() as i32);
    for (i, poly) in faces {
        let f = &b.faces[i];
        let a = &f.align;
        let size = doc.texture_size(&f.texture);
        w.i32(0); // render flags
        w.i32(poly.len() as i32);
        w.vec(a.u_axis);
        w.f32(a.u_offset);
        w.vec(a.v_axis);
        w.f32(a.v_offset);
        w.f32(a.scale_u);
        w.f32(a.scale_v);
        w.f32(a.rotation);
        w.zeros(16);
        w.i32(0); // surface flags
        tx.fixed(w, &f.texture, 64);
        let pl = f.plane().or_else(|| super::geom::polygon_plane(&poly));
        w.vec(pl.map(|p| p.normal).unwrap_or(Vec3::ZERO));
        w.f32(pl.map(|p| p.dist).unwrap_or(0.0));
        w.i32(0);
        // J.A.C.K. keeps corners counter-clockwise seen from outside, each with texture
        // coordinates it works out again from the axes when it loads (in texture repeats here)
        for p in &poly {
            w.vec(*p);
            let (u, v) = a.uv(*p);
            w.f32(u / size.0);
            w.f32(v / size.1);
            w.f32(0.0);
        }
    }
}

#[cfg(test)]
mod tests;
