//! Undo/redo. Every edit is a `Change`: the before and after of each brush, entity, group or
//! world setting it touched, so it can be applied and reverted exactly. Edits are made in a
//! `Tx` (transaction) that applies as it goes and either commits to the `History` or rolls
//! back. The `cmd_*` functions are the editor's commands, built on that.

use super::doc::{Background, Brush, BrushId, Entity, EntityId, Group, GroupId, MapDocument, TexAlign, WorldSettings};
use super::geom::{brush_bounds, brush_polygons};
use super::math::{Affine, Plane, Vec3};
use super::ops::{self, OpResult};
use super::mapfile::fmt_num;

#[derive(Clone, Debug, PartialEq)]
enum Item {
    Brush { id: BrushId, before: Option<Brush>, after: Option<Brush> },
    Entity { id: EntityId, before: Option<Entity>, after: Option<Entity> },
    Group { id: GroupId, before: Option<Group>, after: Option<Group> },
    World { before: WorldSettings, after: WorldSettings },
    /// Parity A: files beside the project moved (a rename, a move into a folder, a delete into the
    /// editor's deleted files folder): undo moves them back, in the same step as the references
    Files { pairs: Vec<(std::path::PathBuf, std::path::PathBuf)> },
    /// 2.0: the flat views' background pictures (their settings; the pictures themselves are kept)
    Backgrounds { before: Vec<Background>, after: Vec<Background> },
}

/// Moves files (from → to), making folders; never over a file. Backward: to → from, in reverse.
fn move_files(pairs: &[(std::path::PathBuf, std::path::PathBuf)], forward: bool) {
    let go = |from: &std::path::Path, to: &std::path::Path| {
        if from.exists() && !to.exists() {
            if let Some(d) = to.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = std::fs::rename(from, to);
        }
    };
    if forward {
        pairs.iter().for_each(|(a, b)| go(a, b));
    } else {
        pairs.iter().rev().for_each(|(a, b)| go(b, a));
    }
}

/// One undoable step.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub label: String,
    /// Consecutive changes with the same key fold into one undo step (a face drag sends many
    /// small moves; undo takes back the whole drag).
    pub merge_key: Option<String>,
    items: Vec<Item>,
    serial: u64,
}

fn put<K: Ord + Copy, V: Clone>(map: &mut std::collections::BTreeMap<K, V>, id: K, v: &Option<V>) {
    match v {
        Some(v) => {
            map.insert(id, v.clone());
        }
        None => {
            map.remove(&id);
        }
    }
}

impl Change {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn apply_items(doc: &mut MapDocument, items: &[Item], forward: bool) {
        let mut apply = |it: &Item| match it {
            Item::Brush { id, before, after } => {
                // P5 (perf): noted for the editor (what to redraw and send)
                doc.touch_brush(*id, [before.as_ref().and_then(|b| b.entity), after.as_ref().and_then(|b| b.entity)]);
                put(&mut doc.brushes, *id, if forward { after } else { before })
            }
            Item::Entity { id, before, after } => {
                doc.touch_entity(*id);
                put(&mut doc.entities, *id, if forward { after } else { before })
            }
            Item::Group { id, before, after } => put(&mut doc.groups, *id, if forward { after } else { before }),
            Item::World { before, after } => doc.world = if forward { after.clone() } else { before.clone() },
            Item::Files { pairs } => move_files(pairs, forward),
            Item::Backgrounds { before, after } => doc.editor.backgrounds = if forward { after.clone() } else { before.clone() },
        };
        if forward {
            items.iter().for_each(&mut apply);
        } else {
            items.iter().rev().for_each(&mut apply);
        }
        doc.revision += 1;
    }

    pub fn apply(&self, doc: &mut MapDocument) {
        Change::apply_items(doc, &self.items, true);
    }
    pub fn revert(&self, doc: &mut MapDocument) {
        Change::apply_items(doc, &self.items, false);
    }

    /// Fold a later change into this one (keep our befores, take its afters).
    fn absorb(&mut self, later: Change) {
        for it in later.items {
            record(&mut self.items, it);
        }
        self.items.retain(|it| !unchanged(it));
    }

    pub fn touched_brushes(&self) -> Vec<BrushId> {
        self.items.iter().filter_map(|i| if let Item::Brush { id, .. } = i { Some(*id) } else { None }).collect()
    }
}

fn unchanged(it: &Item) -> bool {
    match it {
        Item::Brush { before, after, .. } => before == after,
        Item::Entity { before, after, .. } => before == after,
        Item::Group { before, after, .. } => before == after,
        Item::World { before, after } => before == after,
        Item::Files { pairs } => pairs.is_empty(),
        Item::Backgrounds { before, after } => before == after,
    }
}

/// Add an item, merging with an earlier one for the same object.
fn record(items: &mut Vec<Item>, it: Item) {
    for old in items.iter_mut() {
        match (old, &it) {
            (Item::Brush { id: a, after, .. }, Item::Brush { id: b, after: new, .. }) if a == b => {
                *after = new.clone();
                return;
            }
            (Item::Entity { id: a, after, .. }, Item::Entity { id: b, after: new, .. }) if a == b => {
                *after = new.clone();
                return;
            }
            (Item::Group { id: a, after, .. }, Item::Group { id: b, after: new, .. }) if a == b => {
                *after = new.clone();
                return;
            }
            (Item::World { after, .. }, Item::World { after: new, .. }) => {
                *after = new.clone();
                return;
            }
            (Item::Backgrounds { after, .. }, Item::Backgrounds { after: new, .. }) => {
                *after = new.clone();
                return;
            }
            _ => {}
        }
    }
    items.push(it);
}

/// A transaction: edits apply to the document right away and are recorded. Finish with
/// `commit` (one undo step) or `rollback` (as if nothing happened). Dropping a Tx without
/// either also rolls back, so a failed command never leaves half an edit behind.
pub struct Tx<'a> {
    doc: &'a mut MapDocument,
    change: Change,
    done: bool,
}

impl<'a> Tx<'a> {
    pub fn new(doc: &'a mut MapDocument, label: &str) -> Tx<'a> {
        Tx { doc, change: Change { label: label.into(), merge_key: None, items: Vec::new(), serial: 0 }, done: false }
    }
    pub fn merge_key(mut self, key: &str) -> Self {
        self.change.merge_key = Some(key.into());
        self
    }
    pub fn doc(&self) -> &MapDocument {
        self.doc
    }

    pub fn add_brush(&mut self, b: Brush) -> BrushId {
        let id = self.doc.new_brush_id();
        self.set_brush(id, b);
        id
    }
    pub fn set_brush(&mut self, id: BrushId, b: Brush) {
        let before = self.doc.brushes.insert(id, b.clone());
        self.doc.touch_brush(id, [before.as_ref().and_then(|x| x.entity), b.entity]);
        record(&mut self.change.items, Item::Brush { id, before, after: Some(b) });
    }
    pub fn remove_brush(&mut self, id: BrushId) -> Option<Brush> {
        let before = self.doc.brushes.remove(&id)?;
        self.doc.touch_brush(id, [before.entity, None]);
        record(&mut self.change.items, Item::Brush { id, before: Some(before.clone()), after: None });
        Some(before)
    }
    pub fn add_entity(&mut self, e: Entity) -> EntityId {
        let id = self.doc.new_entity_id();
        self.set_entity(id, e);
        id
    }
    pub fn set_entity(&mut self, id: EntityId, e: Entity) {
        self.doc.touch_entity(id);
        let before = self.doc.entities.insert(id, e.clone());
        record(&mut self.change.items, Item::Entity { id, before, after: Some(e) });
    }
    pub fn remove_entity(&mut self, id: EntityId) -> Option<Entity> {
        let before = self.doc.entities.remove(&id)?;
        self.doc.touch_entity(id);
        record(&mut self.change.items, Item::Entity { id, before: Some(before.clone()), after: None });
        Some(before)
    }
    pub fn add_group(&mut self, g: Group) -> GroupId {
        let id = self.doc.new_group_id();
        self.set_group(id, g);
        id
    }
    pub fn set_group(&mut self, id: GroupId, g: Group) {
        let before = self.doc.groups.insert(id, g.clone());
        record(&mut self.change.items, Item::Group { id, before, after: Some(g) });
    }
    pub fn remove_group(&mut self, id: GroupId) -> Option<Group> {
        let before = self.doc.groups.remove(&id)?;
        record(&mut self.change.items, Item::Group { id, before: Some(before.clone()), after: None });
        Some(before)
    }
    /// Parity A: moves files now (each `from` → `to`, never over a file), undone with the rest of the
    /// step. Err (nothing moved) when one can't be.
    pub fn move_files(&mut self, pairs: Vec<(std::path::PathBuf, std::path::PathBuf)>) -> Result<(), String> {
        for (a, b) in &pairs {
            if !a.exists() {
                return Err(crate::i18n::Msg::new("editor.history.fileGone", "{{file}} isn't there any more.").arg("file", a.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).en());
            }
            if b.exists() {
                return Err(crate::i18n::Msg::new("editor.history.fileCalledAlready", "There's a file called {{file}} there already.").arg("file", &(b.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default())).en());
            }
        }
        let mut done: Vec<(std::path::PathBuf, std::path::PathBuf)> = Vec::new();
        for (a, b) in &pairs {
            if let Some(d) = b.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            if let Err(e) = std::fs::rename(a, b) {
                move_files(&done, false);
                return Err(crate::i18n::Msg::new("editor.history.couldntMove", "{{file}} couldn't be moved ({{reason}}).").arg("file", a.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).arg("reason", e).en());
            }
            done.push((a.clone(), b.clone()));
        }
        self.change.items.push(Item::Files { pairs });
        Ok(())
    }

    /// 2.0: the flat views' background pictures, all of them (undoable).
    pub fn set_backgrounds(&mut self, b: Vec<Background>) {
        let before = std::mem::replace(&mut self.doc.editor.backgrounds, b.clone());
        record(&mut self.change.items, Item::Backgrounds { before, after: b });
    }

    pub fn set_world(&mut self, w: WorldSettings) {
        let before = std::mem::replace(&mut self.doc.world, w.clone());
        record(&mut self.change.items, Item::World { before, after: w });
    }

    pub fn commit(mut self, history: &mut History) -> bool {
        self.done = true;
        let mut change = std::mem::replace(&mut self.change, Change { label: String::new(), merge_key: None, items: Vec::new(), serial: 0 });
        change.items.retain(|it| !unchanged(it));
        if change.is_empty() {
            return false;
        }
        self.doc.revision += 1;
        history.push_applied(change);
        true
    }

    pub fn rollback(mut self) {
        self.undo_now();
    }

    fn undo_now(&mut self) {
        if !self.done {
            self.done = true;
            self.change.revert(self.doc);
        }
    }
}

impl Drop for Tx<'_> {
    fn drop(&mut self) {
        self.undo_now();
    }
}

/// The undo and redo stacks.
#[derive(Debug)]
pub struct History {
    undo: Vec<Change>,
    redo: Vec<Change>,
    limit: usize,
    next_serial: u64,
    saved_serial: u64,
}

impl Default for History {
    fn default() -> Self {
        History::new(500)
    }
}

impl History {
    pub fn new(limit: usize) -> History {
        History { undo: Vec::new(), redo: Vec::new(), limit: limit.max(1), next_serial: 1, saved_serial: 0 }
    }

    /// Record a change that is already applied to the document.
    fn push_applied(&mut self, mut change: Change) {
        self.redo.clear();
        if let (Some(last), Some(key)) = (self.undo.last_mut(), change.merge_key.as_ref()) {
            if last.merge_key.as_ref() == Some(key) && last.serial != self.saved_serial {
                last.absorb(change);
                if last.is_empty() {
                    self.undo.pop();
                }
                return;
            }
        }
        change.serial = self.next_serial;
        self.next_serial += 1;
        self.undo.push(change);
        if self.undo.len() > self.limit {
            let extra = self.undo.len() - self.limit;
            self.undo.drain(..extra);
        }
    }

    /// Apply a change built elsewhere and record it.
    pub fn run(&mut self, doc: &mut MapDocument, change: Change) {
        change.apply(doc);
        self.push_applied(change);
    }

    /// Undo the last step; returns its label.
    pub fn undo(&mut self, doc: &mut MapDocument) -> Option<String> {
        let c = self.undo.pop()?;
        c.revert(doc);
        let label = c.label.clone();
        self.redo.push(c);
        Some(label)
    }

    pub fn redo(&mut self, doc: &mut MapDocument) -> Option<String> {
        let c = self.redo.pop()?;
        c.apply(doc);
        let label = c.label.clone();
        self.undo.push(c);
        Some(label)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    /// Labels for the Edit menu ("Undo Hollow").
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|c| c.label.as_str())
    }
    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|c| c.label.as_str())
    }
    /// P5: every step's label for the history panel: undo oldest first, redo next first.
    pub fn labels(&self) -> (Vec<&str>, Vec<&str>) {
        (self.undo.iter().map(|c| c.label.as_str()).collect(), self.redo.iter().rev().map(|c| c.label.as_str()).collect())
    }
    /// Call after saving; `is_dirty` is then false until the next change (or undo/redo away).
    pub fn mark_saved(&mut self) {
        self.saved_serial = self.undo.last().map_or(0, |c| c.serial);
    }
    /// Counts as changed until the next save (a recovered autosave isn't saved anywhere).
    pub fn mark_unsaved(&mut self) {
        self.saved_serial = u64::MAX;
    }
    pub fn is_dirty(&self) -> bool {
        self.undo.last().map_or(0, |c| c.serial) != self.saved_serial
    }
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.saved_serial = 0;
    }
}

// ---------------------------------------------------------------------------------------
// Commands. Each one is a single undo step; on error nothing changes.

fn get_brush(doc: &MapDocument, id: BrushId) -> OpResult<Brush> {
    doc.brushes.get(&id).cloned().ok_or_else(|| crate::i18n::Msg::new("editor.history.thatBrushNoLongerExists", "That brush no longer exists.").en())
}

pub fn cmd_add_brush(doc: &mut MapDocument, h: &mut History, b: Brush, label: &str) -> BrushId {
    let mut tx = Tx::new(doc, label);
    let id = tx.add_brush(b);
    tx.commit(h);
    id
}

/// Delete brushes and entities (an entity's brushes go with it).
pub fn cmd_delete(doc: &mut MapDocument, h: &mut History, brushes: &[BrushId], entities: &[EntityId]) {
    let mut tx = Tx::new(doc, "Delete");
    for id in brushes {
        tx.remove_brush(*id);
    }
    for e in entities {
        let owned: Vec<BrushId> = tx.doc().brushes_of(Some(*e)).map(|(id, _)| id).collect();
        for id in owned {
            tx.remove_brush(id);
        }
        tx.remove_entity(*e);
    }
    tx.commit(h);
}

/// Moves a point entity's origin with `t` (when `move_origin`) and turns its `angle`/`angles`
/// yaw with rotations about z.
fn transform_entity(e: &mut Entity, t: &Affine, move_origin: bool) {
    if let (Some(o), true) = (e.origin(), move_origin) {
        let n = super::geom::tidy(t.apply(o));
        e.set("origin", &format!("{} {} {}", fmt_num(n.x), fmt_num(n.y), fmt_num(n.z)));
    }
    let yaw = (t.m.r[1].x).atan2(t.m.r[0].x).to_degrees();
    let pure_z_rotation = t.m.r[2].approx_eq(Vec3::Z, 1e-9) && (t.m.det() - 1.0).abs() < 1e-9;
    if pure_z_rotation && yaw.abs() > 1e-9 {
        if let Some(a) = e.get("angle").and_then(|a| a.parse::<f64>().ok()) {
            if a >= 0.0 {
                e.set("angle", &fmt_num((a + yaw).rem_euclid(360.0)));
            }
        } else if let Some(v) = e.get("angles").map(|s| s.split_whitespace().filter_map(|x| x.parse::<f64>().ok()).collect::<Vec<_>>()) {
            if v.len() == 3 {
                e.set("angles", &format!("{} {} {}", fmt_num(v[0]), fmt_num((v[1] + yaw).rem_euclid(360.0)), fmt_num(v[2])));
            }
        }
    }
}

/// Move/rotate/scale brushes and point entities together. Point entity origins follow the
/// transform; `angle`/`angles` yaw follows rotations about z.
pub fn cmd_transform(
    doc: &mut MapDocument,
    h: &mut History,
    brushes: &[BrushId],
    entities: &[EntityId],
    t: &Affine,
    lock: bool,
    label: &str,
    merge_key: Option<&str>,
) -> OpResult<()> {
    cmd_transform_with(doc, h, brushes, entities, t, lock, false, label, merge_key)
}

/// `cmd_transform` with the texture scale lock choice: `keep_scale` repeats a stretched
/// brush's textures instead of stretching them (only with `lock`).
#[allow(clippy::too_many_arguments)]
pub fn cmd_transform_with(
    doc: &mut MapDocument,
    h: &mut History,
    brushes: &[BrushId],
    entities: &[EntityId],
    t: &Affine,
    lock: bool,
    keep_scale: bool,
    label: &str,
    merge_key: Option<&str>,
) -> OpResult<()> {
    let mut tx = Tx::new(doc, label);
    if let Some(k) = merge_key {
        tx = tx.merge_key(k);
    }
    for id in brushes {
        let b = get_brush(tx.doc(), *id)?;
        tx.set_brush(*id, ops::transform_with(&b, t, lock, keep_scale)?);
    }
    for id in entities {
        let Some(mut e) = tx.doc().entities.get(id).cloned() else { continue };
        let has_brushes = tx.doc().brushes_of(Some(*id)).next().is_some();
        transform_entity(&mut e, t, !has_brushes);
        tx.set_entity(*id, e);
    }
    tx.commit(h);
    Ok(())
}

/// Push/pull a face. Pass the same `drag_id` for every step of one drag so undo takes back
/// the whole drag at once.
pub fn cmd_move_face(doc: &mut MapDocument, h: &mut History, id: BrushId, face: usize, distance: f64, lock: bool, drag_id: Option<&str>) -> OpResult<()> {
    let b = get_brush(doc, id)?;
    let nb = ops::move_face(&b, face, distance, lock)?;
    let mut tx = Tx::new(doc, "Move face");
    if let Some(k) = drag_id {
        tx = tx.merge_key(k);
    }
    tx.set_brush(id, nb);
    tx.commit(h);
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    Back,
    Front,
    Both,
}

/// Clip brushes by a plane. Returns the ids of the pieces.
pub fn cmd_clip(doc: &mut MapDocument, h: &mut History, ids: &[BrushId], plane: &Plane, keep: Keep, texture: &str) -> OpResult<Vec<BrushId>> {
    let mut tx = Tx::new(doc, "Clip");
    let mut out = Vec::new();
    for id in ids {
        let b = get_brush(tx.doc(), *id)?;
        let (back, front) = ops::clip(&b, plane, texture);
        let mut pieces: Vec<Brush> = Vec::new();
        if keep != Keep::Front {
            pieces.extend(back);
        }
        if keep != Keep::Back {
            pieces.extend(front);
        }
        let mut it = pieces.into_iter();
        match it.next() {
            Some(first) => {
                tx.set_brush(*id, first);
                out.push(*id);
            }
            None => {
                tx.remove_brush(*id);
            }
        }
        for p in it {
            out.push(tx.add_brush(p));
        }
    }
    tx.commit(h);
    Ok(out)
}

pub fn cmd_hollow(doc: &mut MapDocument, h: &mut History, id: BrushId, thickness: f64) -> OpResult<Vec<BrushId>> {
    let b = get_brush(doc, id)?;
    let walls = ops::hollow(&b, thickness)?;
    let mut tx = Tx::new(doc, "Hollow");
    tx.remove_brush(id);
    let ids = walls.into_iter().map(|w| tx.add_brush(Brush { entity: b.entity, group: b.group, ..w })).collect();
    tx.commit(h);
    Ok(ids)
}

/// Carve the cutter out of every brush it overlaps (the cutter stays). Returns how many
/// brushes were cut.
pub fn cmd_carve(doc: &mut MapDocument, h: &mut History, cutter: BrushId, targets: &[BrushId]) -> OpResult<usize> {
    let c = get_brush(doc, cutter)?;
    let cb = brush_bounds(&c);
    let mut tx = Tx::new(doc, "Carve");
    let mut cut = 0;
    for id in targets.iter().filter(|t| **t != cutter) {
        let b = get_brush(tx.doc(), *id)?;
        if !brush_bounds(&b).overlaps(&cb) {
            continue;
        }
        let pieces = ops::subtract(&b, &c);
        if pieces.len() == 1 && pieces[0] == b {
            continue;
        }
        cut += 1;
        tx.remove_brush(*id);
        for p in pieces {
            tx.add_brush(Brush { entity: b.entity, group: b.group, ..p });
        }
    }
    tx.commit(h);
    Ok(cut)
}

pub fn cmd_merge(doc: &mut MapDocument, h: &mut History, ids: &[BrushId]) -> OpResult<(BrushId, bool)> {
    let bs = ids.iter().map(|i| get_brush(doc, *i)).collect::<OpResult<Vec<_>>>()?;
    let m = ops::merge(&bs)?;
    let mut tx = Tx::new(doc, "Merge");
    for id in &ids[1..] {
        tx.remove_brush(*id);
    }
    tx.set_brush(ids[0], m.brush);
    tx.commit(h);
    Ok((ids[0], m.exact))
}

/// Snap brush corners to the grid.
pub fn cmd_snap(doc: &mut MapDocument, h: &mut History, ids: &[BrushId], grid: f64) -> OpResult<()> {
    let mut tx = Tx::new(doc, "Snap to grid");
    for id in ids {
        let b = get_brush(tx.doc(), *id)?;
        tx.set_brush(*id, ops::snap_vertices(&b, grid)?);
    }
    tx.commit(h);
    Ok(())
}

/// Apply a texture to faces (`None` face index = every face of the brush).
pub fn cmd_set_texture(doc: &mut MapDocument, h: &mut History, faces: &[(BrushId, Option<usize>)], texture: &str) -> OpResult<()> {
    let mut tx = Tx::new(doc, "Apply texture");
    for (id, face) in faces {
        let mut b = get_brush(tx.doc(), *id)?;
        match face {
            Some(i) => b.faces.get_mut(*i).ok_or_else(|| crate::i18n::Msg::new("editor.extrude.faceDoesntExist", "That face doesn't exist.").en())?.texture = texture.into(),
            None => b.faces.iter_mut().for_each(|f| f.texture = texture.into()),
        }
        tx.set_brush(*id, b);
    }
    tx.commit(h);
    Ok(())
}

/// Hammer's Alt+right-click: put `from`'s texture (or `texture`) on the faces and carry its
/// alignment onto each, folded round the edge between them so the texture runs on across it.
pub fn cmd_wrap(doc: &mut MapDocument, h: &mut History, from: (BrushId, usize), faces: &[(BrushId, usize)], texture: Option<&str>) -> OpResult<()> {
    let src_brush = get_brush(doc, from.0)?;
    let src = src_brush.faces.get(from.1).ok_or_else(|| crate::i18n::Msg::new("editor.extrude.faceDoesntExist", "That face doesn't exist.").en())?.clone();
    let src_n = src.plane().map(|p| p.normal).ok_or_else(|| crate::i18n::Msg::new("editor.extrude.faceBroken", "That face is broken.").en())?;
    let src_poly = brush_polygons(&src_brush).get(from.1).cloned().unwrap_or_default();
    let tex = texture.map(str::to_string).unwrap_or_else(|| src.texture.clone());
    let mut tx = Tx::new(doc, "Apply texture and alignment");
    for (id, i) in faces {
        if (*id, *i) == from {
            continue;
        }
        let mut b = get_brush(tx.doc(), *id)?;
        let poly = brush_polygons(&b).get(*i).cloned().unwrap_or_default();
        let face = b.faces.get_mut(*i).ok_or_else(|| crate::i18n::Msg::new("editor.extrude.faceDoesntExist", "That face doesn't exist.").en())?;
        let n = face.plane().map(|p| p.normal).unwrap_or(Vec3::Z);
        // where the texture must not jump: a corner both faces share, else the target's corner
        // nearest the source
        let anchor = poly
            .iter()
            .flat_map(|p| src_poly.iter().map(move |q| (*p, (*p - *q).len())))
            .fold(None::<(Vec3, f64)>, |m, x| if m.is_none_or(|m| x.1 < m.1) { Some(x) } else { m })
            .map(|x| x.0)
            .unwrap_or(Vec3::ZERO);
        face.texture = tex.clone();
        face.align = super::texture::wrapped(&src.align, src_n, n, anchor);
        tx.set_brush(*id, b);
    }
    tx.commit(h);
    Ok(())
}

/// Change face alignment with a helper (fit, shift, rotate...). `f` gets the current
/// alignment, the face polygon and the texture size. Pass a drag id to fold a drag into one
/// undo step.
pub fn cmd_align(
    doc: &mut MapDocument,
    h: &mut History,
    faces: &[(BrushId, usize)],
    drag_id: Option<&str>,
    f: impl Fn(&TexAlign, &[Vec3], (f64, f64), Vec3) -> TexAlign,
) -> OpResult<()> {
    let mut tx = Tx::new(doc, "Align texture");
    if let Some(k) = drag_id {
        tx = tx.merge_key(k);
    }
    for (id, i) in faces {
        let mut b = get_brush(tx.doc(), *id)?;
        let polys = brush_polygons(&b);
        let face = b.faces.get_mut(*i).ok_or_else(|| crate::i18n::Msg::new("editor.extrude.faceDoesntExist", "That face doesn't exist.").en())?;
        let normal = face.plane().map(|p| p.normal).unwrap_or(Vec3::Z);
        let size = tx.doc().texture_size(&face.texture);
        face.align = f(&face.align, &polys[*i], size, normal);
        tx.set_brush(*id, b);
    }
    tx.commit(h);
    Ok(())
}

/// Set (or with an empty value, remove) an entity key.
pub fn cmd_set_key(doc: &mut MapDocument, h: &mut History, id: EntityId, key: &str, value: &str) -> OpResult<()> {
    let mut e = doc.entities.get(&id).cloned().ok_or_else(|| crate::i18n::Msg::new("tools.editor.thatEntityNoLongerExists", "That entity no longer exists.").en())?;
    if key.is_empty() || key.contains('"') || value.contains('"') {
        return Err(crate::i18n::Msg::new("editor.history.keysAndValuesCantContain", "Keys and values can't contain quotes.").en().into());
    }
    if value.is_empty() {
        if key == "classname" {
            return Err(crate::i18n::Msg::new("editor.bulk.everyEntityNeedsAClassname", "Every entity needs a classname.").en().into());
        }
        e.remove(key);
    } else {
        e.set(key, value);
    }
    let mut tx = Tx::new(doc, &format!("Set {key}"));
    tx.set_entity(id, e);
    tx.commit(h);
    Ok(())
}

pub fn cmd_add_entity(doc: &mut MapDocument, h: &mut History, e: Entity) -> EntityId {
    let mut tx = Tx::new(doc, &format!("Add {}", e.classname()));
    let id = tx.add_entity(e);
    tx.commit(h);
    id
}

/// Turn world brushes into a brush entity ("tie to entity": func_wall, func_door...).
pub fn cmd_tie_to_entity(doc: &mut MapDocument, h: &mut History, ids: &[BrushId], classname: &str) -> OpResult<EntityId> {
    if ids.is_empty() {
        return Err(crate::i18n::Msg::new("editor.history.pickSomeBrushesFirst", "Pick some brushes first.").en().into());
    }
    let mut tx = Tx::new(doc, &format!("Tie to {classname}"));
    let mut e = Entity::new(classname);
    // 2.0 (editor parity): the compiler only treats func_detail as detail with a detail level
    // (none counts as 0: plain world brushes), so it starts at 1 as Hammer's and J.A.C.K.'s do
    if classname == "func_detail" {
        e.set("zhlt_detaillevel", "1");
    }
    let eid = tx.add_entity(e);
    for id in ids {
        let b = get_brush(tx.doc(), *id)?;
        tx.set_brush(*id, Brush { entity: Some(eid), ..b });
    }
    tx.commit(h);
    Ok(eid)
}

/// Send a brush entity's brushes back to the world and remove the entity.
pub fn cmd_move_to_world(doc: &mut MapDocument, h: &mut History, entity: EntityId) {
    let mut tx = Tx::new(doc, "Move to world");
    let owned: Vec<(BrushId, Brush)> = tx.doc().brushes_of(Some(entity)).map(|(i, b)| (i, b.clone())).collect();
    for (id, b) in owned {
        tx.set_brush(id, Brush { entity: None, ..b });
    }
    tx.remove_entity(entity);
    tx.commit(h);
}

pub fn cmd_set_world(doc: &mut MapDocument, h: &mut History, w: WorldSettings) {
    let mut tx = Tx::new(doc, "Map properties");
    tx.set_world(w);
    tx.commit(h);
}

/// Put brushes and entities in a new group.
pub fn cmd_group(doc: &mut MapDocument, h: &mut History, name: &str, brushes: &[BrushId], entities: &[EntityId]) -> OpResult<GroupId> {
    let mut tx = Tx::new(doc, "Group");
    let gid = tx.add_group(Group { name: name.into(), ..Default::default() });
    for id in brushes {
        let b = get_brush(tx.doc(), *id)?;
        tx.set_brush(*id, Brush { group: Some(gid), ..b });
    }
    for id in entities {
        let mut e = tx.doc().entities.get(id).cloned().ok_or_else(|| crate::i18n::Msg::new("tools.editor.thatEntityNoLongerExists", "That entity no longer exists.").en())?;
        e.group = Some(gid);
        tx.set_entity(*id, e);
    }
    tx.commit(h);
    Ok(gid)
}

/// Remove a group; its members move to the group's parent.
pub fn cmd_ungroup(doc: &mut MapDocument, h: &mut History, gid: GroupId) {
    let mut tx = Tx::new(doc, "Ungroup");
    let Some(g) = tx.remove_group(gid) else { return };
    let bs: Vec<(BrushId, Brush)> = tx.doc().brushes.iter().filter(|(_, b)| b.group == Some(gid)).map(|(i, b)| (*i, b.clone())).collect();
    for (id, b) in bs {
        tx.set_brush(id, Brush { group: g.parent, ..b });
    }
    let es: Vec<(EntityId, Entity)> = tx.doc().entities.iter().filter(|(_, e)| e.group == Some(gid)).map(|(i, e)| (*i, e.clone())).collect();
    for (id, mut e) in es {
        e.group = g.parent;
        tx.set_entity(id, e);
    }
    let gs: Vec<(GroupId, Group)> = tx.doc().groups.iter().filter(|(_, c)| c.parent == Some(gid)).map(|(i, c)| (*i, c.clone())).collect();
    for (id, mut c) in gs {
        c.parent = g.parent;
        tx.set_group(id, c);
    }
    tx.commit(h);
}

/// What a copy, paste or array made.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Created {
    pub brushes: Vec<BrushId>,
    pub entities: Vec<EntityId>,
}

/// Copies `brushes` and `entities` into the transaction with `t` applied. Brushes of a
/// copied entity go to the entity's copy; others keep their owner. Groups aren't copied.
fn copy_into(tx: &mut Tx, src: &MapDocument, brushes: &[BrushId], entities: &[EntityId], t: &Affine, lock: bool, out: &mut Created) -> OpResult<()> {
    let mut new_entity = std::collections::HashMap::new();
    for id in entities {
        let mut e = src.entities.get(id).cloned().ok_or_else(|| crate::i18n::Msg::new("tools.editor.thatEntityNoLongerExists", "That entity no longer exists.").en())?;
        let has_brushes = src.brushes_of(Some(*id)).next().is_some();
        transform_entity(&mut e, t, !has_brushes);
        e.group = None;
        let nid = tx.add_entity(e);
        new_entity.insert(*id, nid);
        out.entities.push(nid);
    }
    for id in brushes {
        let b = src.brushes.get(id).ok_or_else(|| crate::i18n::Msg::new("editor.history.thatBrushNoLongerExists", "That brush no longer exists.").en())?;
        let mut nb = ops::transform(b, t, lock)?;
        nb.entity = b.entity.map(|e| new_entity.get(&e).copied().unwrap_or(e));
        nb.group = None;
        // a copy is a plain brush: the terrain it came from doesn't get a second piece in one place
        nb.terrain = None;
        out.brushes.push(tx.add_brush(nb));
    }
    Ok(())
}

/// Paste special: `copies` copies of the selection, each one `step` on from the one
/// before (an offset, a turn, a stretch, or all three), as one undo step.
pub fn cmd_array(doc: &mut MapDocument, h: &mut History, brushes: &[BrushId], entities: &[EntityId], copies: usize, step: &Affine, lock: bool) -> OpResult<Created> {
    if brushes.is_empty() && entities.is_empty() {
        return Err(crate::i18n::Msg::new("editor.history.pickSomethingToCopyFirst", "Pick something to copy first.").en().into());
    }
    if copies == 0 || copies > 256 {
        return Err(crate::i18n::Msg::new("editor.history.makeBetweenAndCopies", "Make between 1 and 256 copies.").en().into());
    }
    let src = doc.clone();
    let mut tx = Tx::new(doc, if copies == 1 { "Paste special" } else { "Paste copies" });
    let mut out = Created::default();
    let mut t = Affine::IDENTITY;
    for _ in 0..copies {
        t = t.then(step);
        copy_into(&mut tx, &src, brushes, entities, &t, lock, &mut out)?;
    }
    tx.commit(h);
    Ok(out)
}

/// A little document holding just these brushes and entities (with the brushes of picked
/// brush entities), for the clipboard. World settings are left out.
pub fn fragment(doc: &MapDocument, brushes: &[BrushId], entities: &[EntityId]) -> MapDocument {
    let mut f = MapDocument::new();
    let mut ents = std::collections::HashMap::new();
    for id in entities {
        if let Some(e) = doc.entities.get(id) {
            ents.insert(*id, f.insert_entity(Entity { group: None, ..e.clone() }));
        }
    }
    let mut seen = std::collections::HashSet::new();
    let owned = doc.brushes.iter().filter(|(_, b)| b.entity.is_some_and(|e| ents.contains_key(&e))).map(|(i, _)| *i);
    for id in brushes.iter().copied().chain(owned.collect::<Vec<_>>()) {
        if !seen.insert(id) {
            continue;
        }
        if let Some(b) = doc.brushes.get(&id) {
            // a brush of an entity that isn't copied pastes as a world brush
            f.insert_brush(Brush { entity: b.entity.and_then(|e| ents.get(&e).copied()), group: None, ..b.clone() });
        }
    }
    let used: Vec<_> = f.brushes.values().flat_map(|b| b.faces.iter().filter_map(|face| doc.material(&face.texture).cloned())).collect();
    for m in used {
        f.add_material(m);
    }
    f
}

/// Paste a clipboard fragment (from this map or another), moved by `offset`.
pub fn cmd_paste(doc: &mut MapDocument, h: &mut History, frag: &MapDocument, offset: Vec3) -> OpResult<Created> {
    if frag.brushes.is_empty() && frag.entities.is_empty() {
        return Err(crate::i18n::Msg::new("editor.history.theresNothingToPaste", "There's nothing to paste.").en().into());
    }
    if frag.brushes.len() > 50_000 || frag.entities.len() > 10_000 {
        return Err(crate::i18n::Msg::new("editor.history.thatsTooMuchToPaste", "That's too much to paste at once.").en().into());
    }
    for m in frag.materials.values() {
        if doc.material(&m.name).is_none() {
            doc.add_material(m.clone());
        }
    }
    let brushes: Vec<BrushId> = frag.brushes.keys().copied().collect();
    let entities: Vec<EntityId> = frag.entities.keys().copied().collect();
    let mut tx = Tx::new(doc, "Paste");
    let mut out = Created::default();
    copy_into(&mut tx, frag, &brushes, &entities, &Affine::translate(offset), true, &mut out)?;
    tx.commit(h);
    Ok(out)
}

/// Place a prefab: its pieces moved by `offset`, kept together in a group named after it
/// (one click picks the lot; Ungroup frees them), its WADs added to the map's list. One step.
pub fn cmd_place_prefab(doc: &mut MapDocument, h: &mut History, frag: &MapDocument, offset: Vec3, name: &str, wads: &[String]) -> OpResult<(Created, GroupId)> {
    cmd_place_prefab_with(doc, h, frag, &Affine::translate(offset), name, wads)
}

/// Place a prefab with any transform (turned to face out of a wall, then moved).
pub fn cmd_place_prefab_with(doc: &mut MapDocument, h: &mut History, frag: &MapDocument, t: &Affine, name: &str, wads: &[String]) -> OpResult<(Created, GroupId)> {
    cmd_place_prefab_from(doc, h, frag, t, name, wads, None)
}

/// P5: the same, with the group remembering the prefab it came from (its permanent uid).
pub fn cmd_place_prefab_from(doc: &mut MapDocument, h: &mut History, frag: &MapDocument, t: &Affine, name: &str, wads: &[String], source: Option<&str>) -> OpResult<(Created, GroupId)> {
    if frag.brushes.is_empty() && frag.entities.is_empty() {
        return Err(crate::i18n::Msg::new("editor.history.thatPrefabIsEmpty", "That prefab is empty.").en().into());
    }
    if frag.brushes.len() > 50_000 || frag.entities.len() > 10_000 {
        return Err(crate::i18n::Msg::new("editor.history.thatPrefabIsTooBig", "That prefab is too big to place.").en().into());
    }
    for m in frag.materials.values() {
        if doc.material(&m.name).is_none() {
            doc.add_material(m.clone());
        }
    }
    let brushes: Vec<BrushId> = frag.brushes.keys().copied().collect();
    let entities: Vec<EntityId> = frag.entities.keys().copied().collect();
    let mut tx = Tx::new(doc, "Place prefab");
    let mut out = Created::default();
    copy_into(&mut tx, frag, &brushes, &entities, t, true, &mut out)?;
    let gid = tx.add_group(Group {
        name: if name.trim().is_empty() { "Prefab".into() } else { name.trim().chars().take(64).collect() },
        prefab: source.filter(|u| crate::editor::doc::valid_uid(u)).map(String::from),
        ..Default::default()
    });
    for id in &out.brushes {
        let b = get_brush(tx.doc(), *id)?;
        // brushes of a placed entity stay with it (the entity carries the group)
        if b.entity.is_none_or(|e| !out.entities.contains(&e)) {
            tx.set_brush(*id, Brush { group: Some(gid), ..b });
        }
    }
    for id in &out.entities {
        if let Some(mut e) = tx.doc().entities.get(id).cloned() {
            e.group = Some(gid);
            tx.set_entity(*id, e);
        }
    }
    let have = tx.doc().world.wad_names();
    let missing: Vec<String> = wads.iter().filter(|w| {
        let base = w.rsplit(['\\', '/']).next().unwrap_or(w).to_ascii_lowercase();
        !base.is_empty() && !have.contains(&base)
    }).cloned().collect();
    if !missing.is_empty() {
        let mut w = tx.doc().world.clone();
        w.wads.extend(missing);
        tx.set_world(w);
    }
    tx.commit(h);
    Ok((out, gid))
}

/// 2.0: Triangulate: each brush (an invalid solid, or one with broken planes) becomes the valid
/// convex brushes that fill its shape (the biggest keeps its id). One undo step; nothing changes
/// when any of them can't be done. Returns every brush made (kept ids first).
pub fn cmd_triangulate(doc: &mut MapDocument, h: &mut History, ids: &[BrushId]) -> OpResult<Vec<BrushId>> {
    let mut tx = Tx::new(doc, "Triangulate");
    let out = match triangulate_in(&mut tx, ids) {
        Ok(o) => o,
        Err(e) => {
            tx.rollback();
            return Err(e);
        }
    };
    tx.commit(h);
    Ok(out)
}

fn triangulate_in(tx: &mut Tx, ids: &[BrushId]) -> OpResult<Vec<BrushId>> {
    let mut out = Vec::new();
    for id in ids {
        let b = tx.doc().brushes.get(id).cloned().ok_or_else(|| crate::i18n::Msg::new("editor.history.thatBrushNoLongerExists", "That brush no longer exists.").en())?;
        let pieces = super::triangulate::triangulate(&b).map_err(|e| format!("Brush {}: {e}", id.0))?;
        let mut it = pieces.into_iter();
        if let Some(first) = it.next() {
            tx.set_brush(*id, first);
            out.push(*id);
        }
        for p in it {
            out.push(tx.add_brush(p));
        }
    }
    Ok(out)
}

/// Swap one texture for another on every face of the map (names match without case).
pub fn cmd_replace_texture(doc: &mut MapDocument, h: &mut History, from: &str, to: &str) -> usize {
    let mut tx = Tx::new(doc, "Replace texture");
    let n = replace_texture_in(&mut tx, from, to);
    tx.commit(h);
    n
}

fn replace_texture_in(tx: &mut Tx, from: &str, to: &str) -> usize {
    let hits: Vec<(BrushId, Brush)> = tx.doc().brushes.iter().filter(|(_, b)| b.faces.iter().any(|f| f.texture.eq_ignore_ascii_case(from))).map(|(i, b)| (*i, b.clone())).collect();
    let n = hits.len();
    for (id, mut b) in hits {
        for f in b.faces.iter_mut().filter(|f| f.texture.eq_ignore_ascii_case(from)) {
            f.texture = to.to_string();
        }
        tx.set_brush(id, b);
    }
    n
}

/// One problem to fix (from `checks::run`): the fix code and what it's about.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FixIt {
    pub fix: String,
    pub brush: Option<BrushId>,
    pub entity: Option<EntityId>,
    pub texture: Option<String>,
    /// Checks: the face and the details the deeper checks' fixes need
    pub face: Option<usize>,
    pub data: Option<super::checks::FixData>,
}

/// Apply check fixes (one or many) as one undo step; `with` is the texture that replaces
/// missing ones. Returns how many were fixed; things already gone are skipped.
pub fn cmd_fix(doc: &mut MapDocument, h: &mut History, fixes: &[FixIt], with: Option<&str>) -> OpResult<usize> {
    let mut tx = Tx::new(doc, if fixes.len() == 1 { "Fix a problem" } else { "Fix problems" });
    let mut n = 0;
    for f in fixes {
        match f.fix.as_str() {
            "delete-brush" => {
                if let Some(id) = f.brush {
                    n += tx.remove_brush(id).is_some() as usize;
                }
            }
            "delete-entity" | "to-world" => {
                let Some(e) = f.entity else { continue };
                if !tx.doc().entities.contains_key(&e) {
                    continue;
                }
                let owned: Vec<(BrushId, Brush)> = tx.doc().brushes_of(Some(e)).map(|(i, b)| (i, b.clone())).collect();
                for (id, b) in owned {
                    if f.fix == "to-world" {
                        tx.set_brush(id, Brush { entity: None, ..b });
                    } else {
                        tx.remove_brush(id);
                    }
                }
                tx.remove_entity(e);
                n += 1;
            }
            "clear-target" => {
                let Some(id) = f.entity else { continue };
                // P5: every broken link key on it (target, killtarget, master, a multi_manager's names…)
                let dead: Vec<String> = super::io::graph(tx.doc()).broken().filter(|l| l.from == id).map(|l| l.key.clone()).collect();
                let Some(mut e) = tx.doc().entities.get(&id).cloned() else { continue };
                let mut changed = false;
                for k in &dead {
                    if e.get(k).is_some() {
                        e.remove(k);
                        changed = true;
                    }
                }
                if changed {
                    tx.set_entity(id, e);
                    n += 1;
                }
            }
            "add-wads" => {
                let mut w = tx.doc().world.clone();
                for wad in ["halflife.wad", "cstrike.wad"] {
                    if !w.wad_names().iter().any(|x| x.eq_ignore_ascii_case(wad)) {
                        w.wads.push(wad.into());
                    }
                }
                tx.set_world(w);
                n += 1;
            }
            // 2.0: an invalid solid (or broken planes) split into valid brushes
            "triangulate" => {
                let Some(id) = f.brush else { continue };
                if !tx.doc().brushes.contains_key(&id) {
                    continue;
                }
                n += (!triangulate_in(&mut tx, &[id])?.is_empty()) as usize;
            }
            "replace-texture" => {
                let (Some(from), Some(to)) = (f.texture.as_deref(), with) else { return Err(crate::i18n::Msg::new("editor.history.pickTheTextureToUse", "Pick the texture to use instead first.").en().into()) };
                n += (replace_texture_in(&mut tx, from, to) > 0) as usize;
            }
            // Checks: the deeper checks' fixes
            other if super::checks::fixes::handles(other) => {
                n += super::checks::fixes::apply(&mut tx, other, f.brush, f.entity, f.face, f.data.as_ref())?;
            }
            _ => return Err(crate::i18n::Msg::new("editor.checks.fixes.thatProblemCantBeFixed", "That problem can't be fixed here.").en().into()),
        }
    }
    tx.commit(h);
    Ok(n)
}

// ---- the steps' names, translated ------------------------------------------------------------

/// Every undo step's name the editor gives (the labels passed to Tx::new), as messages, so the
/// Edit menu, the history list and the Undid/Redid notes show in the player's language
/// (label_key). The labels stay English in History (the log, MCP, tests). A label not here (one
/// the page named itself) is shown as it is.
static LABELS: [crate::i18n::Msg; 83] = [
    crate::i18n::Msg::new("editor.history.label.addBox", "Add box"),
    crate::i18n::Msg::new("editor.history.label.addCylinder", "Add cylinder"),
    crate::i18n::Msg::new("editor.history.label.addWedge", "Add wedge"),
    crate::i18n::Msg::new("editor.history.label.addSpike", "Add spike"),
    crate::i18n::Msg::new("editor.history.label.addSphere", "Add sphere"),
    crate::i18n::Msg::new("editor.history.label.addCone", "Add cone"),
    crate::i18n::Msg::new("editor.history.label.addTorus", "Add torus"),
    crate::i18n::Msg::new("editor.history.label.addArch", "Add arch"),
    crate::i18n::Msg::new("editor.history.label.addNextPathCorner", "Add next path corner"),
    crate::i18n::Msg::new("editor.history.label.insertPathCorner", "Insert path corner"),
    crate::i18n::Msg::new("editor.history.label.reversePath", "Reverse path"),
    crate::i18n::Msg::new("editor.history.label.addSurfRamp", "Add surf ramp"),
    crate::i18n::Msg::new("editor.history.label.editSurfRamp", "Edit surf ramp"),
    crate::i18n::Msg::new("editor.history.label.keepRampAsBrushes", "Keep ramp as brushes"),
    crate::i18n::Msg::new("editor.history.label.alignTexture", "Align texture"),
    crate::i18n::Msg::new("editor.history.label.applyTexture", "Apply texture"),
    crate::i18n::Msg::new("editor.history.label.applyTextureAndAlignment", "Apply texture and alignment"),
    crate::i18n::Msg::new("editor.history.label.carve", "Carve"),
    crate::i18n::Msg::new("editor.history.label.clip", "Clip"),
    crate::i18n::Msg::new("editor.history.label.delete", "Delete"),
    crate::i18n::Msg::new("editor.history.label.merge", "Merge"),
    crate::i18n::Msg::new("editor.history.label.group", "Group"),
    crate::i18n::Msg::new("editor.history.label.ungroup", "Ungroup"),
    crate::i18n::Msg::new("editor.history.label.triangulate", "Triangulate"),
    crate::i18n::Msg::new("editor.history.label.duplicate", "Duplicate"),
    crate::i18n::Msg::new("editor.history.label.copy", "Copy"),
    crate::i18n::Msg::new("editor.history.label.extrude", "Extrude"),
    crate::i18n::Msg::new("editor.history.label.split", "Split"),
    crate::i18n::Msg::new("editor.history.label.hollow", "Hollow"),
    crate::i18n::Msg::new("editor.history.label.mergeCorners", "Merge corners"),
    crate::i18n::Msg::new("editor.history.label.moveCorners", "Move corners"),
    crate::i18n::Msg::new("editor.history.label.moveFace", "Move face"),
    crate::i18n::Msg::new("editor.history.label.move", "Move"),
    crate::i18n::Msg::new("editor.history.label.rotate", "Rotate"),
    crate::i18n::Msg::new("editor.history.label.scale", "Scale"),
    crate::i18n::Msg::new("editor.history.label.mirror", "Mirror"),
    crate::i18n::Msg::new("editor.history.label.shear", "Shear"),
    crate::i18n::Msg::new("editor.history.label.paste", "Paste"),
    crate::i18n::Msg::new("editor.history.label.pasteCopies", "Paste copies"),
    crate::i18n::Msg::new("editor.history.label.pasteSpecial", "Paste special"),
    crate::i18n::Msg::new("editor.history.label.hideGroup", "Hide group"),
    crate::i18n::Msg::new("editor.history.label.lockGroup", "Lock group"),
    crate::i18n::Msg::new("editor.history.label.moveIntoGroup", "Move into group"),
    crate::i18n::Msg::new("editor.history.label.takeOutOfGroup", "Take out of group"),
    crate::i18n::Msg::new("editor.history.label.renameGroup", "Rename group"),
    crate::i18n::Msg::new("editor.history.label.lineUp", "Line up"),
    crate::i18n::Msg::new("editor.history.label.spreadOut", "Spread out"),
    crate::i18n::Msg::new("editor.history.label.replaceTextures", "Replace textures"),
    crate::i18n::Msg::new("editor.history.label.replaceClassnames", "Replace classnames"),
    crate::i18n::Msg::new("editor.history.label.renameKeys", "Rename keys"),
    crate::i18n::Msg::new("editor.history.label.replaceValues", "Replace values"),
    crate::i18n::Msg::new("editor.history.label.replaceTexture", "Replace texture"),
    crate::i18n::Msg::new("editor.history.label.snapToGrid", "Snap to grid"),
    crate::i18n::Msg::new("editor.history.label.moveToWorld", "Move to world"),
    crate::i18n::Msg::new("editor.history.label.mapSettings", "Map properties"),
    crate::i18n::Msg::new("editor.history.label.placePrefab", "Place prefab"),
    crate::i18n::Msg::new("editor.history.label.placeDecal", "Place decal"),
    crate::i18n::Msg::new("editor.history.label.textureLights", "Texture lights"),
    crate::i18n::Msg::new("editor.history.label.loadComponents", "Load components"),
    crate::i18n::Msg::new("editor.history.label.fixAProblem", "Fix a problem"),
    crate::i18n::Msg::new("editor.history.label.fixProblems", "Fix problems"),
    crate::i18n::Msg::new("editor.history.label.createTerrain", "Create terrain"),
    crate::i18n::Msg::new("editor.history.label.sculptRaise", "Sculpt: raise"),
    crate::i18n::Msg::new("editor.history.label.sculptLower", "Sculpt: lower"),
    crate::i18n::Msg::new("editor.history.label.sculptFlatten", "Sculpt: flatten"),
    crate::i18n::Msg::new("editor.history.label.sculptSmooth", "Sculpt: smooth"),
    crate::i18n::Msg::new("editor.history.label.sculptNoise", "Sculpt: noise"),
    crate::i18n::Msg::new("editor.history.label.sculptMakeWalkable", "Sculpt: make walkable"),
    crate::i18n::Msg::new("editor.history.label.paintBySlope", "Paint by slope"),
    crate::i18n::Msg::new("editor.history.label.paintTerrain", "Paint terrain"),
    crate::i18n::Msg::new("editor.history.label.terrainSettings", "Terrain settings"),
    crate::i18n::Msg::new("editor.history.label.importHeightmap", "Import heightmap"),
    crate::i18n::Msg::new("editor.history.label.turnCollisionBoxIntoBrushes", "Turn collision box into brushes"),
    crate::i18n::Msg::new("editor.history.label.backgroundPicture", "Background picture"),
    crate::i18n::Msg::new("editor.history.label.backgroundPictureSettings", "Background picture settings"),
    crate::i18n::Msg::new("editor.history.label.removeBackgroundPicture", "Remove background picture"),
    crate::i18n::Msg::new("editor.history.label.deleteFile", "Delete {{file}}"),
    crate::i18n::Msg::new("editor.history.label.renameFile", "Rename {{file}}"),
    crate::i18n::Msg::new("editor.history.label.moveFile", "Move {{file}}"),
    crate::i18n::Msg::new("editor.history.label.setKeyOn", "Set {{key}} on {{count}}"),
    crate::i18n::Msg::new("editor.history.label.setKey", "Set {{key}}"),
    crate::i18n::Msg::new("editor.history.label.addEntity", "Add {{classname}}"),
    crate::i18n::Msg::new("editor.history.label.tieTo", "Tie to {{classname}}"),
];

/// A label's message key and values, when it's one of LABELS (exactly, or a template's English
/// with its values filled in: "Tie to func_door").
pub fn label_key(label: &str) -> Option<(String, serde_json::Value)> {
    use std::sync::OnceLock;
    // (key, the template's literal pieces, the placeholders' names), most literal text first
    static T: OnceLock<Vec<(String, Option<regex::Regex>, String, Vec<String>)>> = OnceLock::new();
    let list = T.get_or_init(|| {
        let ph = regex::Regex::new(r"\{\{(\w+)\}\}").expect("a fixed pattern");
        let mut v: Vec<(String, Option<regex::Regex>, String, Vec<String>)> = LABELS
            .iter()
            .filter_map(|m| {
                let j = m.error_json();
                let (key, en) = (j["error_key"].as_str()?.to_string(), j["error"].as_str()?.to_string());
                let names: Vec<String> = ph.captures_iter(&en).map(|c| c[1].to_string()).collect();
                if names.is_empty() {
                    return Some((key, None, en, names));
                }
                let pat = format!("^{}$", ph.split(&en).map(regex::escape).collect::<Vec<_>>().join("(.+?)"));
                Some((key, regex::Regex::new(&pat).ok(), ph.replace_all(&en, "").to_string(), names))
            })
            .collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.2.len()));
        v
    });
    if let Some((k, _, _, _)) = list.iter().find(|x| x.1.is_none() && x.2 == label) {
        return Some((k.clone(), serde_json::json!({})));
    }
    list.iter().filter(|x| x.1.is_some()).find_map(|(k, re, _, names)| {
        let c = re.as_ref()?.captures(label)?;
        let args: serde_json::Map<String, serde_json::Value> = names
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let v = c.get(i + 1).map_or("", |m| m.as_str());
                (n.clone(), if n == "count" { v.parse::<i64>().map_or_else(|_| serde_json::json!(v), |x| serde_json::json!(x)) } else { serde_json::json!(v) })
            })
            .collect();
        Some((k.clone(), serde_json::Value::Object(args)))
    })
}

/// Puts `label` under `field` with `<field>_key` / `<field>_args` beside it (null when it has no
/// key, so a page that merges states doesn't keep an old step's key).
pub fn put_label(out: &mut serde_json::Value, field: &str, label: Option<&str>) {
    let k = label.and_then(label_key);
    out[field] = serde_json::json!(label);
    out[format!("{field}_key")] = k.as_ref().map_or(serde_json::Value::Null, |x| serde_json::json!(x.0));
    out[format!("{field}_args")] = k.map_or(serde_json::Value::Null, |x| x.1);
}

/// Labels as a list with their keys beside (`<field>_keys` / `<field>_args`, one per item, null
/// where none), as i18n::annotate does for `notes`.
pub fn put_labels(out: &mut serde_json::Value, field: &str, labels: &[&str]) {
    let found: Vec<Option<(String, serde_json::Value)>> = labels.iter().map(|l| label_key(l)).collect();
    out[field] = serde_json::json!(labels);
    out[format!("{field}_keys")] = serde_json::Value::Array(found.iter().map(|f| f.as_ref().map_or(serde_json::Value::Null, |x| serde_json::json!(x.0))).collect());
    out[format!("{field}_args")] = serde_json::Value::Array(found.into_iter().map(|f| f.map_or(serde_json::Value::Null, |x| x.1)).collect());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::geom::brush_volume;
    use crate::editor::math::{v3, Mat3};
    use crate::editor::ops::make_box;
    use crate::editor::texture;

    fn setup() -> (MapDocument, History, BrushId) {
        let mut d = MapDocument::new();
        let mut h = History::default();
        let id = cmd_add_brush(&mut d, &mut h, make_box(Vec3::ZERO, v3(64.0, 64.0, 64.0), "CRATE"), "Box");
        (d, h, id)
    }

    #[test]
    fn undo_redo_round_trip() {
        let (mut d, mut h, id) = setup();
        let start = d.clone();
        cmd_hollow(&mut d, &mut h, id, 8.0).unwrap();
        assert_eq!(d.brushes.len(), 6);
        let hollowed = d.clone();
        assert_eq!(h.undo_label(), Some("Hollow"));
        assert_eq!(h.undo(&mut d).as_deref(), Some("Hollow"));
        assert_eq!(d.brushes, start.brushes);
        assert_eq!(h.redo(&mut d).as_deref(), Some("Hollow"));
        assert_eq!(d.brushes, hollowed.brushes);
        h.undo(&mut d);
        h.undo(&mut d);
        assert!(d.brushes.is_empty());
        assert!(!h.can_undo());
        assert!(h.undo(&mut d).is_none());
        h.redo(&mut d);
        // A new edit clears redo.
        cmd_set_texture(&mut d, &mut h, &[(id, None)], "METAL").unwrap();
        assert!(!h.can_redo());
        assert!(d.brushes[&id].faces.iter().all(|f| f.texture == "METAL"));
    }

    #[test]
    fn failed_commands_change_nothing() {
        let (mut d, mut h, id) = setup();
        let before = d.brushes.clone();
        assert!(cmd_hollow(&mut d, &mut h, id, 40.0).is_err());
        assert!(cmd_move_face(&mut d, &mut h, id, 0, -200.0, false, None).is_err());
        let other = cmd_add_brush(&mut d, &mut h, make_box(v3(100.0, 0.0, 0.0), v3(110.0, 10.0, 10.0), "X"), "Box");
        // The second brush can't be flattened, so the first must not move either.
        let flat = Affine::around(Mat3::scale(v3(0.0, 1.0, 1.0)), Vec3::ZERO);
        assert!(cmd_transform(&mut d, &mut h, &[id, other], &[], &flat, false, "Scale", None).is_err());
        assert_eq!(d.brushes[&id], before[&id]);
        assert_eq!(h.undo_label(), Some("Box"));
        // A dropped transaction rolls back too.
        {
            let mut tx = Tx::new(&mut d, "Abandoned");
            tx.remove_brush(id);
        }
        assert!(d.brushes.contains_key(&id));
    }

    #[test]
    fn drags_fold_into_one_step() {
        let (mut d, mut h, id) = setup();
        for _ in 0..4 {
            cmd_move_face(&mut d, &mut h, id, 0, 8.0, false, Some("drag-1")).unwrap();
        }
        assert!((brush_bounds(&d.brushes[&id]).max.z - 96.0).abs() < 1e-9);
        h.undo(&mut d);
        assert!((brush_bounds(&d.brushes[&id]).max.z - 64.0).abs() < 1e-9);
        assert_eq!(h.undo_label(), Some("Box"));
    }

    #[test]
    fn dirty_tracking() {
        let (mut d, mut h, id) = setup();
        assert!(h.is_dirty());
        h.mark_saved();
        assert!(!h.is_dirty());
        cmd_move_face(&mut d, &mut h, id, 0, 8.0, false, Some("d")).unwrap();
        assert!(h.is_dirty());
        h.undo(&mut d);
        assert!(!h.is_dirty());
        h.redo(&mut d);
        h.mark_saved();
        // A drag after saving starts a new step rather than folding into the saved one.
        cmd_move_face(&mut d, &mut h, id, 0, 8.0, false, Some("d")).unwrap();
        assert!(h.is_dirty());
        h.undo(&mut d);
        assert!(!h.is_dirty());
    }

    #[test]
    fn transform_moves_entities_and_turns_them() {
        let (mut d, mut h, id) = setup();
        let mut spawn = Entity::new("info_player_deathmatch");
        spawn.set("origin", "32 0 36");
        spawn.set("angle", "90");
        let sid = cmd_add_entity(&mut d, &mut h, spawn);
        let rot = Affine::around(Mat3::rotation(Vec3::Z, 90.0), Vec3::ZERO);
        cmd_transform(&mut d, &mut h, &[id], &[sid], &rot, true, "Rotate", None).unwrap();
        assert_eq!(d.entities[&sid].get("origin"), Some("0 32 36"));
        assert_eq!(d.entities[&sid].get("angle"), Some("180"));
        h.undo(&mut d);
        assert_eq!(d.entities[&sid].get("origin"), Some("32 0 36"));
    }

    #[test]
    fn carve_merge_clip_and_entities() {
        let (mut d, mut h, id) = setup();
        let cutter = cmd_add_brush(&mut d, &mut h, make_box(v3(16.0, 16.0, -8.0), v3(48.0, 48.0, 72.0), "X"), "Box");
        assert_eq!(cmd_carve(&mut d, &mut h, cutter, &[id, cutter]).unwrap(), 1);
        assert_eq!(d.brushes.len(), 5);
        h.undo(&mut d);
        assert_eq!(d.brushes.len(), 2);

        let ids = cmd_clip(&mut d, &mut h, &[id], &Plane::new(Vec3::X, 32.0), Keep::Both, "CLIP").unwrap();
        assert_eq!(ids.len(), 2);
        let (mid, exact) = cmd_merge(&mut d, &mut h, &ids).unwrap();
        assert!(exact);
        assert!((brush_volume(&d.brushes[&mid]) - 64f64.powi(3)).abs() < 1e-6);

        let eid = cmd_tie_to_entity(&mut d, &mut h, &[mid], "func_wall").unwrap();
        assert_eq!(d.brushes[&mid].entity, Some(eid));
        cmd_set_key(&mut d, &mut h, eid, "rendermode", "4").unwrap();
        assert!(cmd_set_key(&mut d, &mut h, eid, "classname", "").is_err());
        cmd_move_to_world(&mut d, &mut h, eid);
        assert!(d.entities.is_empty() && d.brushes[&mid].entity.is_none());
        h.undo(&mut d);
        assert_eq!(d.entities[&eid].get("rendermode"), Some("4"));

        let gid = cmd_group(&mut d, &mut h, "Crates", &[mid], &[]).unwrap();
        assert_eq!(d.brushes[&mid].group, Some(gid));
        cmd_ungroup(&mut d, &mut h, gid);
        assert!(d.groups.is_empty() && d.brushes[&mid].group.is_none());
        cmd_delete(&mut d, &mut h, &[], &[eid]);
        assert!(!d.brushes.contains_key(&mid));
        h.undo(&mut d);
        assert!(d.brushes.contains_key(&mid));
    }

    #[test]
    fn align_command() {
        let (mut d, mut h, id) = setup();
        cmd_align(&mut d, &mut h, &[(id, 0)], None, |a, poly, (w, hgt), _| texture::fit(a, poly, w, hgt, 1.0, 1.0)).unwrap();
        assert!((d.brushes[&id].faces[0].align.scale_u - 1.0).abs() < 1e-9);
        let mut w = d.world.clone();
        w.keys.push(("skyname".into(), "night".into()));
        cmd_set_world(&mut d, &mut h, w);
        h.undo(&mut d);
        assert!(d.world.get("skyname").is_none());
    }

    #[test]
    fn clip_keeps_back_front_or_both() {
        // a plane through x = 16, normal +x: "back" is the x < 16 side
        let plane = Plane::new(Vec3::X, 16.0);
        for (keep, count, max_x, min_x) in [(Keep::Back, 1, 16.0, 0.0), (Keep::Front, 1, 64.0, 16.0), (Keep::Both, 2, 64.0, 0.0)] {
            let (mut d, mut h, id) = setup();
            let ids = cmd_clip(&mut d, &mut h, &[id], &plane, keep, "CLIP").unwrap();
            assert_eq!(ids.len(), count, "{keep:?}");
            assert_eq!(d.brushes.len(), count);
            let b = d.brushes.values().map(brush_bounds).fold(crate::editor::math::Bounds::empty(), |a, x| a.union(&x));
            assert!((b.max.x - max_x).abs() < 1e-9 && (b.min.x - min_x).abs() < 1e-9, "{keep:?} {b:?}");
            let vol: f64 = d.brushes.values().map(brush_volume).sum();
            let want = if keep == Keep::Back { 16.0 } else if keep == Keep::Front { 48.0 } else { 64.0 } * 64.0 * 64.0;
            assert!((vol - want).abs() < 1e-6, "{keep:?}");
            // the new face has the clip texture, the first piece keeps the old id
            assert!(d.brushes.values().any(|b| b.faces.iter().any(|f| f.texture == "CLIP")));
            assert_eq!(ids[0], id);
            h.undo(&mut d);
            assert_eq!(d.brushes.len(), 1);
        }
    }

    #[test]
    fn paste_special_makes_a_staircase() {
        let (mut d, mut h, id) = setup();
        let mut lamp = Entity::new("light");
        lamp.set("origin", "32 32 80");
        let e = cmd_add_entity(&mut d, &mut h, lamp);
        // 3 copies, each 64 over and 32 up
        let step = Affine::translate(v3(64.0, 0.0, 32.0));
        let out = cmd_array(&mut d, &mut h, &[id], &[e], 3, &step, true).unwrap();
        assert_eq!(out.brushes.len(), 3);
        assert_eq!(out.entities.len(), 3);
        let last = brush_bounds(&d.brushes[&out.brushes[2]]);
        assert!(last.min.approx_eq(v3(192.0, 0.0, 96.0), 1e-9), "{last:?}");
        assert_eq!(d.entities[&out.entities[2]].get("origin"), Some("224 32 176"));
        assert_eq!(h.undo_label(), Some("Paste copies"));
        h.undo(&mut d);
        assert_eq!(d.brushes.len(), 1);
        assert_eq!(d.entities.len(), 1);
        // turning copies round a pivot: 4 copies of 90 degrees come back to the start
        let turn = Affine::around(Mat3::rotation(Vec3::Z, 90.0), v3(128.0, 128.0, 0.0));
        let out = cmd_array(&mut d, &mut h, &[id], &[], 4, &turn, true).unwrap();
        assert_eq!(d.brushes[&out.brushes[3]], d.brushes[&id]);
        assert!(cmd_array(&mut d, &mut h, &[id], &[], 0, &turn, true).is_err());
        assert!(cmd_array(&mut d, &mut h, &[], &[], 2, &turn, true).is_err());
    }

    #[test]
    fn copy_paste_between_maps_through_map_text() {
        let (mut d, mut h, id) = setup();
        let door = cmd_add_brush(&mut d, &mut h, make_box(v3(128.0, 0.0, 0.0), v3(136.0, 64.0, 96.0), "DOOR"), "Box");
        let de = cmd_tie_to_entity(&mut d, &mut h, &[door], "func_door").unwrap();
        cmd_set_key(&mut d, &mut h, de, "targetname", "d1").unwrap();
        // copy a world brush and the door entity (its brush comes along)
        let frag = fragment(&d, &[id], &[de]);
        assert_eq!(frag.brushes.len(), 2);
        assert_eq!(frag.entities.len(), 1);
        let text = crate::editor::mapfile::write_map(&frag, &Default::default()).unwrap();
        // ...into another map
        let mut other = MapDocument::new();
        let mut oh = History::default();
        let back = crate::editor::mapfile::read_map(&text).unwrap();
        let out = cmd_paste(&mut other, &mut oh, &back, v3(0.0, 0.0, 256.0)).unwrap();
        assert_eq!(out.brushes.len(), 2);
        assert_eq!(out.entities.len(), 1);
        let pe = out.entities[0];
        assert_eq!(other.entities[&pe].get("targetname"), Some("d1"));
        assert_eq!(other.brushes_of(Some(pe)).count(), 1);
        let world: Vec<_> = other.brushes_of(None).collect();
        assert_eq!(world.len(), 1);
        assert!(brush_bounds(world[0].1).min.approx_eq(v3(0.0, 0.0, 256.0), 1e-9));
        assert_eq!(oh.undo_label(), Some("Paste"));
        assert!(cmd_paste(&mut other, &mut oh, &MapDocument::new(), Vec3::ZERO).is_err());
    }

    #[test]
    fn check_fixes() {
        use crate::editor::checks;
        let (mut d, mut h, id) = setup();
        let mut relay = Entity::new("trigger_relay");
        relay.set("origin", "0 0 0");
        relay.set("target", "nobody");
        let r = cmd_add_entity(&mut d, &mut h, relay);
        let empty = cmd_add_entity(&mut d, &mut h, Entity::new("func_wall"));
        let issues = checks::run(&d, None);
        let fixes: Vec<FixIt> = issues
            .iter()
            .filter_map(|i| i.fix.filter(|f| !f.starts_with("place:")).map(|f| FixIt { fix: f.into(), brush: i.brush.map(BrushId), entity: i.entity.map(EntityId), texture: i.texture.clone(), face: i.face, data: i.fix_data.clone() }))
            .collect();
        assert!(fixes.iter().any(|f| f.fix == "clear-target"));
        assert!(fixes.iter().any(|f| f.fix == "delete-entity" && f.entity == Some(empty)));
        assert!(fixes.iter().any(|f| f.fix == "add-wads"));
        let n = cmd_fix(&mut d, &mut h, &fixes, None).unwrap();
        assert_eq!(n, fixes.len(), "{fixes:?}");
        assert_eq!(d.entities[&r].get("target"), None);
        assert!(!d.entities.contains_key(&empty));
        assert_eq!(d.world.wads, vec!["halflife.wad".to_string(), "cstrike.wad".to_string()]);
        let left: Vec<&str> = checks::run(&d, None).iter().filter(|i| i.fix.is_some_and(|f| !f.starts_with("place:"))).map(|i| i.code).collect();
        assert!(left.is_empty(), "{left:?}");
        // one undo step brings them all back
        h.undo(&mut d);
        assert!(d.entities.contains_key(&empty));
        // missing texture swapped for another everywhere
        let known: std::collections::HashSet<String> = ["other".to_string()].into();
        let miss = checks::run(&d, Some(&known)).into_iter().find(|i| i.code == "missing-texture").unwrap();
        assert_eq!(miss.fix, Some("replace-texture"));
        assert_eq!(miss.texture.as_deref(), Some("crate"));
        let f = FixIt { fix: "replace-texture".into(), brush: None, entity: None, texture: miss.texture, ..Default::default() };
        assert!(cmd_fix(&mut d, &mut h, &[f.clone()], None).is_err());
        cmd_fix(&mut d, &mut h, &[f], Some("OTHER")).unwrap();
        assert!(d.brushes[&id].faces.iter().all(|f| f.texture == "OTHER"));
    }
}
