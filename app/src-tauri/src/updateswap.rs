//! A server's update in two parts, so it goes in whole or not at all:
//!
//! 1. Prepared in a copy of the server (.update-stage in its folder): setup and the engine's files
//!    go in there, downloads and compiling included, while the server itself isn't touched and can
//!    go on running. Whatever goes wrong there changes nothing.
//! 2. Swapped in, with the server stopped: only the files the update changed, each written beside
//!    the old one and renamed over it, which takes seconds.
//!
//! Why not change the server and roll back: while setup works for minutes in the server itself, it
//! isn't known which changes are its own and which are the owner's. Here the update's files are
//! known before the first one changes, with what each was and will be.
//!
//! The journal (.update/journal.json, written and flushed before what it says begins):
//! - Stopping: nothing is changed yet.
//! - Swap: `files` are going in, the old ones are in .update/old. Found later (the app closed, the
//!   power went), they're put back: each one that's as the update left it. One someone changed
//!   since is kept. Safe to do again, from any point.
//! - Start: that's settled (the update's in, or put back); only its start is left. (And for a Linux
//!   server, whose copy here this is, its machine's part: setup_api.rs machine_part.)
//! And .update/run: whether it's to run after (it was running, or the last Start or Stop pressed).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const STAGE: &str = ".update-stage";
const WORK: &str = ".update";

/// A file's content (its SHA-256), or None: it isn't there
type Is = Option<String>;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Change {
    pub path: String,
    before: Is,
    after: Is,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Stopping,
    Swap,
    Start,
}

#[derive(Serialize, Deserialize, Debug)]
struct Journal {
    state: State,
    files: Vec<Change>,
}

/// Why a swap didn't go in (nothing is changed, or it was put back)
#[derive(Debug, PartialEq)]
pub enum Why {
    /// this file was changed since the update was prepared
    Edited(String),
    Failed(String),
}

// ---- the tests cut the power here -----------------------------------------------------

#[cfg(test)]
thread_local!(static CUT: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) });
#[cfg(test)]
const POWER_CUT: &str = "the power went";

/// Before everything that changes something on disk (nothing outside the tests)
fn tick() -> std::io::Result<()> {
    #[cfg(test)]
    {
        let left = CUT.with(|c| c.get());
        if let Some(n) = left {
            if n == 0 {
                return Err(std::io::Error::other(POWER_CUT));
            }
            CUT.with(|c| c.set(Some(n - 1)));
        }
    }
    Ok(())
}

// ---- files ----------------------------------------------------------------------------

fn hash(p: &Path) -> std::io::Result<Is> {
    use sha2::Digest;
    match std::fs::read(p) {
        Ok(b) => Ok(Some(sha2::Sha256::digest(&b).iter().map(|b| format!("{b:02x}")).collect())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Where a file is written before it's renamed over its place
fn beside(to: &Path) -> PathBuf {
    let name = to.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    to.with_file_name(format!(".{name}.lsupdate.tmp"))
}

/// Writes a file beside its place, flushed, then renames it over: there whole or not at all, after
/// a power cut too.
fn put_bytes(to: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    tick()?;
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = beside(to);
    crate::sys::retry_in_use(|| {
        // (a new file: never through a link left under that name)
        let _ = std::fs::remove_file(&tmp);
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        // (it keeps who may read and run it)
        if let Ok(m) = std::fs::metadata(to) {
            #[cfg(unix)]
            std::fs::set_permissions(&tmp, m.permissions())?;
            #[cfg(not(unix))]
            let _ = m;
        }
        drop(f);
        crate::sys::rename_over(&tmp, to)
    })?;
    // (the rename itself, on a Mac or Linux)
    #[cfg(unix)]
    if let Some(d) = to.parent() {
        let _ = std::fs::File::open(d).and_then(|f| f.sync_all());
    }
    Ok(())
}

/// Copies a file (put_bytes), which has to be what it should be
fn put(from: &Path, to: &Path, is: &str) -> std::io::Result<()> {
    if hash(from)?.as_deref() != Some(is) {
        return Err(std::io::Error::other(format!("{} isn't what it was", from.display())));
    }
    put_bytes(to, &std::fs::read(from)?)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // (a new program: as runnable as where it came from)
        let x = std::fs::metadata(from)?.permissions().mode() & 0o111;
        let m = std::fs::metadata(to)?.permissions().mode();
        if x & !m != 0 {
            std::fs::set_permissions(to, std::fs::Permissions::from_mode(m | x))?;
        }
    }
    Ok(())
}

fn remove(p: &Path) -> std::io::Result<()> {
    tick()?;
    match crate::sys::retry_in_use(|| std::fs::remove_file(p)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

// ---- preparing --------------------------------------------------------------------------

/// What's in the copy an update is prepared in: the game folder, the server's programs and
/// engine files (and what setup reads beside them). Not logs or recordings.
fn staged(rel: &str, game: &str) -> bool {
    let low = rel.to_lowercase();
    let parts: Vec<&str> = low.split('/').collect();
    let name = parts.last().copied().unwrap_or_default();
    if [".log", ".dem", ".tmp", ".pid", ".part"].iter().any(|x| name.ends_with(x)) {
        return false;
    }
    match parts.as_slice() {
        [_] => !name.starts_with('.'),
        [".valve-engine", ..] | ["valve", "dlls", ..] | ["czero", "botchatter.db"] => true,
        [g, rest @ ..] if *g == game => !(rest.first() == Some(&"logs") || rest.join("/").starts_with("addons/amxmodx/logs/")),
        _ => false,
    }
}

/// Maps, models and sounds: big, and only ever written through setup's record, which breaks the
/// link first (Record::prepare). The rest is really copied.
fn linked(rel: &str) -> bool {
    let low = rel.to_lowercase();
    low.contains("/addons/loner-strike/backup/") || [".bsp", ".wad", ".wav", ".mp3", ".mdl", ".spr", ".tga", ".bmp", ".nav"].iter().any(|x| low.ends_with(x))
}

/// What a file was when it went in the copy: its hash, or for a linked one its size and time
fn mark(p: &Path, rel: &str) -> std::io::Result<String> {
    if linked(rel) {
        let m = std::fs::metadata(p)?;
        let t = m.modified()?.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        return Ok(format!("{} {t}", m.len()));
    }
    Ok(hash(p)?.unwrap_or_default())
}

/// The copy an update is prepared in (`rel` -> what it was, for `changes`)
pub type Before = BTreeMap<String, String>;

/// Whether the server's drive can link files (some, like exFAT ones, copy them instead)
fn links_work(dir: &Path) -> bool {
    let (a, b) = (dir.join(".lsupdate-a.tmp"), dir.join(".lsupdate-b.tmp"));
    let _ = (std::fs::remove_file(&a), std::fs::remove_file(&b));
    let ok = std::fs::OpenOptions::new().write(true).create_new(true).open(&a).and_then(|_| std::fs::hard_link(&a, &b)).is_ok();
    let _ = (std::fs::remove_file(&a), std::fs::remove_file(&b));
    ok
}

/// What an update can take on the server's drive: the copy, the files it replaces kept meanwhile
/// (at most the copied ones again), and what it brings
fn space(dir: &Path, game: &str, links: bool) -> u64 {
    let (mut copied, mut big) = (0, 0);
    for f in crate::archive::walk(dir) {
        let Some(rel) = f.strip_prefix(dir).ok().map(|r| r.to_string_lossy().replace('\\', "/")).filter(|r| staged(r, game)) else { continue };
        let len = std::fs::metadata(&f).map(|m| m.len()).unwrap_or(0);
        if linked(&rel) && !links {
            big += len;
        } else if !linked(&rel) {
            copied += len;
        }
    }
    copied * 2 + big + (200 << 20)
}

/// Not begun on a drive that's too full (one that doesn't say is tried)
fn room(free: Option<u64>, need: u64) -> Result<(), String> {
    match free {
        Some(free) if free < need => Err(crate::i18n::Msg::new("updateswap.disk", "The drive the server is on is too full to update it: that needs about {{need}} MB free, and it has {{free}}. Nothing was changed. Make some room, then press Update now.").arg("need", &(need.div_ceil(1 << 20))).arg("free", &(free >> 20)).en()),
        _ => Ok(()),
    }
}

/// Makes the copy. Nothing of the server's is changed.
pub fn stage(dir: &Path, game: &str) -> Result<Before, String> {
    let to = dir.join(STAGE);
    // (a link under that name goes, never what it leads to)
    let _ = std::fs::remove_dir_all(&to).or_else(|_| std::fs::remove_file(&to));
    no_link(dir, STAGE)?;
    room(crate::backup::free_space(dir), space(dir, game, links_work(dir)))?;
    let copy = || -> std::io::Result<Before> {
        let mut before = Before::new();
        for f in crate::archive::walk(dir) {
            let Ok(rel) = f.strip_prefix(dir) else { continue };
            let rel = rel.to_string_lossy().replace('\\', "/");
            if !staged(&rel, game) {
                continue;
            }
            let dst = to.join(&rel);
            if let Some(d) = dst.parent() {
                std::fs::create_dir_all(d)?;
            }
            // (the server may be running: a file it removes meanwhile isn't there any more)
            let done = if linked(&rel) && std::fs::hard_link(&f, &dst).is_ok() { Ok(()) } else { crate::setup::record::copy2(&f, &dst) };
            match done {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
            }
            before.insert(rel.clone(), mark(&dst, &rel)?);
        }
        Ok(before)
    };
    copy().map_err(|e| {
        let _ = std::fs::remove_dir_all(&to);
        crate::i18n::Msg::new("updateswap.couldntPrepare", "Couldn't prepare the update ({{reason}}), so nothing was changed.").arg("reason", &e).en()
    })
}

/// What the prepared update changes
pub fn changes(dir: &Path, before: &Before) -> Result<Vec<Change>, String> {
    let root = dir.join(STAGE);
    let find = || -> std::io::Result<Vec<Change>> {
        let mut out = Vec::new();
        let mut there = std::collections::BTreeSet::new();
        for f in crate::archive::walk(&root) {
            let Ok(rel) = f.strip_prefix(&root) else { continue };
            let rel = rel.to_string_lossy().replace('\\', "/");
            there.insert(rel.clone());
            if rel.ends_with(".tmp") || before.get(&rel).is_some_and(|b| mark(&f, &rel).is_ok_and(|m| m == *b)) {
                continue;
            }
            // (a linked one has no hash from before: it's what the server has)
            let was = match before.get(&rel) {
                Some(_) if linked(&rel) => hash(&dir.join(&rel))?,
                b => b.cloned(),
            };
            let after = hash(&f)?;
            if was != after {
                out.push(Change { path: rel, before: was, after });
            }
        }
        for (rel, b) in before.iter().filter(|(rel, _)| !there.contains(*rel)) {
            let was = if linked(rel) { hash(&dir.join(rel))? } else { Some(b.clone()) };
            out.push(Change { path: rel.clone(), before: was, after: None });
        }
        Ok(out)
    };
    find().map_err(|e| crate::i18n::Msg::new("updateswap.couldntPrepare", "Couldn't prepare the update ({{reason}}), so nothing was changed.").arg("reason", &e).en())
}

/// What the server, the app and its owner write as they go on (settings, people, which plugins a
/// mode loads): what's there stays when it changed since; anything else that did, and the update
/// is prepared again from it.
fn theirs(path: &str) -> bool {
    let p = path.to_lowercase();
    p.contains("/addons/amxmodx/data/") || ["/addons/amxmodx/configs/users.ini", "/addons/amxmodx/configs/plugins-gamemode.ini", "/addons/amxmodx/configs/plugins-gmaddons.ini", "/banned.cfg", "/listip.cfg", "/lsrcon.cfg", "/loner_start.cfg"].iter().any(|f| p.ends_with(f))
}

/// Whether a file of the server's is a link, or is reached through one: an update never writes there
fn through_link(dir: &Path, path: &str) -> bool {
    let mut p = dir.to_path_buf();
    path.split('/').any(|part| {
        p.push(part);
        std::fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_symlink())
    })
}

fn no_link(dir: &Path, path: &str) -> Result<(), String> {
    if through_link(dir, path) {
        return Err(crate::i18n::Msg::new("updateswap.link", "{{path}} in the server's folder is a link, or in a folder that is one, so the update doesn't write there. Put a folder or file of its own in its place, then press Update now.").arg("path", &path).en());
    }
    Ok(())
}

/// The changes to make now, or the first file changed since the update was prepared
fn still(dir: &Path, changes: &[Change]) -> Result<Vec<Change>, Why> {
    let mut out = Vec::new();
    for c in changes {
        let is = hash(&dir.join(&c.path)).map_err(|e| Why::Failed(in_the_way(&c.path, &e)))?;
        if is == c.after || (is != c.before && theirs(&c.path)) {
            continue;
        }
        no_link(dir, &c.path).map_err(Why::Failed)?;
        if is != c.before {
            return Err(Why::Edited(c.path.clone()));
        }
        out.push(c.clone());
    }
    Ok(out)
}

/// Whether one of the files was changed since the update was prepared (before the server is
/// stopped for it)
pub fn edited(dir: &Path, changes: &[Change]) -> Option<String> {
    match still(dir, changes) {
        Err(Why::Edited(f)) => Some(f),
        _ => None,
    }
}

fn in_the_way(file: &str, e: &std::io::Error) -> String {
    crate::i18n::Msg::new("updateswap.couldntChange", "Couldn't change {{file}} ({{reason}}). Close what has it open, then press Update now.").arg("file", &file).arg("reason", e).en()
}

/// The first of the update's files another program holds (Windows doesn't let it be replaced)
pub fn in_use(dir: &Path, changes: &[Change]) -> Option<String> {
    changes.iter().find(|c| crate::sys::locked(&dir.join(&c.path))).map(|c| c.path.clone())
}

// ---- the journal --------------------------------------------------------------------------

fn journal(dir: &Path) -> PathBuf {
    dir.join(WORK).join("journal.json")
}

fn read(dir: &Path) -> Result<Option<Journal>, String> {
    match std::fs::read(journal(dir)) {
        Ok(b) => serde_json::from_slice(&b).map(Some).map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn write(dir: &Path, j: &Journal) -> std::io::Result<()> {
    put_bytes(&journal(dir), serde_json::to_string(j).unwrap_or_default().as_bytes())
}

/// Whether an update isn't settled yet (or only its start is left)
pub fn pending(dir: &Path) -> bool {
    journal(dir).is_file()
}

/// An update's about to stop the server: whether it's to run after. Never over one that isn't
/// settled.
pub fn begin(dir: &Path, run: bool) -> Result<(), String> {
    if pending(dir) {
        return Err("An earlier update of this server isn't settled yet.".into());
    }
    let w = || -> std::io::Result<()> {
        tick()?;
        let work = dir.join(WORK);
        let _ = std::fs::remove_dir_all(&work).or_else(|_| std::fs::remove_file(&work));
        no_link(dir, WORK).map_err(std::io::Error::other)?;
        want(dir, run)?;
        write(dir, &Journal { state: State::Stopping, files: vec![] })
    };
    w().map_err(|e| crate::i18n::Msg::new("updateswap.couldntPrepare", "Couldn't prepare the update ({{reason}}), so nothing was changed.").arg("reason", &e).en())
}

/// The last Start or Stop pressed
pub fn want(dir: &Path, run: bool) -> std::io::Result<()> {
    put_bytes(&dir.join(WORK).join("run"), if run { b"1" } else { b"0" })
}

fn wanted(dir: &Path) -> bool {
    std::fs::read(dir.join(WORK).join("run")).is_ok_and(|b| b.starts_with(b"1"))
}

pub fn set_state(dir: &Path, state: State) -> Result<(), String> {
    let files = read(dir)?.map(|j| j.files).unwrap_or_default();
    write(dir, &Journal { state, files }).map_err(|e| e.to_string())
}

/// The prepared files go in. An Err: the server is as it was (or, if a file couldn't be put back,
/// `settle` does it later: it isn't started before).
pub fn swap(dir: &Path, changes: &[Change]) -> Result<(), Why> {
    let files = still(dir, changes)?;
    let old = dir.join(WORK).join("old");
    for c in &files {
        if let Some(is) = &c.before {
            put(&dir.join(&c.path), &old.join(&c.path), is).map_err(|e| Why::Failed(in_the_way(&c.path, &e)))?;
        }
    }
    write(dir, &Journal { state: State::Swap, files: files.clone() }).map_err(|e| Why::Failed(in_the_way(WORK, &e)))?;
    for c in &files {
        let to = dir.join(&c.path);
        let r = match &c.after {
            Some(is) => put(&dir.join(STAGE).join(&c.path), &to, is),
            None => remove(&to),
        };
        if let Err(e) = r {
            let why = in_the_way(&c.path, &e);
            return Err(Why::Failed(match put_back(dir, &files) {
                Ok(()) => why,
                Err(worse) => format!("{why} {worse}"),
            }));
        }
    }
    set_state(dir, State::Start).map_err(Why::Failed)
}

/// The files of a swap as they were: each one that's as the update left it.
fn put_back(dir: &Path, files: &[Change]) -> Result<(), String> {
    let old = dir.join(WORK).join("old");
    let mut failed = None;
    for c in files.iter().rev() {
        let to = dir.join(&c.path);
        // (one being written when it was cut off)
        if !through_link(dir, &c.path) {
            let _ = std::fs::remove_file(beside(&to));
        }
        let r = hash(&to).and_then(|is| {
            if is != c.after {
                // as it was already, or someone changed it since: kept
                return Ok(());
            }
            no_link(dir, &c.path).map_err(std::io::Error::other)?;
            match &c.before {
                Some(b) => put(&old.join(&c.path), &to, b),
                None => remove(&to),
            }
        });
        if let Err(e) = r {
            failed.get_or_insert(crate::i18n::Msg::new("updateswap.couldntPutBack", "An update of this server didn't finish, and {{file}} couldn't be put back as it was ({{reason}}). Close what has it open, then start the server.").arg("file", &c.path).arg("reason", &e).en());
        }
    }
    match failed {
        Some(why) => Err(why),
        None => set_state(dir, State::Start),
    }
}

/// An update that didn't finish is settled: what it changed is put back. Some: whether the server
/// is to run (then `finish`); None: there's none. An Err: not yet (the server mustn't start).
/// A Linux server's swap whose machine part didn't finish (`machine_begin` without `machine_end`:
/// the app closed, the power went) is put back here too, as its machine puts its own part back.
pub fn settle(dir: &Path) -> Result<Option<bool>, String> {
    let Some(j) = read(dir)? else { return Ok(None) };
    match j.state {
        State::Stopping => set_state(dir, State::Start)?,
        State::Swap => put_back(dir, &j.files)?,
        State::Start if machine_pending(dir) => machine_undo(dir)?,
        State::Start => {}
    }
    Ok(Some(wanted(dir)))
}

fn machine_mark(dir: &Path) -> PathBuf {
    dir.join(WORK).join("machine")
}

/// A Linux server: its machine's part of a swapped update begins (the machine is marked first,
/// remote::update_hold). Until machine_end, the swap here isn't final either.
pub fn machine_begin(dir: &Path) -> Result<(), String> {
    put_bytes(&machine_mark(dir), b"1").map_err(|e| e.to_string())
}

/// Whether a machine part began and didn't end
pub fn machine_pending(dir: &Path) -> bool {
    machine_mark(dir).is_file()
}

/// The machine's part went in: the swap here stays
pub fn machine_end(dir: &Path) {
    let _ = remove(&machine_mark(dir));
}

/// The machine's part didn't go in: the swap here is put back, so this copy is the last good version
/// again, which is then sent to the machine (setup_api::send_back_owed). Files sent meanwhile are written back
/// as they were, newly (the upload record sees them as changed, so the next sync checks them).
pub fn machine_undo(dir: &Path) -> Result<(), String> {
    let files = read(dir)?.map(|j| j.files).unwrap_or_default();
    put_back(dir, &files)?;
    machine_end(dir);
    Ok(())
}

/// A copy an update was being prepared in goes (it didn't get further, or the app closed). Nothing
/// while one isn't settled.
pub fn clean(dir: &Path) {
    if !pending(dir) {
        for d in [STAGE, WORK] {
            let _ = std::fs::remove_dir_all(dir.join(d));
        }
    }
}

/// All done: the journal goes first (what's kept is only of use with it).
pub fn finish(dir: &Path) {
    if remove(&journal(dir)).is_ok() {
        clean(dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD: &[(&str, &str)] = &[
        ("hlds.exe", "engine"), ("swds.dll", "old engine"), ("cstrike/addons/metamod/dlls/metamod.dll", "old"), ("cstrike/dlls/mp.dll", "old"), ("cstrike/addons/amxmodx/configs/gone.cfg", "old"),
        ("cstrike/addons/loner-strike/record.json", "{\"old\":1}"), ("cstrike/addons/amxmodx/configs/weapons.ini", "old"), ("cstrike/motd.txt", "old"), ("cstrike/models/x.mdl", "old model"),
        ("cstrike/addons/amxmodx/data/gamemodes/global.cfg", "old"),
    ];
    const NEW: &[(&str, &str)] = &[
        ("hlds.exe", "engine"), ("swds.dll", "new engine"), ("cstrike/addons/metamod/dlls/metamod.dll", "new"), ("cstrike/dlls/mp.dll", "new"), ("cstrike/addons/amxmodx/plugins/added.amxx", "new"),
        ("cstrike/addons/loner-strike/record.json", "{\"new\":1}"), ("cstrike/addons/amxmodx/configs/weapons.ini", "old"), ("cstrike/motd.txt", "new"), ("cstrike/models/x.mdl", "new model"),
        ("cstrike/addons/amxmodx/data/gamemodes/global.cfg", "old"),
    ];

    fn put_text(d: &Path, f: &str, t: &str) {
        let p = d.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        // (a new file, as an editor saves one: never through a link)
        let _ = std::fs::remove_file(&p);
        std::fs::write(p, t).unwrap();
    }

    fn text(d: &Path, f: &str) -> Option<String> {
        std::fs::read_to_string(d.join(f)).ok()
    }

    /// The server as OLD or NEW has it, every file of both
    fn is(d: &Path, want: &[(&str, &str)]) -> bool {
        let all: std::collections::BTreeSet<&str> = OLD.iter().chain(NEW).map(|(f, _)| *f).collect();
        all.into_iter().all(|f| text(d, f).as_deref() == want.iter().find(|(x, _)| *x == f).map(|(_, t)| *t))
    }

    fn server(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ls-swap-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for (f, t) in OLD {
            put_text(&d, f, t);
        }
        d
    }

    /// Prepares NEW in the copy, as setup would
    fn prepare(d: &Path) -> Vec<Change> {
        let before = stage(d, "cstrike").unwrap();
        let s = d.join(STAGE);
        for (f, _) in OLD.iter().filter(|(f, _)| !NEW.iter().any(|(n, _)| n == f)) {
            std::fs::remove_file(s.join(f)).unwrap();
        }
        for (f, t) in NEW {
            put_text(&s, f, t);
        }
        assert!(is(d, OLD), "the server itself isn't touched");
        changes(d, &before).unwrap()
    }

    fn cut(n: Option<usize>) {
        CUT.with(|c| c.set(n));
    }

    #[test]
    fn an_update_goes_in() {
        let d = server("in");
        let c = prepare(&d);
        let mut paths: Vec<&str> = c.iter().map(|c| c.path.as_str()).collect();
        paths.sort();
        assert_eq!(paths, ["cstrike/addons/amxmodx/configs/gone.cfg", "cstrike/addons/amxmodx/plugins/added.amxx", "cstrike/addons/loner-strike/record.json", "cstrike/addons/metamod/dlls/metamod.dll", "cstrike/dlls/mp.dll", "cstrike/models/x.mdl", "cstrike/motd.txt", "swds.dll"]);
        begin(&d, true).unwrap();
        assert!(begin(&d, true).is_err(), "never over one that isn't settled");
        swap(&d, &c).unwrap();
        assert!(is(&d, NEW));
        assert_eq!(settle(&d), Ok(Some(true)), "in: only its start is left");
        assert!(is(&d, NEW));
        finish(&d);
        assert_eq!(settle(&d), Ok(None));
        assert!(is(&d, NEW) && !d.join(STAGE).exists() && !d.join(WORK).exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// 2.0: a Linux server's copy here, swapped, while its machine's part runs. The app closes (or
    /// the part fails): settling puts this copy back too, as the machine puts its own back. Made
    /// final (machine_end): the swap stays.
    #[test]
    fn a_machine_part_that_didnt_finish_puts_this_copy_back() {
        for how in ["closed", "failed", "final"] {
            let d = server(&format!("machine-{how}"));
            let c = prepare(&d);
            begin(&d, true).unwrap();
            swap(&d, &c).unwrap();
            machine_begin(&d).unwrap();
            assert!(is(&d, NEW) && machine_pending(&d));
            match how {
                // (the app closed: the next settle finds the mark)
                "closed" => assert_eq!(settle(&d), Ok(Some(true))),
                "failed" => machine_undo(&d).unwrap(),
                _ => {
                    machine_end(&d);
                    assert_eq!(settle(&d), Ok(Some(true)));
                }
            }
            assert!(!machine_pending(&d), "{how}");
            assert!(is(&d, if how == "final" { NEW } else { OLD }), "{how}");
            finish(&d);
            assert!(is(&d, if how == "final" { NEW } else { OLD }) && !d.join(WORK).exists(), "{how}");
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    /// The power goes before every single thing an update does, and again during putting it back:
    /// the server is always whole (the old one or the new one) once that's settled, and it's known
    /// whether it was running
    #[test]
    fn a_power_cut_at_any_point() {
        let d = server("cut");
        let (mut n, mut back, mut went_in) = (0, 0, 0);
        loop {
            let c = prepare(&d);
            cut(Some(n));
            let done = begin(&d, true).is_ok() && swap(&d, &c).is_ok();
            let all = CUT.with(|c| c.get()) != Some(0);
            cut(None);
            let begun = pending(&d);
            // putting it back is cut off too, at every point
            for m in 0.. {
                cut(Some(m));
                let r = settle(&d);
                cut(None);
                if r.is_ok() {
                    break;
                }
                assert!(m < 100);
            }
            let run = settle(&d).unwrap();
            assert_eq!(run, begun.then_some(true), "cut at {n}: whether it was running");
            assert_eq!(settle(&d).unwrap(), run, "safe to do again");
            if is(&d, NEW) {
                went_in += 1;
            } else {
                assert!(is(&d, OLD), "cut at {n}: half updated");
                back += 1;
            }
            finish(&d);
            if done && all {
                break;
            }
            for (f, _) in NEW {
                let _ = std::fs::remove_file(d.join(f));
            }
            for (f, t) in OLD {
                put_text(&d, f, t);
            }
            n += 1;
            assert!(n < 200);
        }
        assert!(back > 10 && went_in > 0, "{back} put back, {went_in} in");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The only good copy outlives a second update: one that isn't settled stops it
    #[test]
    fn a_second_update_never_loses_the_good_copy() {
        let d = server("second");
        let c = prepare(&d);
        begin(&d, true).unwrap();
        cut(Some(13));
        assert!(swap(&d, &c).is_err());
        cut(None);
        assert!(!is(&d, OLD) && !is(&d, NEW), "cut off in the middle");
        assert!(begin(&d, false).is_err());
        // (the file being written then was left behind)
        put_text(&d, "cstrike/dlls/.mp.dll.lsupdate.tmp", "half");
        assert!(!is(&d, OLD));
        assert_eq!(settle(&d), Ok(Some(true)));
        assert!(is(&d, OLD) && !d.join("cstrike/dlls/.mp.dll.lsupdate.tmp").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// What people changed meanwhile is kept, whether the update goes in or is put back
    #[test]
    fn edits_meanwhile_are_kept() {
        let d = server("edits");
        // while it's prepared: one the update doesn't change, and settings
        let c = prepare(&d);
        put_text(&d, "cstrike/addons/amxmodx/configs/weapons.ini", "mine");
        put_text(&d, "cstrike/addons/amxmodx/data/gamemodes/global.cfg", "mine");
        assert_eq!(edited(&d, &c), None);
        // one the update does change: it's prepared again from it
        put_text(&d, "cstrike/motd.txt", "mine");
        assert_eq!(edited(&d, &c).as_deref(), Some("cstrike/motd.txt"));
        begin(&d, true).unwrap();
        assert_eq!(swap(&d, &c), Err(Why::Edited("cstrike/motd.txt".into())));
        assert_eq!(text(&d, "swds.dll").as_deref(), Some("old engine"), "nothing changed");
        settle(&d).unwrap();
        finish(&d);
        put_text(&d, "cstrike/motd.txt", "old");
        // cut off in the middle, then edited, then put back: the edits stay
        put_text(&d, "cstrike/addons/amxmodx/configs/weapons.ini", "old");
        put_text(&d, "cstrike/addons/amxmodx/data/gamemodes/global.cfg", "old");
        let c = prepare(&d);
        begin(&d, true).unwrap();
        // (every old file kept, the journal, then all but the last one in)
        cut(Some(c.len() - 1 + 1 + c.len() - 1));
        assert!(swap(&d, &c).is_err());
        cut(None);
        for f in ["cstrike/addons/amxmodx/configs/weapons.ini", "cstrike/motd.txt"] {
            put_text(&d, f, "mine");
        }
        settle(&d).unwrap();
        for f in ["cstrike/addons/amxmodx/configs/weapons.ini", "cstrike/motd.txt"] {
            assert_eq!(text(&d, f).as_deref(), Some("mine"), "{f}");
        }
        for f in ["swds.dll", "cstrike/addons/metamod/dlls/metamod.dll", "cstrike/addons/loner-strike/record.json"] {
            assert_eq!(text(&d, f).as_deref(), OLD.iter().find(|(x, _)| *x == f).map(|(_, t)| *t), "{f}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// It isn't begun on a drive without room for it
    #[test]
    fn a_full_drive() {
        let d = server("full");
        std::fs::write(d.join("cstrike/addons/big.bin"), vec![0; 1 << 20]).unwrap();
        std::fs::write(d.join("cstrike/models/big.mdl"), vec![0; 3 << 20]).unwrap();
        std::fs::write(d.join("cstrike/big.log"), vec![0; 1 << 20]).unwrap();
        // (copied and kept; a linked one counts only where links don't work; a log isn't copied)
        let (with, without) = (space(&d, "cstrike", true), space(&d, "cstrike", false));
        assert!((202 << 20..203 << 20).contains(&with) && (205 << 20..206 << 20).contains(&without), "{with} {without}");
        assert!(room(Some(with), with).is_ok() && room(None, with).is_ok());
        let why = room(Some(50 << 20), with).unwrap_err();
        assert!(why.contains("203 MB") && why.contains("it has 50"), "{why}");
        let _ = links_work(&d);
        assert!(std::fs::read_dir(&d).unwrap().flatten().all(|f| !f.file_name().to_string_lossy().contains("lsupdate-")));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A link in the server's folder never sends an update's files anywhere else
    #[cfg(unix)]
    #[test]
    fn links_are_never_written_through() {
        use std::os::unix::fs::symlink;
        let d = server("links");
        let out = d.with_extension("outside");
        let _ = std::fs::remove_dir_all(&out);
        for f in ["mp.dll", "swds.dll"] {
            put_text(&out, f, "old");
        }
        let untouched = || text(&out, "mp.dll").as_deref() == Some("old") && text(&out, "swds.dll").as_deref() == Some("old") && std::fs::read_dir(&out).unwrap().count() == 2;
        // a folder replaced by one once the update is prepared: refused, nothing changed
        let c = prepare(&d);
        std::fs::remove_dir_all(d.join("cstrike/dlls")).unwrap();
        symlink(&out, d.join("cstrike/dlls")).unwrap();
        begin(&d, true).unwrap();
        assert!(matches!(swap(&d, &c), Err(Why::Failed(why)) if why.contains("cstrike/dlls/mp.dll")));
        assert!(untouched());
        assert_eq!(text(&d, "swds.dll").as_deref(), Some("old engine"));
        settle(&d).unwrap();
        finish(&d);
        // ... in the middle of it: not put back through it either, so not settled until it's gone
        std::fs::remove_file(d.join("cstrike/dlls")).unwrap();
        put_text(&d, "cstrike/dlls/mp.dll", "old");
        let c = prepare(&d);
        begin(&d, true).unwrap();
        cut(Some(c.len() - 1 + 1 + c.len() - 1));
        assert!(swap(&d, &c).is_err());
        cut(None);
        std::fs::rename(d.join("cstrike/dlls"), d.join("aside")).unwrap();
        put_text(&out, "mp.dll", "new");
        symlink(&out, d.join("cstrike/dlls")).unwrap();
        assert!(settle(&d).is_err() && text(&out, "mp.dll").as_deref() == Some("new"));
        std::fs::remove_file(d.join("cstrike/dlls")).unwrap();
        std::fs::rename(d.join("aside"), d.join("cstrike/dlls")).unwrap();
        assert_eq!(settle(&d), Ok(Some(true)));
        assert!(is(&d, OLD));
        finish(&d);
        // ... under the names of the copy, the journal's folder or a temporary file
        put_text(&out, "mp.dll", "old");
        for l in [STAGE, WORK, "cstrike/dlls/.mp.dll.lsupdate.tmp"] {
            let _ = std::fs::remove_dir_all(d.join(l));
            symlink(if l.ends_with(".tmp") { out.join("mp.dll") } else { out.clone() }, d.join(l)).unwrap();
        }
        let c = prepare(&d);
        begin(&d, true).unwrap();
        swap(&d, &c).unwrap();
        assert!(is(&d, NEW) && untouched());
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_dir_all(&out);
    }

    /// The last Start or Stop is the one that counts, after a restart of the app too
    #[test]
    fn the_last_wish_is_kept() {
        let d = server("wish");
        begin(&d, true).unwrap();
        want(&d, false).unwrap();
        assert_eq!(settle(&d), Ok(Some(false)));
        want(&d, true).unwrap();
        assert_eq!(settle(&d), Ok(Some(true)));
        finish(&d);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A library another program holds: found before anything changes, waited for when it's let
    /// go in time, else everything is put back
    #[cfg(windows)]
    #[test]
    fn a_held_library() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = server("held");
        let c = prepare(&d);
        let dll = d.join("cstrike/dlls/mp.dll");
        let hold = || std::fs::OpenOptions::new().read(true).share_mode(1).open(&dll).unwrap();
        assert_eq!(in_use(&d, &c), None);
        let held = hold();
        assert_eq!(in_use(&d, &c).as_deref(), Some("cstrike/dlls/mp.dll"));
        begin(&d, true).unwrap();
        assert!(matches!(swap(&d, &c), Err(Why::Failed(why)) if why.contains("mp.dll")));
        drop(held);
        assert!(is(&d, OLD));
        assert_eq!(settle(&d), Ok(Some(true)));
        finish(&d);
        let c = prepare(&d);
        begin(&d, true).unwrap();
        let held = hold();
        let t = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(800));
            drop(held);
        });
        swap(&d, &c).unwrap();
        t.join().unwrap();
        assert!(is(&d, NEW));
        let _ = std::fs::remove_dir_all(&d);
    }
}
