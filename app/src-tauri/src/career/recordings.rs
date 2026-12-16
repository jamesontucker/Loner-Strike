//! How much of a career's recordings are kept (CAREER-PLAN.md 6, Slice 9): a full recording is
//! about 10 MB a match night (Slice 0), so sizes would grow without a limit. Per career: keep the
//! full recordings of the last N nights, finals and big nights always (semifinals, finals, World
//! Finals games), and a total size cap that trims the oldest first. A trimmed night keeps its
//! result, its box score and the coach's notes (without their Replay moment).

use super::save::Career;
use serde_json::json;

/// Defaults (a career's own: `recordings` in the save)
pub const KEEP: u32 = 10;
pub const CAP_MB: u64 = 500;

pub fn settings(c: &Career) -> (u32, u64) {
    let r = c.extra.get("recordings");
    let keep = r.and_then(|r| r.get("keep")).and_then(|v| v.as_u64()).map(|v| v.clamp(1, 200) as u32).unwrap_or(KEEP);
    let cap = r.and_then(|r| r.get("cap_mb")).and_then(|v| v.as_u64()).map(|v| v.clamp(50, 20_000)).unwrap_or(CAP_MB);
    (keep, cap)
}

pub fn set(c: &mut Career, keep: u32, cap_mb: u64) {
    c.extra.insert("recordings".into(), json!({"keep": keep.clamp(1, 200), "cap_mb": cap_mb.clamp(50, 20_000)}));
}

/// A recording's name as Career writes it (career-<match id>_<file>.csv): one plain file name,
/// letters, digits, dots, dashes and underscores, never a path (a save from elsewhere could say
/// anything there)
pub fn plain_name(name: &str) -> bool {
    plain_name_of(name, "career-")
}

/// A recording's plain name with its owner's prefix (career- for Career, coach- for Play's match
/// reviews, playcoach.rs)
pub fn plain_name_of(name: &str, prefix: &str) -> bool {
    let p = std::path::Path::new(name);
    let mut parts = p.components();
    let one = matches!((parts.next(), parts.next()), (Some(std::path::Component::Normal(_)), None));
    one && name.starts_with(prefix)
        && name.to_ascii_lowercase().ends_with(".csv")
        && name.len() <= 200
        && !name.contains("..")
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// The recording's file, only when it's a plain name and really in the recordings folder (no link
/// pointing out of it)
pub fn file_in(dir: &std::path::Path, name: &str) -> Option<std::path::PathBuf> {
    file_in_of(dir, name, "career-")
}

/// file_in for a prefix of its own (plain_name_of)
pub fn file_in_of(dir: &std::path::Path, name: &str, prefix: &str) -> Option<std::path::PathBuf> {
    if !plain_name_of(name, prefix) {
        return None;
    }
    let joined = dir.join(name);
    let meta = std::fs::symlink_metadata(&joined).ok()?;
    if meta.file_type().is_symlink() {
        return None;
    }
    let (real_dir, real) = (std::fs::canonicalize(dir).ok()?, std::fs::canonicalize(&joined).ok()?);
    (real.parent() == Some(real_dir.as_path())).then_some(real)
}

/// A big night: always kept
pub fn big(night_id: &str) -> bool {
    night_id == "semi" || night_id == "final" || night_id.starts_with("lan_")
}

/// The career's kept recordings: (night id, file name, size in bytes), oldest first
pub fn kept(c: &Career, dir: &std::path::Path) -> Vec<(String, String, u64)> {
    c.nights
        .iter()
        .filter_map(|n| {
            let name = n.result.as_ref()?.recording.clone()?;
            let size = file_in(dir, &name).and_then(|f| std::fs::metadata(f).ok()).map(|m| m.len()).unwrap_or(0);
            Some((n.id.clone(), name, size))
        })
        .collect()
}

/// Which recordings go, from (id, size in bytes, always kept) oldest first: the ordinary ones
/// beyond the last `keep`, then the oldest ordinary ones until the total is under `cap_mb`.
/// Career's nights and Play's match reviews (playcoach.rs) both keep theirs this way.
pub fn to_trim(all: &[(String, u64, bool)], keep: u32, cap_mb: u64) -> Vec<String> {
    let mut gone: Vec<String> = Vec::new();
    let ordinary: Vec<&(String, u64, bool)> = all.iter().filter(|(_, _, big)| !big).collect();
    if ordinary.len() > keep as usize {
        for (id, _, _) in &ordinary[..ordinary.len() - keep as usize] {
            gone.push(id.clone());
        }
    }
    let mut total: u64 = all.iter().filter(|(id, _, _)| !gone.contains(id)).map(|x| x.1).sum();
    for (id, size, _) in &ordinary {
        if total <= cap_mb * 1024 * 1024 {
            break;
        }
        if !gone.contains(id) {
            gone.push(id.clone());
            total = total.saturating_sub(*size);
        }
    }
    gone
}

/// The recordings (and coach Replay moments) the other careers in `root` name: a career imported
/// on the same computer names the same files as the one it came from (save.rs import keeps them)
pub fn named_elsewhere(c: &Career, root: &std::path::Path) -> std::collections::HashSet<String> {
    let mut names = std::collections::HashSet::new();
    for o in super::save::list_in(root).iter().filter(|o| o.id != c.id) {
        for r in o.nights.iter().filter_map(|n| n.result.as_ref()) {
            names.extend(r.recording.iter().cloned());
            names.extend(r.coach.iter().filter_map(|n| n.replay.as_ref().map(|(name, _)| name.clone())));
        }
    }
    names
}

/// A recording this career lets go of (trimmed, or its night replayed): the file goes only when
/// it's a plain file of ours in the recordings folder and no other career on this computer still
/// names it (a career imported on the same computer names the same files: R-035, S-013).
/// True when the file was removed.
pub fn release(c: &Career, dir: &std::path::Path, name: &str) -> bool {
    release_in(c, dir, &super::save::root(), name)
}

/// release with the careers folder given (tests)
pub fn release_in(c: &Career, dir: &std::path::Path, root: &std::path::Path, name: &str) -> bool {
    release_known(dir, name, &named_elsewhere(c, root))
}

/// release with the other careers' names already read (trim lets go of several at once)
fn release_known(dir: &std::path::Path, name: &str, elsewhere: &std::collections::HashSet<String>) -> bool {
    if elsewhere.contains(name) {
        return false;
    }
    file_in(dir, name).is_some_and(|f| std::fs::remove_file(f).is_ok())
}

/// Trims to the settings: beyond the last N (big nights aside), then the oldest until under the
/// cap (big nights aside). Returns the files this career let go of; a file another career on
/// this computer still names stays on disk (R-035).
pub fn trim(c: &mut Career, dir: &std::path::Path) -> Vec<String> {
    let (keep, cap) = settings(c);
    let all: Vec<(String, u64, bool)> = kept(c, dir).into_iter().map(|(id, _, size)| (id.clone(), size, big(&id))).collect();
    let gone = to_trim(&all, keep, cap);
    if gone.is_empty() {
        return vec![];
    }
    let elsewhere = named_elsewhere(c, &super::save::root());
    let mut files = Vec::new();
    for id in gone {
        let Some(n) = c.night_mut(&id) else { continue };
        let Some(o) = n.result.as_mut() else { continue };
        if let Some(name) = o.recording.take() {
            release_known(dir, &name, &elsewhere);
            files.push(name);
        }
        for note in o.coach.iter_mut() {
            note.replay = None;
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::super::save::{Note, Outcome};
    use super::*;

    #[test]
    fn the_last_n_and_the_big_nights_and_a_size_cap() {
        let dir = std::env::temp_dir().join(format!("ls-rec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut c = super::super::new_career("c-rec", "cstrike", 1);
        // twelve nights with a 1 MB recording each, the last two a semi and a final
        c.nights.clear();
        for i in 0..12 {
            let id = match i {
                10 => "semi".to_string(),
                11 => "final".to_string(),
                _ => format!("w{}", i + 1),
            };
            let name = format!("career-c_rec_{id}.csv");
            std::fs::write(dir.join(&name), vec![b'x'; 1 << 20]).unwrap();
            c.nights.push(super::super::save::Night { id, state: "done".into(), result: Some(Outcome { recording: Some(name), coach: vec![Note { replay: Some(("r".into(), 1.0)), ..Default::default() }], ..Default::default() }), ..Default::default() });
        }
        set(&mut c, 4, 50);
        let gone = trim(&mut c, &dir);
        // keep the last 4 ordinary ones (w7-w10) and both big nights
        assert_eq!(gone.len(), 6);
        assert!(c.night("w6").unwrap().result.as_ref().unwrap().recording.is_none());
        assert!(c.night("w6").unwrap().result.as_ref().unwrap().coach[0].replay.is_none());
        assert!(c.night("w7").unwrap().result.as_ref().unwrap().recording.is_some());
        assert!(c.night("semi").unwrap().result.as_ref().unwrap().recording.is_some());
        assert!(!dir.join("career-c_rec_w1.csv").exists());
        // a cap under what's left: the oldest ordinary ones go, the big ones stay
        c.extra.insert("recordings".into(), json!({"keep": 10, "cap_mb": 50}));
        assert_eq!(settings(&c), (10, 50));
        // (the cap's floor is 50 MB: with 6 MB nothing more goes)
        assert!(trim(&mut c, &dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// R-035: a career imported on the same computer names the original's recordings; trimming
    /// one never deletes a file the other still names
    #[test]
    fn a_copy_on_the_same_computer_never_deletes_the_others_recordings() {
        let dir = std::env::temp_dir().join(format!("ls-rec-shared-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut a = super::super::new_career("c-recshared-a", "cstrike", 1);
        a.nights.clear();
        for i in 0..3 {
            let name = format!("career-c_shared_w{i}.csv");
            std::fs::write(dir.join(&name), b"x").unwrap();
            a.nights.push(super::super::save::Night { id: format!("w{i}"), state: "done".into(), result: Some(Outcome { recording: Some(name), ..Default::default() }), ..Default::default() });
        }
        let mut b = a.clone();
        b.id = "c-recshared-b".into();
        for c in [&a, &b] {
            super::super::save::save_to(&super::super::save::dir(&c.id), c).unwrap();
        }
        set(&mut b, 1, 50);
        let gone = trim(&mut b, &dir);
        assert_eq!(gone.len(), 2, "the copy lets go of two");
        assert!(dir.join("career-c_shared_w0.csv").exists() && dir.join("career-c_shared_w1.csv").exists(), "the original still has them");
        super::super::save::save_to(&super::super::save::dir(&b.id), &b).unwrap();
        // the original trims them too: nobody names them now, so they go
        set(&mut a, 1, 50);
        trim(&mut a, &dir);
        assert!(!dir.join("career-c_shared_w0.csv").exists());
        assert!(dir.join("career-c_shared_w2.csv").exists(), "both keep the last one");
        for id in [&a.id, &b.id] {
            let _ = std::fs::remove_dir_all(super::super::save::dir(id));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_a_plain_name_in_the_folder_is_ever_touched() {
        let base = std::env::temp_dir().join(format!("ls-rec-safe-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let dir = base.join("recordings");
        std::fs::create_dir_all(&dir).unwrap();
        let outside = base.join("career-precious.csv");
        std::fs::write(&outside, b"keep me").unwrap();
        for bad in ["../career-precious.csv", "career-../../x.csv", "/etc/career-x.csv", "C:\\career-x.csv", "career-a/b.csv", "notours.csv", "career-x.txt", ""] {
            assert!(!plain_name(bad), "{bad}");
            assert!(file_in(&dir, bad).is_none(), "{bad}");
        }
        assert!(plain_name("career-c_1_w1_1_de_dust2_1796.csv"));
        // a link in the folder pointing out of it
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&outside, dir.join("career-link.csv")).unwrap();
            assert!(file_in(&dir, "career-link.csv").is_none());
        }
        // trimming a save that names files outside: nothing outside goes
        let mut c = super::super::new_career("c-safe", "cstrike", 1);
        c.nights.clear();
        for (i, name) in ["../career-precious.csv", "career-link.csv", "/tmp/career-x.csv"].iter().enumerate() {
            c.nights.push(super::super::save::Night { id: format!("w{}", i + 1), state: "done".into(), result: Some(Outcome { recording: Some(name.to_string()), ..Default::default() }), ..Default::default() });
        }
        set(&mut c, 1, 50);
        trim(&mut c, &dir);
        assert!(outside.exists(), "the file outside the folder is still there");
        let _ = std::fs::remove_dir_all(&base);
    }
}
