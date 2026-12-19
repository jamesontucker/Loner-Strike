//! The whole career as one file, with everything that's its own (K-27): a zip with `career.json`
//! (save.rs export: the career and its journal; a Hardcore transfer's id) first and stored, so a
//! page can read it without unpacking, then the files it names:
//!
//! - `recordings/<name>`: the recordings the career names (recordings.rs named): its nights', the
//!   league's and the world's matches, the ones kept by hand;
//! - `scrapbook/<name>`: the scrapbook's pictures (feel/art.rs);
//! - `site/<name>`: the clan site's banner and music (site.rs FILES).
//!
//! Coming back in, nothing in the file is used as a path: each entry's folder must be one of the
//! three and its name must pass that kind's own check (a plain name, the scrapbook's and the
//! site's fixed names), recordings only the ones the career itself names, each kind with its own
//! size limit and the whole under BUNDLE_MAX. A file from before (plain JSON text) still imports.

use super::save::Career;
use serde_json::{json, Value};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};

/// The first entry: the career itself
pub const CAREER: &str = "career.json";
/// The biggest career file, everything in it: the recordings' biggest cap (recordings.rs set,
/// 20 GB) with room for the rest
pub const BUNDLE_MAX: u64 = 24 << 30;
/// No more entries than this in one file
const MAX_ENTRIES: usize = 20_000;
/// One recording at most (a full one is about 10 MB a match night)
const REC_MAX: u64 = 1 << 30;
/// One scrapbook picture at most
const SCRAP_MAX: u64 = 32 << 20;
/// The phone page gets a big file in parts this size
pub const PART: u64 = 16 << 20;

/// One file the career file carries
#[derive(Debug, Clone)]
pub struct Part {
    pub entry: String,
    pub src: PathBuf,
    pub size: u64,
    /// "recordings", "pictures" or "site"
    pub kind: &'static str,
}

fn plain_file(p: &Path) -> Option<u64> {
    let m = std::fs::symlink_metadata(p).ok()?;
    (m.file_type().is_file()).then_some(m.len())
}

/// What the career file carries besides the career: its recordings (from `recs`, the recordings
/// folder), its scrapbook pictures and its site's files (from `dir`, the career's folder)
pub fn parts(c: &Career, dir: &Path, recs: &Path) -> Vec<Part> {
    let mut out = Vec::new();
    for name in super::recordings::named(c) {
        if let Some(f) = super::recordings::file_in(recs, &name) {
            if let Some(size) = plain_file(&f) {
                out.push(Part { entry: format!("recordings/{name}"), src: f, size, kind: "recordings" });
            }
        }
    }
    let scrap = super::feel::art::scrapbook_dir(dir);
    let mut pics: Vec<String> = std::fs::read_dir(&scrap).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| super::feel::art::scrap_name_ok(n)).collect();
    pics.sort();
    for name in pics {
        let f = scrap.join(&name);
        if let Some(size) = plain_file(&f) {
            out.push(Part { entry: format!("scrapbook/{name}"), src: f, size, kind: "pictures" });
        }
    }
    for name in super::site::FILES {
        let f = dir.join("site").join(name);
        if let Some(size) = plain_file(&f) {
            out.push(Part { entry: format!("site/{name}"), src: f, size, kind: "site" });
        }
    }
    out
}

/// The file's size before it's made, by part (bytes; recordings shrink a little once packed)
pub fn summary(career_len: u64, parts: &[Part]) -> Value {
    let of = |k: &str| parts.iter().filter(|p| p.kind == k).map(|p| p.size).sum::<u64>();
    let total = career_len + parts.iter().map(|p| p.size).sum::<u64>();
    json!({"total": total, "career": career_len, "recordings": of("recordings"), "pictures": of("pictures"), "site": of("site"),
           "files": {"recordings": parts.iter().filter(|p| p.kind == "recordings").count(), "pictures": parts.iter().filter(|p| p.kind == "pictures").count(), "site": parts.iter().filter(|p| p.kind == "site").count()},
           "max": BUNDLE_MAX, "fits": total <= BUNDLE_MAX})
}

fn too_big() -> String {
    crate::i18n::Msg::new("career.bundleTooBig", "This career is too big for one file (more than 24 GB with its recordings). Lower Career settings › Storage first.").en()
}

/// Writes the career file to `out` (beside it first, then moved in place): the career, then every
/// part. Returns the file's size.
pub fn write(out: &Path, career: &Value, parts: &[Part]) -> Result<u64, String> {
    use zip::write::SimpleFileOptions;
    let text = serde_json::to_vec(career).map_err(|e| e.to_string())?;
    if text.len() > super::save::IMPORT_MAX {
        return Err(too_big());
    }
    if text.len() as u64 + parts.iter().map(|p| p.size).sum::<u64>() > BUNDLE_MAX {
        return Err(too_big());
    }
    let tmp = out.with_extension("lscareer.part");
    let made = (|| -> Result<(), String> {
        let f = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        let mut z = zip::ZipWriter::new(std::io::BufWriter::new(f));
        let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        z.start_file(CAREER, stored).map_err(|e| e.to_string())?;
        z.write_all(&text).map_err(|e| e.to_string())?;
        for p in parts {
            // (recordings are text and pack well; pictures and music are packed already)
            let o = if p.kind == "recordings" { SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated) } else { stored };
            z.start_file(&p.entry, o.large_file(p.size >= u32::MAX as u64)).map_err(|e| e.to_string())?;
            let mut src = std::fs::File::open(&p.src).map_err(|e| e.to_string())?;
            std::io::copy(&mut (&mut src).take(p.size), &mut z).map_err(|e| e.to_string())?;
        }
        let mut w = z.finish().map_err(|e| e.to_string())?;
        w.flush().map_err(|e| e.to_string())?;
        Ok(())
    })();
    if let Err(e) = made {
        let _ = std::fs::remove_file(&tmp);
        return Err(crate::i18n::Msg::new("career.bundleWrite", "Couldn't write the career file ({{reason}}).").arg("reason", &e).en());
    }
    std::fs::rename(&tmp, out).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })?;
    Ok(std::fs::metadata(out).map(|m| m.len()).unwrap_or(0))
}

/// A zip (the career file with its files), not the JSON text of one from before
pub fn is_zip(path: &Path) -> bool {
    let mut head = [0u8; 4];
    std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_ok() && head == *b"PK\x03\x04"
}

fn bad() -> String {
    crate::i18n::Msg::new("career.badCareerFile", "That isn't a Loner-Strike career file.").en()
}

/// The career's text in a career file: its career.json, or the whole file from before
pub fn read_career(path: &Path) -> Result<String, String> {
    let limit = super::save::IMPORT_MAX as u64;
    if !is_zip(path) {
        let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
        if f.metadata().map(|m| m.len()).unwrap_or(0) > limit {
            return Err(super::save::too_big());
        }
        let mut s = String::new();
        f.take(limit).read_to_string(&mut s).map_err(|_| bad())?;
        return Ok(s);
    }
    let mut z = zip::ZipArchive::new(std::fs::File::open(path).map_err(|e| e.to_string())?).map_err(|_| bad())?;
    let e = z.by_name(CAREER).map_err(|_| bad())?;
    if e.size() > limit {
        return Err(super::save::too_big());
    }
    let mut s = String::new();
    e.take(limit).read_to_string(&mut s).map_err(|_| bad())?;
    Ok(s)
}

/// Where one entry goes, checked: (destination, the most it may be). None when it's no entry the
/// app ever writes (and so refused).
fn place(entry: &str, named: &std::collections::BTreeSet<String>, dir: &Path, recs: &Path) -> Option<(PathBuf, u64)> {
    let (folder, name) = entry.split_once('/')?;
    if name.is_empty() || name.contains(['/', '\\', '\0']) || name.starts_with('.') {
        return None;
    }
    match folder {
        "recordings" if super::recordings::plain_name(name) && named.contains(name) => Some((recs.join(name), REC_MAX)),
        "scrapbook" if super::feel::art::scrap_name_ok(name) => Some((super::feel::art::scrapbook_dir(dir).join(name), SCRAP_MAX)),
        "site" if super::site::FILES.contains(&name) => Some((dir.join("site").join(name), if name.ends_with(".mp3") { super::site::MAX_MP3 } else { super::site::MAX_IMAGE })),
        _ => None,
    }
}

/// A file's first bytes are what its name says (the site's and the scrapbook's: pictures and music)
fn looks_right(entry: &str, head: &[u8]) -> bool {
    let want = match entry.rsplit('.').next() {
        Some("csv") => return !head.contains(&0),
        Some("jpg") => "jpg",
        Some(x) => x,
        None => return false,
    };
    super::site::sniff(head) == Some(want)
}

/// Unpacks a career file's files for the career `c` (already read from it, under its new id):
/// the recordings into `recs` (one already there by that name stays: it's the same match), the
/// scrapbook and the site into `dir`, its new folder. Returns the files written (to take back if
/// the import fails after).
pub fn unpack(path: &Path, c: &Career, dir: &Path, recs: &Path) -> Result<Vec<PathBuf>, String> {
    let mut written = Vec::new();
    let r = unpack_into(path, c, dir, recs, &mut written);
    if r.is_err() {
        for f in &written {
            let _ = std::fs::remove_file(f);
        }
    }
    r.map(|_| written)
}

fn unpack_into(path: &Path, c: &Career, dir: &Path, recs: &Path, written: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(path).map_err(|e| e.to_string())?).map_err(|_| bad())?;
    if z.len() > MAX_ENTRIES {
        return Err(bad());
    }
    let named = super::recordings::named(c);
    let mut total: u64 = 0;
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|_| bad())?;
        // (zip 9: a name that isn't text is no entry the app wrote)
        let entry = e.name().map(|n| n.to_string()).map_err(|_| bad())?;
        if entry == CAREER {
            continue;
        }
        let Some((dest, max)) = place(&entry, &named, dir, recs) else {
            return Err(crate::i18n::Msg::new("career.bundleStrange", "That career file has something in it that doesn't belong in one ({{name}}).").arg("name", &entry.chars().take(80).collect::<String>()).en());
        };
        if e.size() > max {
            return Err(super::save::too_big());
        }
        if dest.exists() {
            // (the same recording, here already: a career imported on the computer it came from)
            continue;
        }
        let mut head = vec![0u8; 512];
        let n = read_up_to(&mut e, &mut head).map_err(|_| bad())?;
        head.truncate(n);
        if !looks_right(&entry, &head) {
            return Err(crate::i18n::Msg::new("career.bundleStrange", "That career file has something in it that doesn't belong in one ({{name}}).").arg("name", &entry.chars().take(80).collect::<String>()).en());
        }
        if let Some(p) = dest.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let tmp = dest.with_extension("part");
        let mut out = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        out.write_all(&head).map_err(|e| e.to_string())?;
        // (never more than the entry's limit, whatever its header said: a packed bomb stops here)
        let copied = std::io::copy(&mut (&mut e).take(max + 1 - head.len() as u64), &mut out).map_err(|e| e.to_string())? + head.len() as u64;
        drop(out);
        total += copied;
        if copied > max || total > BUNDLE_MAX {
            let _ = std::fs::remove_file(&tmp);
            return Err(super::save::too_big());
        }
        std::fs::rename(&tmp, &dest).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            e.to_string()
        })?;
        written.push(dest);
    }
    Ok(())
}

fn read_up_to(r: &mut impl Read, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        match r.read(&mut buf[n..])? {
            0 => break,
            k => n += k,
        }
    }
    Ok(n)
}

/// Part `n` of a big file (the phone page joins them into one download), and how big it is
pub fn part_of(path: &Path, n: u64) -> Result<(Vec<u8>, u64), String> {
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let size = f.metadata().map_err(|e| e.to_string())?.len();
    let from = n.saturating_mul(PART);
    if from >= size && !(size == 0 && n == 0) {
        return Err("past the end".into());
    }
    f.seek(std::io::SeekFrom::Start(from)).map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    f.take(PART).read_to_end(&mut buf).map_err(|e| e.to_string())?;
    Ok((buf, size))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ls-bundle-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn everything_goes_with_the_career_and_comes_back() {
        let root = scratch("round");
        let (dir, recs) = (root.join("c-1"), root.join("recordings"));
        std::fs::create_dir_all(dir.join("site")).unwrap();
        std::fs::create_dir_all(&recs).unwrap();
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        let rec = "career-c_1_w1_1.csv";
        std::fs::write(recs.join(rec), "t,x,y\n0,1,2\n".repeat(1000)).unwrap();
        c.nights[0].state = "done".into();
        c.nights[0].result = Some(super::super::save::Outcome { recording: Some(rec.into()), ..Default::default() });
        // (a recording nothing names stays behind)
        std::fs::write(recs.join("career-c_1_stray_1.csv"), "x").unwrap();
        let scrap = super::super::feel::art::scrapbook_dir(&dir);
        std::fs::create_dir_all(&scrap).unwrap();
        std::fs::write(scrap.join("w1_shot1.png"), b"\x89PNG\r\n\x1a\nrest").unwrap();
        std::fs::write(dir.join("site").join("music.mp3"), b"ID3....music").unwrap();
        let ps = parts(&c, &dir, &recs);
        assert_eq!(ps.iter().map(|p| p.entry.as_str()).collect::<Vec<_>>(), vec![&format!("recordings/{rec}") as &str, "scrapbook/w1_shot1.png", "site/music.mp3"]);
        let file = super::super::save::export(&dir, &c);
        let s = summary(serde_json::to_vec(&file).unwrap().len() as u64, &ps);
        assert!(s["fits"].as_bool().unwrap() && s["recordings"].as_u64().unwrap() == 12_000);
        let out = root.join("out.lscareer");
        write(&out, &file, &ps).unwrap();
        assert!(is_zip(&out));
        // (career.json first and stored: a page reads it straight from the file's start)
        let bytes = std::fs::read(&out).unwrap();
        assert_eq!(u16::from_le_bytes([bytes[8], bytes[9]]), 0, "stored");
        assert_eq!(&bytes[30..30 + CAREER.len()], CAREER.as_bytes());
        // back in, on another computer: a new folder, no recordings yet
        let text = read_career(&out).unwrap();
        let (c2, _) = super::super::save::import(&text, "c-2").unwrap();
        let (dir2, recs2) = (root.join("c-2"), root.join("recordings2"));
        let w = unpack(&out, &c2, &dir2, &recs2).unwrap();
        assert_eq!(w.len(), 3);
        assert_eq!(std::fs::read(recs2.join(rec)).unwrap(), std::fs::read(recs.join(rec)).unwrap());
        assert!(super::super::feel::art::scrapbook_dir(&dir2).join("w1_shot1.png").exists());
        assert!(dir2.join("site").join("music.mp3").exists());
        // on the same computer: the recording is there already and stays
        let w = unpack(&out, &c2, &root.join("c-3"), &recs).unwrap();
        assert_eq!(w.len(), 2);
        // a file from before (JSON text) still reads
        let old = root.join("old.lscareer");
        std::fs::write(&old, serde_json::to_string(&file).unwrap()).unwrap();
        assert!(!is_zip(&old) && read_career(&old).unwrap().contains("lscareer"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A file made to write elsewhere (../, absolute, a name the app never writes, a recording the
    /// career doesn't name, a picture that isn't one) is refused and leaves nothing behind
    #[test]
    fn nothing_in_the_file_is_a_path() {
        let root = scratch("slip");
        let c = super::super::new_career("c-1", "cstrike", 1);
        let file = super::super::save::export(&root, &c);
        let make = |entry: &str, body: &[u8]| {
            let p = root.join("evil.lscareer");
            let mut z = zip::ZipWriter::new(std::fs::File::create(&p).unwrap());
            let o = zip::write::SimpleFileOptions::default();
            z.start_file(CAREER, o).unwrap();
            z.write_all(serde_json::to_string(&file).unwrap().as_bytes()).unwrap();
            z.start_file(entry, o).unwrap();
            z.write_all(body).unwrap();
            z.finish().unwrap();
            p
        };
        let (dir, recs) = (root.join("new"), root.join("recs"));
        for (entry, body) in [
            ("../escape.txt", &b"x"[..]),
            ("recordings/../../escape.csv", b"x"),
            ("/etc/passwd", b"x"),
            ("site/evil.html", b"<html>"),
            ("site/music.mp3", b"<html>not music"),
            ("scrapbook/../w1.png", b"\x89PNG"),
            ("scrapbook/a.png", b"<svg>"),
            ("recordings/career-c_1_notnamed_1.csv", b"t\n"),
            ("recordings\\..\\x.csv", b"t\n"),
        ] {
            let p = make(entry, body);
            assert!(unpack(&p, &c, &dir, &recs).is_err(), "{entry}");
        }
        assert!(!root.join("escape.txt").exists() && !dir.exists() && !recs.exists(), "nothing written");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn parts_for_the_phone() {
        let root = scratch("parts");
        let f = root.join("big");
        std::fs::write(&f, vec![7u8; (PART + 10) as usize]).unwrap();
        let (a, size) = part_of(&f, 0).unwrap();
        let (b, _) = part_of(&f, 1).unwrap();
        assert_eq!((a.len() as u64, b.len(), size), (PART, 10, PART + 10));
        assert!(part_of(&f, 2).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
