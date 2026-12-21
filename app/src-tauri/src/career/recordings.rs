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

/// A night whose recording someone asked to keep ("Replay later" on the live match page:
/// career/live.rs): kept like a big night
pub const KEEP_MARK: &str = "keepRecording";

fn kept_by_hand(c: &Career, night_id: &str) -> bool {
    c.night(night_id).is_some_and(|n| n.extra.get(KEEP_MARK).and_then(|v| v.as_bool()) == Some(true))
}

/// The other clans' recordings kept by hand, by file name, at the career's level (U-015): a league
/// fixture, a regional cup's or a World Cyber Gathering game goes when the season turns, and its kept
/// recording must not go with it
pub const KEPT_OTHERS: &str = "keptRecordings";

/// The names kept by hand (plain names only: a save from elsewhere could say anything there)
pub fn kept_others(c: &Career) -> Vec<String> {
    c.extra.get(KEPT_OTHERS).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str()).filter(|n| plain_name(n)).map(String::from).collect()).unwrap_or_default()
}

/// Keeps (or lets go of) one of the other clans' recordings by name
pub fn keep_other(c: &mut Career, name: &str, keep: bool) {
    if !plain_name(name) {
        return;
    }
    let mut v = kept_others(c);
    v.retain(|n| n != name);
    if keep {
        v.push(name.to_string());
    }
    if v.is_empty() {
        c.extra.remove(KEPT_OTHERS);
    } else {
        c.extra.insert(KEPT_OTHERS.into(), json!(v));
    }
}

/// Every fixture kept by hand whose recording is in now gets its name kept at the career's level
/// (a fixture kept while it was still being played has no recording yet; trim and the season's
/// turn call this before the fixtures can go)
pub fn note_kept(c: &mut Career) {
    let world = super::regions::world_games(c);
    let names: Vec<String> = c.league.iter().flat_map(|s| s.fixtures.iter()).chain(world.iter().map(|(_, f)| f)).filter(|f| f.keep).filter_map(|f| f.recording.clone()).collect();
    for n in names {
        if !kept_others(c).contains(&n) {
            keep_other(c, &n, true);
        }
    }
}

/// Your own nights' recordings from calendars before this one (K-16: the season's turn cleared the
/// nights, and with them the only names of their files: nothing counted, trimmed or opened them,
/// "always kept" finals included). Each: {id: "<night>@<calendar>", night, name, always, season,
/// year, vs, kind}, oldest first.
pub const PAST: &str = "pastRecordings";

pub fn past(c: &Career) -> Vec<serde_json::Value> {
    c.extra.get(PAST).and_then(|v| v.as_array()).map(|a| a.iter().filter(|e| e["name"].as_str().is_some_and(plain_name) && e["id"].as_str().is_some()).cloned().collect()).unwrap_or_default()
}

fn set_past(c: &mut Career, v: Vec<serde_json::Value>) {
    if v.is_empty() {
        c.extra.remove(PAST);
    } else {
        c.extra.insert(PAST.into(), json!(v));
    }
}

/// Before the nights go (a new season's calendar: calendar::fresh, ladder::next_season), their
/// recordings' names are kept at the career's level, stamped with the season they were played in
pub fn keep_past(c: &mut Career) {
    let cal = super::calendar::calendar(c);
    let mut v = past(c);
    let mut add = vec![];
    for n in c.nights.iter() {
        let Some(name) = n.result.as_ref().and_then(|o| o.recording.clone()).filter(|x| plain_name(x)) else { continue };
        if v.iter().chain(add.iter()).any(|e: &serde_json::Value| e["name"] == json!(name)) {
            continue;
        }
        let always = big(&n.id) || kept_by_hand(c, &n.id);
        add.push(json!({"id": format!("{}@{cal}", n.id), "night": n.id, "name": name, "always": always, "season": c.season, "year": c.year, "vs": n.vs, "kind": n.kind}));
        // (its earlier tries' recordings, a night that stopped and went on: N-03)
        for (k, (p, _)) in n.result.as_ref().map(|o| o.parts.clone()).unwrap_or_default().into_iter().enumerate().filter(|(_, (p, _))| plain_name(p)) {
            add.push(json!({"id": format!("{}@{cal}#p{k}", n.id), "night": n.id, "name": p, "always": always, "season": c.season, "year": c.year, "vs": n.vs, "kind": n.kind, "part": true}));
        }
    }
    if !add.is_empty() {
        v.extend(add);
        set_past(c, v);
    }
}

/// Every recording this career names by file (its nights' and their coach notes' Replay moments,
/// earlier calendars', the league's and the world's fixtures, the ones kept by hand): the career
/// file carries these (bundle.rs), and an imported one may bring only these
pub fn named(c: &Career) -> std::collections::BTreeSet<String> {
    let mut v = std::collections::BTreeSet::new();
    for o in c.nights.iter().filter_map(|n| n.result.as_ref()) {
        v.extend(o.recording.iter().cloned());
        v.extend(o.parts.iter().map(|(p, _)| p.clone()));
        v.extend(o.coach.iter().filter_map(|n| n.replay.as_ref().map(|(name, _)| name.clone())));
    }
    v.extend(past(c).iter().filter_map(|e| e["name"].as_str().map(String::from)));
    v.extend(c.league.iter().flat_map(|s| s.fixtures.iter()).filter_map(|f| f.recording.clone()));
    v.extend(super::regions::world_games(c).into_iter().filter_map(|(_, f)| f.recording));
    v.extend(kept_others(c));
    v.retain(|n| plain_name(n));
    v
}

/// The start of this career's recording names (career-<career id>_..., night::match_id)
fn prefix(c: &Career) -> String {
    let id: String = c.id.chars().map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' }).collect();
    format!("career-{id}_")
}

/// Whether a recording name is one of the other clans' matches on the hidden server: a league
/// fixture, a regional cup's or a World Cyber Gathering game (<career>_f<queue entry>_<try>,
/// season::fixture_match_id; a cup's and the LAN's entries are regions.rs CUP_BASE / LAN_BASE codes)
fn fixture_file(c: &Career, name: &str) -> bool {
    let Some(rest) = name.strip_prefix(&prefix(c)).and_then(|r| r.strip_prefix('f')) else { return false };
    let digits = rest.chars().take_while(|ch| ch.is_ascii_digit()).count();
    digits > 0 && rest[digits..].starts_with('_') && plain_name(name)
}

/// The other clans' match recordings of this career in the folder (league fixtures played on the
/// hidden server; also older tries and seasons nothing names any more): (name, size, modified,
/// kept by hand), oldest first
pub fn others(c: &Career, dir: &std::path::Path) -> Vec<(String, u64, std::time::SystemTime, bool)> {
    let nights: std::collections::HashSet<String> = c.nights.iter().filter_map(|n| n.result.as_ref()?.recording.clone()).collect();
    // (the league's fixtures, and the regional cups' and World Cyber Gathering's games: regions.rs)
    let world = super::regions::world_games(c);
    let mut pinned: std::collections::HashSet<String> = c.league.iter().flat_map(|s| s.fixtures.iter()).chain(world.iter().map(|(_, f)| f)).filter(|f| f.keep).filter_map(|f| f.recording.clone()).collect();
    // (and the ones kept from seasons before: their fixtures are gone)
    pinned.extend(kept_others(c));
    let mut v: Vec<(String, u64, std::time::SystemTime, bool)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if !fixture_file(c, &name) || nights.contains(&name) {
                return None;
            }
            let md = e.metadata().ok().filter(|m| m.is_file())?;
            Some((name.clone(), md.len(), md.modified().ok()?, pinned.contains(&name)))
        })
        .collect();
    v.sort_by(|a, b| a.2.cmp(&b.2).then(a.0.cmp(&b.0)));
    v
}

/// Which of the other clans' recordings go: past the newest `keep` (those kept by hand aside),
/// then the oldest until they fit in what the cap leaves after your own nights. One written in
/// the last hour never goes (it may not be in a fixture yet: tick_season brings it in).
pub fn others_to_trim(all: &[(String, u64, std::time::SystemTime, bool)], keep: u32, room: u64, now: std::time::SystemTime) -> Vec<String> {
    let fresh = |t: &std::time::SystemTime| now.duration_since(*t).map_or(true, |d| d < std::time::Duration::from_secs(3600));
    let ordinary: Vec<&(String, u64, std::time::SystemTime, bool)> = all.iter().filter(|x| !x.3).collect();
    let mut gone: Vec<String> = ordinary.iter().take(ordinary.len().saturating_sub(keep as usize)).filter(|x| !fresh(&x.2)).map(|x| x.0.clone()).collect();
    let mut total: u64 = all.iter().filter(|x| !gone.contains(&x.0)).map(|x| x.1).sum();
    for x in &ordinary {
        if total <= room {
            break;
        }
        if !gone.contains(&x.0) && !fresh(&x.2) {
            gone.push(x.0.clone());
            total = total.saturating_sub(x.1);
        }
    }
    gone
}

/// The career's kept recordings: (night id, file name, size in bytes), oldest first: earlier
/// calendars' (PAST, id "<night>@<calendar>"), then this one's nights
pub fn kept(c: &Career, dir: &std::path::Path) -> Vec<(String, String, u64)> {
    let size = |name: &str| file_in(dir, name).and_then(|f| std::fs::metadata(f).ok()).map(|m| m.len()).unwrap_or(0);
    let mut out: Vec<(String, String, u64)> = past(c).iter().map(|e| (e["id"].as_str().unwrap_or("").to_string(), e["name"].as_str().unwrap_or("").to_string(), size(e["name"].as_str().unwrap_or("")))).collect();
    // (a night that stopped and went on: its earlier tries' recordings count with it, N-03)
    out.extend(c.nights.iter().filter_map(|n| {
        let o = n.result.as_ref()?;
        let name = o.recording.clone()?;
        Some((n.id.clone(), name.clone(), size(&name) + o.parts.iter().map(|(p, _)| size(p)).sum::<u64>()))
    }));
    out
}

/// Always kept: a big night or one kept by hand, this calendar's or an earlier one's
fn always(c: &Career, id: &str) -> bool {
    match past(c).iter().find(|e| e["id"] == json!(id)) {
        Some(e) => e["always"].as_bool().unwrap_or(false),
        None => big(id) || kept_by_hand(c, id),
    }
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
            names.extend(r.parts.iter().map(|(p, _)| p.clone()));
            names.extend(r.coach.iter().filter_map(|n| n.replay.as_ref().map(|(name, _)| name.clone())));
        }
        names.extend(o.league.iter().flat_map(|s| s.fixtures.iter()).filter_map(|f| f.recording.clone()));
        names.extend(super::regions::world_games(o).into_iter().filter_map(|(_, f)| f.recording));
        names.extend(kept_others(o));
        names.extend(past(o).iter().filter_map(|e| e["name"].as_str().map(String::from)));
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

/// What trimming to the settings would let go of: (your nights' ids, the other clans' file names)
fn plan(c: &Career, dir: &std::path::Path) -> (Vec<String>, Vec<String>) {
    let (keep, cap) = settings(c);
    let all: Vec<(String, u64, bool)> = kept(c, dir).into_iter().map(|(id, _, size)| (id.clone(), size, always(c, &id))).collect();
    let gone = to_trim(&all, keep, cap);
    // the other clans' matches: the same "last N", in what the cap leaves after your nights
    let mine: u64 = all.iter().filter(|x| !gone.contains(&x.0)).map(|x| x.1).sum();
    let others_gone = others_to_trim(&others(c, dir), keep, (cap * 1024 * 1024).saturating_sub(mine), std::time::SystemTime::now());
    (gone, others_gone)
}

/// How many recordings new settings would delete now, nothing deleted (Career settings asks
/// first: K-17): (your nights', the league's)
pub fn would_trim(c: &Career, dir: &std::path::Path, keep: u32, cap_mb: u64) -> (usize, usize) {
    let mut t = c.clone();
    set(&mut t, keep, cap_mb);
    note_kept(&mut t);
    let (a, b) = plan(&t, dir);
    (a.len(), b.len())
}

/// A career deleted: its recordings go with it, the ones it names and every other one with its
/// name on (career-<id>_...), except a file another career on this computer still names. (L-14:
/// they stayed, and the next career made that day got the same id and listed them as its own.)
/// Returns how many went.
pub fn release_career(c: &Career, dir: &std::path::Path, root: &std::path::Path) -> usize {
    let elsewhere = named_elsewhere(c, root);
    // (its nights' and their coach notes', earlier calendars', the league's and world's, the kept ones)
    let mut names: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for o in c.nights.iter().filter_map(|n| n.result.as_ref()) {
        names.extend(o.recording.iter().cloned());
        names.extend(o.parts.iter().map(|(p, _)| p.clone()));
        names.extend(o.coach.iter().filter_map(|n| n.replay.as_ref().map(|(name, _)| name.clone())));
    }
    names.extend(past(c).iter().filter_map(|e| e["name"].as_str().map(String::from)));
    names.extend(c.league.iter().flat_map(|s| s.fixtures.iter()).filter_map(|f| f.recording.clone()));
    names.extend(super::regions::world_games(c).into_iter().filter_map(|(_, f)| f.recording));
    names.extend(kept_others(c));
    names.retain(|n| plain_name(n));
    let pre = prefix(c);
    names.extend(std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.starts_with(&pre) && plain_name(n)));
    names.iter().filter(|n| release_known(dir, n, &elsewhere)).count()
}

/// Trims to the settings: beyond the last N (big nights aside), then the oldest until under the
/// cap (big nights aside). Returns the files this career let go of; a file another career on
/// this computer still names stays on disk (R-035).
pub fn trim(c: &mut Career, dir: &std::path::Path) -> Vec<String> {
    note_kept(c);
    // (a kept name whose file isn't there any more is let go)
    let gone_by_hand: Vec<String> = kept_others(c).into_iter().filter(|n| file_in(dir, n).is_none()).collect();
    for n in gone_by_hand {
        keep_other(c, &n, false);
    }
    let (gone, others_gone) = plan(c, dir);
    if gone.is_empty() && others_gone.is_empty() {
        return vec![];
    }
    let elsewhere = named_elsewhere(c, &super::save::root());
    let mut files = Vec::new();
    for name in others_gone {
        if release_known(dir, &name, &elsewhere) {
            if let Some(s) = c.league.as_mut() {
                for f in s.fixtures.iter_mut().filter(|f| f.recording.as_deref() == Some(name.as_str())) {
                    f.recording = None;
                }
            }
            for (code, _) in super::regions::world_games(c).into_iter().filter(|(_, f)| f.recording.as_deref() == Some(name.as_str())) {
                super::regions::edit(c, code, |f| f.recording = None);
            }
            files.push(name);
        }
    }
    // (earlier calendars' nights: their names go from the list)
    let mut past_left = past(c);
    let before = past_left.len();
    past_left.retain(|e| {
        let id = e["id"].as_str().unwrap_or("");
        if !gone.iter().any(|g| g == id) {
            return true;
        }
        let name = e["name"].as_str().unwrap_or("").to_string();
        release_known(dir, &name, &elsewhere);
        files.push(name);
        false
    });
    if past_left.len() != before {
        set_past(c, past_left);
    }
    for id in gone {
        let Some(n) = c.night_mut(&id) else { continue };
        let Some(o) = n.result.as_mut() else { continue };
        if let Some(name) = o.recording.take() {
            release_known(dir, &name, &elsewhere);
            files.push(name);
        }
        for (name, _) in std::mem::take(&mut o.parts) {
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
    fn last_seasons_recordings_stay_the_careers() {
        // (K-16: the season's turn cleared the nights and the only names of their files)
        let dir = std::env::temp_dir().join(format!("ls-rec-past-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut c = super::super::new_career("c-past", "cstrike", 1);
        c.nights.clear();
        for id in ["w1", "w2", "final"] {
            let name = format!("career-c_past_{id}_1.csv");
            std::fs::write(dir.join(&name), vec![b'x'; 1 << 20]).unwrap();
            c.nights.push(super::super::save::Night { id: id.into(), state: "done".into(), result: Some(Outcome { recording: Some(name), ..Default::default() }), ..Default::default() });
        }
        super::super::calendar::fresh(&mut c);
        assert!(c.nights.is_empty());
        assert_eq!(kept(&c, &dir).len(), 3, "still counted");
        assert!(past(&c).iter().any(|e| e["night"] == "final" && e["always"] == true && e["season"] == json!(c.season)));
        // a second turn doesn't count them twice
        super::super::recordings::keep_past(&mut c);
        assert_eq!(past(&c).len(), 3);
        // the cap trims last season's ordinary nights first, never the final
        set(&mut c, 1, 50);
        let gone = trim(&mut c, &dir);
        assert_eq!(gone, vec!["career-c_past_w1_1.csv".to_string()]);
        assert!(!dir.join("career-c_past_w1_1.csv").exists());
        assert_eq!(past(&c).len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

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
