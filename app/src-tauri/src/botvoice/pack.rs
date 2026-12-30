//! The voice pack on this computer: downloaded once (checked by sha256) into the app's folder, and put
//! into each game hosted here (addons/amxmodx/data/gm_botvoice) before its bots talk.
//!
//! The pack: voices.ini, lines.ini, retired.ini, <voice>/<line>.lsv (the made-ahead lines as the game's
//! voice packets), <voice>/voice.spk (the voice's fingerprint, for live lines), preview/<voice>.ogg.
//! Every voice in it is invented (Qwen3-TTS voice design, blended and baked): none is a real person's.
//!
//! A game's own files stay: assigned.ini (each bot's voice for good), pinned.ini and mic.ini (the app writes them from
//! cards) and the plugin's live/ clips.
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

/// The pack this version of the app uses. 2g (2.0.1): pack 2f plus native casts for the speech-to-text languages added in
/// 2.0.1 that the voice model doesn't speak, Romanian, Bulgarian, Czech, Serbian, Croatian, Lithuanian, Kazakh, Uzbek and
/// Hungarian (experiments/bot-voice/langs castspec8.py, voices4/README.md "Pack 2g": invented voices designed with VoxCPM2;
/// each language's words from the maker its pilot picked: VoxCPM2 for Romanian, Bulgarian, Kazakh and Hungarian, Piper +
/// Chatterbox voice conversion for Czech, Chatterbox Multilingual for Serbian, Croatian and Lithuanian, a Chatterbox
/// fine-tune for Uzbek), with their languages' most typed bot chat lines, each take heard right (Uzbek by BuzzASR's Uzbek
/// model); pack lines only, the rest is typed. Not uploaded yet: the url waits for the owner's OK
/// (https://dl.lonerstrike.com/voices/gm_botvoice-2g.zip). 2f: pack 2e plus native casts for the speech-to-text languages the voice model
/// doesn't speak, Latvian, Polish, Turkish and Ukrainian (experiments/bot-voice/langs castspec4.py, voices4/README.md:
/// invented voices, VoxCPM2 for Polish and Turkish, Piper + Chatterbox voice conversion for Latvian and Ukrainian), with
/// their languages' most typed bot chat lines, each take heard right by Whisper; they say pack lines only (gm_botvoice
/// voice_lang), the rest is typed. 2e (the 2.0 remake): pack 2d with the native casts' made-ahead lines made
/// again from the shipped bot chat (experiments/bot-voice/langs natlines2.py: a line whose words didn't change keeps 2d's
/// take) and the 2.0 age groups in every voice language: kids of about 12-15 (boys' voices breaking at 13-14) and very
/// old people of about 75-90 (castspec_ages.py; "native" outside English), with their lines (each take heard right by
/// Whisper). 2d, before it: pack 2c plus native casts for the languages the voice model speaks (de es fr it ja ko pt
/// ru zh), voices.ini's 6th field "native". 2c: pack 1 plus 28 lines bots type most (pack2.py, pack2b.py, pack2c.py).
pub const PACK: PackFile = PackFile {
    version: "2g",
    url: "https://dl.lonerstrike.com/voices/gm_botvoice-2g.zip",
    sha256: "3f4f29cbd58a5da2105c67ac7b291ced30c52bbe50327c1549b4ce18e24ae2e8",
    bytes: 250_237_760,
    voices: 802,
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

/// An unpacked pack's folder: <root>/pack-<version>/gm_botvoice
fn folder_of(root: &Path, ver: &str) -> PathBuf {
    root.join(format!("pack-{ver}")).join("gm_botvoice")
}

/// Unpacked and whole (its "complete" mark is written last, and goes first when it's tidied away)
fn whole(f: &Path) -> bool {
    f.join("voices.ini").is_file() && f.join("complete").is_file()
}

/// The pack in use: this version's when it's here, else the newest older one that's whole. An app updated to
/// a newer pack keeps the older one's voices until the newer one is in: a download that fails, or hasn't
/// finished, leaves the older pack working (it goes only once the newer one is unpacked whole).
fn in_use() -> Option<(String, PathBuf)> {
    match local_test().filter(|p| p.is_dir()) {
        Some(p) => Some(("test".into(), p)),
        None => in_use_at(&dir(), &version()),
    }
}

fn in_use_at(root: &Path, ver: &str) -> Option<(String, PathBuf)> {
    if whole(&folder_of(root, ver)) {
        return Some((ver.to_string(), folder_of(root, ver)));
    }
    let mut older: Vec<((u32, String), String)> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let v = e.file_name().to_string_lossy().strip_prefix("pack-")?.to_string();
            let r = rank(&v)?;
            (v != ver && whole(&folder_of(root, &v))).then_some((r, v))
        })
        .collect();
    older.sort();
    older.pop().map(|(_, v)| (v.clone(), folder_of(root, &v)))
}

/// A pack version's order: its number, then the letters after it ("2" < "2b" < "3"); None for anything else
/// (an unpacking's leftover, "pack-2.unpacking")
fn rank(v: &str) -> Option<(u32, String)> {
    let digits = v.len() - v.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let (n, rest) = v.split_at(digits);
    if !rest.chars().all(|c| c.is_ascii_lowercase()) {
        return None;
    }
    Some((n.parse().ok()?, rest.to_string()))
}

/// The pack's folder: the one in use (or a test build's folder as it is), else where this version's goes
pub fn folder() -> PathBuf {
    in_use().map(|(_, f)| f).unwrap_or_else(|| folder_of(&dir(), &version()))
}

/// This version's pack is here and whole (else it's to be fetched)
pub fn here() -> bool {
    local_test().is_some_and(|p| p.is_dir()) || whole(&folder_of(&dir(), &version()))
}

/// A pack can be used: this version's, or an older one while the newer one comes
pub fn usable() -> bool {
    in_use().is_some()
}

/// An older pack is in use (the app was updated to a newer one): the newer one is fetched without waiting
/// for a game, and the games keep the older one's voices meanwhile
pub fn older_here() -> bool {
    !here() && usable()
}

/// Voices in the pack in use
pub fn voices() -> usize {
    match in_use() {
        Some((_, f)) => super::cast(&f).len(),
        None => 0,
    }
}

/// Downloads and unpacks it (`progress`: bytes so far; `unpacking`: the download is in and its
/// ~12,000 files are being unpacked, about a minute on a slow disk); older packs go once it's in.
pub fn fetch(progress: &dyn Fn(u64), unpacking: &dyn Fn()) -> Result<(), String> {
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
    unpacking();
    let result = unpack(&root, &ver, &zip);
    // (only a download of its own is deleted: never the app's resource or a test file)
    if zip.starts_with(&root) {
        let _ = std::fs::remove_file(&zip);
    }
    result
}

/// The archive unpacked to <root>/pack-<ver>, then older packs go. Anything that fails leaves what was
/// there (an older pack in use stays in use).
fn unpack(root: &Path, ver: &str, zip: &Path) -> Result<(), String> {
    let tmp = root.join(format!("pack-{ver}.unpacking"));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    // (a few hundred MB at most unpacked: the clips are already Opus)
    if let Err(e) = crate::archive::extract(zip, &tmp, 2 * 1024 * 1024 * 1024) {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(e);
    }
    // (the archive holds gm_botvoice/ at its top)
    let inner = if tmp.join("gm_botvoice").join("voices.ini").is_file() { tmp.join("gm_botvoice") } else { tmp.clone() };
    if !inner.join("voices.ini").is_file() {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err("the voice pack download has no voices.ini".into());
    }
    std::fs::write(inner.join("complete"), ver).map_err(|e| e.to_string())?;
    let dest = root.join(format!("pack-{ver}"));
    let _ = std::fs::remove_dir_all(&dest);
    if inner == tmp {
        std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, dest.join("gm_botvoice")).map_err(|e| e.to_string())?;
    } else {
        std::fs::rename(&tmp, &dest).map_err(|e| e.to_string())?;
    }
    tidy_old(root, ver);
    Ok(())
}

/// Packs of other versions, and leftovers of an unpacking that stopped (an older pack's "complete" mark goes
/// first: one only partly deleted, a file held open on Windows, is never used again)
fn tidy_old(root: &Path, keep: &str) {
    let Ok(rd) = std::fs::read_dir(root) else { return };
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if n.starts_with("pack-") && n != format!("pack-{keep}") {
            let _ = std::fs::remove_file(e.path().join("gm_botvoice").join("complete"));
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// The voices to pick from (the pack in use on this computer): id, sex, age, language, a preview or not
pub fn list() -> Vec<super::Voice> {
    match in_use() {
        Some((_, f)) => super::cast(&f),
        None => Vec::new(),
    }
}

/// The installed pack's native-cast voices (voices.ini's 6th field "native": they only speak their own language)
pub fn natives() -> std::collections::HashSet<String> {
    match in_use() {
        Some((_, f)) => super::native_ids(&f),
        None => Default::default(),
    }
}

/// A voice's preview (Ogg Vorbis, a calm line in that voice), by its id
pub fn preview(id: &str) -> Option<PathBuf> {
    if !super::valid_id(id) {
        return None;
    }
    let p = in_use()?.1.join("preview").join(format!("{id}.ogg"));
    p.is_file().then_some(p)
}

/// The pack's folder in a game, as the record names it
pub const GAME_REL: &str = "addons/amxmodx/data/gm_botvoice";

/// The game's own pack folder
pub fn in_game(game_dir: &Path) -> PathBuf {
    super::dir(game_dir)
}

/// The pack in use is in this game already (its mark says that version)
pub fn installed_in(game_dir: &Path) -> bool {
    in_use().is_some_and(|(ver, _)| marked(game_dir, &ver))
}

fn marked(game_dir: &Path, ver: &str) -> bool {
    std::fs::read_to_string(in_game(game_dir).join("pack.txt")).is_ok_and(|v| v.trim() == ver)
}

/// Puts the pack in use into a game (game_dir: its cstrike or czero folder). The game's assigned.ini and
/// live/ stay; voices a newer pack dropped go (retired.ini, from the pack, sends their bots to the closest).
/// Ok(true): it was put in now (the plugin should re-read it: gm_botvoice_reload).
pub fn install_into(game_dir: &Path) -> Result<bool, String> {
    let Some((ver, src)) = in_use() else {
        return Err("the voice pack isn't here".into());
    };
    install_from(&ver, &src, game_dir)
}

pub(crate) fn install_from(ver: &str, src: &Path, game_dir: &Path) -> Result<bool, String> {
    // (Loner-Strike's in this game: a full uninstall takes it out with the record; setup/record.rs OWNED)
    crate::setup::record::note_owned(game_dir, GAME_REL);
    if marked(game_dir, ver) {
        return Ok(false);
    }
    let dest = in_game(game_dir);
    std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    // (the old mark goes first: a newer pack that stops halfway in is put in again, not taken as in)
    let _ = std::fs::remove_file(dest.join("pack.txt"));
    drop_old_voices(src, &dest);
    copy_tree(src, &dest)?;
    std::fs::write(dest.join("pack.txt"), ver).map_err(|e| e.to_string())?;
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
        } else if !["assigned.ini", "pinned.ini", "mic.ini", "complete", "pack.txt"].contains(&n.as_str()) {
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
            // (a new pack is a new file: the mirror's files never change under a pin)
            assert!(PACK.url.ends_with(&format!("/gm_botvoice-{}.zip", PACK.version)), "{}", PACK.url);
        }
    }

    /// The real pack as built (LS_PACK_ZIP=<gm_botvoice-<version>.zip>): it unpacks through the app's own
    /// extractor, its checksum is the pinned one, every voice has its fingerprint, lines.ini fits the
    /// plugin (gm_botvoice.sma: MAX_LINES 2048 lines (2g: 1149), MAX_PHRASES 4096 phrases with botvoice-near.ini's, ids of 15
    /// letters, phrases of 39, rows of 255) and no mark of the
    /// app's or file of a game's came along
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
        for own in ["complete", "pack.txt", "assigned.ini", "pinned.ini", "mic.ini"] {
            assert!(!pack.join(own).exists(), "{own} in the pack");
        }
        let lines = std::fs::read_to_string(pack.join("lines.ini")).unwrap();
        let rows: Vec<&str> = lines.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with([';', '#'])).collect();
        assert!(rows.len() <= 2048, "{} lines", rows.len());
        let phrases: usize = rows.iter().map(|r| r.split_once('=').map_or(0, |(_, p)| p.split('|').count())).sum();
        assert!(phrases + 400 <= 4096, "{phrases} phrases (and botvoice-near.ini's ~360)");
        for r in &rows {
            assert!(r.len() < 255, "{r}");
            let (id, phrases) = r.split_once('=').unwrap();
            assert!(id.trim().len() <= 15, "{r}");
            assert!(phrases.split('|').all(|p| p.trim().len() <= 39), "{r}");
        }
        let cast = crate::botvoice::cast(&pack);
        assert_eq!(cast.len() as u32, PACK.voices);
        // (a native cast's voice has the lines its language's chat types, fewer than the English pack's ~50)
        let native: std::collections::HashSet<String> = std::fs::read_to_string(pack.join("voices.ini"))
            .unwrap()
            .lines()
            .filter(|l| l.split_whitespace().nth(5) == Some("native"))
            .map(|l| l.split_whitespace().next().unwrap().to_string())
            .collect();
        assert!(native.len() >= 150, "{} native voices", native.len());
        for v in &cast {
            assert_eq!(std::fs::metadata(pack.join(&v.id).join("voice.spk")).unwrap().len(), 8192, "{}", v.id);
            let clips = std::fs::read_dir(pack.join(&v.id)).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "lsv")).count();
            assert!(clips >= if native.contains(&v.id) { 10 } else { 40 }, "{} {clips}", v.id);
            assert!(pack.join("preview").join(format!("{}.ogg", v.id)).is_file(), "{} preview", v.id);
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

    /// A small pack as the real one is zipped: gm_botvoice/ with voices.ini, lines.ini and <voice>/<line>.lsv
    fn pack_zip(at: &Path, lines: &str, clips: &[(&str, &str, &str)]) {
        use std::io::Write;
        let mut z = zip::ZipWriter::new(std::fs::File::create(at).unwrap());
        let o = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (name, text) in [("voices.ini", "dad m 46 English 1\nmel f 29 English 2\n"), ("lines.ini", lines)] {
            z.start_file(format!("gm_botvoice/{name}"), o).unwrap();
            z.write_all(text.as_bytes()).unwrap();
        }
        for (voice, line, data) in clips {
            z.start_file(format!("gm_botvoice/{voice}/{line}.lsv"), o).unwrap();
            z.write_all(data.as_bytes()).unwrap();
        }
        z.finish().unwrap();
    }

    const LINES_1: &str = "nice = nice|nicee\n";
    const LINES_2: &str = "nice = nice|nicee\n; pack 2\nrushb = rush b|b rush\n";

    #[test]
    fn an_install_on_pack_1_moves_to_pack_2() {
        let (root, game) = (tmp("up-root"), tmp("up-game"));
        let (zip1, zip2) = (root.join("one.zip"), root.join("two.zip"));
        pack_zip(&zip1, LINES_1, &[("dad", "nice", "d1"), ("mel", "nice", "m1")]);
        // (pack 2: pack 1 as it was plus the new takes; mel has none for rushb)
        pack_zip(&zip2, LINES_2, &[("dad", "nice", "d1"), ("mel", "nice", "m1"), ("dad", "rushb", "d2")]);
        // pack 1 as an earlier app left it, in the game, a bot's voice kept there
        unpack(&root, "1", &zip1).unwrap();
        let (ver, src) = in_use_at(&root, "2").expect("pack 1 in use until pack 2 is here");
        assert_eq!(ver, "1");
        assert!(install_from(&ver, &src, &game).unwrap());
        let g = in_game(&game);
        std::fs::write(g.join("assigned.ini"), "dad\tBrownie\n").unwrap();
        assert!(!install_from(&ver, &src, &game).unwrap(), "in already");
        // pack 2 comes: it's the one in use, pack 1 goes, and the game gets it once
        unpack(&root, "2", &zip2).unwrap();
        let (ver, src) = in_use_at(&root, "2").unwrap();
        assert_eq!(ver, "2");
        assert!(!root.join("pack-1").exists(), "the older pack goes once the newer one is in");
        assert!(!marked(&game, "2"));
        assert!(install_from(&ver, &src, &game).unwrap());
        assert!(!install_from(&ver, &src, &game).unwrap());
        assert_eq!(std::fs::read_to_string(g.join("pack.txt")).unwrap(), "2");
        assert_eq!(std::fs::read_to_string(g.join("lines.ini")).unwrap(), LINES_2);
        assert_eq!(std::fs::read_to_string(g.join("dad").join("rushb.lsv")).unwrap(), "d2");
        assert!(!g.join("mel").join("rushb.lsv").exists(), "a take that didn't pass is simply not there");
        assert_eq!(std::fs::read_to_string(g.join("mel").join("nice.lsv")).unwrap(), "m1");
        assert_eq!(std::fs::read_to_string(g.join("assigned.ini")).unwrap(), "dad\tBrownie\n");
        assert_eq!(crate::botvoice::cast(&g).len(), 2);
        for d in [root, game] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// An install on `from` keeps it while `to` breaks off, then moves to `to` once it's whole (the game once)
    fn moves_on(from: &str, to: &str) {
        let (root, game) = (tmp(&format!("up{to}-root")), tmp(&format!("up{to}-game")));
        let (zf, zt) = (root.join("from.zip"), root.join("to.zip"));
        pack_zip(&zf, LINES_2, &[("dad", "nice", "d1"), ("mel", "nice", "m1"), ("dad", "rushb", "d2")]);
        // (the newer build: a take the second check threw out is gone, a remade one is new)
        pack_zip(&zt, LINES_2, &[("dad", "nice", "d1"), ("mel", "nice", "m1"), ("mel", "rushb", "m2")]);
        unpack(&root, from, &zf).unwrap();
        let (ver, src) = in_use_at(&root, to).expect("the older pack in use until the newer one is here");
        assert_eq!(ver, from);
        install_from(&ver, &src, &game).unwrap();
        let g = in_game(&game);
        std::fs::write(g.join("assigned.ini"), "mel\tBrownie\n").unwrap();
        std::fs::write(g.join("pinned.ini"), "mel\tBrownie\n").unwrap();
        // a download that broke off: the older pack stays in use
        let broken = root.join("broken.zip");
        std::fs::write(&broken, b"PK\x03\x04 not all of it").unwrap();
        assert!(unpack(&root, to, &broken).is_err());
        assert_eq!(in_use_at(&root, to).unwrap().0, from);
        assert!(marked(&game, from));
        // the newer one comes: in use, the older goes, the game gets it once
        unpack(&root, to, &zt).unwrap();
        let (ver, src) = in_use_at(&root, to).unwrap();
        assert_eq!(ver, to);
        assert!(!root.join(format!("pack-{from}")).exists());
        assert!(install_from(&ver, &src, &game).unwrap());
        assert!(!install_from(&ver, &src, &game).unwrap());
        assert_eq!(std::fs::read_to_string(g.join("pack.txt")).unwrap(), to);
        assert_eq!(std::fs::read_to_string(g.join("mel").join("rushb.lsv")).unwrap(), "m2");
        assert_eq!(std::fs::read_to_string(g.join("assigned.ini")).unwrap(), "mel\tBrownie\n");
        assert_eq!(std::fs::read_to_string(g.join("pinned.ini")).unwrap(), "mel\tBrownie\n");
        for d in [root, game] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn an_install_on_pack_2_moves_to_2b() {
        moves_on("2", "2b");
    }

    #[test]
    fn an_install_on_2b_moves_to_2c() {
        moves_on("2b", "2c");
    }

    #[test]
    fn an_install_on_2c_moves_to_2d() {
        moves_on("2c", "2d");
    }

    #[test]
    fn an_install_on_2d_moves_to_2e() {
        moves_on("2d", "2e");
    }

    #[test]
    fn an_install_on_2e_moves_to_2f() {
        moves_on("2e", "2f");
    }

    #[test]
    fn an_install_on_2f_moves_to_2g() {
        moves_on("2f", "2g");
    }

    #[test]
    fn pack_versions_order_with_their_letters() {
        assert!(rank("1") < rank("2") && rank("2") < rank("2b") && rank("2b") < rank("2c") && rank("2c") < rank("2d") && rank("2d") < rank("2e") && rank("2e") < rank("2f") && rank("2f") < rank("2g") && rank("2g") < rank("3") && rank("9") < rank("10"));
        assert_eq!(rank("2.unpacking"), None);
        assert_eq!(rank("test"), None);
        assert_eq!(rank("2B"), None);
        // the newest older pack is the one used while a newer one comes
        let root = tmp("rank-root");
        for v in ["1", "2", "2b", "2c"] {
            let f = folder_of(&root, v);
            std::fs::create_dir_all(&f).unwrap();
            std::fs::write(f.join("voices.ini"), "dad m 46 English 1\n").unwrap();
            std::fs::write(f.join("complete"), v).unwrap();
        }
        assert_eq!(in_use_at(&root, "3").unwrap().0, "2c");
        assert_eq!(in_use_at(&root, "2d").unwrap().0, "2c");
        assert_eq!(in_use_at(&root, "2").unwrap().0, "2");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_failed_pack_2_leaves_pack_1_working() {
        let (root, game) = (tmp("fail-root"), tmp("fail-game"));
        let zip1 = root.join("one.zip");
        pack_zip(&zip1, LINES_1, &[("dad", "nice", "d1"), ("mel", "nice", "m1")]);
        unpack(&root, "1", &zip1).unwrap();
        let (ver, src) = in_use_at(&root, "2").unwrap();
        install_from(&ver, &src, &game).unwrap();
        // a download that broke off (not a whole zip), one without voices.ini, an unpacking that stopped,
        // a pack-2 folder half there (no "complete" mark)
        let broken = root.join("broken.zip");
        std::fs::write(&broken, b"PK\x03\x04 not all of it").unwrap();
        assert!(unpack(&root, "2", &broken).is_err());
        let empty = root.join("empty.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&empty).unwrap());
            z.start_file("gm_botvoice/lines.ini", zip::write::SimpleFileOptions::default()).unwrap();
            z.finish().unwrap();
        }
        assert_eq!(unpack(&root, "2", &empty).unwrap_err(), "the voice pack download has no voices.ini");
        assert!(!root.join("pack-2.unpacking").exists(), "a failed unpacking leaves nothing behind");
        for half in ["pack-2.unpacking", "pack-2"] {
            std::fs::create_dir_all(root.join(half).join("gm_botvoice")).unwrap();
            std::fs::write(root.join(half).join("gm_botvoice").join("voices.ini"), "dad m 46 English 1\n").unwrap();
        }
        // pack 1 is still the one in use, whole, and the game still has it
        let (ver, src) = in_use_at(&root, "2").expect("pack 1 still in use");
        assert_eq!(ver, "1");
        assert_eq!(src, folder_of(&root, "1"));
        assert_eq!(crate::botvoice::cast(&src).len(), 2);
        assert!(src.join("mel").join("nice.lsv").is_file());
        assert!(marked(&game, "1"));
        assert!(!install_from(&ver, &src, &game).unwrap(), "nothing to put in again");
        assert_eq!(std::fs::read_to_string(in_game(&game).join("dad").join("nice.lsv")).unwrap(), "d1");
        // (no pack at all: nothing in use)
        let none = tmp("fail-none");
        assert!(in_use_at(&none, "2").is_none());
        for d in [root, game, none] {
            let _ = std::fs::remove_dir_all(d);
        }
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
