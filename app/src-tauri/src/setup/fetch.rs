//! Downloads (cached and checked by sha256) and unpacking.
//!
//! The cache is <cache dir>/Loner-Strike/downloads; files the Python installer
//! already downloaded (~/.loner-strike/downloads) are reused once they check out.

use super::Progress;
use crate::archive;
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

const USER_AGENT: &str = "Loner-Strike-installer/0.1";
/// Nothing we install comes close; this only stops a runaway download or archive.
const MAX_BYTES: u64 = 2 * 1024 * 1024 * 1024;

pub fn cache_dir() -> PathBuf {
    if let Some(p) = std::env::var_os("LONER_STRIKE_DOWNLOADS") {
        return PathBuf::from(p);
    }
    crate::sys::cache_root().join("downloads")
}

/// The Python installer's cache (not used when LONER_STRIKE_DOWNLOADS picks a folder, or in
/// a test build).
pub fn legacy_cache() -> Option<PathBuf> {
    if cfg!(test) || std::env::var_os("LONER_STRIKE_DOWNLOADS").is_some() {
        return None;
    }
    dirs::home_dir().map(|h| h.join(".loner-strike").join("downloads"))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn sha256(path: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex(&h.finalize()))
}

fn matches(path: &Path, sha: Option<&str>) -> bool {
    path.is_file() && sha.map(|s| sha256(path).map(|h| h.eq_ignore_ascii_case(s)).unwrap_or(false)).unwrap_or(true)
}

/// The cache file name: sha1(url)[:16]-<last path part>.
pub fn cache_name(url: &str) -> String {
    let digest = hex(&Sha1::digest(url.as_bytes()));
    let base = url.split('?').next().unwrap_or(url).rsplit('/').next().unwrap_or("");
    format!("{}-{}", &digest[..16], base)
}

/// Loner-Strike's own copy of the pinned downloads (Cloudflare R2), tried before the
/// original: GitHub's downloads now and then fail for minutes at a time. Same file names;
/// the checksum still decides, so a copy that isn't the pinned file is never used.
pub const MIRROR: &str = "https://dl.lonerstrike.com";

/// Where the mirror keeps a download (its file name)
pub fn mirror_url(url: &str) -> String {
    format!("{MIRROR}/{}", url.split('?').next().unwrap_or(url).rsplit('/').next().unwrap_or(""))
}

/// Where the modes' and add-ons' backup copies are: `mods/<component>/<file>` (the Quake sounds'
/// under mods/addon-quakesounds), each beside a README.txt crediting its authors, with
/// mods/README.txt and mods/index.json listing them all.
pub const BACKUPS: &str = "https://dl.lonerstrike.com/mods/";

/// A third-party download's backup copy on Loner-Strike's download server: a catalog fetch
/// item's "mirror" ({"url", "sha256", "size"}), the original file unchanged. Like the era maps'
/// copies (gamebanana.rs `Mirrored`), the original comes first and the copy is used only when
/// the original can't send that file (down, gone, or a different file now); either way the file
/// must have its SHA-256. (The other pinned downloads, the foundation's, use `mirror_url` first.)
#[derive(Debug, Clone, PartialEq)]
pub struct Backup {
    pub url: String,
    pub sha256: String,
    pub size: u64,
}

impl Backup {
    /// A fetch item's backup copy; None when it has none, or one that isn't on Loner-Strike's
    /// download server or has no proper SHA-256
    pub fn of(item: &serde_json::Value) -> Option<Backup> {
        let m = &item["mirror"];
        let url = m["url"].as_str()?;
        let sha = m["sha256"].as_str()?.to_lowercase();
        let ok = sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit()) && (url.starts_with(BACKUPS) || cfg!(test));
        ok.then(|| Backup { url: url.to_string(), sha256: sha, size: m["size"].as_u64().unwrap_or(0) })
    }
}

/// The original only (a few tries), checked by `sha` when it's pinned: a download with a backup
/// copy, which comes after it.
pub fn download_original(url: &str, sha: Option<&str>, what: &str, p: &dyn Progress) -> Result<PathBuf, String> {
    download_from(url, url, sha, what, p, true)
}

/// A download's backup copy, kept in the cache as `url`'s file: only the copy with its own SHA-256.
pub fn download_backup(url: &str, b: &Backup, what: &str, p: &dyn Progress) -> Result<PathBuf, String> {
    p.detail(&crate::i18n::Msg::new("setup.fetch.fromBackup", "Downloading {{what}} from Loner-Strike's backup copy").arg("what", &what).en());
    download_from(&b.url, url, Some(&b.sha256), what, p, true)
}

/// Path to a cached copy of url, downloading it if needed. With sha, the file must
/// match it exactly (a changed upstream file stops the install), and Loner-Strike's
/// mirror is tried first. `what` names the download for the progress line ("AMX Mod X").
pub fn download(url: &str, sha: Option<&str>, what: &str, p: &dyn Progress) -> Result<PathBuf, String> {
    if sha.is_some() {
        // once, quickly: if it isn't there or doesn't answer, the original it is
        if let Ok(path) = download_from(&mirror_url(url), url, sha, what, p, false) {
            return Ok(path);
        }
    }
    download_from(url, url, sha, what, p, true)
}

/// Downloads `from` into the cache as `url`'s file (a few tries apart if `retry`).
fn download_from(from: &str, url: &str, sha: Option<&str>, what: &str, p: &dyn Progress, retry: bool) -> Result<PathBuf, String> {
    let cache = cache_dir();
    std::fs::create_dir_all(&cache).map_err(|e| crate::i18n::Msg::new("setup.fetch.couldntMakeTheDownloadFolder", "Couldn't make the download folder {{cache}} ({{reason}}).").arg("cache", &cache.display()).arg("reason", &e).en())?;
    let name = cache_name(url);
    let path = cache.join(&name);
    if matches(&path, sha) {
        return Ok(path);
    }
    if let Some(old) = legacy_cache().map(|d| d.join(&name)) {
        if matches(&old, sha) && std::fs::copy(&old, &path).is_ok() {
            return Ok(path);
        }
    }
    p.detail(&crate::i18n::Msg::new("setup.fetch.downloading", "Downloading {{what}}").arg("what", &what).en());
    let tmp = cache.join(format!("{name}.part"));
    let fail = |e: String| {
        if e == DISK_FULL {
            crate::i18n::Msg::new("setup.fetch.diskFull", "Couldn't download {{what}}: the disk is full. Free some space and try again.").arg("what", &what).en()
        } else {
            crate::i18n::Msg::new("setup.fetch.failed", "Couldn't download {{what}} ({{reason}}). Check your internet connection and try again.").arg("what", &what).arg("reason", &e).en()
        }
    };
    // the download servers (GitHub's above all) now and then answer 502/503/504 or drop the
    // connection for a moment, before or during the download: a few tries, a little apart,
    // before giving up
    const WAITS: [u64; 4] = [2, 5, 10, 20];
    let most = if retry { WAITS.len() } else { 0 };
    let mut tries = 0;
    // (what's already on disk from a try that dropped part way: the next try asks for the rest)
    let mut have: u64 = 0;
    loop {
        let again = |tries: usize| {
            p.detail(&crate::i18n::Msg::new("setup.fetch.downloadingTryingAgain", "Downloading {{what}} (trying again)").arg("what", &what).en());
            // (a test's stand-in server: milliseconds)
            std::thread::sleep(if cfg!(test) { Duration::from_millis(WAITS[tries]) } else { Duration::from_secs(WAITS[tries]) });
        };
        let mut req = crate::sys::http_download().get(from).header("User-Agent", USER_AGENT);
        if have > 0 {
            req = req.header("Range", format!("bytes={have}-"));
        }
        let sent = req.send();
        let retry = match &sent {
            Ok(r) => r.status().is_server_error() || r.status().as_u16() == 429,
            Err(e) => e.is_connect() || e.is_timeout() || e.is_request(),
        };
        if retry && tries < most {
            again(tries);
            tries += 1;
            continue;
        }
        let mut resp = sent.map_err(|e| fail(short_err(&e)))?;
        // (the try that dropped had in fact got it all: nothing left to send)
        if already_whole(have, resp.status().as_u16()) {
            break;
        }
        if !resp.status().is_success() {
            return Err(fail(format!("the server answered {}", resp.status())));
        }
        // the rest of it (206), or the whole thing again (a server that won't resume)
        let resumed = have > 0 && resp.status().as_u16() == 206;
        if !resumed {
            have = 0;
        }
        let size = resp.content_length().map(|n| n + have).unwrap_or(0);
        let mut out = if resumed {
            std::fs::OpenOptions::new().append(true).open(&tmp)
        } else {
            std::fs::File::create(&tmp)
        }
        .map_err(|e| fail(disk_err(&e)))?;
        let mut got: u64 = have;
        let mut last_shown = 0u64;
        let mut buf = vec![0u8; 256 * 1024];
        let dropped = loop {
            let n = match resp.read(&mut buf) {
                Ok(0) => break None,
                Ok(n) => n,
                Err(e) => break Some(e),
            };
            got += n as u64;
            if got > MAX_BYTES {
                let _ = std::fs::remove_file(&tmp);
                return Err(fail("it's far bigger than expected".into()));
            }
            out.write_all(&buf[..n]).map_err(|e| fail(disk_err(&e)))?;
            if got - last_shown >= 512 * 1024 {
                last_shown = got;
                let mb = |b: u64| b as f64 / 1_048_576.0;
                if size > 0 {
                    p.detail(&crate::i18n::Msg::new("setup.fetch.downloadingOfMb", "Downloading {{what}} ({{done}} of {{size}} MB)").arg("what", &what).arg("done", format!("{:.1}", mb(got))).arg("size", format!("{:.1}", mb(size))).en());
                    p.fraction(got as f64 / size as f64);
                } else {
                    p.detail(&crate::i18n::Msg::new("setup.fetch.downloadingMb", "Downloading {{what}} ({{done}} MB)").arg("what", &what).arg("done", format!("{:.1}", mb(got))).en());
                }
            }
        };
        match dropped {
            None => break,
            Some(e) => {
                drop(out);
                // (kept: the next try carries on from here)
                have = got;
                if tries < most {
                    again(tries);
                    tries += 1;
                    continue;
                }
                let _ = std::fs::remove_file(&tmp);
                return Err(fail(e.to_string()));
            }
        }
    }
    if let Some(s) = sha {
        if !sha256(&tmp).map(|h| h.eq_ignore_ascii_case(s)).unwrap_or(false) {
            let _ = std::fs::remove_file(&tmp);
            return Err(crate::i18n::Msg::new("setup.fetch.downloadIsntFileLoner", "The download of {{what}} isn't the file Loner-Strike was tested with, so setup stopped to keep your game safe. Check for a Loner-Strike update in Settings, or try again later.").arg("what", &what).en());
        }
    }
    std::fs::rename(&tmp, &path).map_err(|e| fail(e.to_string()))?;
    Ok(path)
}

/// A resume (asking from byte `have` on) that the server answers 416, range not
/// satisfiable: there's nothing after `have`, so the file is already whole (the sha check
/// after still says if it isn't).
fn already_whole(have: u64, status: u16) -> bool {
    have > 0 && status == 416
}

fn short_err(e: &reqwest::Error) -> String {
    if e.is_timeout() {
        "it took too long".into()
    } else if e.is_connect() {
        "couldn't connect".into()
    } else {
        e.to_string()
    }
}

// ---- unpacking -------------------------------------------------------------------

/// Unpacks zip and tar (.gz/.xz/.bz2) archives into dest; refuses paths that leave
/// dest and skips links. Anything else (rar, 7z) goes to the map store's unpacker.
pub fn unpack(archive_path: &Path, dest: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    let mut magic = [0u8; 6];
    let n = std::fs::File::open(archive_path).and_then(|mut f| f.read(&mut magic)).map_err(|e| e.to_string())?;
    let magic = &magic[..n];
    let bad = |e: String| crate::i18n::Msg::new("setup.fetch.unpackFailed", "Couldn't unpack a download ({{reason}}). Try again. If it keeps happening, clear Downloads under Settings, Storage.").arg("reason", &e).en();
    let open = || std::fs::File::open(archive_path).map(std::io::BufReader::new).map_err(|e| bad(e.to_string()));
    if magic.starts_with(b"PK\x03\x04") || magic.starts_with(b"PK\x05\x06") {
        unzip(archive_path, dest).map_err(bad)?;
    } else if magic.starts_with(&[0x1f, 0x8b]) {
        untar(flate2::read::MultiGzDecoder::new(open()?), dest).map_err(bad)?;
    } else if magic.starts_with(&[0xfd, b'7', b'z', b'X', b'Z', 0]) {
        untar(lzma_rust2::XzReader::new(open()?, true), dest).map_err(bad)?;
    } else if magic.starts_with(b"BZh") {
        untar(bzip2::read::MultiBzDecoder::new(open()?), dest).map_err(bad)?;
    } else if is_plain_tar(archive_path) {
        untar(open()?, dest).map_err(bad)?;
    } else {
        archive::extract(archive_path, dest, archive::MAX_UNPACKED).map_err(bad)?;
        archive::strip_links(dest);
    }
    Ok(dest.to_path_buf())
}

fn is_plain_tar(path: &Path) -> bool {
    let mut b = [0u8; 262];
    std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut b)).is_ok() && &b[257..262] == b"ustar"
}

/// dest/name, or an error if name would leave dest.
fn safe_target(dest: &Path, name: &str) -> Result<Option<PathBuf>, String> {
    let name = name.replace('\\', "/");
    let trimmed = name.trim_start_matches("./");
    if trimmed.is_empty() || trimmed == "." {
        return Ok(None);
    }
    super::record::inside(dest, trimmed).map(Some).ok_or_else(|| format!("it contains an unsafe path: {name}"))
}

fn write_limited(mut src: impl Read, target: &Path, total: &mut u64) -> Result<(), String> {
    if let Some(d) = target.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let mut out = std::fs::File::create(target).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = src.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(());
        }
        *total += n as u64;
        if *total > MAX_BYTES {
            return Err("it unpacks to far more than expected".into());
        }
        out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
    }
}

fn untar(r: impl Read, dest: &Path) -> Result<(), String> {
    let mut t = tar::Archive::new(r);
    let mut total = 0u64;
    for entry in t.entries().map_err(|e| e.to_string())? {
        let mut e = entry.map_err(|e| e.to_string())?;
        let kind = e.header().entry_type();
        if !(kind.is_file() || kind.is_dir()) {
            continue; // no links or devices
        }
        let name = e.path().map_err(|e| e.to_string())?.to_string_lossy().to_string();
        let Some(target) = safe_target(dest, &name)? else { continue };
        if kind.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        } else {
            write_limited(&mut e, &target, &mut total)?;
        }
    }
    Ok(())
}

fn unzip(path: &Path, dest: &Path) -> Result<(), String> {
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    let mut total = 0u64;
    for i in 0..z.len() {
        let mut m = z.by_index(i).map_err(|e| e.to_string())?;
        if m.is_symlink() {
            continue;
        }
        let name = m.name().map_err(|e| e.to_string())?.to_string();
        let Some(target) = safe_target(dest, &name)? else { continue };
        if m.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        } else {
            write_limited(&mut m, &target, &mut total)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_names_match_python() {
        // the Python installer's names, so its cache can be reused
        assert_eq!(
            cache_name("https://github.com/rehlds/ReGameDLL_CS/releases/download/5.30.0.814/regamedll-bin-5.30.0.814.zip"),
            "1b489a21eb2b1398-regamedll-bin-5.30.0.814.zip"
        );
    }

    #[test]
    fn resume_past_the_end_is_done() {
        assert!(already_whole(1024, 416));
        // (a fresh download answered 416 is a real failure)
        assert!(!already_whole(0, 416));
        assert!(!already_whole(1024, 206) && !already_whole(1024, 200));
    }

    #[test]
    fn refuses_escaping_paths() {
        let d = Path::new("/tmp/x");
        assert!(safe_target(d, "../evil").is_err());
        assert!(safe_target(d, "/etc/passwd").is_err());
        assert!(safe_target(d, "a/../../b").is_err());
        assert_eq!(safe_target(d, "./a/b").unwrap(), Some(d.join("a/b")));
        assert_eq!(safe_target(d, "./").unwrap(), None);
    }
}

const DISK_FULL: &str = "disk full";

/// A disk problem in plain words (a full disk isn't the internet's fault).
fn disk_err(e: &std::io::Error) -> String {
    let full = e.raw_os_error().is_some_and(|c| c == 112 || c == 28) || e.to_string().to_lowercase().contains("no space");
    if full {
        DISK_FULL.into()
    } else {
        e.to_string()
    }
}
