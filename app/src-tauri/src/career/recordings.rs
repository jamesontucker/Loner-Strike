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
            let size = std::fs::metadata(dir.join(&name)).map(|m| m.len()).unwrap_or(0);
            Some((n.id.clone(), name, size))
        })
        .collect()
}

/// Trims to the settings: beyond the last N (big nights aside), then the oldest until under the
/// cap (big nights aside). Returns the files removed.
pub fn trim(c: &mut Career, dir: &std::path::Path) -> Vec<String> {
    let (keep, cap) = settings(c);
    let all = kept(c, dir);
    let mut gone: Vec<String> = Vec::new();
    let ordinary: Vec<&(String, String, u64)> = all.iter().filter(|(id, _, _)| !big(id)).collect();
    if ordinary.len() > keep as usize {
        for (id, _, _) in &ordinary[..ordinary.len() - keep as usize] {
            gone.push(id.clone());
        }
    }
    let mut total: u64 = all.iter().filter(|(id, _, _)| !gone.contains(id)).map(|x| x.2).sum();
    for (id, _, size) in &ordinary {
        if total <= cap * 1024 * 1024 {
            break;
        }
        if !gone.contains(id) {
            gone.push(id.clone());
            total = total.saturating_sub(*size);
        }
    }
    let mut files = Vec::new();
    for id in gone {
        let Some(n) = c.night_mut(&id) else { continue };
        let Some(o) = n.result.as_mut() else { continue };
        if let Some(name) = o.recording.take() {
            let _ = std::fs::remove_file(dir.join(&name));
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
}
