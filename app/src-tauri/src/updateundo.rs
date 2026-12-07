//! What a server's update changes on this computer, kept aside while it goes in, so one that
//! fails part way (a file another program holds) puts the server back as it was instead of
//! leaving it half updated. In the server's folder (.update-undo, never uploaded): the copies,
//! and `ready` once they're all there. Still there at a start: the app closed during an update,
//! and it's put back then.
//!
//! Kept: the server's programs and libraries, and what's in the game folder's root, dlls and
//! addons. Not what the server or the app write meanwhile (data, logs, bans, users.ini), nor
//! maps, models and sounds: the files an update adds there are known from setup's record.

use crate::setup::record::{copy2, inside, Record};
use std::path::{Path, PathBuf};

const DIR: &str = ".update-undo";

fn kept(dir: &Path) -> PathBuf {
    dir.join(DIR).join("files")
}

fn ready(dir: &Path) -> PathBuf {
    dir.join(DIR).join("ready")
}

/// Whether a file of the server's folder (`rel`) is one an update may change
fn covered(rel: &Path, game: &str) -> bool {
    let p = rel.to_string_lossy().replace('\\', "/").to_lowercase();
    let parts: Vec<&str> = p.split('/').collect();
    let name = parts.last().copied().unwrap_or_default();
    if name.starts_with('.') || [".log", ".pid", ".tmp", ".dem", ".wad", ".bsp"].iter().any(|x| name.ends_with(x)) {
        return false;
    }
    match parts.as_slice() {
        [_] => true,
        ["valve", "dlls", _, ..] => true,
        [g, _] if *g == game => !matches!(name, "banned.cfg" | "listip.cfg" | "lsrcon.cfg"),
        [g, "dlls", ..] if *g == game => true,
        [g, "addons", rest @ ..] if *g == game => {
            let rest = rest.join("/");
            !["amxmodx/data/", "amxmodx/logs/", "loner-strike/backup/"].iter().any(|d| rest.starts_with(d)) && rest != "amxmodx/configs/users.ini"
        }
        _ => false,
    }
}

fn files(dir: &Path, game: &str) -> Vec<PathBuf> {
    crate::archive::walk(dir).into_iter().filter_map(|f| f.strip_prefix(dir).ok().map(Path::to_path_buf)).filter(|rel| covered(rel, game)).collect()
}

/// The first of a server's programs and libraries another program holds (Windows doesn't let
/// them be replaced then), if any
pub fn in_use(dir: &Path, game: &str) -> Option<PathBuf> {
    files(dir, game).into_iter().find(|rel| {
        let ext = rel.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        matches!(ext.as_str(), "dll" | "exe" | "so") && crate::sys::locked(&dir.join(rel))
    })
}

/// Keeps what an update may change. An Err changed nothing.
pub fn keep(dir: &Path, game: &str) -> Result<(), String> {
    forget(dir);
    let copy = || -> std::io::Result<()> {
        let to = kept(dir);
        for rel in files(dir, game) {
            let dst = to.join(&rel);
            if let Some(d) = dst.parent() {
                std::fs::create_dir_all(d)?;
            }
            copy2(&dir.join(&rel), &dst)?;
        }
        std::fs::create_dir_all(dir.join(DIR))?;
        crate::sys::write_atomic(&ready(dir), b"1\n")
    };
    copy().map_err(|e| {
        forget(dir);
        crate::i18n::Msg::new("updateundo.couldntKeep", "Couldn't keep a copy of the server's files before updating it ({{reason}}), so nothing was changed.").arg("reason", &e).en()
    })
}

/// Whether an update was going in and neither finished nor was put back
pub fn unfinished(dir: &Path) -> bool {
    ready(dir).is_file()
}

/// The copies go: the update is in (or nothing needs putting back any more)
pub fn forget(dir: &Path) {
    // (`ready` first: a half deleted copy is never put back)
    let _ = crate::sys::retry_in_use(|| std::fs::remove_file(ready(dir)));
    let _ = std::fs::remove_dir_all(dir.join(DIR));
}

fn same(a: &Path, b: &Path) -> bool {
    let len = |p: &Path| std::fs::metadata(p).map(|m| m.len()).ok();
    len(a).is_some() && len(a) == len(b) && matches!((std::fs::read(a), std::fs::read(b)), (Ok(x), Ok(y)) if x == y)
}

/// Puts the server back as it was before the update. An Err says which file couldn't be: the
/// copies stay, and it's tried again at the next start.
pub fn put_back(dir: &Path, game: &str) -> Result<(), String> {
    if !unfinished(dir) {
        return Ok(());
    }
    let from = kept(dir);
    let gdir = dir.join(game);
    // what this update added: in setup's record now, not before (read before it's put back)
    let (old, new) = (Record::open(&from.join(game)), Record::open(&gdir));
    let added: Vec<(String, Option<String>)> = new.data.files.iter().filter(|(rel, _)| !old.data.files.contains_key(*rel)).map(|(rel, f)| (rel.clone(), f.backup.clone())).collect();
    let mut failed = None;
    for f in crate::archive::walk(&from) {
        let Ok(rel) = f.strip_prefix(&from) else { continue };
        let dst = dir.join(rel);
        if same(&f, &dst) {
            continue;
        }
        if let Some(d) = dst.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if let Err(e) = copy2(&f, &dst) {
            failed.get_or_insert((rel.display().to_string(), e));
        }
    }
    if let Some((file, e)) = failed {
        return Err(crate::i18n::Msg::new("updateundo.couldntPutBack", "Couldn't put {{file}} back as it was ({{reason}}). It's tried again when the server next starts.").arg("file", &file).arg("reason", &e).en());
    }
    for (rel, backup) in added {
        let Some(full) = inside(&gdir, &rel) else { continue };
        if from.join(game).join(&rel).exists() {
            continue;
        }
        // (one that was there before setup touched it: the copy setup made of it)
        match backup.and_then(|b| inside(&new.dir, &b)).filter(|b| b.is_file()) {
            Some(b) => {
                let _ = copy2(&b, &full);
            }
            None => {
                let _ = std::fs::remove_file(&full);
            }
        }
    }
    forget(dir);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ls-undo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for (f, t) in [
            ("hlds.exe", "engine"), ("swds.dll", "engine"), ("cstrike/addons/metamod/dlls/metamod.dll", "old"), ("cstrike/dlls/mp.dll", "old"), ("cstrike/addons/metamod/plugins.ini", "old"),
            ("cstrike/addons/amxmodx/data/gamemodes/admins.json", "old"), ("cstrike/addons/amxmodx/configs/users.ini", "old"), ("cstrike/maps/de_x.bsp", "map"), ("cstrike/banned.cfg", "old"),
        ] {
            put(&d, f, t);
        }
        record(&d, &["addons/metamod/dlls/metamod.dll"]);
        d
    }

    fn put(d: &Path, f: &str, t: &str) {
        let p = d.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, t).unwrap();
    }

    fn text(d: &Path, f: &str) -> String {
        std::fs::read_to_string(d.join(f)).unwrap_or_default()
    }

    fn record(d: &Path, files: &[&str]) {
        let files: serde_json::Map<String, serde_json::Value> = files.iter().map(|f| (f.to_string(), serde_json::json!({"components": ["foundation"]}))).collect();
        put(d, "cstrike/addons/loner-strike/record.json", &serde_json::json!({"files": files, "components": {"foundation": {"version": files.len().to_string()}}}).to_string());
    }

    #[test]
    fn a_failed_update_is_put_back() {
        let d = server("back");
        keep(&d, "cstrike").unwrap();
        assert!(unfinished(&d));
        // the update goes part way: files changed, one added, its record saved
        for f in ["cstrike/addons/metamod/dlls/metamod.dll", "cstrike/dlls/mp.dll", "swds.dll"] {
            put(&d, f, "new");
        }
        std::fs::remove_file(d.join("cstrike/addons/metamod/plugins.ini")).unwrap();
        put(&d, "cstrike/models/added.mdl", "new");
        put(&d, "cstrike/models/mine.mdl", "the owner's");
        record(&d, &["addons/metamod/dlls/metamod.dll", "models/added.mdl"]);
        // ... and the app saved settings meanwhile
        for f in ["cstrike/addons/amxmodx/data/gamemodes/admins.json", "cstrike/addons/amxmodx/configs/users.ini", "cstrike/banned.cfg"] {
            put(&d, f, "meanwhile");
        }
        put_back(&d, "cstrike").unwrap();
        for f in ["cstrike/addons/metamod/dlls/metamod.dll", "cstrike/dlls/mp.dll", "cstrike/addons/metamod/plugins.ini"] {
            assert_eq!(text(&d, f), "old", "{f}");
        }
        assert_eq!(text(&d, "swds.dll"), "engine");
        assert!(!d.join("cstrike/models/added.mdl").exists() && text(&d, "cstrike/models/mine.mdl") == "the owner's" && text(&d, "cstrike/maps/de_x.bsp") == "map");
        for f in ["cstrike/addons/amxmodx/data/gamemodes/admins.json", "cstrike/addons/amxmodx/configs/users.ini", "cstrike/banned.cfg"] {
            assert_eq!(text(&d, f), "meanwhile", "{f}");
        }
        // the update isn't marked as done: the record is the old one, so it's offered again
        assert_eq!(Record::open(&d.join("cstrike")).data.components["foundation"]["version"], "1");
        assert!(!unfinished(&d) && !d.join(DIR).exists());
        // nothing kept: nothing is put back
        put(&d, "swds.dll", "new");
        put_back(&d, "cstrike").unwrap();
        assert_eq!(text(&d, "swds.dll"), "new");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_finished_update_stays() {
        let d = server("done");
        keep(&d, "cstrike").unwrap();
        put(&d, "swds.dll", "new");
        forget(&d);
        put_back(&d, "cstrike").unwrap();
        assert_eq!(text(&d, "swds.dll"), "new");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A library held the way a running server holds it: found, and free again once it's let go
    #[cfg(windows)]
    #[test]
    fn a_held_library_is_found() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = server("held");
        assert_eq!(in_use(&d, "cstrike"), None);
        let dll = d.join("cstrike/addons/metamod/dlls/metamod.dll");
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&dll).unwrap();
        assert!(in_use(&d, "cstrike").unwrap().ends_with("metamod.dll"));
        // freed while it's being written: the write waits for it
        let t = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(800));
            drop(held);
        });
        copy2(&d.join("hlds.exe"), &dll).unwrap();
        t.join().unwrap();
        assert_eq!(text(&d, "cstrike/addons/metamod/dlls/metamod.dll"), "engine");
        // not freed: an error, and the file as it was
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&dll).unwrap();
        assert!(copy2(&d.join("cstrike/dlls/mp.dll"), &dll).is_err());
        drop(held);
        assert_eq!(text(&d, "cstrike/addons/metamod/dlls/metamod.dll"), "engine");
        let _ = std::fs::remove_dir_all(&d);
    }
}
