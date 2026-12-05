//! ffmpeg for Demo to clip (tools/clip.rs), downloaded the first time a clip is made rather
//! than shipped with the app: the ffmpeg-static project's builds (GPL, with libx264;
//! github.com/eugeneware/ffmpeg-static, tag b6.1.1: ffmpeg 6.1.1 on Windows, 6.0 on a Mac,
//! 7.0.2 on Linux, checked 2026-12-05), one gzipped program per
//! platform, each pinned here by URL and sha256 and checked as it downloads
//! (smartchat::runtime::download). It's kept in `<local app data>/tools/ffmpeg/` and made
//! executable on a Mac and Linux. The Mac app runs the game through CrossOver, but ffmpeg is a
//! Mac program run natively (arm64 or x64, whichever this app is).
//!
//! An ffmpeg already installed comes first (PATH, then where Homebrew, winget, Chocolatey,
//! Scoop and Linux packages put it), when `-version` runs and says 5 or newer and it has GIF and
//! an H.264 encoder; only without one is ffmpeg downloaded.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The release the pinned builds come from (in the downloaded file's name).
pub const VERSION: &str = "b6.1.1";
const BASE: &str = "https://github.com/eugeneware/ffmpeg-static/releases/download/b6.1.1";

/// This computer's build: (file, sha256 of the .gz, its size).
pub fn build() -> Option<(&'static str, &'static str, u64)> {
    if cfg!(all(windows, target_arch = "x86_64")) {
        Some(("ffmpeg-win32-x64.gz", "8883a3dffbd0a16cf4ef95206ea05283f78908dbfb118f73c83f4951dcc06d77", 29_581_307))
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some(("ffmpeg-darwin-arm64.gz", "8923876afa8db5585022d7860ec7e589af192f441c56793971276d450ed3bbfa", 19_246_198))
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        Some(("ffmpeg-darwin-x64.gz", "929b375c1182d956c51f7ac25e0b2b0411fb01f6f407aa15c9758efeb4242106", 25_296_431))
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some(("ffmpeg-linux-x64.gz", "bfe8a8fc511530457b528c48d77b5737527b504a3797a9bc4866aeca69c2dffa", 29_354_986))
    } else {
        None
    }
}

fn dir() -> PathBuf {
    crate::localdata::dir("tools/ffmpeg")
}

/// Where the downloaded program goes.
pub fn exe_path() -> PathBuf {
    dir().join(format!("ffmpeg-{VERSION}{}", if cfg!(windows) { ".exe" } else { "" }))
}

/// Written once the download was checked, unpacked and ran: from then on it's trusted.
fn mark() -> PathBuf {
    dir().join(format!("ffmpeg-{VERSION}.ok"))
}

/// Answers `-version` with "ffmpeg version <major>..." at `min` or newer.
fn runs(exe: &Path, min: u32) -> bool {
    let mut c = crate::sys::command(exe);
    c.arg("-hide_banner").arg("-version");
    let Some((true, out, _)) = crate::sys::run_output(c, Duration::from_secs(20)) else { return false };
    major(&out).is_some_and(|m| m >= min)
}

/// The major version in ffmpeg's `-version` line ("ffmpeg version 6.1.1-static ...",
/// "ffmpeg version n7.0 ..."); None for a git build without one.
pub fn major(version_text: &str) -> Option<u32> {
    let rest = version_text.lines().next()?.strip_prefix("ffmpeg version ")?;
    let digits: String = rest.trim_start_matches('n').chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// Where an installed ffmpeg may be: PATH first, then the package managers' usual places.
fn installed_places() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = crate::sys::find_tool("ffmpeg").into_iter().collect();
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    if cfg!(windows) {
        if let Some(l) = env("LOCALAPPDATA") {
            v.push(l.join(r"Microsoft\WinGet\Links\ffmpeg.exe"));
            // (winget's Gyan.FFmpeg package: Packages\Gyan.FFmpeg_...\ffmpeg-<version>-full_build\bin)
            if let Ok(rd) = std::fs::read_dir(l.join(r"Microsoft\WinGet\Packages")) {
                for pkg in rd.flatten().filter(|e| e.file_name().to_string_lossy().to_lowercase().contains("ffmpeg")) {
                    if let Ok(inner) = std::fs::read_dir(pkg.path()) {
                        v.extend(inner.flatten().map(|e| e.path().join(r"bin\ffmpeg.exe")));
                    }
                }
            }
        }
        if let Some(p) = env("ProgramData") {
            v.push(p.join(r"chocolatey\bin\ffmpeg.exe"));
        }
        if let Some(h) = env("USERPROFILE") {
            v.push(h.join(r"scoop\apps\ffmpeg\current\bin\ffmpeg.exe"));
            v.push(h.join(r"scoop\shims\ffmpeg.exe"));
        }
        v.push(PathBuf::from(r"C:\ffmpeg\bin\ffmpeg.exe"));
    } else {
        for d in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/snap/bin", "/opt/local/bin"] {
            v.push(Path::new(d).join("ffmpeg"));
        }
    }
    let mut seen = Vec::new();
    v.retain(|p| p.is_file() && !seen.contains(p) && {
        seen.push(p.clone());
        true
    });
    v
}

/// Fit for clips: runs, version 5 or newer, GIF and an H.264 encoder.
fn fit(p: &Path) -> bool {
    if !runs(p, 5) {
        return false;
    }
    let mut c = crate::sys::command(p);
    c.args(["-hide_banner", "-encoders"]);
    let Some((_, enc, _)) = crate::sys::run_output(c, Duration::from_secs(20)) else { return false };
    let has = |n: &str| enc.lines().any(|l| l.split_whitespace().nth(1) == Some(n));
    has("gif") && ["libx264", "h264_videotoolbox", "h264_mf", "h264_nvenc", "h264_qsv", "h264_amf", "libopenh264"].iter().any(|n| has(n))
}

/// The installed ffmpeg to use, if there's a fit one (looked for at most once a minute: it
/// runs each candidate). LS_FFMPEG_NO_SYSTEM=1 leaves it out (tests of the download).
pub fn installed() -> Option<PathBuf> {
    use std::sync::Mutex;
    use std::time::Instant;
    static SEEN: Mutex<Option<(Instant, Option<PathBuf>)>> = Mutex::new(None);
    if std::env::var_os("LS_FFMPEG_NO_SYSTEM").is_some() {
        return None;
    }
    let mut g = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((t, p)) = g.as_ref() {
        if t.elapsed() < Duration::from_secs(60) {
            return p.clone();
        }
    }
    let found = installed_places().into_iter().find(|p| fit(p));
    *g = Some((Instant::now(), found.clone()));
    found
}

/// Which ffmpeg a clip would use now: "installed", "downloaded", or None (it'll download).
pub fn source() -> Option<&'static str> {
    if installed().is_some() {
        Some("installed")
    } else if ready().is_some() {
        Some("downloaded")
    } else {
        None
    }
}

/// The downloaded ffmpeg, when it's here and was checked.
pub fn ready() -> Option<PathBuf> {
    let p = exe_path();
    (p.is_file() && mark().is_file()).then_some(p)
}

/// ffmpeg to use: an installed fit one, else the downloaded one, else it's downloaded now
/// (`progress(bytes, total)`). The error says what went wrong with the download.
pub fn ensure(progress: &dyn Fn(u64, u64)) -> Result<PathBuf, String> {
    if let Some(p) = installed().or_else(ready) {
        return Ok(p);
    }
    download(progress)
}

fn download(progress: &dyn Fn(u64, u64)) -> Result<PathBuf, String> {
    let (file, sha, size) = build().ok_or_else(|| crate::i18n::Msg::new("tools.clip.noFfmpegHere", "Clips can't be made on this kind of computer yet.").en())?;
    let gz = dir().join(file);
    crate::smartchat::runtime::download(&format!("{BASE}/{file}"), sha, &gz, "ffmpeg", &|got| progress(got, size))?;
    let exe = exe_path();
    let tmp = exe.with_extension("part");
    let unpack = || -> std::io::Result<()> {
        let mut d = flate2::read::GzDecoder::new(std::io::BufReader::new(std::fs::File::open(&gz)?));
        let mut out = std::fs::File::create(&tmp)?;
        // (a program, never more than a few hundred MB)
        std::io::copy(&mut (&mut d).take(512 << 20), &mut out)?;
        Ok(())
    };
    let r = unpack();
    let _ = std::fs::remove_file(&gz);
    r.map_err(|e| crate::i18n::Msg::new("tools.clip.ffmpegUnpack", "ffmpeg downloaded but couldn't be unpacked ({{reason}}). Try again.").arg("reason", &e).en())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755));
    }
    crate::sys::rename_over(&tmp, &exe).map_err(|e| e.to_string())?;
    if !runs(&exe, 6) {
        let _ = std::fs::remove_file(&exe);
        return Err(crate::i18n::Msg::new("tools.clip.ffmpegWontRun", "ffmpeg downloaded but doesn't run on this computer, so clips can't be made.").en());
    }
    let _ = std::fs::write(mark(), sha);
    Ok(exe)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(major("ffmpeg version 6.1.1-static https://johnvansickle.com\nbuilt with gcc"), Some(6));
        assert_eq!(major("ffmpeg version n7.0.2 Copyright"), Some(7));
        assert_eq!(major("ffmpeg version 4.4.2-0ubuntu0.22.04.1"), Some(4));
        assert_eq!(major("ffmpeg version N-112345-gabc"), None);
        assert_eq!(major("something else"), None);
        assert!(build().is_some());
    }
}
