//! 2.0: prefab libraries from the other editors, read into documents (one per prefab) so the
//! library can make them its own prefabs (tools/editor/prefabs.rs):
//! - Hammer / Worldcraft `.ol` ("Worldcraft Prefab Library" 0.1): a directory of named RMF maps.
//! - J.A.C.K. `.jol` ("JHOL" 1): named JMF maps with a preview picture each.
//! Layouts from sledge-formats (WorldcraftPrefabLibrary.cs, JackhammerPrefabLibrary.cs, MIT).
//! Read with bounds checks; a damaged entry is skipped with why, the rest still come.

use super::doc::MapDocument;
use super::rmf::{decode_text, read_jmf, read_rmf};

const OL_HEADER: &[u8] = b"Worldcraft Prefab Library\r\n\x1a";
/// The most prefabs taken from one library (the library keeps 200 of anyone's own a file too).
pub const MAX_PREFABS: usize = 200;
/// More entries than any library holds: refused as damaged.
const MAX_ENTRIES: usize = 4096;

/// One prefab from a library.
#[derive(Debug)]
pub struct LibPrefab {
    pub name: String,
    pub description: String,
    pub doc: MapDocument,
    /// the preview picture J.A.C.K. keeps (when it's a PNG or BMP)
    pub picture: Option<Vec<u8>>,
}

/// What a library held: its prefabs, its own description, and entries that couldn't be read.
#[derive(Debug)]
pub struct Library {
    pub description: String,
    pub prefabs: Vec<LibPrefab>,
    pub skipped: Vec<String>,
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    b.get(at..at + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn i32_at(b: &[u8], at: usize) -> Option<i32> {
    u32_at(b, at).map(|x| x as i32)
}
fn text_at(b: &[u8], at: usize, n: usize) -> Option<String> {
    let s = b.get(at..at + n)?;
    let end = s.iter().position(|c| *c == 0).unwrap_or(s.len());
    Some(decode_text(&s[..end]).trim().to_string())
}
fn slice(b: &[u8], at: usize, len: usize) -> Option<&[u8]> {
    b.get(at..at.checked_add(len)?)
}

fn damaged(what: &str) -> String {
    crate::i18n::Msg::new("editor.ol.libraryDamaged", "This {{what}} prefab library is damaged or from a newer editor.").arg("what", what).en()
}

/// Whether bytes are a prefab library this reads.
pub fn is_library(b: &[u8]) -> bool {
    b.starts_with(OL_HEADER) || b.starts_with(b"JHOL")
}

/// Reads a Hammer .ol or a J.A.C.K. .jol (by its first bytes) whole (tests; the library takes
/// them one at a time with `each_prefab`).
pub fn read_library(b: &[u8]) -> Result<Library, String> {
    let mut prefabs = Vec::new();
    let (description, skipped) = each_prefab(b, |p| prefabs.push(p))?;
    Ok(Library { description, prefabs, skipped })
}

/// Reads a library's prefabs one at a time, handing each to `take` before the next is read (so
/// only one is ever held), at most `MAX_PREFABS`. The directory is checked first: every entry
/// inside the file, none overlapping another, all of them together no bigger than the file.
/// Returns the library's description and what was skipped.
pub fn each_prefab(b: &[u8], take: impl FnMut(LibPrefab)) -> Result<(String, Vec<String>), String> {
    if b.starts_with(OL_HEADER) {
        read_ol(b, take)
    } else if b.starts_with(b"JHOL") {
        read_jol(b, take)
    } else {
        Err(crate::i18n::Msg::new("editor.ol.notALibrary", "That isn't a Hammer (.ol) or J.A.C.K. (.jol) prefab library.").en())
    }
}

/// Checks a library's spans (offset, length): each inside the file, none overlapping, all
/// together no bigger than the file.
fn spans_ok(spans: &[(usize, usize)], file: usize) -> bool {
    let mut total = 0usize;
    let mut s: Vec<(usize, usize)> = spans.to_vec();
    for (o, l) in &s {
        total = total.saturating_add(*l);
        if o.checked_add(*l).is_none_or(|end| end > file) || total > file {
            return false;
        }
    }
    s.sort();
    s.windows(2).all(|w| w[0].0 + w[0].1 <= w[1].0)
}

/// A Hammer / Worldcraft .ol.
fn read_ol(b: &[u8], mut take: impl FnMut(LibPrefab)) -> Result<(String, Vec<String>), String> {
    let at = OL_HEADER.len();
    let version = b.get(at..at + 4).map(|s| f32::from_le_bytes([s[0], s[1], s[2], s[3]])).ok_or_else(|| damaged("Hammer"))?;
    if (version - 0.1).abs() > 0.01 {
        return Err(crate::i18n::Msg::new("editor.ol.olVersion", "This Hammer prefab library is version {{version}}; this editor reads 0.1.").arg("version", format!("{version:.2}")).en());
    }
    let dir = u32_at(b, at + 4).ok_or_else(|| damaged("Hammer"))? as usize;
    let n = u32_at(b, at + 8).ok_or_else(|| damaged("Hammer"))? as usize;
    if n > MAX_ENTRIES {
        return Err(damaged("Hammer"));
    }
    let description = text_at(b, at + 12, 500).unwrap_or_default();
    let mut skipped = Vec::new();
    const ENTRY: usize = 4 + 4 + 31 + 500 + 5;
    // the directory first, whole: every entry readable and its map inside the file
    let mut entries = Vec::new();
    for i in 0..n {
        let e = dir.checked_add(i * ENTRY).ok_or_else(|| damaged("Hammer"))?;
        let (Some(off), Some(len), Some(name), Some(desc)) = (u32_at(b, e), u32_at(b, e + 4), text_at(b, e + 8, 31), text_at(b, e + 39, 500)) else {
            skipped.push(format!("prefab {}: {}", i + 1, damaged("Hammer")));
            break;
        };
        entries.push((off as usize, len as usize, name, desc));
    }
    if !spans_ok(&entries.iter().map(|e| (e.0, e.1)).collect::<Vec<_>>(), b.len()) {
        return Err(damaged("Hammer"));
    }
    if entries.len() > MAX_PREFABS {
        skipped.push(format!("only the first {MAX_PREFABS} of {} prefabs", entries.len()));
        entries.truncate(MAX_PREFABS);
    }
    for (i, (off, len, name, desc)) in entries.into_iter().enumerate() {
        let name = if name.is_empty() { format!("Prefab {}", i + 1) } else { name };
        match slice(b, off, len).ok_or_else(|| damaged("Hammer")).and_then(read_rmf) {
            Ok(im) => take(LibPrefab { name, description: desc, doc: im.doc, picture: None }),
            Err(why) => skipped.push(format!("{name}: {why}")),
        }
    }
    Ok((description, skipped))
}

/// A J.A.C.K. .jol.
fn read_jol(b: &[u8], mut take: impl FnMut(LibPrefab)) -> Result<(String, Vec<String>), String> {
    let h = |k: usize| i32_at(b, 4 + k * 4).ok_or_else(|| damaged("J.A.C.K."));
    if h(0)? != 1 {
        return Err(crate::i18n::Msg::new("editor.ol.jolVersion", "This J.A.C.K. prefab library is version {{version}}; this editor reads version 1.").arg("version", h(0)?).en());
    }
    let desc_no = h(1)?;
    let entry_len = h(4)?;
    let (entry_off, entry_size) = (h(5)?, h(6)?);
    let (map_off, _map_size) = (h(7)?, h(8)?);
    let (img_off, _img_size) = (h(9)?, h(10)?);
    let str_off = h(11)?;
    let bad = |x: i32| x < 0 || x as usize > b.len();
    if [entry_len, entry_off, entry_size, map_off, img_off, str_off].into_iter().any(bad) || entry_len < 72 || entry_off as usize + entry_size as usize > b.len() {
        return Err(damaged("J.A.C.K."));
    }
    // the texts: a count, their offsets (not needed), then each as a length and its characters;
    // numbered from 1 (all of them inside the file)
    let mut strings = vec![String::new()];
    let mut at = str_off as usize;
    let count = i32_at(b, at).ok_or_else(|| damaged("J.A.C.K."))?;
    if count < 0 || count as usize > MAX_ENTRIES * 4 || at + 4 + count as usize * 4 > b.len() {
        return Err(damaged("J.A.C.K."));
    }
    at += 4 + count as usize * 4;
    for _ in 0..count {
        let len = i32_at(b, at).ok_or_else(|| damaged("J.A.C.K."))?;
        if len < 0 || len > 1 << 16 {
            return Err(damaged("J.A.C.K."));
        }
        strings.push(text_at(b, at + 4, len as usize).ok_or_else(|| damaged("J.A.C.K."))?);
        at += 4 + len as usize;
    }
    let text = |i: i32| strings.get(i.max(0) as usize).cloned().unwrap_or_default();
    let n = (entry_size / entry_len) as usize;
    if n > MAX_ENTRIES {
        return Err(damaged("J.A.C.K."));
    }
    // the directory first, whole: maps and pictures inside the file, none overlapping
    let mut entries = Vec::new();
    let (mut maps, mut pics) = (Vec::new(), Vec::new());
    for i in 0..n {
        let e = entry_off as usize + i * entry_len as usize;
        let get = |k: usize| i32_at(b, e + k);
        let (Some(name_no), Some(desc_no), Some(moff), Some(mlen), Some(ioff), Some(ilen)) = (get(0), get(4), get(16), get(20), get(28), get(32)) else {
            return Err(damaged("J.A.C.K."));
        };
        if moff < 0 || mlen <= 0 || ioff < 0 || ilen < 0 {
            return Err(damaged("J.A.C.K."));
        }
        let kind = b.get(e + 24..e + 28).unwrap_or_default() == b"JHMF";
        let m = (map_off as usize + moff as usize, mlen as usize);
        maps.push(m);
        let p = (img_off as usize + ioff as usize, ilen as usize);
        if ilen > 0 {
            pics.push(p);
        }
        entries.push((name_no, desc_no, kind, m, p));
    }
    if !spans_ok(&maps, b.len()) || !spans_ok(&pics, b.len()) || maps.iter().chain(&pics).map(|s| s.1).fold(0usize, usize::saturating_add) > b.len() {
        return Err(damaged("J.A.C.K."));
    }
    let mut skipped = Vec::new();
    if entries.len() > MAX_PREFABS {
        skipped.push(format!("only the first {MAX_PREFABS} of {} prefabs", entries.len()));
        entries.truncate(MAX_PREFABS);
    }
    for (i, (name_no, desc_no, kind, m, p)) in entries.into_iter().enumerate() {
        let name = Some(text(name_no)).filter(|s| !s.is_empty()).unwrap_or_else(|| format!("Prefab {}", i + 1));
        if !kind {
            skipped.push(format!("{name}: not a J.A.C.K. map inside"));
            continue;
        }
        match slice(b, m.0, m.1).ok_or_else(|| damaged("J.A.C.K.")).and_then(read_jmf) {
            Ok(im) => {
                let pic = slice(b, p.0, p.1).filter(|x| !x.is_empty()).filter(|x| x.starts_with(b"\x89PNG") || x.starts_with(b"BM")).map(<[u8]>::to_vec);
                take(LibPrefab { name, description: text(desc_no), doc: im.doc, picture: pic });
            }
            Err(why) => skipped.push(format!("{name}: {why}")),
        }
    }
    Ok((text(desc_no), skipped))
}

/// A Hammer .ol of these prefabs (what Hammer's prefab library writes; the tests build
/// libraries with it).
pub fn write_ol(description: &str, prefabs: &[(&str, &str, &MapDocument)]) -> Vec<u8> {
    let fixed = |s: &str, n: usize| {
        let mut v: Vec<u8> = s.bytes().filter(|c| *c != 0).take(n - 1).collect();
        v.resize(n, 0);
        v
    };
    let mut out = OL_HEADER.to_vec();
    out.extend_from_slice(&0.1f32.to_le_bytes());
    let dir_at = out.len();
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(prefabs.len() as u32).to_le_bytes());
    out.extend(fixed(description, 500));
    out.extend_from_slice(&0u32.to_le_bytes());
    let mut spans = Vec::new();
    for (_, _, d) in prefabs {
        let at = out.len();
        out.extend(super::rmfwrite::write_rmf(d).bytes);
        spans.push((at as u32, (out.len() - at) as u32));
    }
    let dir = out.len() as u32;
    out[dir_at..dir_at + 4].copy_from_slice(&dir.to_le_bytes());
    for ((name, desc, _), (at, len)) in prefabs.iter().zip(spans) {
        out.extend_from_slice(&at.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend(fixed(name, 31));
        out.extend(fixed(desc, 500));
        out.extend_from_slice(&[0; 5]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::doc::Entity;
    use crate::editor::math::v3;
    use crate::editor::ops::make_box;

    fn crate_stack() -> MapDocument {
        let mut d = MapDocument::new();
        d.insert_brush(make_box(v3(0.0, 0.0, 0.0), v3(32.0, 32.0, 32.0), "CRATE01"));
        d.insert_brush(make_box(v3(0.0, 0.0, 32.0), v3(32.0, 32.0, 64.0), "CRATE02"));
        d
    }

    fn lamp() -> MapDocument {
        let mut d = MapDocument::new();
        d.insert_brush(make_box(v3(-4.0, -4.0, 0.0), v3(4.0, 4.0, 64.0), "METAL"));
        let mut e = Entity::new("light");
        e.set("origin", "0 0 72");
        e.set("_light", "255 220 180 200");
        d.insert_entity(e);
        d
    }

    #[test]
    fn hammer_ol_reads_every_prefab() {
        let (a, b) = (crate_stack(), lamp());
        let bytes = write_ol("Office bits", &[("Crate stack", "Two crates", &a), ("Lamp", "A lamp post with its light", &b)]);
        assert!(is_library(&bytes));
        let lib = read_library(&bytes).unwrap();
        assert_eq!(lib.description, "Office bits");
        assert!(lib.skipped.is_empty());
        assert_eq!(lib.prefabs.len(), 2);
        assert_eq!((lib.prefabs[0].name.as_str(), lib.prefabs[0].description.as_str()), ("Crate stack", "Two crates"));
        assert_eq!(lib.prefabs[0].doc.brushes.len(), 2);
        assert_eq!(lib.prefabs[1].doc.entities.values().next().unwrap().get("_light"), Some("255 220 180 200"));
    }

    #[test]
    fn damaged_libraries_say_so_and_keep_what_they_can() {
        let bytes = write_ol("x", &[("A", "", &crate_stack()), ("B", "", &lamp())]);
        // cut short: the directory is gone
        let e = read_library(&bytes[..bytes.len() - 600]).map(|l| l.prefabs.len());
        assert!(matches!(e, Ok(1) | Err(_)), "{e:?}");
        // the first prefab's map broken: it's skipped with why, the second still comes
        let mut bad = bytes.clone();
        let first = OL_HEADER.len() + 4 + 4 + 4 + 500 + 4;
        bad[first + 4] = b'X';
        let lib = read_library(&bad).unwrap();
        assert_eq!(lib.prefabs.len(), 1);
        assert_eq!(lib.skipped.len(), 1);
        assert!(lib.skipped[0].starts_with("A:"), "{:?}", lib.skipped);
        // not a library at all, a wrong version
        assert!(read_library(b"hello").is_err());
        let mut v = bytes.clone();
        v[OL_HEADER.len()..OL_HEADER.len() + 4].copy_from_slice(&2.0f32.to_le_bytes());
        assert!(read_library(&v).unwrap_err().contains("version"));
        // a huge count doesn't allocate
        let mut n = bytes;
        n[OL_HEADER.len() + 8..OL_HEADER.len() + 12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(read_library(&n).is_err());
    }

    /// A J.A.C.K. library as JHOL lays it out: header, entries, maps, pictures, texts.
    fn jol(prefabs: &[(&str, &str, Vec<u8>, Vec<u8>)], desc: &str) -> Vec<u8> {
        const ENTRY: usize = 4 * 10 + 24 + 8 * 4;
        let mut strings: Vec<String> = vec![desc.to_string()];
        let mut entries = Vec::new();
        let (mut maps, mut pics): (Vec<u8>, Vec<u8>) = (Vec::new(), Vec::new());
        for (name, d, map, pic) in prefabs {
            strings.push(name.to_string());
            let ni = strings.len() as i32;
            strings.push(d.to_string());
            let di = strings.len() as i32;
            let mut e = Vec::new();
            for x in [ni, di, 0, 0, maps.len() as i32, map.len() as i32] {
                e.extend_from_slice(&x.to_le_bytes());
            }
            e.extend_from_slice(b"JHMF");
            for x in [pics.len() as i32, pic.len() as i32] {
                e.extend_from_slice(&x.to_le_bytes());
            }
            e.extend_from_slice(b"PNG ");
            e.extend(std::iter::repeat_n(0u8, 24));
            for x in [1i32, 1, 0, 0, 0, 0, 0, 1] {
                e.extend_from_slice(&x.to_le_bytes());
            }
            assert_eq!(e.len(), ENTRY);
            entries.extend(e);
            maps.extend(map);
            pics.extend(pic);
        }
        let mut st = Vec::new();
        st.extend_from_slice(&(strings.len() as i32).to_le_bytes());
        st.extend(std::iter::repeat_n(0u8, strings.len() * 4));
        for s in &strings {
            st.extend_from_slice(&(s.len() as i32).to_le_bytes());
            st.extend_from_slice(s.as_bytes());
        }
        let head = 4 + 4 * 13;
        let (eo, mo) = (head, head + entries.len());
        let (io, so) = (mo + maps.len(), mo + maps.len() + pics.len());
        let mut out = b"JHOL".to_vec();
        for x in [1, 1, 0, 0, ENTRY as i32, eo as i32, entries.len() as i32, mo as i32, maps.len() as i32, io as i32, pics.len() as i32, so as i32, st.len() as i32] {
            out.extend_from_slice(&(x as i32).to_le_bytes());
        }
        out.extend(entries);
        out.extend(maps);
        out.extend(pics);
        out.extend(st);
        out
    }

    /// Security: a crafted library can't make the reader take more than the file holds: entries
    /// pointing outside it, overlapping (the same map listed over and over) or adding up to more
    /// than the file are refused before any map is read; past 200 prefabs the rest are left out.
    #[test]
    fn crafted_libraries_are_refused_before_reading() {
        let a = crate_stack();
        let bytes = write_ol("x", &[("A", "", &a), ("B", "", &a)]);
        let dir = u32::from_le_bytes(bytes[OL_HEADER.len() + 4..OL_HEADER.len() + 8].try_into().unwrap()) as usize;
        const ENTRY: usize = 4 + 4 + 31 + 500 + 5;
        let put = |b: &mut Vec<u8>, at: usize, v: u32| b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        // the second entry overlapping the first (the same map twice)
        let mut overlap = bytes.clone();
        let first = u32::from_le_bytes(bytes[dir..dir + 4].try_into().unwrap());
        put(&mut overlap, dir + ENTRY, first + 4);
        assert!(read_library(&overlap).is_err());
        // a length past the end of the file
        let mut long = bytes.clone();
        put(&mut long, dir + 4, u32::MAX / 2);
        assert!(read_library(&long).is_err());
        // 4000 entries all naming the one map: refused at the directory, quickly
        let mut many = bytes[..dir].to_vec();
        let (off, len) = (u32::from_le_bytes(bytes[dir..dir + 4].try_into().unwrap()), u32::from_le_bytes(bytes[dir + 4..dir + 8].try_into().unwrap()));
        let n = 4000u32;
        put(&mut many, OL_HEADER.len() + 8, n);
        for _ in 0..n {
            many.extend_from_slice(&off.to_le_bytes());
            many.extend_from_slice(&len.to_le_bytes());
            many.extend(std::iter::repeat_n(0u8, ENTRY - 8));
        }
        let t = std::time::Instant::now();
        assert!(read_library(&many).is_err());
        assert!(t.elapsed().as_secs() < 2);
        // 205 real prefabs: the first 200 come, and it says so
        let list: Vec<(String, MapDocument)> = (0..205).map(|i| (format!("P{i}"), crate_stack())).collect();
        let refs: Vec<(&str, &str, &MapDocument)> = list.iter().map(|(n, d)| (n.as_str(), "", d)).collect();
        let mut got = 0;
        let (_, skipped) = each_prefab(&write_ol("big", &refs), |_| got += 1).unwrap();
        assert_eq!(got, MAX_PREFABS);
        assert!(skipped.iter().any(|s| s.contains("first 200")), "{skipped:?}");
    }

    #[test]
    fn jack_jol_reads_prefabs_and_pictures() {
        let png = crate::editor::prefab::thumbnail(&crate_stack(), 16, 16);
        let bytes = jol(&[("Crates", "Stacked", super::super::rmfwrite::write_jmf(&crate_stack()).bytes, png.clone()), ("Lamp", "", super::super::rmfwrite::write_jmf(&lamp()).bytes, vec![1, 2, 3])], "My bits");
        let lib = read_library(&bytes).unwrap();
        assert_eq!(lib.description, "My bits");
        assert_eq!(lib.prefabs.len(), 2, "{:?}", lib.skipped);
        assert_eq!(lib.prefabs[0].name, "Crates");
        assert_eq!(lib.prefabs[0].picture.as_deref(), Some(&png[..]));
        // (a picture that isn't a PNG or BMP isn't kept)
        assert!(lib.prefabs[1].picture.is_none());
        assert_eq!(lib.prefabs[1].doc.entities.len(), 1);
        // damaged
        assert!(read_library(&bytes[..40]).is_err());
    }
}
