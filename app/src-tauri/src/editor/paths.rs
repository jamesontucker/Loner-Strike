//! 2.0 (editor parity): path_corner and path_track chains, the way Hammer's path tool and
//! J.A.C.K.'s path commands edit them: add the next corner (named and linked for you), insert
//! one between two linked corners, reverse a whole chain, and a duplicated corner linked in
//! after the one it was copied from (Hammer's Shift-drag). Each `cmd_*` is one undo step; on
//! error nothing changes.

use super::bulk::{all_names, next_name};
use super::doc::{Entity, EntityId, MapDocument};
use super::history::{History, Tx};
use super::mapfile::fmt_num;
use super::math::Vec3;
use super::ops::OpResult;
use std::collections::{HashMap, HashSet};

/// The entities a train follows.
pub fn is_path(classname: &str) -> bool {
    matches!(classname, "path_corner" | "path_track")
}

fn path_entity(doc: &MapDocument, id: EntityId) -> OpResult<&Entity> {
    let e = doc.entities.get(&id).ok_or_else(|| crate::i18n::Msg::new("tools.editor.thatEntityNoLongerExists", "That entity no longer exists.").en())?;
    if !is_path(e.classname()) {
        return Err(crate::i18n::Msg::new("editor.paths.pickAPathCorner", "Pick a path_corner or path_track first.").en());
    }
    Ok(e)
}

/// Path entities by targetname (the first of a name wins, as the game's own lookup does).
fn by_name(doc: &MapDocument) -> HashMap<String, EntityId> {
    let mut m = HashMap::new();
    for (id, e) in &doc.entities {
        if is_path(e.classname()) {
            if let Some(n) = e.get("targetname").filter(|n| !n.is_empty()) {
                m.entry(n.to_string()).or_insert(*id);
            }
        }
    }
    m
}

/// The corner `id` sets off next, if it's a path entity.
fn next_of(doc: &MapDocument, names: &HashMap<String, EntityId>, id: EntityId) -> Option<EntityId> {
    let t = doc.entities.get(&id)?.get("target").filter(|t| !t.is_empty())?;
    names.get(t).copied()
}

/// The whole chain `id` is in, in order from its first corner (the one no other corner leads
/// to; for a loop, `id` itself), and whether it closes into a loop.
pub fn chain_of(doc: &MapDocument, id: EntityId) -> (Vec<EntityId>, bool) {
    let names = by_name(doc);
    // who leads to whom (path entities only)
    let mut prev: HashMap<EntityId, EntityId> = HashMap::new();
    for pid in names.values().chain(doc.entities.iter().filter(|(_, e)| is_path(e.classname())).map(|(i, _)| i)) {
        if let Some(n) = next_of(doc, &names, *pid) {
            prev.entry(n).or_insert(*pid);
        }
    }
    let mut head = id;
    let mut seen = HashSet::from([id]);
    let mut looped = false;
    while let Some(p) = prev.get(&head) {
        if !seen.insert(*p) {
            looped = true;
            break;
        }
        head = *p;
    }
    if looped {
        head = id;
    }
    let mut out = vec![head];
    let mut seen = HashSet::from([head]);
    let mut cur = head;
    while let Some(n) = next_of(doc, &names, cur) {
        if !seen.insert(n) {
            return (out, n == head);
        }
        out.push(n);
        cur = n;
    }
    (out, false)
}

fn set_origin(e: &mut Entity, o: Vec3) {
    e.set("origin", &format!("{} {} {}", fmt_num(o.x.round()), fmt_num(o.y.round()), fmt_num(o.z.round())));
}

fn ok_point(p: Vec3) -> OpResult<Vec3> {
    if [p.x, p.y, p.z].iter().all(|v| v.is_finite() && v.abs() <= 65536.0) {
        Ok(p)
    } else {
        Err(crate::i18n::Msg::new("editor.paths.thatPlaceIsOutside", "That place is outside the map's limits.").en())
    }
}

/// A new corner after `id`, linked in: `id` sets it off, and it sets off what `id` did. It
/// copies `id`'s keys (speed, wait, flags), gets the next free name after `id`'s (path1 ->
/// path2) and stands at `at`, or one step on along the chain (the last step's direction and
/// length, else 64 units along x). Returns the new corner's id.
pub fn cmd_add_next(doc: &mut MapDocument, h: &mut History, id: EntityId, at: Option<Vec3>) -> OpResult<EntityId> {
    add_after(doc, h, id, at, "Add next path corner")
}

fn add_after(doc: &mut MapDocument, h: &mut History, id: EntityId, at: Option<Vec3>, label: &str) -> OpResult<EntityId> {
    let e = path_entity(doc, id)?.clone();
    let o = e.origin().unwrap_or(Vec3::ZERO);
    let (chain, _) = chain_of(doc, id);
    let i = chain.iter().position(|x| *x == id).unwrap_or(0);
    let step = i.checked_sub(1).and_then(|p| doc.entities.get(&chain[p])).and_then(Entity::origin).map(|p| o - p).filter(|d| d.len() >= 1.0).unwrap_or(Vec3 { x: 64.0, y: 0.0, z: 0.0 });
    let place = ok_point(at.unwrap_or(o + step))?;
    let taken = all_names(doc);
    let mut src = e.clone();
    let base = e.get("targetname").filter(|n| !n.is_empty()).unwrap_or("path0").to_string();
    let name = next_name(&base, &taken);
    let mut n = e.clone();
    n.set("targetname", &name);
    set_origin(&mut n, place);
    match e.get("target").filter(|t| !t.is_empty()) {
        Some(t) => n.set("target", t),
        None => {
            n.remove("target");
        }
    }
    src.set("target", &name);
    let mut tx = Tx::new(doc, label);
    tx.set_entity(id, src);
    let nid = tx.add_entity(n);
    tx.commit(h);
    Ok(nid)
}

/// A new corner halfway between `id` and the corner it sets off, linked in between them.
pub fn cmd_insert_after(doc: &mut MapDocument, h: &mut History, id: EntityId) -> OpResult<EntityId> {
    let e = path_entity(doc, id)?.clone();
    let names = by_name(doc);
    let next = next_of(doc, &names, id).ok_or_else(|| crate::i18n::Msg::new("editor.paths.nothingAfterThisCorner", "This corner doesn't lead to another one yet: use Add next corner instead.").en())?;
    let (a, b) = (e.origin().unwrap_or(Vec3::ZERO), doc.entities[&next].origin().unwrap_or(Vec3::ZERO));
    add_after(doc, h, id, Some((a + b) * 0.5), "Insert path corner")
}

/// Reverses the chain `id` is in: every corner now sets off the one that set it off before.
/// A loop stays a loop. Trains keep the corner they start at. Returns how many corners.
pub fn cmd_reverse(doc: &mut MapDocument, h: &mut History, id: EntityId) -> OpResult<usize> {
    path_entity(doc, id)?;
    let (chain, looped) = chain_of(doc, id);
    if chain.len() < 2 {
        return Err(crate::i18n::Msg::new("editor.paths.aChainNeedsTwo", "There's nothing to reverse: this corner isn't linked to another one.").en());
    }
    // every corner needs a name to be pointed at
    let mut taken = all_names(doc);
    let mut ents: Vec<Entity> = chain.iter().map(|c| doc.entities[c].clone()).collect();
    for e in ents.iter_mut() {
        if e.get("targetname").map_or(true, str::is_empty) {
            let n = next_name("path0", &taken);
            taken.insert(n.clone());
            e.set("targetname", &n);
        }
    }
    let names: Vec<String> = ents.iter().map(|e| e.get("targetname").unwrap_or_default().to_string()).collect();
    let k = ents.len();
    for (i, e) in ents.iter_mut().enumerate() {
        if i > 0 {
            e.set("target", &names[i - 1]);
        } else if looped {
            e.set("target", &names[k - 1]);
        } else {
            e.remove("target");
        }
    }
    let mut tx = Tx::new(doc, "Reverse path");
    for (cid, e) in chain.iter().zip(ents) {
        tx.set_entity(*cid, e);
    }
    tx.commit(h);
    Ok(k)
}

/// Hammer's Shift-drag of a corner: when one path entity is duplicated (with new names), the
/// copy goes in after the original: the original sets off the copy, and the copy sets off what
/// the original did (it already does: its target came along). `original` is the corner as it
/// was; `copy` the renamed copy. Returns the original with its new target, or None when
/// nothing should change (not a path entity, or no name to point at).
pub fn link_duplicate(original: &Entity, copy: &Entity) -> Option<Entity> {
    if !is_path(original.classname()) {
        return None;
    }
    let name = copy.get("targetname").filter(|n| !n.is_empty() && Some(*n) != original.get("targetname"))?;
    let mut o = original.clone();
    o.set("target", name);
    Some(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corner(doc: &mut MapDocument, name: &str, target: Option<&str>, x: f64) -> EntityId {
        let mut e = Entity::new("path_corner");
        e.set("targetname", name);
        if let Some(t) = target {
            e.set("target", t);
        }
        e.set("origin", &format!("{x} 0 0"));
        e.set("speed", "100");
        let id = doc.new_entity_id();
        doc.entities.insert(id, e);
        id
    }
    fn target(doc: &MapDocument, id: EntityId) -> Option<String> {
        doc.entities[&id].get("target").map(String::from)
    }
    fn name(doc: &MapDocument, id: EntityId) -> String {
        doc.entities[&id].get("targetname").unwrap().to_string()
    }

    #[test]
    fn add_next_names_links_and_steps_on() {
        let mut d = MapDocument::new();
        let mut h = History::new(100);
        let a = corner(&mut d, "p1", Some("p2"), 0.0);
        let b = corner(&mut d, "p2", None, 128.0);
        let c = cmd_add_next(&mut d, &mut h, b, None).unwrap();
        assert_eq!(name(&d, c), "p3");
        assert_eq!(target(&d, b).as_deref(), Some("p3"));
        assert_eq!(target(&d, c), None);
        assert_eq!(d.entities[&c].get("origin"), Some("256 0 0"), "one more step along the chain");
        assert_eq!(d.entities[&c].get("speed"), Some("100"), "keys come along");
        assert_eq!(chain_of(&d, a).0, vec![a, b, c]);
        // in the middle: goes between, at the given place
        let m = cmd_add_next(&mut d, &mut h, a, Some(Vec3 { x: 10.0, y: 20.0, z: 0.0 })).unwrap();
        assert_eq!(chain_of(&d, a).0, vec![a, m, b, c]);
        assert_eq!(name(&d, m), "p4");
        // one undo step each
        h.undo(&mut d);
        assert_eq!(chain_of(&d, a).0, vec![a, b, c]);
        assert!(!d.entities.contains_key(&m));
        // not a path entity
        let mut w = Entity::new("func_wall");
        w.set("targetname", "w");
        let wid = d.new_entity_id();
        d.entities.insert(wid, w);
        assert!(cmd_add_next(&mut d, &mut h, wid, None).is_err());
    }

    #[test]
    fn insert_goes_halfway_between() {
        let mut d = MapDocument::new();
        let mut h = History::new(100);
        let a = corner(&mut d, "t1", Some("t2"), 0.0);
        let b = corner(&mut d, "t2", None, 100.0);
        let m = cmd_insert_after(&mut d, &mut h, a).unwrap();
        assert_eq!(chain_of(&d, b).0, vec![a, m, b]);
        assert_eq!(d.entities[&m].get("origin"), Some("50 0 0"));
        assert_eq!(h.undo_label(), Some("Insert path corner"));
        assert!(cmd_insert_after(&mut d, &mut h, b).is_err(), "the last corner has nothing after it");
    }

    #[test]
    fn reverse_keeps_loops_and_names_the_unnamed() {
        let mut d = MapDocument::new();
        let mut h = History::new(100);
        let a = corner(&mut d, "a", Some("b"), 0.0);
        let b = corner(&mut d, "b", Some("c"), 1.0);
        let c = corner(&mut d, "c", None, 2.0);
        assert_eq!(cmd_reverse(&mut d, &mut h, b).unwrap(), 3);
        assert_eq!(chain_of(&d, a).0, vec![c, b, a]);
        assert_eq!(target(&d, a), None);
        h.undo(&mut d);
        assert_eq!(chain_of(&d, c).0, vec![a, b, c]);
        // a loop
        d.entities.get_mut(&c).unwrap().set("target", "a");
        let (ch, looped) = chain_of(&d, b);
        assert!(looped && ch.len() == 3);
        cmd_reverse(&mut d, &mut h, a).unwrap();
        assert_eq!((target(&d, a).as_deref(), target(&d, b).as_deref(), target(&d, c).as_deref()), (Some("c"), Some("a"), Some("b")));
        // nothing linked
        let lone = corner(&mut d, "lone", None, 9.0);
        assert!(cmd_reverse(&mut d, &mut h, lone).is_err());
    }

    #[test]
    fn a_duplicated_corner_goes_in_after_its_original() {
        let mut o = Entity::new("path_track");
        o.set("targetname", "t1");
        o.set("target", "t2");
        let mut c = o.clone();
        c.set("targetname", "t3");
        let linked = link_duplicate(&o, &c).unwrap();
        assert_eq!(linked.get("target"), Some("t3"));
        assert_eq!(c.get("target"), Some("t2"), "the copy keeps the original's next corner");
        assert!(link_duplicate(&Entity::new("func_door"), &c).is_none());
        let same = o.clone();
        assert!(link_duplicate(&o, &same).is_none(), "no new name: nothing to link");
    }
}
