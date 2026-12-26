//! Crash or quit: why a Career night's game stopped (the crash rule, consequences.rs).
//!
//! A stopped night goes on from its last finished round, everyone at $4500. On Hardcore a second
//! counted stop of the same night is a forfeit. A genuine crash never counts as a stop; leaving
//! (disconnecting, quitting the game, closing its window, leaving the server) does, so quitting on
//! an eco for the $4500 stays honest. Each stop is judged crash / quit / unknown from what it
//! left behind, written in the night's `stoplog` and the career's journal with the evidence, and
//! told to the player in plain words.
//!
//! What's looked at (gather), on Windows, macOS (the game in CrossOver) and Linux (native or Proton):
//! - **The game's own word** (gm_scrim, every platform): career_live.json's `end` is "left" or
//!   "shutdown" when the server shut down cleanly (disconnect, quit, the window closed), and
//!   "fatal" with the text when the engine's Sys_Error told the game DLL (FM_Sys_Error) before
//!   the game closed. Nothing: the game went without a word (crashed, killed, the power went).
//! - **How the game process ended** (watch, while the app runs): Windows holds a handle to hl.exe
//!   and reads its exit code (0 clean, 0xC0000005 and the like a crash, 1 a kill from Task
//!   Manager or taskkill) and sees an engine "Fatal Error" box; Linux reads /proc (CoreDumping,
//!   a zombie's exit status) and a Proton game's winedbg; macOS sees CrossOver's crash dialog
//!   (winedbg) next to hl.exe. The game isn't the app's child (Steam starts it), so on macOS and
//!   Linux the exit code itself can't be read: the other signs stand in.
//! - **Crash dumps and reports** written during the night: the bot brain's crash log and crash
//!   files in the game folder (the game DLL is in the game on a listen server: every platform);
//!   Windows Error Reporting's AppCrash_hl.exe / AppHang_hl.exe folders and LocalDumps; Steam's
//!   dumps folder and *.mdmp beside hl.exe; Linux /tmp/dumps, /var/crash and systemd-coredump;
//!   macOS DiagnosticReports for CrossOver's wine processes.
//! - **Engine error lines** in qconsole.log (the game runs with -condebug) after the night began:
//!   FATAL ERROR, Sys_Error, Host_Error, an unhandled exception. A typed command (its "]" line)
//!   isn't taken.
//! - **The app itself**: night-on.json (MARKER) is written when a night starts and goes when it
//!   ends or its stop is judged; the app's session file says whether the last run of the app
//!   ended cleanly. A marker left by a session that never closed: the app crashed mid-night.
//! - **The computer**: the boot time in the marker against now. Started again since: a restart
//!   or a power cut; Windows' System log (Kernel-Power 41 / 6008 unexpected, 1074 planned), the
//!   previous boot's journal on Linux and macOS's "Previous shutdown cause" tell which.
//! - **The hidden server** (a skipped night; never counted, but told right): its exit status (the
//!   app's own child), its console's fatal lines and the brain's crash log in its folder.
//!
//! The judgment (classify), and why:
//! - A fatal error the game DLL heard, a crash dump, report or crash log, a crash dialog, a crash
//!   exit code or signal: **crash**. These need the game to really fault; a player can't make
//!   them by closing it.
//! - The server shut down cleanly (end "left" / "shutdown"): **quit**, even when the game then
//!   crashed on its way out (it was already leaving). If an engine error line is in the log too
//!   (a Host_Error drops the server the same clean way, but `echo` can print one), **unknown**.
//! - A restart of the computer that closed the game: **crash** when it was unexpected (power,
//!   bluescreen), **unknown** when planned or when the system can't say.
//! - Gone without a word and no trace (exit code 1 on Windows: Task Manager's End task on a game
//!   that didn't answer, taskkill /F; SIGKILL; the app wasn't watching): **unknown**. A hard kill
//!   and a crash that left nothing behind look the same, so it's bad luck or a dodge.
//! - **Unknown leans toward the player once a night** (it doesn't count, the reason is recorded);
//!   a second unknown stop the same night counts. Bad luck twice in one night is rare; killing the
//!   game every eco is not. An engine error line alone is never a crash: `echo` and a kill would
//!   fake it, and a real fatal error is heard by the game DLL.
//! - Not guarded: a program written to end hl.exe with a crash code, or faking dumps. That takes
//!   real effort for a $4500 round; the evidence is in the journal for anyone who looks.

use super::save::{self, Career};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// In the career's folder while a night is on (written at its start, gone when it ends or its stop
/// is judged)
pub const MARKER: &str = "night-on.json";
/// In the career's folder: what the watch saw of the game process this try
pub const WATCH: &str = "night-watch.json";
/// In the app's folder: this run of the app (gone when it closes cleanly)
const SESSION: &str = "career-session.json";
/// A restart counts once the boot time moved this far (the clock and rounding move it a little)
const BOOT_SLACK: u64 = 120;
/// Most of qconsole.log read for engine errors (its end)
const MAX_LOG: u64 = 4 << 20;

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ---- the marker and the watch file -----------------------------------------------------------

/// A night being on, as the app knew it at the start
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Marker {
    pub night: String,
    #[serde(rename = "match")]
    pub match_id: String,
    /// unix seconds
    pub started: u64,
    /// the computer's boot time then (unix seconds; 0 unknown)
    pub boot: u64,
    /// the app's session then
    pub app: String,
    /// qconsole.log's length then, beside hl.exe (where -condebug writes it) and in the game
    /// folder (engine errors are read from there on)
    pub qlog: u64,
    #[serde(default)]
    pub qlog_game: u64,
    /// "play" / "watch" (your game) or "skip" (the hidden server)
    #[serde(default)]
    pub how: String,
}

/// What the watch saw of the game process
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Watch {
    #[serde(rename = "match")]
    pub match_id: String,
    pub pid: u32,
    pub seen_at: u64,
    #[serde(default)]
    pub ended_at: Option<u64>,
    /// the exit code (Windows: the 32-bit code, 0xC0000005 for an access violation)
    #[serde(default)]
    pub code: Option<i64>,
    /// the signal that ended it (Linux, when seen)
    #[serde(default)]
    pub signal: Option<i32>,
    /// a crash or fatal-error dialog seen while it ran: "Fatal Error", "winedbg"
    #[serde(default)]
    pub dialog: Option<String>,
    /// Linux: it was writing a core dump
    #[serde(default)]
    pub core: bool,
}

fn read_json<T: serde::de::DeserializeOwned>(p: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(p).ok()?).ok()
}

fn write_json<T: Serialize>(p: &Path, v: &T) {
    if let Ok(b) = serde_json::to_vec(v) {
        let _ = crate::sys::write_atomic(p, &b);
    }
}

pub fn marker(folder: &Path) -> Option<Marker> {
    read_json(&folder.join(MARKER))
}

/// A night starts (your game, in the Half-Life folder `hl` and game folder `game_dir`, or the
/// hidden server): the marker, and no watch from an earlier try
pub fn mark_start(folder: &Path, night: &str, match_id: &str, how: &str, hl: Option<&Path>, game_dir: Option<&Path>) {
    let len = |d: Option<&Path>| d.and_then(|d| std::fs::metadata(d.join("qconsole.log")).ok()).map(|m| m.len()).unwrap_or(0);
    let m = Marker { night: night.into(), match_id: match_id.into(), started: now(), boot: boot_time().unwrap_or(0), app: session().0.clone(), qlog: len(hl), qlog_game: len(game_dir), how: how.into() };
    let _ = std::fs::create_dir_all(folder);
    let _ = std::fs::remove_file(folder.join(WATCH));
    write_json(&folder.join(MARKER), &m);
}

/// A night ended (its result came in, or its stop was judged)
pub fn mark_end(folder: &Path) {
    let _ = std::fs::remove_file(folder.join(MARKER));
    let _ = std::fs::remove_file(folder.join(WATCH));
}

// ---- the app's session -----------------------------------------------------------------------

/// (this run's id, the last run's id when that one never closed cleanly)
fn session() -> &'static (String, Option<String>) {
    static S: OnceLock<(String, Option<String>)> = OnceLock::new();
    S.get_or_init(|| {
        let file = crate::sys::app_dir().join(SESSION);
        let before = read_json::<Value>(&file).and_then(|v| v["id"].as_str().map(String::from));
        let id = format!("{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0));
        let _ = std::fs::create_dir_all(crate::sys::app_dir());
        write_json(&file, &json!({"id": id, "pid": std::process::id(), "started": now()}));
        (id, before)
    })
}

/// The app has started: its session file (the last one, still there, means the app didn't close
/// cleanly last time)
pub fn app_started() {
    let _ = session();
}

/// The app closes cleanly
pub fn app_exiting() {
    let _ = std::fs::remove_file(crate::sys::app_dir().join(SESSION));
}

/// Whether the app run that started a night (its marker's session) ended without closing cleanly
fn app_crashed_since(m: &Marker) -> bool {
    let (now_id, before) = session();
    !m.app.is_empty() && m.app != *now_id && before.as_deref() == Some(m.app.as_str())
}

// ---- the computer's boot time and how it last went down --------------------------------------

/// When the computer started (unix seconds)
pub fn boot_time() -> Option<u64> {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetTickCount64() -> u64;
        }
        // SAFETY: no arguments, reads the tick count
        let up = unsafe { GetTickCount64() } / 1000;
        Some(now().saturating_sub(up))
    }
    #[cfg(target_os = "macos")]
    {
        let mut tv = libc::timeval { tv_sec: 0, tv_usec: 0 };
        let mut len = std::mem::size_of::<libc::timeval>();
        // SAFETY: kern.boottime fills a timeval of the size given
        let r = unsafe { libc::sysctlbyname(c"kern.boottime".as_ptr(), &mut tv as *mut _ as *mut libc::c_void, &mut len, std::ptr::null_mut(), 0) };
        (r == 0 && tv.tv_sec > 0).then_some(tv.tv_sec as u64)
    }
    #[cfg(target_os = "linux")]
    {
        let s = std::fs::read_to_string("/proc/stat").ok()?;
        s.lines().find_map(|l| l.strip_prefix("btime ")).and_then(|v| v.trim().parse().ok())
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    None
}

/// The computer went down after `since` and started again at `boot`: Some(true) planned (a
/// restart or shutdown someone or something asked for), Some(false) unexpected (power, a
/// bluescreen, a hard reset), None when the system can't say
fn restart_planned(since: u64, boot: u64) -> Option<bool> {
    #[cfg(windows)]
    {
        let _ = boot;
        // Kernel-Power 41 and EventLog 6008: the last shutdown wasn't clean; User32 1074: one asked for
        let script = format!(
            "Get-WinEvent -FilterHashtable @{{LogName='System';Id=41,6008,1074;StartTime=[DateTimeOffset]::FromUnixTimeSeconds({}).LocalDateTime}} -MaxEvents 20 -ErrorAction SilentlyContinue | ForEach-Object {{ \"$($_.Id)\" }}",
            since.saturating_sub(60)
        );
        let mut c = crate::sys::command("powershell");
        c.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
        let (_, out, _) = crate::sys::run_output(c, Duration::from_secs(20))?;
        let ids: Vec<&str> = out.split_whitespace().collect();
        if ids.iter().any(|i| *i == "41" || *i == "6008") {
            return Some(false);
        }
        ids.contains(&"1074").then_some(true)
    }
    #[cfg(target_os = "linux")]
    {
        let _ = (since, boot);
        let mut c = crate::sys::command("journalctl");
        c.args(["-b", "-1", "-n", "60", "--no-pager", "-o", "cat"]);
        let (ok, out, _) = crate::sys::run_output(c, Duration::from_secs(10))?;
        if !ok || out.trim().is_empty() {
            return None;
        }
        Some(planned_journal(&out))
    }
    #[cfg(target_os = "macos")]
    {
        let _ = since;
        let (from, to) = (local_stamp(boot.saturating_sub(60))?, local_stamp(boot + 600)?);
        let mut c = crate::sys::command("/usr/bin/log");
        c.args(["show", "--style", "compact", "--start", &from, "--end", &to, "--predicate", "eventMessage CONTAINS \"Previous shutdown cause\""]);
        let (_, out, _) = crate::sys::run_output(c, Duration::from_secs(30))?;
        shutdown_cause(&out).map(|n| n == 5)
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = (since, boot);
        None
    }
}

/// The previous boot's journal ended with a shutdown systemd carried out (else it just stopped)
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn planned_journal(text: &str) -> bool {
    ["Reached target System Reboot", "Reached target System Power Off", "Reached target Power-Off", "Reached target Reboot", "Reached target System Halt", "systemd-shutdown", "Journal stopped"]
        .iter()
        .any(|w| text.contains(w))
}

/// macOS's "Previous shutdown cause: N" (5: a normal shutdown or restart)
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
fn shutdown_cause(text: &str) -> Option<i64> {
    text.lines().rev().find_map(|l| l.split("Previous shutdown cause:").nth(1)).and_then(|v| v.split_whitespace().next()).and_then(|n| n.parse().ok())
}

#[cfg(target_os = "macos")]
fn local_stamp(t: u64) -> Option<String> {
    let secs = t as libc::time_t;
    // SAFETY: localtime_r fills the tm given
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&secs, &mut tm) }.is_null() {
        return None;
    }
    Some(format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec))
}

// ---- watching the game process ---------------------------------------------------------------

fn active() -> &'static Mutex<HashSet<PathBuf>> {
    static A: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    A.get_or_init(|| Mutex::new(HashSet::new()))
}

/// Whether a watch runs for this career's night now
pub fn watching(folder: &Path) -> bool {
    active().lock().map(|a| a.contains(folder)).unwrap_or(false)
}

/// Watches your game (hl.exe in `hl`, the Half-Life folder) for this try of a night: waits up to
/// ten minutes for it to start, then until it ends, and writes what it saw to WATCH. One watch per
/// career at a time; a later call while one runs does nothing (the app started again mid-night:
/// it takes the game up where it is).
pub fn watch(folder: &Path, hl: &Path, match_id: &str) {
    {
        let Ok(mut a) = active().lock() else { return };
        if !a.insert(folder.to_path_buf()) {
            return;
        }
    }
    let (folder, hl, match_id) = (folder.to_path_buf(), hl.to_path_buf(), match_id.to_string());
    std::thread::spawn(move || {
        let file = folder.join(WATCH);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            // (the same try, already watched by an earlier run of the app: its pid, unless it ended)
            let before = read_json::<Watch>(&file).filter(|w| w.match_id == match_id && w.ended_at.is_none());
            let until = std::time::Instant::now() + Duration::from_secs(600);
            let pid = loop {
                if let Some(p) = find_game(&hl) {
                    break Some(p);
                }
                if before.is_some() || std::time::Instant::now() > until {
                    break None;
                }
                std::thread::sleep(Duration::from_secs(2));
            };
            let Some(pid) = pid else { return };
            let mut w = before.filter(|w| w.pid == pid).unwrap_or(Watch { match_id: match_id.clone(), pid, seen_at: now(), ..Default::default() });
            write_json(&file, &w);
            follow(pid, &mut w);
            w.ended_at = Some(now());
            // (still this try's: a new start in the meantime cleared it)
            if read_json::<Watch>(&file).is_some_and(|x| x.match_id == match_id) {
                write_json(&file, &w);
            }
        }));
        let _ = r;
        if let Ok(mut a) = active().lock() {
            a.remove(&folder);
        }
    });
}

/// The game's process for this Half-Life folder, if it runs
pub(crate) fn find_game(hl: &Path) -> Option<u32> {
    #[cfg(windows)]
    {
        let mut c = crate::sys::command("tasklist");
        c.args(["/FI", "IMAGENAME eq hl.exe", "/FO", "CSV", "/NH"]);
        let (_, out, _) = crate::sys::run_output(c, Duration::from_secs(5))?;
        out.lines().filter_map(|l| l.split(',').nth(1)).filter_map(|p| p.trim_matches('"').parse::<u32>().ok()).find(|&pid| {
            win::image(pid).is_some_and(|path| Path::new(&path).parent().is_some_and(|d| crate::sys::same_game_dir(&d.to_string_lossy(), hl)))
        })
    }
    #[cfg(target_os = "macos")]
    {
        let mut c = crate::sys::command("/usr/bin/pgrep");
        c.args(["-ifl", r"\\hl\.exe"]);
        let (_, out, _) = crate::sys::run_output(c, Duration::from_secs(3))?;
        out.lines().find_map(|l| {
            let (pid, rest) = l.trim().split_once(' ')?;
            let dir = crate::sys::game_dir_in(rest)?;
            crate::sys::same_game_dir(&dir, hl).then(|| pid.parse().ok()).flatten()
        })
    }
    #[cfg(target_os = "linux")]
    {
        crate::sys::linux_games().into_iter().find(|(_, d)| crate::sys::same_game_dir(&d.to_string_lossy(), hl)).map(|(p, _)| p as u32)
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = hl;
        None
    }
}

/// Follows the game process until it's gone, noting how it went
pub(crate) fn follow(pid: u32, w: &mut Watch) {
    #[cfg(windows)]
    {
        let Some(h) = win::Process::open(pid) else {
            // (not allowed to hold it, say it runs as administrator: followed by its name until it's gone)
            while win::image(pid).is_some() {
                std::thread::sleep(Duration::from_secs(2));
            }
            return;
        };
        let mut tick = 0u32;
        loop {
            if h.wait(1000) {
                break;
            }
            tick += 1;
            // (the engine's own "Fatal Error" box: the game sits behind it until it's closed)
            if tick % 2 == 0 && w.dialog.is_none() {
                if let Some(t) = win::fatal_box(pid) {
                    w.dialog = Some(t);
                }
            }
        }
        w.code = h.exit_code().map(|c| c as i64);
    }
    #[cfg(target_os = "macos")]
    {
        // (under CrossOver: hl.exe's wine process; a crash brings up winedbg's dialog)
        loop {
            std::thread::sleep(Duration::from_secs(2));
            if w.dialog.is_none() && winedbg_running() {
                w.dialog = Some("winedbg".into());
            }
            // SAFETY: signal 0 only asks whether the process is there
            if unsafe { libc::kill(pid as i32, 0) } != 0 && std::io::Error::last_os_error().raw_os_error() != Some(libc::EPERM) {
                break;
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        let proton = std::fs::read_link(format!("/proc/{pid}/exe")).ok().is_none_or(|e| e.file_name().is_none_or(|n| n != "hl_linux"));
        let mut tick = 0u32;
        loop {
            let Ok(status) = std::fs::read_to_string(format!("/proc/{pid}/status")) else { break };
            if status.lines().any(|l| l.starts_with("CoreDumping:") && l.trim_end().ends_with('1')) {
                w.core = true;
            }
            // a zombie: its exit status, until its parent takes it
            if status.lines().any(|l| l.starts_with("State:") && l.contains('Z')) {
                if let Some(st) = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok().as_deref().and_then(zombie_status) {
                    if st & 0x7f != 0 {
                        w.signal = Some(st & 0x7f);
                    } else {
                        w.code = Some(((st >> 8) & 0xff) as i64);
                    }
                }
            }
            tick += 1;
            if proton && tick % 4 == 0 && w.dialog.is_none() && winedbg_running() {
                w.dialog = Some("winedbg".into());
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = (pid, w);
    }
}

/// A zombie's wait status from /proc/<pid>/stat (field 52, exit_code)
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn zombie_status(stat: &str) -> Option<i32> {
    let rest = &stat[stat.rfind(')')? + 1..];
    rest.split_whitespace().nth(49).and_then(|v| v.parse().ok())
}

/// Wine's crash dialog (winedbg) is up
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn winedbg_running() -> bool {
    #[cfg(target_os = "macos")]
    {
        let mut c = crate::sys::command("/usr/bin/pgrep");
        c.args(["-if", "winedbg"]);
        matches!(crate::sys::run_output(c, Duration::from_secs(3)), Some((true, out, _)) if !out.trim().is_empty())
    }
    #[cfg(target_os = "linux")]
    {
        let Ok(rd) = std::fs::read_dir("/proc") else { return false };
        rd.flatten().filter(|e| e.file_name().to_str().is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))).any(|e| {
            std::fs::read(e.path().join("cmdline")).is_ok_and(|c| String::from_utf8_lossy(c.split(|b| *b == 0).next().unwrap_or_default()).to_ascii_lowercase().contains("winedbg"))
        })
    }
}

#[cfg(windows)]
mod win {
    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
        fn WaitForSingleObject(h: isize, ms: u32) -> u32;
        fn GetExitCodeProcess(h: isize, code: *mut u32) -> i32;
        fn CloseHandle(h: isize) -> i32;
        fn QueryFullProcessImageNameW(h: isize, flags: u32, name: *mut u16, size: *mut u32) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(cb: extern "system" fn(isize, isize) -> i32, lparam: isize) -> i32;
        fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
        fn GetWindowTextW(hwnd: isize, text: *mut u16, max: i32) -> i32;
        fn IsWindowVisible(hwnd: isize) -> i32;
    }
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const QUERY_LIMITED: u32 = 0x1000;
    const STILL_ACTIVE: u32 = 259;

    pub struct Process(isize);

    impl Process {
        pub fn open(pid: u32) -> Option<Process> {
            // SAFETY: plain call; a null handle is checked
            let h = unsafe { OpenProcess(SYNCHRONIZE | QUERY_LIMITED, 0, pid) };
            (h != 0).then_some(Process(h))
        }
        /// Whether it ended within `ms`
        pub fn wait(&self, ms: u32) -> bool {
            // SAFETY: a handle this owns, opened with SYNCHRONIZE
            let r = unsafe { WaitForSingleObject(self.0, ms) };
            r != 258 // WAIT_TIMEOUT: still running; WAIT_OBJECT_0 or a failure: done waiting
        }
        pub fn exit_code(&self) -> Option<u32> {
            let mut code = 0u32;
            // SAFETY: a handle this owns, opened with query rights
            let ok = unsafe { GetExitCodeProcess(self.0, &mut code) } != 0;
            (ok && code != STILL_ACTIVE).then_some(code)
        }
    }

    impl Drop for Process {
        fn drop(&mut self) {
            // SAFETY: closes the handle this owns, once
            unsafe { CloseHandle(self.0) };
        }
    }

    /// The program file of a process
    pub fn image(pid: u32) -> Option<String> {
        // SAFETY: plain call; a null handle is checked and closed below
        let h = unsafe { OpenProcess(QUERY_LIMITED, 0, pid) };
        if h == 0 {
            return None;
        }
        let mut buf = vec![0u16; 1024];
        let mut len = buf.len() as u32;
        // SAFETY: the buffer and its length go together
        let ok = unsafe { QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) } != 0;
        // SAFETY: the handle opened above
        unsafe { CloseHandle(h) };
        ok.then(|| String::from_utf16_lossy(&buf[..len as usize]))
    }

    struct Find {
        pid: u32,
        title: Option<String>,
    }

    extern "system" fn each(hwnd: isize, lparam: isize) -> i32 {
        // SAFETY: lparam is the &mut Find fatal_box passed, alive for the EnumWindows call
        let f = unsafe { &mut *(lparam as *mut Find) };
        let mut pid = 0u32;
        // SAFETY: plain calls on a window EnumWindows handed over
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        if pid != f.pid || unsafe { IsWindowVisible(hwnd) } == 0 {
            return 1;
        }
        let mut buf = [0u16; 128];
        // SAFETY: the buffer's own length
        let n = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        let t = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
        if super::fatal_title(&t) {
            f.title = Some(t);
            return 0;
        }
        1
    }

    /// The title of the engine's fatal error box when the game shows one
    pub fn fatal_box(pid: u32) -> Option<String> {
        let mut f = Find { pid, title: None };
        // SAFETY: the callback only uses the Find for this call
        unsafe { EnumWindows(each, &mut f as *mut Find as isize) };
        f.title
    }
}

/// A window title that's the engine's (or SDL's) fatal error box
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn fatal_title(t: &str) -> bool {
    let t = t.trim().to_ascii_lowercase();
    t == "fatal error" || t.starts_with("fatal error") || t == "error" || t == "sys_error"
}

// ---- evidence --------------------------------------------------------------------------------

/// The computer started again during the night
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Restart {
    /// the new boot time
    pub boot: u64,
    /// Some(true) planned, Some(false) unexpected, None the system couldn't say
    pub planned: Option<bool>,
}

/// Everything a stop left behind (what the journal keeps with the judgment)
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Evidence {
    /// the hidden server's night (a skipped one), not your game
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    pub server: bool,
    /// how gm_scrim saw the server end: "left", "shutdown", "stopped" (the hidden server stopped
    /// by the app: you stopped it, the game started); "" nothing (it went without a word)
    pub end: String,
    /// the engine's fatal error the game DLL heard (Sys_Error), its text
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub fatal: Option<String>,
    /// the app saw the game process end
    pub watched: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub code: Option<i64>,
    /// the exit code Steam's crashhandler.dll leaves on Windows after the game had already shut
    /// down cleanly (0xC0000409, a fail-fast at process teardown, on every quit of the stock
    /// hl.exe): kept apart from `code`, it says nothing about the night (gather)
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub teardown_code: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub signal: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub dialog: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    pub core: bool,
    /// engine error lines from the console log during the night
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub log: Vec<String>,
    /// crash dumps, reports and crash logs written during the night (names, no paths)
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub dumps: Vec<String>,
    /// Windows Error Reporting saw the game hang (AppHang): it stopped answering
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    pub hang: bool,
    /// the app run that started the night ended without closing cleanly
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    pub app_crashed: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub restart: Option<Restart>,
    /// the hidden server's run failed to start or finish (its own words)
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub error: Option<String>,
    /// the hidden server was stopped because you opened the game ("game") or started one of your
    /// servers ("server"): a pause, said as one (tools/health.rs Run.busy)
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub busy: Option<String>,
}

/// Windows: hl.exe's exit code after every quit of the stock game (Steam's crashhandler.dll fails
/// fast, 0xC0000409, once the engine has shut down; seen with Steam's crashhandler 10.77 to 11.34)
pub const TEARDOWN_CODE: u32 = 0xC000_0409;

/// A Windows exit code that only a fault gives: NTSTATUS errors (0xC0000005 access violation,
/// 0xC0000409 stack buffer overrun, 0xC00000FD stack overflow, 0xC0000374 heap corruption...),
/// the C runtime's abort (3), a breakpoint (0x80000003), a fatal app exit (0x40000015), an
/// unhandled C++ exception (0xE06D7363), and -1 (0xFFFFFFFF). Not 0xC000013A (Ctrl+C / console
/// closed), not 1 (Task Manager's End task, taskkill /F).
pub fn crash_code(code: i64) -> bool {
    let c = code as u32;
    c != 0xC000_013A && (c >= 0xC000_0000 || matches!(c, 3 | 0x4000_0015 | 0x8000_0003 | 0x8000_0004 | 0xE06D_7363))
}

/// A signal only a fault gives (SIGSEGV, SIGABRT, SIGBUS, SIGFPE, SIGILL, SIGTRAP, SIGSYS)
pub fn crash_signal(sig: i32) -> bool {
    matches!(sig, 11 | 6 | 7 | 8 | 4 | 5 | 31)
}

/// The engine's error lines in a console log: FATAL ERROR (Sys_Error), Host_Error, an unhandled
/// exception (Wine says so for a crashed program). Lines must start with the words (chat lines
/// start with a name); a line typed into the console ("] ...") and what an `echo` typed just
/// before it printed aren't taken. At most 5, each cut to 200 characters.
pub fn log_errors(text: &str) -> Vec<String> {
    const WORDS: [&str; 7] = ["FATAL ERROR", "Fatal Error", "Fatal error", "Sys_Error", "Host_Error", "Unhandled exception", "wine: Unhandled"];
    let mut out = vec![];
    let mut typed_echo = false;
    for l in text.lines() {
        let t = l.trim();
        if t.starts_with(']') {
            typed_echo = t.to_ascii_lowercase().contains("echo");
            continue;
        }
        let hit = WORDS.iter().any(|w| t.starts_with(w));
        if hit && !typed_echo && out.len() < 5 {
            out.push(t.chars().take(200).collect());
        }
        typed_echo = false;
    }
    out
}

/// career_live.json's end: (how the server ended, the fatal error's text, its time)
pub fn live_end(live: &str) -> (String, Option<String>, u64) {
    let v: Value = serde_json::from_str(live).unwrap_or_default();
    let end = v["end"].as_str().filter(|e| matches!(*e, "left" | "shutdown" | "fatal")).unwrap_or("").to_string();
    let fatal = v["fatal"].as_str().map(|s| s.chars().filter(|c| !c.is_control()).take(200).collect::<String>()).filter(|s| !s.is_empty());
    (end, fatal, v["ts"].as_u64().unwrap_or(0))
}

/// qconsole.log from `from` on (the whole file when it's shorter now: it was emptied), at most its
/// last MAX_LOG bytes
pub(crate) fn log_since(path: &Path, from: u64) -> String {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(path) else { return String::new() };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let from = if from > len { 0 } else { from }.max(len.saturating_sub(MAX_LOG));
    let _ = f.seek(SeekFrom::Start(from));
    let mut b = vec![];
    let _ = f.take(MAX_LOG).read_to_end(&mut b);
    String::from_utf8_lossy(&b).to_string()
}

/// A file's modification time (unix seconds)
fn mtime(p: &Path) -> u64 {
    std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0)
}

/// Entries of `dir` written since `since` whose names pass `want` (names only)
fn new_in(dir: &Path, since: u64, want: impl Fn(&str) -> bool) -> Vec<(String, u64)> {
    let Ok(rd) = std::fs::read_dir(dir) else { return vec![] };
    rd.flatten()
        .take(5000)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let t = mtime(&e.path());
            (t >= since && want(&name.to_ascii_lowercase())).then_some((name, t))
        })
        .collect()
}

/// Crash dumps and reports this computer wrote for the game since `since`: names, and whether one
/// is a hang report (Windows' AppHang)
pub fn dumps_since(hl: Option<&Path>, game_dir: Option<&Path>, since: u64) -> (Vec<String>, bool) {
    let mut out: Vec<String> = vec![];
    let mut hang = false;
    // the bot brain's crash log and crash files (the game DLL runs in the game on a listen server)
    if let Some(g) = game_dir {
        for c in crate::crashes::local_since(g, since).iter().take(5) {
            let file = c["file"].as_str().unwrap_or("crash log");
            let fault = c["fault"].as_str().unwrap_or("");
            out.push(format!("{file} {fault}").trim().to_string());
        }
    }
    let dumpish = |n: &str| n.ends_with(".mdmp") || n.ends_with(".dmp");
    if let Some(hl) = hl {
        // beside hl.exe, and Steam's dumps folder (.../Steam/steamapps/common/Half-Life)
        out.extend(new_in(hl, since, dumpish).into_iter().map(|(n, _)| n));
        if let Some(steam) = hl.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
            out.extend(new_in(&steam.join("dumps"), since, |n| dumpish(n) && (n.contains("hl.exe") || n.contains("hl_linux") || n.contains("hl_"))).into_iter().map(|(n, _)| n));
        }
    }
    #[cfg(windows)]
    {
        let mut roots = vec![];
        if let Some(l) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
            out.extend(new_in(&l.join("CrashDumps"), since, |n| n.starts_with("hl.exe")).into_iter().map(|(n, _)| n));
            roots.push(l.join(r"Microsoft\Windows\WER"));
        }
        if let Some(p) = std::env::var_os("ProgramData").map(PathBuf::from) {
            roots.push(p.join(r"Microsoft\Windows\WER"));
        }
        for r in roots {
            for sub in ["ReportArchive", "ReportQueue"] {
                for (n, _) in new_in(&r.join(sub), since, |n| n.starts_with("appcrash_hl.exe") || n.starts_with("apphang_hl.exe")) {
                    hang |= n.to_ascii_lowercase().starts_with("apphang");
                    out.push(n);
                }
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        out.extend(new_in(Path::new("/tmp/dumps"), since, dumpish).into_iter().map(|(n, _)| n));
        out.extend(new_in(Path::new("/var/crash"), since, |n| n.contains("hl_linux") || n.contains("hl.exe")).into_iter().map(|(n, _)| n));
        // systemd-coredump (Arch, Fedora, SteamOS): the game's dumps since
        let mut c = crate::sys::command("coredumpctl");
        c.args(["list", "--no-pager", "--no-legend", "-q", &format!("--since=@{since}"), "hl_linux"]);
        if let Some((true, text, _)) = crate::sys::run_output(c, Duration::from_secs(8)) {
            out.extend(text.lines().filter(|l| l.contains("hl_linux")).take(3).map(|l| format!("coredump {}", l.split_whitespace().filter(|w| w.starts_with("SIG")).next().unwrap_or("")).trim().to_string()));
        }
    }
    #[cfg(target_os = "macos")]
    {
        // a CrossOver wine process itself crashing (the game's or Steam's)
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            out.extend(new_in(&home.join("Library/Logs/DiagnosticReports"), since, |n| n.starts_with("wine")).into_iter().map(|(n, _)| n));
        }
    }
    out.sort();
    out.dedup();
    out.truncate(10);
    (out, hang)
}

/// What a stop of your game left behind (folder: the career's; the game's Half-Life folder and
/// game folder; the night's career_live.json; the try's match id)
pub fn gather(folder: &Path, hl: Option<&Path>, game_dir: Option<&Path>, live: Option<&str>, match_id: &str, started: u64) -> Evidence {
    let m = marker(folder).filter(|m| m.match_id == match_id);
    let since = m.as_ref().map_or(started, |m| m.started).max(1);
    let (end, fatal, end_at) = live.map(live_end).unwrap_or_default();
    // (the watch writes once the game is gone: a moment to finish)
    for _ in 0..30 {
        if !watching(folder) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let w = read_json::<Watch>(&folder.join(WATCH)).filter(|w| w.match_id == match_id);
    let (dumps, hang) = dumps_since(hl, game_dir, since);
    // (from where the log was when the night started: without the marker, where that was isn't known)
    let mut log = vec![];
    if let Some(m) = m.as_ref() {
        for (d, from) in [(hl, m.qlog), (game_dir, m.qlog_game)] {
            if let Some(d) = d {
                log.extend(log_errors(&log_since(&d.join("qconsole.log"), from)));
            }
        }
        log.truncate(5);
    }
    let restart = m.as_ref().and_then(|m| {
        let boot = boot_time()?;
        // (started again since the night began, and the game's last word, if any, came shortly before)
        let near = end.is_empty() || end_at + 600 >= boot;
        (m.boot > 0 && boot > m.boot + BOOT_SLACK && near).then(|| Restart { boot, planned: restart_planned(m.started, boot) })
    });
    let code = w.as_ref().and_then(|w| w.code);
    // (the game shut down cleanly and then Steam's crash handler failed fast as hl.exe tore down:
    // the stock game does it on every quit, so that code isn't the night's evidence)
    let teardown = code.filter(|c| *c as u32 == TEARDOWN_CODE && matches!(end.as_str(), "left" | "shutdown"));
    Evidence {
        server: false,
        end: if end == "fatal" { String::new() } else { end },
        fatal,
        watched: w.as_ref().is_some_and(|w| w.ended_at.is_some()),
        code: if teardown.is_some() { None } else { code },
        teardown_code: teardown,
        signal: w.as_ref().and_then(|w| w.signal),
        dialog: w.as_ref().and_then(|w| w.dialog.clone()),
        core: w.as_ref().is_some_and(|w| w.core),
        log,
        dumps,
        hang,
        app_crashed: m.as_ref().is_some_and(app_crashed_since),
        restart,
        error: None,
        busy: None,
    }
}

/// How the hidden server ended (tools/health.rs, the moment it closed by itself): its exit status,
/// its console's error lines, the brain's crash log in its game folder
pub fn server_exit(status: &std::process::ExitStatus, game_dir: &Path, since: u64, console: &str) -> Value {
    #[cfg(unix)]
    let signal = std::os::unix::process::ExitStatusExt::signal(status);
    #[cfg(not(unix))]
    let signal: Option<i32> = None;
    // (Windows: the 32-bit code as it is, 0xC0000005 rather than a negative number)
    let code = status.code().map(|c| if cfg!(windows) { c as u32 as i64 } else { c as i64 });
    let dumps: Vec<String> = crate::crashes::local_since(game_dir, since).iter().take(5).map(|c| format!("{} {}", c["file"].as_str().unwrap_or("crash log"), c["fault"].as_str().unwrap_or("")).trim().to_string()).collect();
    json!({"code": code, "signal": signal, "log": log_errors(console), "dumps": dumps})
}

/// What a stop of the hidden server's night left behind, from its run (career_progress: None when
/// the app started again since)
pub fn gather_server(folder: &Path, run: Option<&Value>, match_id: &str) -> Evidence {
    let m = marker(folder).filter(|m| m.match_id == match_id);
    let exit = run.map(|r| &r["exit"]).filter(|e| e.is_object());
    let phase = run.and_then(|r| r["phase"].as_str()).unwrap_or("");
    let list = |v: Option<&Value>| v.and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect::<Vec<_>>()).unwrap_or_default();
    Evidence {
        server: true,
        end: if phase == "stopped" { "stopped".into() } else { String::new() },
        watched: exit.is_some(),
        code: exit.and_then(|e| e["code"].as_i64()),
        signal: exit.and_then(|e| e["signal"].as_i64()).map(|s| s as i32),
        log: list(exit.map(|e| &e["log"])),
        dumps: list(exit.map(|e| &e["dumps"])),
        app_crashed: run.is_none() && m.as_ref().is_some_and(app_crashed_since),
        error: run.and_then(|r| r["error"].as_str()).map(|s| s.chars().take(200).collect()),
        busy: run.and_then(|r| r["busy"].as_str()).filter(|b| matches!(*b, "game" | "server")).map(String::from),
        ..Default::default()
    }
}

// ---- the judgment ----------------------------------------------------------------------------

/// "crash", "quit" or "unknown", and the reason (a short word the page and the journal use)
pub fn classify(e: &Evidence) -> (&'static str, &'static str) {
    if e.fatal.is_some() {
        return ("crash", "fatal_error");
    }
    // the hidden server stopped for the game you opened or a server you started: a pause
    if e.server {
        match e.busy.as_deref() {
            Some("game") => return ("quit", "busy_game"),
            Some("server") => return ("quit", "busy_server"),
            _ => {}
        }
    }
    // the server shut down cleanly: the person left (a crash on the way out was already leaving)
    if !e.end.is_empty() {
        if e.server {
            return ("quit", "stopped");
        }
        if !e.log.is_empty() {
            return ("unknown", "engine_error");
        }
        if e.restart.is_some() {
            return ("unknown", "restart");
        }
        return ("quit", "left");
    }
    if e.hang {
        return ("crash", "hang");
    }
    if !e.dumps.is_empty() {
        return ("crash", "dump");
    }
    if e.dialog.is_some() {
        return ("crash", "dialog");
    }
    if e.code.is_some_and(crash_code) {
        return ("crash", "crash_code");
    }
    if e.signal.is_some_and(crash_signal) || e.core {
        return ("crash", "signal");
    }
    // the hidden server's own console said it (no player types there)
    if e.server && !e.log.is_empty() {
        return ("crash", "engine_error");
    }
    if let Some(r) = &e.restart {
        return if r.planned == Some(false) { ("crash", "power") } else { ("unknown", "restart") };
    }
    if !e.log.is_empty() {
        return ("unknown", "engine_error");
    }
    if e.code == Some(0) {
        return if e.server { ("unknown", "closed") } else { ("quit", "clean_exit") };
    }
    if e.code.is_some() || e.signal.is_some() {
        return ("unknown", "killed");
    }
    if e.app_crashed {
        return ("unknown", "app_crashed");
    }
    if e.server && e.error.is_some() {
        return ("unknown", "failed");
    }
    if !e.watched {
        return ("unknown", "not_watched");
    }
    ("unknown", "no_reason")
}

/// One stop of a night, judged
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Stop {
    pub at: u64,
    /// "crash", "quit" or "unknown"
    pub kind: String,
    pub reason: String,
    /// it counted as leaving (toward the Hardcore forfeit)
    pub counts: bool,
    /// an unknown stop let go: the once a night the doubt goes the player's way
    #[serde(default)]
    pub lenient: bool,
    /// it made the night a forfeit
    #[serde(default)]
    pub forfeit: bool,
    /// the round the night goes on from (1-based; None: from the start, or it's over)
    pub from_round: Option<u32>,
    /// rounds finished when it stopped
    #[serde(default)]
    pub rounds: Option<u32>,
    /// the hidden server's night
    #[serde(default)]
    pub server: bool,
    /// the plain words for the player
    pub text: String,
    pub evidence: Evidence,
}

/// Judges a stop of `night` (already "stopped" with its rounds so far): the kind, whether it
/// counts (unknown is let go once a night), the Hardcore forfeit (consequences::count_stop), the
/// words, and the stop added to the night's `stoplog`. The career's journal gets it too.
pub fn judge(c: &mut Career, night: &str, e: Evidence) -> Option<Stop> {
    let (kind, reason) = classify(&e);
    let hard = super::consequences::hardcore(c);
    let n = c.night(night)?;
    let played = n.how == "play" || n.how == "watch";
    let lenient_used = n.extra.get("lenient").and_then(Value::as_u64).unwrap_or(0) > 0;
    let counts = played
        && match kind {
            "quit" => true,
            "crash" => false,
            _ => lenient_used,
        };
    let lenient = played && kind == "unknown" && !counts;
    let forfeit = super::consequences::count_stop(c, night, counts);
    let n = c.night_mut(night)?;
    if lenient {
        n.extra.insert("lenient".into(), json!(1));
    }
    let from_round = if forfeit { None } else { super::night::resume_point(n).map(|(_, _, r, _)| r + 1) };
    let rounds = n.so_far.as_ref().map(|o| o.log.len() as u32);
    let text = words(kind, reason, counts, lenient, forfeit, hard, e.server, from_round);
    let stop = Stop { at: now(), kind: kind.into(), reason: reason.into(), counts, lenient, forfeit, from_round, rounds, server: e.server, text, evidence: e };
    let mut log = n.extra.get("stoplog").and_then(Value::as_array).cloned().unwrap_or_default();
    log.push(serde_json::to_value(&stop).unwrap_or_default());
    // (a long run of tries keeps its last 20)
    let cut = log.len().saturating_sub(20);
    n.extra.insert("stoplog".into(), Value::Array(log.split_off(cut)));
    // (the hidden server's run says what went wrong in its own words; a pause has said it already)
    n.note = match (&stop.evidence.error, stop.server) {
        (Some(why), true) if stop.evidence.busy.is_none() => format!("{} ({why})", stop.text),
        _ => stop.text.clone(),
    };
    // (the page shows this note in the stop's own words, from stoplog, while it's still the one
    // the stop wrote: stops.tsx noteText)
    let note = n.note.clone();
    n.extra.insert("stopNote".into(), json!(note));
    save::journal(&save::dir(&c.id), json!({"at": stop.at, "what": "stop", "night": night, "kind": stop.kind, "reason": stop.reason, "counts": counts, "lenient": lenient, "forfeit": forfeit, "from": from_round, "evidence": stop.evidence}));
    Some(stop)
}

/// The plain words for a stop (US English; the page has the same in its own language, from the
/// stop's kind, reason and flags)
#[allow(clippy::too_many_arguments)]
pub fn words(kind: &str, reason: &str, counts: bool, lenient: bool, forfeit: bool, hard: bool, server: bool, from_round: Option<u32>) -> String {
    let what = match (kind, reason, server) {
        (_, "busy_game", true) => "Paused: you opened Counter-Strike, and bots don't play on the hidden server while it's open.",
        (_, "busy_server", true) => "Paused: one of your servers started, and bots don't play on the hidden server while it runs.",
        (_, "stopped", true) => "The bots' night on the hidden server was stopped.",
        ("crash", _, true) => "The hidden server crashed.",
        (_, _, true) => "The hidden server closed without saying why.",
        (_, "power", _) => "The computer lost power or restarted unexpectedly.",
        (_, "hang", _) => "The game stopped responding and was closed.",
        ("crash", _, _) => "The game crashed.",
        ("quit", _, _) => "You left the night.",
        (_, "restart", _) => "The computer restarted during the night.",
        (_, "engine_error", _) => "The game reported an engine error and closed.",
        (_, "killed", _) => "The game was closed from outside (like Task Manager), with no sign of a crash.",
        (_, "app_crashed", _) => "Loner-Strike closed unexpectedly during the night, so it couldn't see how the game ended.",
        _ => "The game closed without saying why.",
    };
    let count = if server {
        ""
    } else if forfeit {
        " Leaving the same night a second time on Hardcore is a forfeit: the night is lost."
    } else if kind == "crash" {
        " This doesn't count as leaving."
    } else if lenient && hard {
        " It gets the benefit of the doubt this once tonight: it doesn't count as leaving."
    } else if counts && hard && kind == "unknown" {
        " It's the second time tonight with no sign of a crash, so it counts as leaving."
    } else if counts && hard {
        " That counts as leaving: leave this night again and it's a forfeit."
    } else {
        ""
    };
    let next = match (forfeit, from_round, reason) {
        (true, _, _) => String::new(),
        (false, Some(r), "busy_game") => format!(" Close the game and press Let bots play: bots go on from round {r}. Or press Go on: play and finish it yourself."),
        (false, Some(r), "busy_server") => format!(" Stop that server and press Let bots play: bots go on from round {r}."),
        (false, None, "busy_game") => " Close the game and press Let bots play to start it again.".into(),
        (false, None, "busy_server") => " Stop that server and press Let bots play to start it again.".into(),
        (false, Some(r), _) => format!(" The night goes on from round {r}."),
        (false, None, _) => " The night starts again from the beginning.".into(),
    };
    format!("{what}{count}{next}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev() -> Evidence {
        Evidence { watched: true, ..Default::default() }
    }

    #[test]
    fn a_clean_quit_counts() {
        // the window closed / quit / disconnect: gm_scrim heard the shutdown, exit 0
        let e = Evidence { end: "shutdown".into(), code: Some(0), ..ev() };
        assert_eq!(classify(&e), ("quit", "left"));
        assert_eq!(classify(&Evidence { end: "left".into(), ..ev() }), ("quit", "left"));
        // macOS / Linux: no exit code, the game's word is enough
        assert_eq!(classify(&Evidence { end: "shutdown".into(), watched: false, ..Default::default() }), ("quit", "left"));
        // a crash on the way out of a quit is still the quit
        assert_eq!(classify(&Evidence { end: "shutdown".into(), code: Some(0xC000_0005), dumps: vec!["ls_crash.log".into()], ..ev() }), ("quit", "left"));
        // the game gone with exit 0 and no word from the night (the plugin missed it): a quit
        assert_eq!(classify(&Evidence { code: Some(0), ..ev() }), ("quit", "clean_exit"));
    }

    #[test]
    fn genuine_crashes_never_count() {
        assert_eq!(classify(&Evidence { fatal: Some("ED_Alloc: no free edicts".into()), end: String::new(), code: Some(1), ..ev() }), ("crash", "fatal_error"));
        // a fatal error beats a clean shutdown that came after it
        assert_eq!(classify(&Evidence { fatal: Some("x".into()), end: "shutdown".into(), ..ev() }), ("crash", "fatal_error"));
        assert_eq!(classify(&Evidence { code: Some(0xC000_0005), ..ev() }), ("crash", "crash_code"));
        assert_eq!(classify(&Evidence { code: Some(0xC000_0409), ..ev() }), ("crash", "crash_code"));
        assert_eq!(classify(&Evidence { code: Some(0xFFFF_FFFF), ..ev() }), ("crash", "crash_code"));
        assert_eq!(classify(&Evidence { code: Some(1), dumps: vec!["AppCrash_hl.exe_abc".into()], ..ev() }), ("crash", "dump"));
        assert_eq!(classify(&Evidence { dialog: Some("winedbg".into()), watched: true, ..Default::default() }), ("crash", "dialog"));
        assert_eq!(classify(&Evidence { dialog: Some("Fatal Error".into()), code: Some(1), ..ev() }), ("crash", "dialog"));
        assert_eq!(classify(&Evidence { signal: Some(11), ..ev() }), ("crash", "signal"));
        assert_eq!(classify(&Evidence { core: true, ..ev() }), ("crash", "signal"));
        assert_eq!(classify(&Evidence { hang: true, dumps: vec!["AppHang_hl.exe_1".into()], ..ev() }), ("crash", "hang"));
        // the app wasn't watching (it crashed too), but the brain's crash log is there
        assert_eq!(classify(&Evidence { dumps: vec!["ls_crash.log 0xc0000005".into()], app_crashed: true, ..Default::default() }), ("crash", "dump"));
    }

    #[test]
    fn a_hard_kill_is_unknown() {
        // Task Manager / taskkill /F: exit 1, no dump, no fatal word, no log line
        assert_eq!(classify(&Evidence { code: Some(1), ..ev() }), ("unknown", "killed"));
        assert_eq!(classify(&Evidence { signal: Some(9), ..ev() }), ("unknown", "killed"));
        assert_eq!(classify(&Evidence { code: Some(0xC000_013A), ..ev() }), ("unknown", "killed"));
        // macOS / Linux: gone without a word and no trace
        assert_eq!(classify(&ev()), ("unknown", "no_reason"));
        assert_eq!(classify(&Evidence::default()), ("unknown", "not_watched"));
        assert_eq!(classify(&Evidence { app_crashed: true, ..Default::default() }), ("unknown", "app_crashed"));
        // an engine error line alone never makes a crash (echo + a kill would fake it)
        assert_eq!(classify(&Evidence { log: vec!["Host_Error: x".into()], code: Some(1), ..ev() }), ("unknown", "engine_error"));
        assert_eq!(classify(&Evidence { log: vec!["Host_Error: x".into()], end: "shutdown".into(), ..ev() }), ("unknown", "engine_error"));
    }

    #[test]
    fn restarts_and_power() {
        let r = |planned| Some(Restart { boot: 100, planned });
        assert_eq!(classify(&Evidence { restart: r(Some(false)), ..Default::default() }), ("crash", "power"));
        assert_eq!(classify(&Evidence { restart: r(Some(true)), ..Default::default() }), ("unknown", "restart"));
        assert_eq!(classify(&Evidence { restart: r(None), ..Default::default() }), ("unknown", "restart"));
        // a planned restart closed the game cleanly: not a plain quit
        assert_eq!(classify(&Evidence { restart: r(Some(true)), end: "shutdown".into(), ..Default::default() }), ("unknown", "restart"));
    }

    #[test]
    fn the_hidden_server() {
        let s = |e: Evidence| classify(&Evidence { server: true, ..e });
        assert_eq!(s(Evidence { end: "stopped".into(), ..ev() }), ("quit", "stopped"));
        assert_eq!(s(Evidence { code: Some(0xC000_0005), ..ev() }), ("crash", "crash_code"));
        assert_eq!(s(Evidence { signal: Some(11), ..ev() }), ("crash", "signal"));
        assert_eq!(s(Evidence { log: vec!["FATAL ERROR (shutting down): x".into()], code: Some(255), ..ev() }), ("crash", "engine_error"));
        assert_eq!(s(Evidence { code: Some(1), ..ev() }), ("unknown", "killed"));
        assert_eq!(s(Evidence { code: Some(0), ..ev() }), ("unknown", "closed"));
        assert_eq!(s(Evidence { app_crashed: true, ..Default::default() }), ("unknown", "app_crashed"));
        // (U-062) stopped for the game you opened or a server you started: a pause, said as one
        assert_eq!(s(Evidence { end: "stopped".into(), busy: Some("game".into()), error: Some("x".into()), ..ev() }), ("quit", "busy_game"));
        assert_eq!(s(Evidence { end: "stopped".into(), busy: Some("server".into()), ..ev() }), ("quit", "busy_server"));
        let run = json!({"phase": "stopped", "busy": "game", "error": "Counter-Strike is open"});
        assert_eq!(gather_server(Path::new("/nonexistent"), Some(&run), "m1").busy.as_deref(), Some("game"));
        assert_eq!(gather_server(Path::new("/nonexistent"), Some(&json!({"phase": "stopped", "busy": "other"})), "m1").busy, None);
    }

    #[test]
    fn codes_and_signals() {
        for c in [0xC000_0005i64, 0xC000_00FD, 0xC000_0374, 3, 0x8000_0003, 0x4000_0015, 0xE06D_7363, -1, 0xFFFF_FFFF] {
            assert!(crash_code(c), "{c:#x}");
        }
        for c in [0i64, 1, 2, 0xC000_013A, 259] {
            assert!(!crash_code(c), "{c:#x}");
        }
        assert!(crash_signal(11) && crash_signal(6) && !crash_signal(9) && !crash_signal(15));
    }

    #[test]
    fn engine_lines_from_the_log() {
        let log = "Loading map de_dust2\nPlayer : FATAL ERROR lol\n] echo FATAL ERROR (shutting down): fake\nFATAL ERROR (shutting down): fake\nHost_Error: PF_precache_model_I: Model 'x.mdl' failed to precache\n] status\nSys_Error: real\n";
        assert_eq!(log_errors(log), vec!["Host_Error: PF_precache_model_I: Model 'x.mdl' failed to precache".to_string(), "Sys_Error: real".to_string()]);
        assert!(log_errors("wine: Unhandled page fault on read access to 00000000\n").len() == 1);
        assert!(log_errors("normal\nlines\n").is_empty());
    }

    #[test]
    fn the_end_in_the_live_file() {
        assert_eq!(live_end(r#"{"id":"x","ts":50,"end":"shutdown","fatal":"","complete":0}"#), ("shutdown".into(), None, 50));
        assert_eq!(live_end(r#"{"id":"x","ts":51,"end":"fatal","fatal":"ED_Alloc: no free edicts","complete":0}"#), ("fatal".into(), Some("ED_Alloc: no free edicts".into()), 51));
        assert_eq!(live_end(r#"{"id":"x","ts":52,"complete":0}"#), ("".into(), None, 52));
        assert_eq!(live_end(r#"{"end":"whatever"}"#).0, "");
    }

    #[test]
    fn small_parsers() {
        // /proc/<pid>/stat of a zombie killed by SIGSEGV (exit_code 139 = core + 11)
        let mut f: Vec<String> = (0..52).map(|i| i.to_string()).collect();
        f[49] = "139".into();
        let stat = format!("4242 (hl_linux) Z {}", f[1..].join(" "));
        assert_eq!(zombie_status(&stat), Some(139));
        assert_eq!(shutdown_cause("2026-12-10 13:00:01.0 kernel: Previous shutdown cause: -128\n"), Some(-128));
        assert_eq!(shutdown_cause("Previous shutdown cause: 5"), Some(5));
        assert!(planned_journal("...\nReached target System Reboot.\nsystemd-shutdown[1]: Syncing filesystems"));
        assert!(!planned_journal("kernel: usb 1-1: new device\nNetworkManager: ok"));
        assert!(fatal_title("Fatal Error") && fatal_title("Fatal error - Dedicated server") && !fatal_title("Counter-Strike"));
    }

    #[test]
    fn judging_a_hardcore_night() {
        let mut c = super::super::new_career(&format!("c-crash-{}", std::process::id()), "cstrike", 1);
        c.consequences = "hardcore".into();
        let id = c.nights[0].id.clone();
        {
            let n = &mut c.nights[0];
            n.how = "play".into();
            n.maxrounds = 30;
            n.state = "stopped".into();
            n.so_far = Some(save::Outcome { score: [8, 5], log: vec![save::Round { w: 0, side: "CT".into(), ..Default::default() }; 13], ..Default::default() });
        }
        let crash = || Evidence { code: Some(0xC000_0005), ..ev() };
        let kill = || Evidence { code: Some(1), ..ev() };
        let quit = || Evidence { end: "shutdown".into(), code: Some(0), ..ev() };
        // crashes, as many as there are, never count
        for _ in 0..3 {
            let s = judge(&mut c, &id, crash()).unwrap();
            assert!(!s.counts && !s.forfeit && s.kind == "crash" && s.from_round == Some(14) && s.rounds == Some(13));
            assert_eq!(s.text, "The game crashed. This doesn't count as leaving. The night goes on from round 14.");
        }
        // the first hard kill gets the benefit of the doubt, the second counts
        let s = judge(&mut c, &id, kill()).unwrap();
        assert!(s.lenient && !s.counts && !s.forfeit);
        let s = judge(&mut c, &id, kill()).unwrap();
        assert!(!s.lenient && s.counts && !s.forfeit, "one counted stop so far");
        // and leaving after that is the second counted stop: a forfeit
        let s = judge(&mut c, &id, quit()).unwrap();
        assert!(s.counts && s.forfeit && s.from_round.is_none());
        let log = c.nights[0].extra["stoplog"].as_array().unwrap();
        assert_eq!(log.len(), 6);
        assert_eq!(log[0]["kind"], "crash");
        assert_eq!(log[0]["evidence"]["code"], 0xC000_0005u32);
        assert_eq!(c.nights[0].extra["stops"], 2);
        // a skipped night (the hidden server) never counts or uses up the doubt
        let mut k = super::super::new_career(&format!("c-crash-k-{}", std::process::id()), "cstrike", 1);
        k.consequences = "hardcore".into();
        let kid = k.nights[0].id.clone();
        k.nights[0].how = "skip".into();
        for _ in 0..3 {
            let s = judge(&mut k, &kid, Evidence { server: true, code: Some(1), ..ev() }).unwrap();
            assert!(!s.counts && !s.lenient && !s.forfeit);
        }
        let _ = std::fs::remove_dir_all(save::dir(&c.id));
        let _ = std::fs::remove_dir_all(save::dir(&k.id));
    }

    #[test]
    fn steams_teardown_code_after_a_clean_quit_is_set_apart() {
        // Windows: every quit of the stock hl.exe ends 0xC0000409 (Steam's crashhandler.dll) after
        // "Server module shutdown." The night's word says it shut down cleanly: not evidence
        // (the night began now: a dump the machine already has, an hlds' in /tmp/dumps on Linux, isn't this night's)
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let folder = std::env::temp_dir().join(format!("ls-crash-teardown-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let w = Watch { match_id: "m1".into(), pid: 1, seen_at: 1, ended_at: Some(2), code: Some(0xC000_0409), ..Default::default() };
        write_json(&folder.join(WATCH), &w);
        let live = |end: &str| format!(r#"{{"id":"m1","end":"{end}","ts":1}}"#);
        let e = gather(&folder, None, None, Some(&live("left")), "m1", now);
        assert_eq!((e.code, e.teardown_code), (None, Some(0xC000_0409)));
        assert_eq!(classify(&e), ("quit", "left"));
        let v = serde_json::to_value(&e).unwrap();
        assert!(v.get("code").is_none() && v["teardown_code"] == 0xC000_0409u32, "{v}");
        // no word from the night (it went without one): the same code is a crash
        let e = gather(&folder, None, None, Some(&live("")), "m1", now);
        assert_eq!((e.code, e.teardown_code), (Some(0xC000_0409), None));
        assert_eq!(classify(&e), ("crash", "crash_code"));
        // another crash code after a clean shutdown stays where it was (the quit is still the quit)
        write_json(&folder.join(WATCH), &Watch { code: Some(0xC000_0005), ..w });
        let e = gather(&folder, None, None, Some(&live("shutdown")), "m1", now);
        assert_eq!((e.code, e.teardown_code), (Some(0xC000_0005), None));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_words() {
        assert_eq!(words("crash", "crash_code", false, false, false, true, false, Some(14)), "The game crashed. This doesn't count as leaving. The night goes on from round 14.");
        assert_eq!(words("quit", "left", true, false, false, false, false, Some(9)), "You left the night. The night goes on from round 9.");
        assert_eq!(words("quit", "left", true, false, false, true, false, Some(9)), "You left the night. That counts as leaving: leave this night again and it's a forfeit. The night goes on from round 9.");
        assert_eq!(words("quit", "left", true, false, true, true, false, None), "You left the night. Leaving the same night a second time on Hardcore is a forfeit: the night is lost.");
        assert!(words("unknown", "killed", false, true, false, true, false, Some(3)).contains("benefit of the doubt"));
        assert!(words("unknown", "killed", true, false, false, true, false, Some(3)).contains("counts as leaving"));
        assert_eq!(words("crash", "signal", false, false, false, false, true, Some(5)), "The hidden server crashed. The night goes on from round 5.");
        // (U-062) a pause: what to press, and the round bots go on from; never "map simulator"
        let w = words("quit", "busy_game", false, false, false, true, true, Some(8));
        assert_eq!(w, "Paused: you opened Counter-Strike, and bots don't play on the hidden server while it's open. Close the game and press Let bots play: bots go on from round 8. Or press Go on: play and finish it yourself.");
        assert!(words("quit", "busy_server", false, false, false, false, true, Some(3)).contains("Stop that server and press Let bots play: bots go on from round 3."));
        assert!(!words("quit", "busy_game", false, false, false, false, true, None).contains("map simulator"));
    }
}
