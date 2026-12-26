//! Small cross-platform helpers: where the app keeps its files, HTTPS, finding
//! and running helper programs, and making sure child programs die with the app.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The app's own files (install records, caches, playit key): <config dir>/Loner-Strike.
/// An agent's visible test build on a computer whose real app is running: everything of its own
/// under this folder (LS_ISOLATED_APP_DIR when it was built; build it with TAURI_CONFIG giving it its
/// own identifier too, so its single-instance lock and window data are its own). Never set for a
/// release.
pub const ISOLATED: Option<&str> = option_env!("LS_ISOLATED_APP_DIR");

pub fn app_dir() -> PathBuf {
    // test builds (the Tools dev server, agents' test servers, cargo test) never touch the
    // real app's files: everything goes under LS_APP_DIR, or a scratch folder (QA4-CORE F6)
    #[cfg(test)]
    {
        let root = test_root();
        check_isolated_once(&root);
        return root;
    }
    #[allow(unreachable_code)]
    if let Some(d) = ISOLATED {
        return PathBuf::from(d).join("app");
    }
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("Loner-Strike")
}

/// A game file's path as a plugin or a list wrote it (models/player/x/x.mdl), checked before it's
/// joined to a game folder: a plain relative path under one of the game's asset folders, each part
/// a normal name. None for anything that could name another place: an absolute path (/etc/x), a
/// drive (C:\x), a UNC path (\\host\share\x, which on Windows would reach out to that host), any
/// backslash or colon, `..` or `.`.
pub fn game_asset_rel(rel: &str) -> Option<&Path> {
    const TOP: [&str; 6] = ["models", "sound", "sprites", "gfx", "maps", "overviews"];
    if rel.is_empty() || rel.len() > 255 || rel.contains(['\\', ':', '\0']) || rel.split('/').any(|s| s.is_empty() || s == "." || s == "..") {
        return None;
    }
    let p = Path::new(rel);
    if !p.components().all(|c| matches!(c, std::path::Component::Normal(_))) {
        return None;
    }
    match p.components().next() {
        Some(std::path::Component::Normal(top)) if TOP.iter().any(|t| top.eq_ignore_ascii_case(t)) => Some(p),
        _ => None,
    }
}

/// Test builds: where every app path goes (LS_APP_DIR, else a scratch folder in the temp folder).
#[cfg(test)]
pub fn test_root() -> PathBuf {
    std::env::var_os("LS_APP_DIR").map(PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join("loner-strike-test-app"))
}

/// Every folder and file the app keeps its own data in (settings, records, caches, downloads,
/// the window's data, the old panel's folder it adopts). In a test build all of them must be
/// under the test root, or the build refuses to go on.
#[cfg_attr(not(test), allow(dead_code))]
pub fn app_paths() -> Vec<(&'static str, PathBuf)> {
    let mut v = vec![
        ("the app folder", app_dir_unchecked()),
        ("settings.json", crate::app_api::settings_path()),
        ("the cache", cache_root()),
        ("setup's downloads", crate::setup::fetch::cache_dir()),
        ("the big folders", crate::localdata::local_root()),
    ];
    for rel in crate::localdata::BIG {
        v.push(("a big folder", crate::localdata::dir(rel)));
    }
    v.extend(window_data_dirs().into_iter().map(|d| ("the window's data", d)));
    if let Some(d) = old_panel_dir() {
        v.push(("the old panel's folder", d));
    }
    if let Some(d) = crate::setup::fetch::legacy_cache() {
        v.push(("the old installer's downloads", d));
    }
    v
}

#[cfg_attr(not(test), allow(dead_code))]
fn app_dir_unchecked() -> PathBuf {
    #[cfg(test)]
    return test_root();
    #[allow(unreachable_code)]
    if let Some(d) = ISOLATED {
        return PathBuf::from(d).join("app");
    }
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("Loner-Strike")
}

/// The paths of `app_paths` that aren't under `root` (a test build's check).
#[cfg_attr(not(test), allow(dead_code))]
pub fn outside(root: &Path, paths: &[(&'static str, PathBuf)]) -> Vec<String> {
    paths.iter().filter(|(_, p)| !p.starts_with(root)).map(|(what, p)| format!("{what}: {}", p.display())).collect()
}

/// A test build refuses to go on (panics) the first time an app path is asked for, if any of
/// them would be outside the test root: real app data is never written by a test.
#[cfg(test)]
fn check_isolated_once(root: &Path) {
    static CHECKED: OnceLock<()> = OnceLock::new();
    thread_local!(static CHECKING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if CHECKED.get().is_some() || CHECKING.with(|c| c.get()) {
        return;
    }
    CHECKING.with(|c| c.set(true));
    let bad = outside(root, &app_paths());
    CHECKING.with(|c| c.set(false));
    if !bad.is_empty() {
        panic!("Test build: these app paths aren't under the test folder {} (LS_APP_DIR), so nothing runs:\n{}", root.display(), bad.join("\n"));
    }
    let _ = CHECKED.set(());
}

/// The window's own data (a Tauri plugin's and the web view's folders).
pub fn window_data_dirs() -> Vec<PathBuf> {
    #[cfg(test)]
    return vec![test_root().join("window-data")];
    #[allow(unreachable_code)]
    [dirs::data_dir(), dirs::config_dir(), dirs::cache_dir()].into_iter().flatten().map(|d| d.join("gg.lonerstrike.app")).collect()
}

/// The app's cache (setup's downloads and work folders). On Windows not the system cache
/// folder's Loner-Strike: that's %LOCALAPPDATA%\Loner-Strike, where the installer puts the
/// app itself (installMode currentUser), so clearing the cache there deleted the app. It
/// goes in the app's own %LOCALAPPDATA%\gg.lonerstrike.app (the window's data is there too).
pub fn cache_root() -> PathBuf {
    #[cfg(test)]
    return test_root().join("system-cache");
    #[allow(unreachable_code)]
    if let Some(d) = ISOLATED {
        return PathBuf::from(d).join("cache");
    }
    let base = dirs::cache_dir().unwrap_or_else(std::env::temp_dir);
    if cfg!(windows) {
        base.join("gg.lonerstrike.app").join("cache")
    } else {
        base.join("Loner-Strike")
    }
}

/// The old Python panel's folder, to bring its records over the first time.
pub fn old_panel_dir() -> Option<PathBuf> {
    #[cfg(test)]
    return Some(test_root().join("CZ Control Panel"));
    #[allow(unreachable_code)]
    if let Some(d) = ISOLATED {
        return Some(PathBuf::from(d).join("CZ Control Panel"));
    }
    dirs::home_dir().map(|h| h.join("CZ Control Panel"))
}

/// Copies `from` to `to` if `to` doesn't exist yet (one-time move from the old panel).
/// Writes a file so readers only ever see the old or the new version: a temporary
/// file beside it (unique to this write), then renamed over it.
// ---- Remove everything under way ---------------------------------------------------------------
#[cfg(not(test))]
static REMOVING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
// (a test's own: tests share the process, and one test's removal must not hold back the others' writes)
#[cfg(test)]
thread_local!(static REMOVING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// Remove everything has started: nothing more is written into the app's own folders (U2, c13 Arch
/// bench: settings.json was written again while the folder was being deleted, so it stayed).
pub fn start_removing() {
    #[cfg(not(test))]
    REMOVING.store(true, std::sync::atomic::Ordering::SeqCst);
    #[cfg(test)]
    REMOVING.with(|r| r.set(true));
}

pub fn removing() -> bool {
    #[cfg(not(test))]
    return REMOVING.load(std::sync::atomic::Ordering::SeqCst);
    #[cfg(test)]
    REMOVING.with(|r| r.get())
}

/// A file in one of the app's own folders while Remove everything runs: not written.
pub fn held_back(path: &Path) -> bool {
    removing() && [app_dir(), cache_root()].iter().chain(window_data_dirs().iter()).any(|d| path.starts_with(d))
}

/// Deletes a folder, trying again for a moment while something still writes into it (a page's
/// last request, a background task finishing); what's left after that is reported.
pub fn remove_dir_settled(d: &Path, keep: &[&str]) -> Vec<String> {
    let mut failed = vec![];
    for i in 0..10 {
        failed.clear();
        if !d.exists() {
            break;
        }
        if keep.is_empty() {
            if let Err(e) = std::fs::remove_dir_all(d) {
                failed.push(format!("{} ({e})", d.display()));
            }
        } else {
            for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                if keep.iter().any(|k| e.file_name().to_string_lossy().eq_ignore_ascii_case(k)) {
                    continue;
                }
                let p = e.path();
                let r = if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
                if let Err(err) = r {
                    failed.push(format!("{} ({err})", p.display()));
                }
            }
        }
        if failed.is_empty() {
            break;
        }
        if i < 9 {
            std::thread::sleep(Duration::from_millis(200));
        }
    }
    failed
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    if held_back(path) {
        return Ok(());
    }
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let tmp = path.with_file_name(format!(".{name}.{}-{}.tmp", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    std::fs::write(&tmp, bytes)?;
    rename_over(&tmp, path)
}

/// write_atomic for a file holding keys: only this user can read it (on the Mac and Linux;
/// Windows keeps the app's folder to its user already). The file is never readable by
/// others, not even for a moment while it's written.
pub fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};
    if held_back(path) {
        return Ok(());
    }
    static N: AtomicU64 = AtomicU64::new(0);
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let tmp = path.with_file_name(format!(".{name}.{}-{}.tmp", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    let written = o.open(&tmp).and_then(|mut f| f.write_all(bytes).and_then(|_| f.sync_all()));
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    rename_over(&tmp, path)
}

/// A key file saved before write_private existed: made readable by this user only.
pub fn tighten(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if std::fs::metadata(path).is_ok_and(|m| m.permissions().mode() & 0o077 != 0) {
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
        }
    }
    #[cfg(not(unix))]
    let _ = path;
}

/// write_private for a secret in a game or server folder (gamesecrets.rs, users.ini): only this
/// user can read it, as the game and every server the app starts run as this user. In a folder
/// another user owns (an imported server that runs as its own user), the file is written in
/// place and keeps its owner and mode, so that user's server can still read it. A link is
/// followed, not replaced.
pub fn write_secret(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let path = &real_file(path);
    if another_users(path) {
        return std::fs::write(path, bytes);
    }
    write_private(path, bytes)
}

/// write_secret for Latin-1 text
pub fn write_secret_latin1(path: &Path, text: &str) -> std::io::Result<()> {
    write_secret(path, &latin1_bytes(text))
}

/// A secret written before write_secret existed: only this user can read it (left alone in
/// another user's folder).
pub fn tighten_secret(path: &Path) {
    let path = &real_file(path);
    if path.is_file() && !another_users(path) {
        tighten(path);
    }
}

/// What a link points at; any other path as it is
fn real_file(path: &Path) -> PathBuf {
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    }
    path.to_path_buf()
}

/// Whether a file or the folder it's in is another user's
fn another_users(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let me = unsafe { libc::geteuid() };
        [Some(path), path.parent()].into_iter().flatten().any(|p| std::fs::metadata(p).is_ok_and(|m| m.uid() != me))
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        false
    }
}

/// Moves a finished temporary file over `path`. On Windows an antivirus scan or the game
/// reading the file can hold it for a moment, which fails the rename: tried a few times
/// before giving up. The temporary file is removed when it fails.
pub fn rename_over(tmp: &Path, path: &Path) -> std::io::Result<()> {
    // (Windows: a read-only target can't be replaced; players mark config.cfg read-only)
    if cfg!(windows) {
        make_writable(path);
    }
    let mut tries = 0;
    loop {
        match std::fs::rename(tmp, path) {
            Ok(()) => return Ok(()),
            Err(e) if cfg!(windows) && tries < 5 && transient_lock(&e) => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(60 * tries));
            }
            Err(e) => {
                let _ = std::fs::remove_file(tmp);
                return Err(e);
            }
        }
    }
}

/// A Windows error that usually clears by itself in a moment: access denied (5) while an
/// antivirus or the indexer has the file, the file in use by another process (32: Rust calls
/// it "uncategorized", not PermissionDenied) or a part of it locked (33).
pub fn transient_lock(e: &std::io::Error) -> bool {
    e.kind() == std::io::ErrorKind::PermissionDenied || matches!(e.raw_os_error(), Some(5 | 32 | 33))
}

/// A Windows error from changing a file another program holds: a lock, or a program or library
/// that's loaded (1224)
pub fn in_use(e: &std::io::Error) -> bool {
    cfg!(windows) && (transient_lock(e) || e.raw_os_error() == Some(1224))
}

/// Does something to a file, again for a few seconds while another program holds it (a server
/// that's just ended, an antivirus scan).
pub fn retry_in_use<T>(op: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    retry_while(Duration::from_secs(5), in_use, op)
}

fn retry_while<T>(limit: Duration, again: impl Fn(&std::io::Error) -> bool, mut op: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    let until = Instant::now() + limit;
    loop {
        match op() {
            Err(e) if again(&e) && Instant::now() < until => std::thread::sleep(Duration::from_millis(200)),
            r => return r,
        }
    }
}

/// Whether another program holds a file so that it can't be changed (Windows; nothing is changed)
pub fn locked(path: &Path) -> bool {
    cfg!(windows) && matches!(std::fs::OpenOptions::new().write(true).open(path), Err(e) if matches!(e.raw_os_error(), Some(32 | 33 | 1224)))
}

/// Windows: no "has stopped working" or "can't find a file" boxes for this app and every
/// program it starts (they inherit the error mode): a crashed hlds.exe exits at once, so the
/// server watcher and the crash records see it, instead of sitting behind a dialog until
/// someone clicks. (Valve's own fatal-error message boxes still show.)
pub fn quiet_crash_dialogs() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn SetErrorMode(mode: u32) -> u32;
        }
        const SEM_FAILCRITICALERRORS: u32 = 0x0001;
        const SEM_NOGPFAULTERRORBOX: u32 = 0x0002;
        const SEM_NOOPENFILEERRORBOX: u32 = 0x8000;
        // (SAFETY: SetErrorMode only sets this process's error mode flags)
        unsafe {
            let old = SetErrorMode(0);
            SetErrorMode(old | SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX);
        }
    }
}

/// Windows: the app's own standard handles (its output and error, when it was started with them
/// sent to a file or a pipe: a script, `tauri dev`) aren't handed down to the programs it starts.
/// Windows gives a child every handle that can be inherited, and a server kept running after the
/// app closes held them for as long as it ran: the file stayed locked, so the next start of the
/// app with the same output file failed before the app even ran, and a pipe never reached its
/// end (Windows 10, 2026-12-03). A child that's meant to share them still gets them: Rust passes
/// it copies made for it.
pub fn keep_std_handles() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{SetHandleInformation, HANDLE_FLAG_INHERIT};
        #[link(name = "kernel32")]
        extern "system" {
            fn GetStdHandle(which: u32) -> *mut std::ffi::c_void;
        }
        // STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE
        for which in [-10i32 as u32, -11i32 as u32, -12i32 as u32] {
            // (SAFETY: GetStdHandle returns this process's own handle or null/-1; only the
            // inherit flag of a real one is changed)
            unsafe {
                let h = GetStdHandle(which);
                if !h.is_null() && h as isize != -1 {
                    SetHandleInformation(h as _, HANDLE_FLAG_INHERIT, 0);
                }
            }
        }
    }
}

/// A UDP port nothing holds: tried on every address and, when the server binds one, on that
/// address too (on Windows a bind to all addresses can succeed while another program holds the
/// port on one of them).
///
/// On Windows it's looked up in the system's list of UDP ports instead (GetExtendedUdpTable) and
/// nothing is bound: the app binding a port on every address makes Windows' firewall ask about
/// Loner-Strike itself ("allow public and private networks to access this app?"), which a check
/// before Career's hidden server did on the r62 Windows bench. Any program on the port, on any
/// address, makes it taken there.
pub fn udp_port_free(ip: Option<&str>, port: u16) -> bool {
    #[cfg(windows)]
    if let Some(held) = win_udp::ports() {
        return !held.contains(&port);
    }
    let all = std::net::UdpSocket::bind(("0.0.0.0", port)).is_ok();
    let one = match ip.filter(|i| !i.is_empty()) {
        Some(i) => std::net::UdpSocket::bind((i, port)).is_ok(),
        None => std::net::UdpSocket::bind(("127.0.0.1", port)).is_ok(),
    };
    all && one
}

/// The UDP ports programs hold on this computer's IPv4 addresses (GetExtendedUdpTable's basic
/// table: an address and a port per socket). None: the list couldn't be read.
#[cfg(windows)]
mod win_udp {
    #[link(name = "iphlpapi")]
    extern "system" {
        fn GetExtendedUdpTable(table: *mut u8, size: *mut u32, order: i32, af: u32, class: i32, reserved: u32) -> u32;
    }
    const AF_INET: u32 = 2;
    const UDP_TABLE_BASIC: i32 = 0;
    const ERROR_INSUFFICIENT_BUFFER: u32 = 122;

    pub fn ports() -> Option<std::collections::HashSet<u16>> {
        let mut size = 0u32;
        let mut buf: Vec<u8> = Vec::new();
        for _ in 0..4 {
            // (SAFETY: the table is written into buf, at most `size` bytes, which it says it needs)
            let r = unsafe { GetExtendedUdpTable(if buf.is_empty() { std::ptr::null_mut() } else { buf.as_mut_ptr() }, &mut size, 0, AF_INET, UDP_TABLE_BASIC, 0) };
            match r {
                0 if !buf.is_empty() => return parse(&buf),
                0 | ERROR_INSUFFICIENT_BUFFER => buf = vec![0u8; size as usize + 256],
                _ => return None,
            }
            size = buf.len() as u32;
        }
        None
    }

    /// MIB_UDPTABLE: a u32 count, then each row's address and port (u32 each, the port's two bytes
    /// first, in network order)
    pub(super) fn parse(b: &[u8]) -> Option<std::collections::HashSet<u16>> {
        let n = u32::from_le_bytes(b.get(..4)?.try_into().ok()?) as usize;
        let mut out = std::collections::HashSet::new();
        for i in 0..n {
            let row = b.get(4 + i * 8..4 + i * 8 + 8)?;
            out.insert(u16::from_be_bytes([row[4], row[5]]));
        }
        Some(out)
    }
}

/// Two Windows paths name the same folder: case-blind for every letter (not only ASCII:
/// D:\Игры and d:\игры), "/" and "\" alike, a trailing separator ignored, a "\\?\" prefix
/// dropped.
pub fn same_windows_path(a: &str, b: &str) -> bool {
    let norm = |s: &str| {
        let s = s.replace('/', "\\");
        let s = s.strip_prefix("\\\\?\\").unwrap_or(&s).to_string();
        s.trim_end_matches('\\').to_lowercase()
    };
    norm(a) == norm(b)
}

/// A JSON file that's there but doesn't parse is kept aside (name.bad) rather than
/// silently replaced by an empty one on the next save.
pub fn set_aside(path: &Path) {
    if path.is_file() {
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let _ = std::fs::rename(path, path.with_file_name(format!("{name}.bad")));
    }
}

/// A JSON object file; missing is empty, and one that doesn't parse is set aside first.
/// A text file: None if it isn't there. Other errors (often another program, like an
/// antivirus, holding it for a moment on Windows) are retried briefly first.
pub fn read_text(path: &Path) -> std::io::Result<Option<String>> {
    let mut tries = 0;
    loop {
        match std::fs::read_to_string(path) {
            Ok(t) => return Ok(Some(t)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) if tries >= 5 => return Err(e),
            Err(_) => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(60));
            }
        }
    }
}

pub fn read_json_map(path: &Path) -> serde_json::Map<String, serde_json::Value> {
    match read_text(path).ok().flatten().ok_or(()) {
        Ok(t) => serde_json::from_str::<serde_json::Value>(&t).ok().and_then(|v| v.as_object().cloned()).unwrap_or_else(|| {
            set_aside(path);
            Default::default()
        }),
        Err(_) => Default::default(),
    }
}

/// Waits for a program we started and don't need anything back from, on its own
/// thread, so it doesn't stay behind as a zombie until the app quits.
pub fn reap(mut child: Child) {
    std::thread::spawn(move || {
        let _ = child.wait();
    });
}

pub fn adopt(from: &Path, to: &Path) {
    if !to.exists() && from.is_file() {
        if let Some(d) = to.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::copy(from, to);
    }
}

/// An address on this computer or the local network: loopback, private, link-local, CGNAT
/// (100.64/10), 0.0.0.0/8, broadcast, multicast. IPv6 forms of an IPv4 address (mapped ::ffff:,
/// compatible ::a.b.c.d, NAT64 64:ff9b::/96) are judged as that IPv4 address (2.0 security review).
pub fn local_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => local_v4(v4),
        std::net::IpAddr::V6(v6) => {
            let s = v6.segments();
            let embedded = if s[..5] == [0, 0, 0, 0, 0] && (s[5] == 0xffff || (s[5] == 0 && (s[6] != 0 || s[7] > 1))) {
                // ::ffff:a.b.c.d (mapped) and ::a.b.c.d (compatible; :: and ::1 are IPv6's own)
                Some(std::net::Ipv4Addr::new((s[6] >> 8) as u8, s[6] as u8, (s[7] >> 8) as u8, s[7] as u8))
            } else if s[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
                // NAT64's well-known prefix
                Some(std::net::Ipv4Addr::new((s[6] >> 8) as u8, s[6] as u8, (s[7] >> 8) as u8, s[7] as u8))
            } else {
                None
            };
            if let Some(v4) = embedded {
                return local_v4(v4);
            }
            v6.is_loopback() || v6.is_unspecified() || v6.is_multicast()
                // unique local fc00::/7, link-local fe80::/10, the old site-local fec0::/10, NAT64's local-use 64:ff9b:1::/48
                || (s[0] & 0xfe00) == 0xfc00 || (s[0] & 0xffc0) == 0xfe80 || (s[0] & 0xffc0) == 0xfec0 || (s[0] == 0x64 && s[1] == 0xff9b && s[2] == 1)
        }
    }
}

fn local_v4(ip: std::net::Ipv4Addr) -> bool {
    let o = ip.octets();
    o[0] == 0 || ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.is_broadcast() || ip.is_multicast() || (o[0] == 100 && (o[1] & 0xc0) == 64)
}

/// A URL's host is this computer or the local network by its own text: an address (local_ip) or
/// localhost. A name is judged by what it resolves to, when it's connected to (RedirectDns).
fn local_host(u: &reqwest::Url) -> bool {
    let Some(h) = u.host_str() else { return true };
    match h.trim_start_matches('[').trim_end_matches(']').parse::<std::net::IpAddr>() {
        Ok(ip) => local_ip(ip),
        Err(_) => h.eq_ignore_ascii_case("localhost") || h.to_ascii_lowercase().ends_with(".localhost"),
    }
}

/// Host names a request from a public address was just redirected to (lower case, when): for a
/// short while, their local addresses are dropped when connecting (RedirectDns), so a name that
/// resolves to this computer or the LAN (127.0.0.1.nip.io, DNS rebinding) leads nowhere.
static REDIRECTED_TO: Mutex<Option<std::collections::HashMap<String, Instant>>> = Mutex::new(None);
const REDIRECT_HOLD: Duration = Duration::from_secs(120);

fn hold_redirect_target(host: &str) {
    let mut g = REDIRECTED_TO.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(Default::default);
    m.retain(|_, at| at.elapsed() < REDIRECT_HOLD);
    m.insert(host.to_ascii_lowercase(), Instant::now());
}

fn redirect_target(host: &str) -> bool {
    REDIRECTED_TO.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&host.to_ascii_lowercase())).is_some_and(|at| at.elapsed() < REDIRECT_HOLD)
}

/// The app's HTTP clients' name lookups: a name a public address redirected to (REDIRECTED_TO)
/// connects only to public addresses, whatever its DNS says by then. The rule is on the address
/// connected to, not on the name's text.
pub struct RedirectDns;

impl reqwest::dns::Resolve for RedirectDns {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let host = name.as_str().to_ascii_lowercase();
        Box::pin(async move {
            let all: Vec<std::net::SocketAddr> = tokio::net::lookup_host((host.as_str(), 0)).await?.collect();
            let held = redirect_target(&host);
            let keep = public_only(all, held);
            if keep.is_empty() {
                return Err(format!("{host} leads only to this computer or the local network").into());
            }
            Ok(Box::new(keep.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

fn public_only(all: Vec<std::net::SocketAddr>, held: bool) -> Vec<std::net::SocketAddr> {
    if held {
        all.into_iter().filter(|a| !local_ip(a.ip())).collect()
    } else {
        all
    }
}

/// Redirects the app's HTTP clients follow (2.0 security review): never from https:// down to
/// http:// (a download is checked by its hash, but SteamCMD's isn't, and a page's answer would be
/// readable on the way), never from a public address to this computer or the local network (by
/// the address, or by the addresses the name has when it's connected to: RedirectDns), at most 10.
pub fn redirect_policy() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|attempt| {
        let first = attempt.previous().first().cloned();
        match redirect_refused(first.as_ref(), attempt.url(), attempt.previous().len()) {
            Some(why) => attempt.error(why),
            None => {
                if let Some(h) = redirect_hold(first.as_ref(), attempt.url()) {
                    hold_redirect_target(&h);
                }
                attempt.follow()
            }
        }
    })
}

fn redirect_refused(first: Option<&reqwest::Url>, to: &reqwest::Url, hops: usize) -> Option<&'static str> {
    if hops >= 10 {
        return Some("too many redirects");
    }
    let first_https = first.map_or(true, |u| u.scheme() == "https");
    match to.scheme() {
        "https" => {}
        "http" if !first_https => {}
        _ => return Some("redirected away from https"),
    }
    if local_host(to) && !first.is_some_and(local_host) {
        return Some("redirected to a local address");
    }
    None
}

/// The name whose local addresses are dropped for this redirect: another host's name, from a
/// request that started at a public one
fn redirect_hold(first: Option<&reqwest::Url>, to: &reqwest::Url) -> Option<String> {
    let host = to.host_str()?;
    if host.trim_start_matches('[').trim_end_matches(']').parse::<std::net::IpAddr>().is_ok() || first.is_some_and(local_host) {
        return None;
    }
    (first.and_then(|f| f.host_str()).map(str::to_ascii_lowercase).as_deref() != Some(&host.to_ascii_lowercase())).then(|| host.to_ascii_lowercase())
}

/// The name lookups every client that takes redirect_policy takes with it (RedirectDns)
pub fn redirect_dns() -> std::sync::Arc<RedirectDns> {
    std::sync::Arc::new(RedirectDns)
}

/// A blocking HTTPS client. Only use from std threads or spawn_blocking.
/// For big downloads: hours for the whole download (a slow connection still gets there; a
/// dropped one is resumed), and keepalives so a dead connection is noticed.
pub fn http_download() -> &'static reqwest::blocking::Client {
    static CLIENT: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
        reqwest::blocking::Client::builder()
            .connect_timeout(Duration::from_secs(15))
            .tcp_keepalive(Duration::from_secs(30))
            .timeout(Duration::from_secs(3 * 3600))
            .redirect(redirect_policy())
            .dns_resolver(redirect_dns())
            .build()
            .expect("https client")
    })
}

pub fn http() -> &'static reqwest::blocking::Client {
    static CLIENT: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
        reqwest::blocking::Client::builder()
            .connect_timeout(Duration::from_secs(15))
            .redirect(redirect_policy())
            .dns_resolver(redirect_dns())
            .build()
            .expect("https client")
    })
}

/// GoldSrc text is Latin-1: every byte is one character.
pub fn read_latin1(path: &Path) -> std::io::Result<String> {
    std::fs::read(path).map(|b| b.iter().map(|&c| c as char).collect())
}

/// A player's file the app is about to change (userconfig.cfg), read byte for byte: one that isn't
/// there is empty; any other error is returned, never taken as empty (writing then would wipe it).
pub fn read_latin1_for_change(path: &Path) -> std::io::Result<String> {
    match read_latin1(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        r => r,
    }
}

/// Clears a file's read-only mark (some guides tell people to set it on liblist.gam), so a
/// repair can write it.
pub fn make_writable(path: &Path) {
    if let Ok(meta) = std::fs::metadata(path) {
        let mut perms = meta.permissions();
        if perms.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            perms.set_readonly(false);
            let _ = std::fs::set_permissions(path, perms);
        }
    }
}

pub fn write_latin1(path: &Path, text: &str) -> std::io::Result<()> {
    std::fs::write(path, latin1_bytes(text))
}

/// write_latin1, but written whole or not at all (write_atomic): for a config the game or
/// the plugin reads, which a crash part way mustn't leave cut short.
pub fn write_latin1_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    write_atomic(path, &latin1_bytes(text))
}

pub(crate) fn latin1_bytes(text: &str) -> Vec<u8> {
    text.chars().map(|c| if (c as u32) < 256 { c as u8 } else { b'?' }).collect()
}

/// A settings file with names people typed (weapons.ini, classes.ini, creatures.ini, modes.ini):
/// UTF-8, which the plugins pass on as it is and the game draws (docs/notes/I18N-SCRIPTS.md).
/// A line that isn't (Latin-1, from before 1.2 or by hand) is read as Latin-1.
pub fn read_game_text(path: &Path) -> std::io::Result<String> {
    std::fs::read(path).map(|b| game_text(&b))
}

/// read_game_text's decoding.
pub fn game_text(bytes: &[u8]) -> String {
    if let Ok(t) = std::str::from_utf8(bytes) {
        return t.to_string();
    }
    let mut out = String::with_capacity(bytes.len() + 16);
    for line in bytes.split_inclusive(|b| *b == b'\n') {
        match std::str::from_utf8(line) {
            Ok(t) => out.push_str(t),
            Err(_) => out.extend(line.iter().map(|b| *b as char)),
        }
    }
    out
}

/// Writes a file read_game_text reads, whole or not at all.
pub fn write_game_text_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    write_atomic(path, &game_bytes(text))
}

/// write_game_text_atomic's encoding: UTF-8. A line read as Latin-1 by code that doesn't know
/// better (each byte of its UTF-8 a character) goes back as the bytes it was, not encoded twice.
pub fn game_bytes(text: &str) -> Vec<u8> {
    if text.is_ascii() {
        return text.as_bytes().to_vec();
    }
    let mut out = Vec::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let raw: Option<Vec<u8>> = if line.is_ascii() { None } else { line.chars().map(|c| u8::try_from(c as u32).ok()).collect() };
        match raw.filter(|b| std::str::from_utf8(b).is_ok()) {
            Some(b) => out.extend(b),
            None => out.extend_from_slice(line.as_bytes()),
        }
    }
    out
}

/// A program the app ships for Linux servers, read whole: the file itself, or its .gz (the
/// Linux build ships them gzipped: the AppImage's packager, linuxdeploy, rewrites every Linux
/// program it bundles, which would break their checksums). The path is the plain file's.
pub fn read_shipped(bin: &Path) -> Option<Vec<u8>> {
    if bin.is_file() {
        return std::fs::read(bin).ok();
    }
    let gz = std::fs::File::open(PathBuf::from(format!("{}.gz", bin.display()))).ok()?;
    let mut out = Vec::new();
    // (a few MB at most; anything far bigger isn't it)
    std::io::Read::read_to_end(&mut std::io::Read::take(flate2::read::GzDecoder::new(gz), 256 << 20), &mut out).ok()?;
    // (an empty one: a build without that program)
    (!out.is_empty()).then_some(out)
}

/// Whether read_shipped finds `bin` (it or its .gz)
pub fn shipped_here(bin: &Path) -> bool {
    bin.is_file() || PathBuf::from(format!("{}.gz", bin.display())).is_file()
}

/// A program on PATH, or in one of the usual extra places (Homebrew on a Mac).
/// Where a program shipped with the app may be: next to the app's own program, or in its
/// resources (inside a Mac .app too).
pub fn bundled_places(file: &str) -> Vec<PathBuf> {
    let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) else { return Vec::new() };
    vec![d.join(file), d.join("resources").join(file), d.join("../Resources").join(file), d.join("../Resources/resources").join(file)]
}

pub fn find_tool(name: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    if let Some(path) = std::env::var_os("PATH") {
        for d in std::env::split_paths(&path) {
            let p = d.join(&exe);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    ["/opt/homebrew/bin", "/usr/local/bin"].iter().map(|d| Path::new(d).join(&exe)).find(|p| p.is_file())
}

/// A folder or file path as typed or pasted: no surrounding spaces or quotes (Windows
/// "Copy as path" adds them) and no trailing slash, except on a drive root like D:\.
pub fn clean_path(s: &str) -> String {
    let t = s.trim().trim_matches(['"', '\'']).trim();
    let bare = t.trim_end_matches(['/', '\\']);
    if bare.is_empty() {
        return t.chars().take(1).collect();
    }
    if bare.len() == 2 && bare.ends_with(':') {
        return format!("{bare}\\");
    }
    bare.to_string()
}

/// A canonical path without Windows' \\?\ prefix, which many programs (and people) can't read.
pub fn canonical(p: &Path) -> std::io::Result<PathBuf> {
    let c = p.canonicalize()?;
    let s = c.to_string_lossy();
    Ok(if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{rest}"))
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        c
    })
}

// ---- the AppImage's own environment, kept from the programs the app starts -------------------
//
// The AppImage's AppRun puts its own folders first in LD_LIBRARY_PATH, PATH and XDG_DATA_DIRS, and
// its GTK hook points GIO, GDK, GTK and GStreamer at the libraries inside it (all Ubuntu 22.04's).
// The app needs them; a program from the computer it starts doesn't: with them, Arch's own
// update-desktop-database loaded the AppImage's older glib and failed (c13 Arch bench A4), and the
// same went for xdg-open and the browser, Steam and the game, a server and every other helper. So
// every child gets the environment the person's desktop gave the AppImage: the AppImage's folders
// taken out of the path lists, and the variables only the AppImage set taken away.

/// Lists of folders the AppImage puts its own in front of.
const APPIMAGE_PATH_LISTS: &[&str] = &[
    "LD_LIBRARY_PATH", "PATH", "XDG_DATA_DIRS", "XDG_CONFIG_DIRS", "GST_PLUGIN_SYSTEM_PATH", "GST_PLUGIN_SYSTEM_PATH_1_0", "GST_PLUGIN_PATH",
    "GST_PLUGIN_PATH_1_0", "GI_TYPELIB_PATH", "GIO_EXTRA_MODULES", "GTK_PATH", "PYTHONPATH", "PYTHONHOME", "PERLLIB", "QT_PLUGIN_PATH", "GSETTINGS_SCHEMA_DIR",
];
/// Variables the AppImage (its runtime, AppRun or GTK hook) sets for itself.
const APPIMAGE_OWN: &[&str] = &[
    "APPDIR", "APPIMAGE", "ARGV0", "OWD", "APPIMAGE_GTK_THEME", "GTK_THEME", "GTK_DATA_PREFIX", "GTK_EXE_PREFIX", "GTK_IM_MODULE_FILE", "GIO_MODULE_DIR",
    "GDK_PIXBUF_MODULE_FILE", "GST_PLUGIN_SCANNER", "GST_PLUGIN_SCANNER_1_0", "GST_PTP_HELPER", "GST_PTP_HELPER_1_0", "GST_REGISTRY", "GST_REGISTRY_1_0",
    "WEBKIT_EXEC_PATH", "FONTCONFIG_FILE", "FONTCONFIG_PATH",
];

/// The AppImage's own folder, when the app runs from one (its runtime sets both).
pub fn appimage_dir() -> Option<PathBuf> {
    if !cfg!(target_os = "linux") || std::env::var_os("APPIMAGE").is_none() {
        return None;
    }
    std::env::var_os("APPDIR").map(PathBuf::from).filter(|d| d.is_dir())
}

/// What a child program gets for `key` (whose value here is `value`), running from the AppImage
/// at `appdir`: None to leave it out. A path list keeps only folders outside the AppImage; a
/// variable only the AppImage sets goes, unless it was the person's own (not pointing into it)
/// and the AppImage never sets it to something of its own (APPDIR, GTK_THEME and the like always go).
pub fn host_value(key: &str, value: &str, appdir: &Path) -> Option<String> {
    let mine = appdir.to_string_lossy();
    let mine = mine.trim_end_matches('/');
    let inside = |v: &str| {
        let v = v.trim();
        !mine.is_empty() && (v == mine || v.strip_prefix(mine).is_some_and(|rest| rest.starts_with('/')))
    };
    if APPIMAGE_PATH_LISTS.contains(&key) {
        let kept: Vec<&str> = value.split(':').filter(|p| !p.is_empty() && !inside(p)).collect();
        return (!kept.is_empty()).then(|| kept.join(":"));
    }
    if APPIMAGE_OWN.contains(&key) {
        return None;
    }
    (!inside(value)).then(|| value.to_string())
}

/// The environment the app was given, as a child should see it: (key, value or None to remove).
/// Empty when the app isn't an AppImage (nothing changes).
pub fn host_env() -> Vec<(String, Option<String>)> {
    let Some(appdir) = appimage_dir() else { return vec![] };
    std::env::vars_os()
        .filter_map(|(k, v)| {
            let (k, v) = (k.to_string_lossy().into_owned(), v.to_string_lossy().into_owned());
            let kept = host_value(&k, &v, &appdir);
            (kept.as_deref() != Some(v.as_str())).then_some((k, kept))
        })
        .collect()
}

/// `var` as a child program should see it (LD_LIBRARY_PATH for a game or server that adds its own
/// folder in front: never the AppImage's).
pub fn host_var(key: &str) -> Option<String> {
    let v = std::env::var(key).ok()?;
    match appimage_dir() {
        Some(appdir) => host_value(key, &v, &appdir),
        None => Some(v),
    }
}

/// The app set GDK_BACKEND=x11 for its own window (linuxdesktop::use_xwayland: the person hadn't
/// set one): it's the app's alone, so no program it starts gets it (STAB L3: a browser started by
/// "Open in browser" on a Wayland desktop would run under XWayland, blurry with fractional scaling)
static APP_GDK_BACKEND: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// linuxdesktop::use_xwayland set GDK_BACKEND itself
pub fn app_set_gdk_backend() {
    APP_GDK_BACKEND.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Applies host_env to a command; and its folder, when the app's own is inside the AppImage (its
/// runtime starts the app there): the home folder, so a program left running (the browser, the game)
/// isn't in a folder that's gone once the AppImage closes. A folder the caller sets wins. The
/// GDK_BACKEND the app set for itself (app_set_gdk_backend) is left out, AppImage or not.
pub fn to_host(c: &mut Command) -> &mut Command {
    for (k, v) in host_env() {
        match v {
            Some(v) => c.env(k, v),
            None => c.env_remove(k),
        };
    }
    if APP_GDK_BACKEND.load(std::sync::atomic::Ordering::SeqCst) {
        c.env_remove("GDK_BACKEND");
    }
    if let Some(appdir) = appimage_dir() {
        if std::env::current_dir().is_ok_and(|d| d.starts_with(&appdir)) {
            if let Some(home) = dirs::home_dir() {
                c.current_dir(home);
            }
        }
    }
    c
}

/// A Command for a program of the computer's (or one of the app's own helpers): the AppImage's
/// environment taken out (see above). Every program the app starts is made with this, `command`
/// or `guarded_command`.
pub fn host_command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = Command::new(program);
    to_host(&mut c);
    c
}

/// A Command that doesn't flash a console window on Windows (and, from the AppImage, without its
/// environment: host_command).
pub fn command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut c = host_command(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

/// The AI helpers (llama-server, ls-tts, ls-intent, ls-voice) run a step below the game: when the
/// processor is short, the game's frames come first and a reply or a voice line waits a little.
/// Windows: BELOW_NORMAL_PRIORITY_CLASS; Linux and macOS: nice 5 (one step down, not idle).
/// Measured on the PC (Ryzen 3950X, AI Conversation Light on the processor, 2026-12-26): with the
/// helper's threads on every core, a game-like 100 fps thread's slowest 1% of frames went from 16.4
/// to 11.1 ms and replies stayed at 0.6-0.7 s; with spare cores, replies took the same; with 27 of 32
/// threads busy elsewhere, about 0.2 s longer (1.0 -> 1.2 s). Every core held by programs at normal
/// priority leaves a helper little time: its reply or line then comes too late, and the bots type
/// or say a pack line, as with any late one.
pub fn helper_priority(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS
        cmd.creation_flags(0x0800_0000 | 0x0000_4000);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY: setpriority only changes the new process's own scheduling, between fork and exec
        unsafe {
            cmd.pre_exec(|| {
                libc::setpriority(libc::PRIO_PROCESS, 0, 5);
                Ok(())
            });
        }
    }
}

/// Runs a command and returns (success, stdout, stderr), killing it after `timeout`.
pub fn run_output(mut cmd: Command, timeout: Duration) -> Option<(bool, String, String)> {
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().ok()?;
    let out = child.stdout.take();
    let err = child.stderr.take();
    let read = |s: Option<std::process::ChildStdout>| {
        std::thread::spawn(move || {
            let mut v = Vec::new();
            if let Some(mut s) = s {
                let _ = std::io::Read::read_to_end(&mut s, &mut v);
            }
            v
        })
    };
    let t_out = read(out);
    let t_err = std::thread::spawn(move || {
        let mut v = Vec::new();
        if let Some(mut s) = err {
            let _ = std::io::Read::read_to_end(&mut s, &mut v);
        }
        v
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if start.elapsed() > timeout => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(_) => break None,
        }
    };
    let o = String::from_utf8_lossy(&t_out.join().unwrap_or_default()).to_string();
    let e = String::from_utf8_lossy(&t_err.join().unwrap_or_default()).to_string();
    Some((status.map(|s| s.success()).unwrap_or(false), o, e))
}

// ---- child programs that must not outlive the app -----------------------------

static CHILDREN: Mutex<Vec<u32>> = Mutex::new(Vec::new());

/// Makes sure `child` is stopped when the app quits, even though Tauri ends the
/// process with exit() (so nothing gets dropped).
/// Unix: an atexit hook sends it SIGTERM. Windows: a job object that kills its
/// members when the app's handle to it closes (also on a crash).
pub fn tie_to_app(child: &Child) {
    #[cfg(unix)]
    {
        static HOOK: std::sync::Once = std::sync::Once::new();
        extern "C" fn on_exit() {
            if let Ok(list) = CHILDREN.try_lock() {
                for &pid in list.iter() {
                    unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
                }
            }
        }
        HOOK.call_once(|| unsafe {
            libc::atexit(on_exit);
        });
        CHILDREN.lock().unwrap().push(child.id());
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::JobObjects::*;
        static JOB: OnceLock<usize> = OnceLock::new();
        let job = *JOB.get_or_init(|| unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job.is_null() {
                return 0;
            }
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const std::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            );
            job as usize
        });
        if job != 0 {
            unsafe { AssignProcessToJobObject(job as _, child.as_raw_handle() as _) };
        }
        CHILDREN.lock().unwrap().push(child.id());
    }
}

/// The AI programs (llama-server, ls-intent, ls-tts, Play's ls-voice) end with the app on every
/// system, a crash or kill -9 included, so a model is only loaded while it's used. The app keeps each
/// one's stdin open and never writes to it: the system closes it when the app ends, however it ends.
/// - Our own programs watch their stdin (`--parent-stdin`, or Play's ls-voice --mic) and quit when it
///   closes.
/// - A program that doesn't (llama-server) runs under GUARD on a Mac and Linux.
/// - Windows: also tie_to_app's job object, which kills its members when the app's handle closes.
///
/// (Linux's PR_SET_PDEATHSIG isn't used: it fires when the *thread* that started the program ends, and
/// starts happen on tokio's blocking threads, which end after 10 s idle: the model would be killed
/// while it's in use.)
///
/// Spawns `cmd` with its stdin as that pipe and ties it to the app. The returned Child holds the pipe:
/// keep it (not its stdin taken) until the program is stopped (stop_child).
pub fn spawn_tied(mut cmd: Command) -> std::io::Result<Child> {
    cmd.stdin(Stdio::piped());
    let child = cmd.spawn()?;
    tie_to_app(&child);
    Ok(child)
}

/// The guard (POSIX sh) a program that doesn't watch its stdin runs under: `sh -c GUARD ls-guard
/// <program> <args>…`. The program gets /dev/null as its stdin and the guard's stdout and stderr;
/// a watcher (the shell's own `read`, no extra program) waits on the app's pipe and, once it closes,
/// ends the program (SIGTERM, then SIGKILL after 3 s). SIGTERM to the guard (stop_child) is passed on
/// and the guard waits for the program; if the guard itself is killed, the watcher is still there and
/// ends the program once stop_child drops the pipe. The guard exits with the program's status.
#[cfg(unix)]
pub const GUARD: &str = r#"exec 3<&0 0</dev/null
"$@" 3<&- &
p=$!
trap 'kill -TERM $p 2>/dev/null' TERM INT HUP
( while read -r _ <&3; do :; done; kill -TERM $p 2>/dev/null || exit 0; for i in 1 2 3 4 5 6; do sleep 0.5; kill -0 $p 2>/dev/null || exit 0; done; kill -KILL $p 2>/dev/null ) &
w=$!
exec 3<&-
while :; do wait $p; r=$?; kill -0 $p 2>/dev/null || break; done
kill $w 2>/dev/null
exit $r"#;

/// A Command for a program that doesn't end by itself when the app does (llama-server): under GUARD on
/// a Mac and Linux, as it is on Windows (tie_to_app's job object). Spawn it with spawn_tied; its
/// arguments, environment and folder are set on the returned Command as usual.
pub fn guarded_command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    #[cfg(unix)]
    {
        let mut c = host_command("/bin/sh");
        c.args(["-c", GUARD, "ls-guard"]).arg(program);
        c
    }
    #[cfg(not(unix))]
    command(program)
}

pub fn untie(child_id: u32) {
    CHILDREN.lock().unwrap().retain(|&p| p != child_id);
}

/// Asks a child to stop (SIGTERM on Unix), then kills it if it hasn't after `grace`.
pub fn stop_child(mut child: Child, grace: Duration) {
    untie(child.id());
    if matches!(child.try_wait(), Ok(Some(_))) {
        return;
    }
    #[cfg(unix)]
    unsafe {
        libc::kill(child.id() as libc::pid_t, libc::SIGTERM);
    }
    #[cfg(not(unix))]
    let _ = grace;
    #[cfg(unix)]
    {
        let start = Instant::now();
        while start.elapsed() < grace {
            if matches!(child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Seconds since 1970, as Python's time.time().
pub fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

/// "YYYYmmdd-HHMMSS" (UTC), for backup file names.
pub fn stamp() -> String {
    stamp_at(now() as i64)
}

/// "YYYYmmdd-HHMMSS" in the computer's own time (with its summer time), as the game's and the
/// other logs write theirs: the error log's lines (diagnostics.rs)
pub fn local_stamp() -> String {
    let t = now() as i64;
    stamp_at(t + crate::career::pace::offset(t))
}

/// "YYYYmmdd-HHMMSS" for `secs` since 1970
fn stamp_at(secs: i64) -> String {
    let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    // civil-from-days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}{m:02}{d:02}-{:02}{:02}{:02}", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// A new, empty, uniquely named folder inside `parent`.
pub fn make_temp_dir(parent: &Path, prefix: &str) -> std::io::Result<PathBuf> {
    use rand::Rng;
    std::fs::create_dir_all(parent)?;
    for _ in 0..20 {
        let n: u64 = rand::thread_rng().gen();
        let p = parent.join(format!("{prefix}{n:016x}"));
        match std::fs::create_dir(&p) {
            Ok(()) => return Ok(p),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::other("couldn't make a temporary folder"))
}

#[cfg(test)]
mod host_env_tests {
    use super::host_value;
    use std::path::Path;

    /// A4 (c13 Arch bench): a program the AppImage starts gets the person's own environment
    #[test]
    fn the_appimages_own_environment_stays_with_it() {
        let app = Path::new("/tmp/.mount_Loner-abc");
        assert_eq!(host_value("LD_LIBRARY_PATH", "/tmp/.mount_Loner-abc/usr/lib/:/tmp/.mount_Loner-abc/usr/lib/x86_64-linux-gnu/:/opt/mine/lib", app).as_deref(), Some("/opt/mine/lib"));
        assert_eq!(host_value("LD_LIBRARY_PATH", "/tmp/.mount_Loner-abc/usr/lib/", app), None);
        assert_eq!(host_value("PATH", "/tmp/.mount_Loner-abc/usr/bin/:/usr/local/bin:/usr/bin", app).as_deref(), Some("/usr/local/bin:/usr/bin"));
        assert_eq!(host_value("XDG_DATA_DIRS", "/tmp/.mount_Loner-abc//usr/share:/usr/share:/usr/local/share", app).as_deref(), Some("/usr/share:/usr/local/share"));
        for k in ["GIO_MODULE_DIR", "GDK_PIXBUF_MODULE_FILE", "GTK_EXE_PREFIX", "APPDIR", "APPIMAGE", "GTK_THEME"] {
            assert_eq!(host_value(k, "/tmp/.mount_Loner-abc//usr/lib/gio/modules", app), None, "{k}");
        }
        // the person's own values stay, and a folder that only starts the same way isn't the AppImage's
        assert_eq!(host_value("HOME", "/home/p", app).as_deref(), Some("/home/p"));
        assert_eq!(host_value("STEAM_RUNTIME", "/tmp/.mount_Loner-abcdef/x", app).as_deref(), Some("/tmp/.mount_Loner-abcdef/x"));
        assert_eq!(host_value("SOMETHING", "/tmp/.mount_Loner-abc/usr/x", app), None);
    }
}

#[cfg(test)]
mod tests {
    use std::process::Stdio;

    /// STAB L3: the GDK_BACKEND=x11 the app set for its own window never reaches a program it starts
    /// (a browser, the file manager, the game); one the person set themselves is theirs and stays
    #[test]
    fn the_apps_own_gdk_backend_stays_the_apps() {
        let gdk = |c: &std::process::Command| c.get_envs().find(|(k, _)| *k == "GDK_BACKEND").map(|(_, v)| v.map(|v| v.to_os_string()));
        super::app_set_gdk_backend();
        let c = super::host_command("xdg-open");
        assert_eq!(gdk(&c), Some(None), "taken out of the child's environment");
        let c = super::command("xdg-open");
        assert_eq!(gdk(&c), Some(None));
        // (a caller that sets one itself, after: theirs)
        let mut c = super::host_command("x");
        c.env("GDK_BACKEND", "wayland");
        assert_eq!(gdk(&c), Some(Some("wayland".into())));
    }

    #[test]
    fn stamp_shape() {
        let s = super::stamp();
        assert_eq!(s.len(), 15);
        assert!(s.starts_with("20"));
    }

    fn pid_alive(pid: u32) -> bool {
        #[cfg(unix)]
        {
            // (a zombie isn't running: ps says Z)
            let st = std::process::Command::new("ps").args(["-o", "stat=", "-p", &pid.to_string()]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
            !st.is_empty() && !st.starts_with('Z')
        }
        #[cfg(windows)]
        {
            let mut c = super::command("tasklist");
            c.args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"]);
            super::run_output(c, std::time::Duration::from_secs(5)).is_some_and(|(_, out, _)| out.contains(&format!("\"{pid}\"")))
        }
    }

    /// Not a test on its own: the "app" the next test starts and kills. It starts a long-running
    /// program the way llama-server is started (guarded_command + spawn_tied), writes the program's pid
    /// and waits to be killed.
    #[test]
    #[ignore]
    fn fake_app_with_a_sidecar() {
        let Ok(out) = std::env::var("LS_FAKE_APP_OUT") else { return };
        let out = std::path::PathBuf::from(out);
        #[cfg(unix)]
        let (cmd, pid_from_file) = {
            // (exec keeps the shell's pid: the pid written is the sleeping program's)
            let mut c = super::guarded_command("/bin/sh");
            c.args(["-c", &format!("echo $$ > '{}'; exec sleep 120", out.with_extension("prog").display())]);
            (c, true)
        };
        #[cfg(windows)]
        let (cmd, pid_from_file) = {
            let mut c = super::guarded_command("ping");
            c.args(["-n", "120", "127.0.0.1"]);
            c.stdout(Stdio::null());
            (c, false)
        };
        let child = super::spawn_tied(cmd).unwrap();
        if !pid_from_file {
            std::fs::write(out.with_extension("prog"), child.id().to_string()).unwrap();
        }
        std::fs::write(&out, child.id().to_string()).unwrap();
        std::thread::sleep(std::time::Duration::from_secs(120));
        drop(child);
    }

    /// The app killed outright (kill -9; TerminateProcess on Windows, as Task Manager does): the program
    /// it started (llama-server's way) is gone within a few seconds.
    #[test]
    fn a_tied_program_ends_when_the_app_is_killed() {
        use std::time::{Duration, Instant};
        let d = std::env::temp_dir().join(format!("ls-tied-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        let out = d.join("fake-app.txt");
        let _ = std::fs::remove_file(&out);
        let _ = std::fs::remove_file(out.with_extension("prog"));
        let mut app = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "sys::tests::fake_app_with_a_sidecar", "--ignored", "--nocapture", "--test-threads=1"])
            .env("LS_FAKE_APP_OUT", &out)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let start = Instant::now();
        let prog = loop {
            if let Some(p) = std::fs::read_to_string(out.with_extension("prog")).ok().and_then(|s| s.trim().parse::<u32>().ok()).filter(|_| out.exists()) {
                break p;
            }
            assert!(start.elapsed() < Duration::from_secs(30), "the fake app didn't start its program");
            std::thread::sleep(Duration::from_millis(50));
        };
        std::thread::sleep(Duration::from_millis(300));
        assert!(pid_alive(prog), "the program runs while the app does");
        app.kill().unwrap();
        let _ = app.wait();
        let killed = Instant::now();
        while pid_alive(prog) && killed.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(100));
        }
        let took = killed.elapsed();
        let _ = std::fs::remove_dir_all(&d);
        assert!(!pid_alive(prog), "the program outlived the app");
        assert!(took < Duration::from_secs(5), "it took {took:?}");
    }
}

/// Whether Counter-Strike or Condition Zero (hl.exe) is running. Setup won't change
/// the game's files while it is: Windows locks them, and the game would crash.
/// Closes the game (hl.exe) and waits up to 15 seconds for it to be gone.
pub fn close_game() -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let mut c = command("/usr/bin/pkill");
        c.args(["-if", r"\\hl\.exe"]);
        let _ = run_output(c, Duration::from_secs(5));
    }
    #[cfg(windows)]
    {
        let mut c = command("taskkill");
        c.args(["/IM", "hl.exe", "/F"]);
        let _ = run_output(c, Duration::from_secs(5));
    }
    #[cfg(target_os = "linux")]
    for (pid, _) in linux_games() {
        // SAFETY: a plain signal to a process of this user's
        unsafe { libc::kill(pid, libc::SIGTERM) };
    }
    for _ in 0..30 {
        if !game_running() {
            // Steam takes a moment to see the game has gone before it starts it again
            std::thread::sleep(Duration::from_secs(3));
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    Err("Counter-Strike didn't close. Quit it yourself and try again.".into())
}

pub fn game_running() -> bool {
    // (tests that run a server copy as the person's own game: steam.rs TEST_LAUNCH)
    #[cfg(test)]
    if crate::steam::TEST_LAUNCH.lock().map(|l| l.is_some()).unwrap_or(false) {
        return crate::steam::TEST_GAME_UP.load(std::sync::atomic::Ordering::SeqCst);
    }
    #[cfg(target_os = "macos")]
    {
        // under CrossOver the game shows up as ...\Half-Life\hl.exe (not hlds.exe, the server)
        let mut c = command("/usr/bin/pgrep");
        c.args(["-if", r"\\hl\.exe"]);
        matches!(run_output(c, Duration::from_secs(3)), Some((true, out, _)) if !out.trim().is_empty())
    }
    #[cfg(windows)]
    {
        let mut c = command("tasklist");
        c.args(["/FI", "IMAGENAME eq hl.exe", "/NH"]);
        matches!(run_output(c, Duration::from_secs(5)), Some((_, out, _)) if out.to_lowercase().contains("hl.exe"))
    }
    #[cfg(target_os = "linux")]
    {
        !linux_games().is_empty()
    }
    #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
    false
}

/// The game's processes on Linux with their Half-Life folders, from /proc: the native game
/// (hl_linux), and the Windows one under Proton (hl.exe, whose command line names it the Wine
/// way: Z:\home\...\Half-Life\hl.exe, Z: being /, or under Proton 11 S:\steamapps\...).
#[cfg(target_os = "linux")]
pub fn linux_games() -> Vec<(i32, std::path::PathBuf)> {
    let Ok(rd) = std::fs::read_dir("/proc") else { return vec![] };
    rd.flatten()
        .filter_map(|e| {
            let pid: i32 = e.file_name().to_str()?.parse().ok()?;
            if let Ok(exe) = std::fs::read_link(e.path().join("exe")) {
                if exe.file_name()? == "hl_linux" {
                    return Some((pid, exe.parent().map(|p| p.to_path_buf()).unwrap_or_default()));
                }
            }
            let cmd = std::fs::read(e.path().join("cmdline")).ok()?;
            let first = String::from_utf8_lossy(cmd.split(|b| *b == 0).next()?).to_string();
            // (Proton maps the Steam library to its own drive, S: in Proton 11: the prefix's
            // dosdevices links say where each drive is)
            let drive = |letter: char| {
                let env = std::fs::read(e.path().join("environ")).ok()?;
                let prefix = env.split(|b| *b == 0).find_map(|v| v.strip_prefix(b"WINEPREFIX="))?;
                let devices = std::path::PathBuf::from(String::from_utf8_lossy(prefix).to_string()).join("dosdevices");
                let target = std::fs::read_link(devices.join(format!("{}:", letter.to_ascii_lowercase()))).ok()?;
                Some(devices.join(target))
            };
            proton_game_dir(&first, drive).map(|d| (pid, d))
        })
        .collect()
}

/// The Half-Life folder from a Proton game's first argument: a Wine path to hl.exe
/// ("Z:\\home\\me\\...\\Half-Life\\hl.exe", Z: being /; another drive through `drive`, which
/// gives where a drive letter points: "S:\\steamapps\\common\\Half-Life\\hl.exe" with S: the
/// Steam folder) or a plain Linux path to it; None for anything else.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn proton_game_dir(arg0: &str, drive: impl Fn(char) -> Option<std::path::PathBuf>) -> Option<std::path::PathBuf> {
    let b = arg0.as_bytes();
    let p = if b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\' {
        let rest = arg0[3..].replace('\\', "/");
        let letter = b[0] as char;
        if letter.eq_ignore_ascii_case(&'z') { std::path::PathBuf::from("/").join(rest) } else { drive(letter)?.join(rest) }
    } else if arg0.starts_with('/') {
        std::path::PathBuf::from(arg0)
    } else {
        return None;
    };
    p.file_name()?.to_str()?.eq_ignore_ascii_case("hl.exe").then(|| p.parent().map(|d| d.to_path_buf())).flatten()
}

/// The folders the running game (hl.exe) was started from, as the system names them: a full
/// Windows path on Windows; under CrossOver the Windows path from its command line.
pub fn running_game_dirs() -> Vec<String> {
    #[cfg(target_os = "macos")]
    {
        let mut c = command("/usr/bin/pgrep");
        c.args(["-ifl", r"\\hl\.exe"]);
        match run_output(c, Duration::from_secs(3)) {
            Some((true, out, _)) => out.lines().filter_map(game_dir_in).collect(),
            _ => Vec::new(),
        }
    }
    #[cfg(windows)]
    {
        let mut c = command("powershell");
        // (UTF-8 out: Windows PowerShell otherwise writes the old code page, and a folder like
        // D:\Игры would come back garbled and never match)
        c.args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "[Console]::OutputEncoding=[Text.Encoding]::UTF8; (Get-Process hl -ErrorAction SilentlyContinue).Path",
        ]);
        match run_output(c, Duration::from_secs(8)) {
            // (a line that still came back garbled can't be compared: left out)
            Some((_, out, _)) => out.lines().filter(|l| !l.contains('\u{FFFD}')).filter_map(game_dir_in).collect(),
            _ => Vec::new(),
        }
    }
    #[cfg(target_os = "linux")]
    {
        linux_games().into_iter().map(|(_, d)| d.to_string_lossy().to_string()).collect()
    }
    #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
    Vec::new()
}

/// The folder before \hl.exe in a process line or path ("C:\Games\Half-Life\hl.exe -steam"
/// -> "C:\Games\Half-Life").
pub(crate) fn game_dir_in(line: &str) -> Option<String> {
    // (ASCII lowercase keeps byte positions the same as the line's)
    let low = line.to_ascii_lowercase();
    let at = low.find("\\hl.exe")?;
    // the drive: a letter just before the first ":\" (not any earlier letter, like CrossOver's C)
    let b = line.as_bytes();
    let start = line[..at].find(":\\").filter(|&i| i > 0 && b[i - 1].is_ascii_alphabetic()).map(|i| i - 1).unwrap_or(0);
    Some(line[start..at].trim().to_string())
}

/// Whether a running game's folder (a Windows path) is the game folder Loner-Strike set up
/// (this computer's path to it: under CrossOver, inside the bottle). Compared by the folders'
/// own names and, on Windows, the whole path.
pub fn same_game_dir(running: &str, ours: &Path) -> bool {
    let name = |s: &str| s.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or("").to_lowercase();
    if cfg!(windows) {
        return same_windows_path(running, &ours.to_string_lossy());
    }
    if cfg!(target_os = "linux") {
        let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        return real(Path::new(running)) == real(ours);
    }
    name(running) == name(&ours.to_string_lossy())
}

#[cfg(test)]
mod windows_tests {
    use super::*;

    /// 2.0 security review: no redirect down to http://, none from outside to this computer or the LAN
    #[test]
    fn redirects_never_downgrade_or_go_local() {
        let u = |s: &str| reqwest::Url::parse(s).unwrap();
        let ok = |from: &str, to: &str| redirect_refused(Some(&u(from)), &u(to), 1).is_none();
        assert!(ok("https://gamebanana.com/dl/1", "https://files.gamebanana.com/x.zip"));
        assert!(ok("http://fastdl.example.com/cstrike", "http://fastdl.example.com/cstrike/"));
        assert!(ok("http://fastdl.example.com/cstrike", "https://fastdl.example.com/cstrike/"));
        for (from, to) in [
            ("https://gamebanana.com/dl/1", "http://files.gamebanana.com/x.zip"),
            ("https://gamebanana.com/dl/1", "https://127.0.0.1:8027/api/cmd"),
            ("https://gamebanana.com/dl/1", "https://192.168.1.1/admin"),
            ("https://gamebanana.com/dl/1", "https://10.0.0.5/"),
            ("https://gamebanana.com/dl/1", "https://0.1.2.3/"),
            ("https://gamebanana.com/dl/1", "https://100.64.0.1/"),
            ("https://gamebanana.com/dl/1", "https://[::1]/"),
            ("https://gamebanana.com/dl/1", "https://[fd00::1]/"),
            ("https://gamebanana.com/dl/1", "https://[::ffff:127.0.0.1]/"),
            ("https://gamebanana.com/dl/1", "https://[::ffff:100.64.0.1]/"),
            ("https://gamebanana.com/dl/1", "https://[64:ff9b::a00:1]/"),
            ("https://gamebanana.com/dl/1", "https://localhost/"),
            ("https://gamebanana.com/dl/1", "https://169.254.169.254/latest/meta-data"),
            ("https://gamebanana.com/dl/1", "file:///etc/passwd"),
            ("http://fastdl.example.com/", "http://192.168.0.2/"),
        ] {
            assert!(!ok(from, to), "{from} -> {to}");
        }
        // a local address may go on to itself (llama-server, the app's own)
        assert!(ok("http://127.0.0.1:8080/health", "http://127.0.0.1:8080/health/"));
        assert!(redirect_refused(Some(&u("https://a.example.com/")), &u("https://b.example.com/"), 10).is_some(), "at most 10");
        // a name another public host redirects to is held: its local addresses are dropped when
        // connecting (127.0.0.1.nip.io, DNS rebinding); the same host, an address, or a request
        // that started locally isn't
        assert_eq!(redirect_hold(Some(&u("https://gamebanana.com/dl/1")), &u("https://127.0.0.1.nip.io/x")).as_deref(), Some("127.0.0.1.nip.io"));
        assert_eq!(redirect_hold(Some(&u("https://gamebanana.com/dl/1")), &u("https://GameBanana.com/dl/2")), None);
        assert_eq!(redirect_hold(Some(&u("https://gamebanana.com/dl/1")), &u("https://93.184.216.34/")), None);
        assert_eq!(redirect_hold(Some(&u("http://192.168.1.5/fastdl")), &u("http://nas.lan/fastdl")), None);
    }

    /// SEC-L2: every HTTP client the app builds follows redirects only by redirect_policy, with
    /// its name lookups (RedirectDns), or never follows one (the pinned shared-control clients): no
    /// client of its own (the downloads' had none) is led to this computer or the local network
    #[test]
    fn every_http_client_takes_the_redirect_guard() {
        fn walk(d: &Path, out: &mut Vec<PathBuf>) {
            for e in std::fs::read_dir(d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        let mut files = vec![];
        walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
        let mut clients = 0;
        // (put together here, so this test isn't one)
        let builder = ["Client", "::builder()"].concat();
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap();
            for (at, _) in text.match_indices(&builder) {
                let chain = &text[at..at + text[at..].find(".build()").unwrap_or(text.len() - at)];
                let guarded = chain.contains(".redirect(redirect_policy())") || chain.contains(".redirect(sys::redirect_policy())") || chain.contains(".redirect(crate::sys::redirect_policy())");
                let dns = chain.contains(".dns_resolver(redirect_dns())") || chain.contains(".dns_resolver(sys::redirect_dns())") || chain.contains(".dns_resolver(crate::sys::redirect_dns())");
                let never = chain.contains(".redirect(reqwest::redirect::Policy::none())");
                assert!((guarded && dns) || never, "{}: a client without the redirect guard: {chain}", f.display());
                clients += 1;
            }
        }
        assert!(clients >= 5, "{clients}");
    }

    /// 2.0 security review: one IPv4 rule for every form of an address
    #[test]
    fn local_addresses_in_every_form() {
        let ip = |s: &str| s.parse::<std::net::IpAddr>().unwrap();
        for l in [
            "127.0.0.1", "127.9.9.9", "10.1.2.3", "172.16.0.1", "192.168.1.1", "169.254.169.254", "0.0.0.0", "0.1.2.3", "100.64.0.1", "100.127.255.255", "255.255.255.255", "224.0.0.1",
            "::1", "::", "fe80::1", "fc00::1", "fd12::3", "fec0::1", "ff02::1",
            "::ffff:127.0.0.1", "::ffff:10.0.0.1", "::ffff:100.64.0.1", "::ffff:0.0.0.0", "::ffff:169.254.1.1",
            "::127.0.0.1", "::10.0.0.1", "64:ff9b::7f00:1", "64:ff9b::a00:1", "64:ff9b::6440:1", "64:ff9b:1::1",
        ] {
            assert!(local_ip(ip(l)), "{l}");
        }
        for p in ["8.8.8.8", "1.1.1.1", "100.128.0.1", "93.184.216.34", "2606:4700::1111", "::ffff:8.8.8.8", "64:ff9b::808:808", "::8.8.8.8"] {
            assert!(!local_ip(ip(p)), "{p}");
        }
    }

    /// 2.0 security review: the rule holds on the address connected to. A held name (one a public
    /// host redirected to) that resolves to this computer leads nowhere; the same name not held
    /// resolves as usual.
    #[test]
    fn a_held_name_never_connects_locally() {
        use reqwest::dns::Resolve;
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let resolve = |name: &str| rt.block_on(RedirectDns.resolve(name.parse().unwrap())).map(|a| a.collect::<Vec<_>>());
        let before = resolve("localhost").expect("localhost resolves");
        assert!(before.iter().all(|a| a.ip().is_loopback()));
        hold_redirect_target("LocalHost");
        assert!(resolve("localhost").is_err(), "held: only local addresses, so none");
        let mixed = vec!["127.0.0.1:0".parse().unwrap(), "[::ffff:10.0.0.1]:0".parse().unwrap(), "93.184.216.34:0".parse().unwrap()];
        assert_eq!(public_only(mixed.clone(), true), vec!["93.184.216.34:0".parse::<std::net::SocketAddr>().unwrap()]);
        assert_eq!(public_only(mixed.clone(), false), mixed);
        REDIRECTED_TO.lock().unwrap().as_mut().unwrap().remove("localhost");
    }

    /// QA4-CORE F6: under test every app path (settings.json, the cache, setup's downloads, the
    /// big folders, the window's data, the old panel's folder, servers by default) is in the
    /// test folder, and one outside it is caught
    #[test]
    fn test_builds_keep_every_app_path_in_the_test_folder() {
        let root = super::test_root();
        let paths = super::app_paths();
        assert!(paths.len() >= 10, "{paths:?}");
        assert!(super::outside(&root, &paths).is_empty(), "{:?}", super::outside(&root, &paths));
        assert_eq!(crate::app_api::settings_path(), root.join("settings.json"));
        assert!(super::cache_root().starts_with(&root) && crate::setup::fetch::cache_dir().starts_with(&root));
        assert!(crate::setup::fetch::legacy_cache().is_none());
        let client = crate::steam::Install { hl: "/x/Half-Life".into(), kind: "crossover".into(), bottle: Some("Steam".into()), games: vec!["cstrike".into()], dedicated: false };
        assert!(crate::servers::default_root(&client).unwrap().starts_with(&root));
        let mut bad = paths.clone();
        bad.push(("settings.json", std::path::PathBuf::from("/Users/someone/Library/Application Support/Loner-Strike/settings.json")));
        assert_eq!(super::outside(&root, &bad).len(), 1);
    }


    #[test]
    fn windows_paths_compare_like_windows() {
        assert!(same_windows_path(r"D:\Игры\Steam\steamapps\common\Half-Life\", r"d:\игры\steam\steamapps\common\half-life"));
        assert!(same_windows_path(r"C:/Users/Zoë/Games/Half-Life", r"c:\users\ZOË\games\half-life"));
        assert!(same_windows_path(r"\\?\C:\Program Files (x86)\Steam", r"C:\Program Files (x86)\Steam\"));
        assert!(same_windows_path(r"\\server\share\Half-Life", r"\\SERVER\Share\half-life"));
        assert!(!same_windows_path(r"C:\Half-Life", r"D:\Half-Life"));
    }

    #[test]
    fn a_port_another_program_holds_isnt_free() {
        let held = std::net::UdpSocket::bind(("127.0.0.1", 0)).unwrap();
        let port = held.local_addr().unwrap().port();
        assert!(!udp_port_free(None, port), "held on 127.0.0.1");
        assert!(!udp_port_free(Some("127.0.0.1"), port));
        drop(held);
        assert!(udp_port_free(None, port));
    }

    #[test]
    fn lock_errors_that_clear_by_themselves() {
        for code in [5, 32, 33] {
            assert!(transient_lock(&std::io::Error::from_raw_os_error(code)), "{code}");
        }
        assert!(transient_lock(&std::io::Error::from(std::io::ErrorKind::PermissionDenied)));
        assert!(!transient_lock(&std::io::Error::from(std::io::ErrorKind::NotFound)));
    }

    /// A file in use is tried again until it's free, or the time is up
    #[test]
    fn a_file_in_use_is_tried_again() {
        let held = || std::io::Error::from_raw_os_error(32);
        let mut tries = 0;
        let r = retry_while(Duration::from_secs(5), |e| e.raw_os_error() == Some(32), || {
            tries += 1;
            if tries < 3 { Err(held()) } else { Ok(tries) }
        });
        assert_eq!(r.unwrap(), 3, "freed in time");
        let t = Instant::now();
        assert!(retry_while(Duration::from_millis(300), |_| true, || Err::<(), _>(held())).is_err());
        assert!(t.elapsed() >= Duration::from_millis(300), "not freed: it gives up");
        // another error isn't waited for
        let mut tries = 0;
        let r: std::io::Result<()> = retry_while(Duration::from_secs(5), |e| e.raw_os_error() == Some(32), || {
            tries += 1;
            Err(std::io::Error::from_raw_os_error(2))
        });
        assert!(r.is_err() && tries == 1);
    }

    #[test]
    fn read_only_files_can_be_made_writable() {
        let d = std::env::temp_dir().join(format!("ls-ro-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("config.cfg");
        std::fs::write(&f, "a").unwrap();
        let mut p = std::fs::metadata(&f).unwrap().permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&f, p).unwrap();
        make_writable(&f);
        assert!(!std::fs::metadata(&f).unwrap().permissions().readonly());
        std::fs::write(&f, "b").unwrap();
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[cfg(test)]
mod path_tests {
    use super::clean_path;
    #[test]
    fn cleans() {
        assert_eq!(clean_path(r#"  "C:\Games\Half-Life\"  "#), r"C:\Games\Half-Life");
        assert_eq!(clean_path("D:\\"), "D:\\");
        assert_eq!(clean_path("D:"), "D:\\");
        assert_eq!(clean_path("/"), "/");
        assert_eq!(clean_path("'/Users/me/key'"), "/Users/me/key");
        assert_eq!(clean_path(""), "");
    }

    #[test]
    fn proton_game_folder() {
        use super::proton_game_dir;
        use std::path::PathBuf;
        let none = |_: char| None;
        assert_eq!(proton_game_dir(r"Z:\home\me\.local\share\Steam\steamapps\common\Half-Life\hl.exe", none).unwrap(), PathBuf::from("/home/me/.local/share/Steam/steamapps/common/Half-Life"));
        assert_eq!(proton_game_dir("/mnt/lib/steamapps/common/Half-Life/HL.EXE", none).unwrap(), PathBuf::from("/mnt/lib/steamapps/common/Half-Life"));
        assert_eq!(proton_game_dir(r"C:\windows\system32\steam.exe", none), None);
        assert_eq!(proton_game_dir("/usr/bin/bash", none), None);
        // Proton 11 (seen 2026-11-24): the Steam library as S:
        let s = |l: char| (l == 'S').then(|| PathBuf::from("/home/me/.local/share/Steam"));
        assert_eq!(proton_game_dir(r"S:\steamapps\common\Half-Life\hl.exe", s).unwrap(), PathBuf::from("/home/me/.local/share/Steam/steamapps/common/Half-Life"));
        assert_eq!(proton_game_dir(r"S:\steamapps\common\Half-Life\hl.exe", none), None);
    }

    #[test]
    fn running_game_folder() {
        use super::{game_dir_in, same_game_dir};
        assert_eq!(game_dir_in(r"12345 C:\Program Files (x86)\Steam\steamapps\common\Half-Life\hl.exe -steam -game czero").as_deref(), Some(r"C:\Program Files (x86)\Steam\steamapps\common\Half-Life"));
        assert_eq!(game_dir_in(r"F:\Counter-Strike Condition Zero 1.2 build 2771\hl.exe").as_deref(), Some(r"F:\Counter-Strike Condition Zero 1.2 build 2771"));
        assert_eq!(game_dir_in("bash something"), None);
        assert_eq!(game_dir_in(r"812 /Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine C:\Games\Half-Life\hl.exe -steam").as_deref(), Some(r"C:\Games\Half-Life"));
        if cfg!(target_os = "linux") {
            // the native game's own folder, from /proc: compared as paths
            let ours = std::path::Path::new("/home/x/.local/share/Steam/steamapps/common/Half-Life");
            assert!(same_game_dir("/home/x/.local/share/Steam/steamapps/common/Half-Life", ours));
            assert!(!same_game_dir("/mnt/games/SteamLibrary/steamapps/common/Half-Life", ours));
        } else if !cfg!(windows) {
            let ours = std::path::Path::new("/Users/x/Library/Application Support/CrossOver/Bottles/Steam/drive_c/Program Files (x86)/Steam/steamapps/common/Half-Life");
            assert!(same_game_dir(r"C:\Program Files (x86)\Steam\steamapps\common\Half-Life", ours));
            assert!(!same_game_dir(r"F:\Counter-Strike Condition Zero 1.2 build 2771", ours));
        }
    }
}

#[cfg(test)]
mod game_text_tests {
    use super::*;

    #[test]
    fn names_in_any_alphabet_survive_a_game_file() {
        let d = make_temp_dir(&std::env::temp_dir(), "ls-gametext").unwrap();
        let p = d.join("weapons.ini");
        for name in ["Мышь", "Ёх", "等离子步枪", "Łódź ćma", "Işık Ğ", "Café", "日本語", "à"] {
            let text = format!("[a]\r\nname = {name}\r\n");
            write_game_text_atomic(&p, &text).unwrap();
            assert_eq!(std::fs::read(&p).unwrap(), text.as_bytes(), "{name}");
            assert_eq!(read_game_text(&p).unwrap(), text);
            // read the old way and written back: the same file
            write_game_text_atomic(&p, &read_latin1(&p).unwrap()).unwrap();
            assert_eq!(read_game_text(&p).unwrap(), text, "{name}");
        }
        // a line from before, in Latin-1, next to a new one
        std::fs::write(&p, b"name = Caf\xe9\nname = \xd0\x9c\n").unwrap();
        assert_eq!(read_game_text(&p).unwrap(), "name = Café\nname = М\n");
        let _ = std::fs::remove_dir_all(&d);
    }
}
