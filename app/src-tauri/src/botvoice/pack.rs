//! The voice pack on this computer: downloaded once (checked by sha256) into the app's folder, and put
//! into each game hosted here (addons/amxmodx/data/gm_botvoice) before its bots talk.
//!
//! The pack: voices.ini, lines.ini, retired.ini, <voice>/<line>.lsv (the made-ahead lines as the game's
//! voice packets), <voice>/voice.spk (the voice's fingerprint, for live lines), preview/<voice>.ogg.
//! Every voice in it is invented (Qwen3-TTS voice design, blended and baked): none is a real person's.
//!
//! A game's own files stay: assigned.ini (each bot's voice for good) and the plugin's live/ clips.
//! Where it comes from: a build that carries it (resources/botvoice/gm_botvoice-<version>.zip, the app's own
//! resources) unpacks that; otherwise it's downloaded from the mirror (PACK.url).
//! Testing: LONER_STRIKE_VOICE_PACK names a local pack folder (with voices.ini) or .zip.

use std::path::{Path, PathBuf};

pub struct PackFile {
    /// the pack's version: the folder it unpacks to and the mark a game gets
    pub version: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
    pub bytes: u64,
    pub voices: u32,
}

/// Not uploaded yet: offered only with a local test pack (LONER_STRIKE_VOICE_PACK)
pub const NOT_UPLOADED: &str = "";

/// The pack this version of the app uses (made by experiments/bot-voice/cast/pack.py)
pub const PACK: PackFile = PackFile {
    version: "1",
    url: "https://dl.lonerstrike.com/voices/gm_botvoice-1.zip",
    sha256: "79c81c372e23a8fe8b46bcff10f8bb7120b80d7e70eb54e8f2d0bc6db1a1d6a2",
    bytes: 52_994_755,
    voices: 245,
};

static RES: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// The app's resources folder (main.rs, at start)
pub fn init(res: PathBuf) {
    let _ = RES.set(res);
}

/// The app's resources folder, once main.rs said
pub fn res() -> Option<PathBuf> {
    RES.get().cloned()
}

/// The pack this build carries, when it does
fn bundled() -> Option<PathBuf> {
    let name = format!("gm_botvoice-{}.zip", PACK.version);
    let mut places: Vec<PathBuf> = RES.get().map(|r| vec![r.join("botvoice").join(&name)]).unwrap_or_default();
    if cfg!(debug_assertions) {
        places.push(crate::setup::repo_root().join("app/src-tauri/resources/botvoice").join(&name));
    }
    places.into_iter().find(|p| p.is_file())
}

/// <app folder>/bot-voices (Local AppData on Windows)
pub fn dir() -> PathBuf {
    crate::localdata::dir("bot-voices")
}

/// A test build's own pack (a folder with voices.ini, or a .zip)
fn local_test() -> Option<PathBuf> {
    std::env::var_os("LONER_STRIKE_VOICE_PACK").map(PathBuf::from).filter(|p| p.join("voices.ini").is_file() || p.extension().is_some_and(|x| x.eq_ignore_ascii_case("zip")) && p.is_file())
}

/// It can be had: on the mirror, or a test build's local pack
pub fn offered() -> bool {
    PACK.url != NOT_UPLOADED || local_test().is_some() || bundled().is_some()
}

fn version() -> String {
    if PACK.url == NOT_UPLOADED && bundled().is_none() && local_test().is_some() {
        "test".into()
    } else {
        PACK.version.into()
    }
}

/// The unpacked pack: <dir>/pack-<version>/gm_botvoice (or a test build's folder as it is)
pub fn folder() -> PathBuf {
    if let Some(p) = local_test().filter(|p| p.is_dir()) {
        return p;
    }
    dir().join(format!("pack-{}", version())).join("gm_botvoice")
}

/// Here and whole (its "complete" mark is written last)
pub fn here() -> bool {
    let f = folder();
    f.join("voices.ini").is_file() && (local_test().is_some_and(|p| p.is_dir()) || f.join("complete").is_file())
}

/// Voices in the pack that's here
pub fn voices() -> usize {
    if !here() {
        return 0;
    }
    super::cast(&folder()).len()
}

/// Downloads and unpacks it (`progress`: bytes so far); older packs go.
pub fn fetch(progress: &dyn Fn(u64)) -> Result<(), String> {
    if here() {
        return Ok(());
    }
    let ver = version();
    let root = dir();
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let zip = match bundled().or_else(local_test) {
        Some(p) => p,
        None => {
            if PACK.url == NOT_UPLOADED {
                return Err("the voice pack isn't available yet".into());
            }
            let z = root.join(format!("gm_botvoice-{ver}.zip"));
            crate::smartchat::runtime::download(PACK.url, PACK.sha256, &z, "the bot voice pack", progress)?;
            z
        }
    };
    let tmp = root.join(format!("pack-{ver}.unpacking"));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    // (a few hundred MB at most unpacked: the clips are already Opus)
    let result = crate::archive::extract(&zip, &tmp, 2 * 1024 * 1024 * 1024);
    // (only a download of its own is deleted: never the app's resource or a test file)
    if zip.starts_with(&root) {
        let _ = std::fs::remove_file(&zip);
    }
    result?;
    // (the archive holds gm_botvoice/ at its top)
    let inner = if tmp.join("gm_botvoice").join("voices.ini").is_file() { tmp.join("gm_botvoice") } else { tmp.clone() };
    if !inner.join("voices.ini").is_file() {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err("the voice pack download has no voices.ini".into());
    }
    std::fs::write(inner.join("complete"), &ver).map_err(|e| e.to_string())?;
    let dest = root.join(format!("pack-{ver}"));
    let _ = std::fs::remove_dir_all(&dest);
    if inner == tmp {
        std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, dest.join("gm_botvoice")).map_err(|e| e.to_string())?;
    } else {
        std::fs::rename(&tmp, &dest).map_err(|e| e.to_string())?;
    }
    tidy_old(&ver);
    Ok(())
}

/// Packs of other versions, and leftovers of an unpacking that stopped
fn tidy_old(keep: &str) {
    let Ok(rd) = std::fs::read_dir(dir()) else { return };
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if n.starts_with("pack-") && n != format!("pack-{keep}") {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// The voices to pick from (the pack on this computer): id, sex, age, language, a preview or not
pub fn list() -> Vec<super::Voice> {
    if !here() {
        return Vec::new();
    }
    super::cast(&folder())
}

/// A voice's preview (Ogg Vorbis, a calm line in that voice), by its id
pub fn preview(id: &str) -> Option<PathBuf> {
    if !super::valid_id(id) || !here() {
        return None;
    }
    let p = folder().join("preview").join(format!("{id}.ogg"));
    p.is_file().then_some(p)
}

/// The game's own pack folder
pub fn in_game(game_dir: &Path) -> PathBuf {
    super::dir(game_dir)
}

/// The pack is in this game already (its mark says this version)
pub fn installed_in(game_dir: &Path) -> bool {
    std::fs::read_to_string(in_game(game_dir).join("pack.txt")).is_ok_and(|v| v.trim() == version())
}

/// Puts the pack into a game (game_dir: its cstrike or czero folder). The game's assigned.ini and live/
/// stay; voices a newer pack dropped go (retired.ini, from the pack, sends their bots to the closest).
/// Ok(true): it was put in now (the plugin should re-read it: gm_botvoice_reload).
pub fn install_into(game_dir: &Path) -> Result<bool, String> {
    if !here() {
        return Err("the voice pack isn't here".into());
    }
    if installed_in(game_dir) {
        return Ok(false);
    }
    let src = folder();
    let dest = in_game(game_dir);
    std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    drop_old_voices(&src, &dest);
    copy_tree(&src, &dest)?;
    std::fs::write(dest.join("pack.txt"), version()).map_err(|e| e.to_string())?;
    Ok(true)
}

/// Voice folders in a game's pack that the pack now doesn't have (an older pack's)
fn drop_old_voices(src: &Path, dest: &Path) {
    let keep: std::collections::HashSet<String> = super::cast(src).into_iter().map(|v| v.id).collect();
    if keep.is_empty() {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dest) else { return };
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if e.path().is_dir() && n != "live" && n != "preview" && super::valid_id(&n) && !keep.contains(&n) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// The pack's files into the game: each voice's folder by one of a few threads (thousands of small
/// files: one at a time took over a minute on Windows, where every new file is scanned). A file goes in
/// as a hard link to the app's copy where the two are on one drive (nothing written, nothing to scan),
/// else as a copy. Unchanged files are left alone (same size and not older).
fn copy_tree(src: &Path, dest: &Path) -> Result<(), String> {
    let mut dirs: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut files: Vec<(PathBuf, PathBuf)> = Vec::new();
    list_files(src, dest, &mut dirs, &mut files)?;
    for (_, to) in &dirs {
        std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let err: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
    std::thread::scope(|sc| {
        for _ in 0..COPY_THREADS {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((from, to)) = files.get(i) else { break };
                if let Err(e) = put(from, to) {
                    err.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert(e);
                    break;
                }
            });
        }
    });
    match err.into_inner().unwrap_or_else(|e| e.into_inner()) {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

const COPY_THREADS: usize = 6;

/// Every folder and file of the pack, with where each goes (the game's own files skipped)
fn list_files(src: &Path, dest: &Path, dirs: &mut Vec<(PathBuf, PathBuf)>, files: &mut Vec<(PathBuf, PathBuf)>) -> Result<(), String> {
    for e in std::fs::read_dir(src).map_err(|e| e.to_string())?.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        let (from, to) = (e.path(), dest.join(&n));
        if from.is_dir() {
            dirs.push((from.clone(), to.clone()));
            list_files(&from, &to, dirs, files)?;
        } else if n != "assigned.ini" && n != "mic.ini" && n != "complete" && n != "pack.txt" {
            files.push((from, to));
        }
    }
    Ok(())
}

/// One file in: left alone when unchanged, else a hard link (a copy where that can't be). The old
/// file goes first, so a link is never written through into the app's own copy.
fn put(from: &Path, to: &Path) -> Result<(), String> {
    let same = match (from.metadata(), to.metadata()) {
        (Ok(a), Ok(b)) => a.len() == b.len() && b.modified().ok() >= a.modified().ok(),
        _ => false,
    };
    if same {
        return Ok(());
    }
    let _ = std::fs::remove_file(to);
    if std::fs::hard_link(from, to).is_ok() {
        return Ok(());
    }
    std::fs::copy(from, to).map(|_| ()).map_err(|e| format!("{}: {e}", to.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("botvoice-pack-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn the_pack_is_pinned_or_not_offered() {
        assert!(PACK.sha256.len() == 64 && PACK.sha256.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
        if PACK.url != NOT_UPLOADED {
            assert!(PACK.url.starts_with("https://dl.lonerstrike.com/") && PACK.url.ends_with(".zip"), "{}", PACK.url);
            assert!(PACK.bytes > 1_000_000 && PACK.voices > 0 && !PACK.sha256.starts_with("00000000"));
        }
    }

    /// The real pack as built (LS_PACK_ZIP=<gm_botvoice-1.zip>): it unpacks through the app's own
    /// extractor, its checksum is the pinned one, and every voice has its fingerprint
    #[test]
    #[ignore]
    fn the_built_pack_unpacks() {
        let Some(zip) = std::env::var_os("LS_PACK_ZIP").map(PathBuf::from) else { return };
        use sha2::{Digest, Sha256};
        let bytes = std::fs::read(&zip).unwrap();
        assert_eq!(bytes.len() as u64, PACK.bytes);
        let hex: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, PACK.sha256);
        let d = tmp("built");
        crate::archive::extract(&zip, &d, 2 * 1024 * 1024 * 1024).unwrap();
        let pack = d.join("gm_botvoice");
        let cast = crate::botvoice::cast(&pack);
        assert_eq!(cast.len() as u32, PACK.voices);
        for v in &cast {
            assert_eq!(std::fs::metadata(pack.join(&v.id).join("voice.spk")).unwrap().len(), 8192, "{}", v.id);
            assert!(std::fs::read_dir(pack.join(&v.id)).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "lsv")).count() >= 40, "{}", v.id);
        }
        // and it goes into a game
        let game = tmp("built-game");
        drop_old_voices(&pack, &in_game(&game));
        std::fs::create_dir_all(in_game(&game)).unwrap();
        copy_tree(&pack, &in_game(&game)).unwrap();
        assert_eq!(crate::botvoice::cast(&in_game(&game)).len(), cast.len());
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_dir_all(&game);
    }

    #[test]
    fn a_game_keeps_its_own_files_and_drops_old_voices() {
        let (src, game) = (tmp("src"), tmp("game"));
        std::fs::write(src.join("voices.ini"), "dad m 46 English 1\nmel f 29 English 2\n").unwrap();
        for v in ["dad", "mel"] {
            std::fs::create_dir_all(src.join(v)).unwrap();
            std::fs::write(src.join(v).join("nice.lsv"), v).unwrap();
        }
        let dest = in_game(&game);
        std::fs::create_dir_all(dest.join("gone")).unwrap();
        std::fs::create_dir_all(dest.join("live")).unwrap();
        std::fs::write(dest.join("live").join("0.lsv"), "x").unwrap();
        std::fs::write(dest.join("assigned.ini"), "dad\tBrownie\n").unwrap();
        drop_old_voices(&src, &dest);
        copy_tree(&src, &dest).unwrap();
        assert!(dest.join("dad").join("nice.lsv").is_file() && dest.join("mel").join("nice.lsv").is_file());
        assert!(!dest.join("gone").exists());
        assert!(dest.join("live").join("0.lsv").is_file());
        assert_eq!(std::fs::read_to_string(dest.join("assigned.ini")).unwrap(), "dad\tBrownie\n");
        let _ = std::fs::remove_dir_all(&src);
        let _ = std::fs::remove_dir_all(&game);
    }

    #[test]
    fn a_newer_pack_never_writes_into_the_old_copy() {
        // (files go in as hard links where they can: a newer pack's file replaces the link, never writes
        // through it into the older pack's own copy)
        let (old, new, game) = (tmp("old"), tmp("new"), tmp("game2"));
        for (d, text) in [(&old, "a"), (&new, "bb")] {
            std::fs::create_dir_all(d.join("dad")).unwrap();
            std::fs::write(d.join("dad").join("nice.lsv"), text).unwrap();
        }
        let dest = in_game(&game);
        std::fs::create_dir_all(&dest).unwrap();
        copy_tree(&old, &dest).unwrap();
        assert_eq!(std::fs::read_to_string(dest.join("dad").join("nice.lsv")).unwrap(), "a");
        copy_tree(&new, &dest).unwrap();
        assert_eq!(std::fs::read_to_string(dest.join("dad").join("nice.lsv")).unwrap(), "bb");
        assert_eq!(std::fs::read_to_string(old.join("dad").join("nice.lsv")).unwrap(), "a");
        // (again: unchanged, left alone)
        copy_tree(&new, &dest).unwrap();
        assert_eq!(std::fs::read_to_string(dest.join("dad").join("nice.lsv")).unwrap(), "bb");
        for d in [old, new, game] {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}
