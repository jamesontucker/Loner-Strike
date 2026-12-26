//! Your game's crashes and freezes in Play and Join, kept for a bug report (Career nights judge
//! their own stops: career/crash.rs, whose watch and evidence this uses).
//!
//! When Play or Join starts the game, a watch follows hl.exe until it ends (one at a time). If it
//! ended with a crash's exit code, an engine "Fatal Error" box, a crash dump or Windows report
//! written meanwhile, or an engine error line in qconsole.log, a record goes into the app's
//! `game-crashes.json` (the last 10): when, how it was started, the exit code, the dumps and
//! reports and where they are, Windows' faulting module (from Report.wer: an AMD or NVIDIA driver
//! file says the graphics driver crashed the game), and the console's error lines. A "not
//! responding" close leaves Windows' AppHang report: a freeze. Copy diagnostics lists them
//! (diagnostics.rs). Nothing is uploaded or copied anywhere.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const FILE: &str = "game-crashes.json";
const KEEP: usize = 10;

static WATCHING: AtomicBool = AtomicBool::new(false);

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn len(p: &Path) -> u64 {
    std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)
}

/// Play or Join just started the game (`how`: "play" or "join"): followed until it ends, in the
/// background. A Career night isn't watched here (its own watch judges it).
pub fn watch(hl: &Path, game_dir: &Path, how: &'static str) {
    if WATCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    let (hl, game_dir) = (hl.to_path_buf(), game_dir.to_path_buf());
    std::thread::spawn(move || {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| follow_one(&hl, &game_dir, how)));
        WATCHING.store(false, Ordering::SeqCst);
    });
}

fn follow_one(hl: &Path, game_dir: &Path, how: &str) {
    let started = now();
    let (q_hl, q_game) = (hl.join("qconsole.log"), game_dir.join("qconsole.log"));
    let (from_hl, from_game) = (len(&q_hl), len(&q_game));
    // (Steam starts it: up to three minutes, a first start or an update included)
    let until = std::time::Instant::now() + Duration::from_secs(180);
    let pid = loop {
        if let Some(p) = crate::career::crash::find_game(hl) {
            break p;
        }
        if std::time::Instant::now() > until {
            return;
        }
        std::thread::sleep(Duration::from_secs(2));
    };
    let mut w = crate::career::crash::Watch { pid, seen_at: now(), ..Default::default() };
    crate::career::crash::follow(pid, &mut w);
    // (Windows Error Reporting writes its report a moment after the process is gone)
    std::thread::sleep(Duration::from_secs(8));
    let (dumps, hang) = crate::career::crash::dumps_since(Some(hl), Some(game_dir), started);
    let mut errors = crate::career::crash::log_errors(&crate::career::crash::log_since(&q_hl, from_hl));
    errors.extend(crate::career::crash::log_errors(&crate::career::crash::log_since(&q_game, from_game)));
    errors.truncate(5);
    let rec = record(how, started, &w, dumps, hang, errors, fault_module(started));
    if let Some(r) = rec {
        crate::diagnostics::log_error("game", &summary(&r));
        save(r);
    }
}

/// The record of a game that ended this way, or None when it just closed
fn record(how: &str, started: u64, w: &crate::career::crash::Watch, dumps: Vec<String>, hang: bool, errors: Vec<String>, fault: Option<String>) -> Option<Value> {
    let code_crash = w.code.is_some_and(crate::career::crash::crash_code) || w.signal.is_some_and(crate::career::crash::crash_signal) || w.core;
    if !code_crash && w.dialog.is_none() && dumps.is_empty() && errors.is_empty() {
        return None;
    }
    let kind = if hang && !code_crash { "froze (closed while not responding)" } else { "crashed" };
    Some(json!({
        "at": now(), "started": started, "how": how, "kind": kind,
        "code": w.code.map(|c| format!("0x{:08X}", c as u32)), "signal": w.signal, "dialog": w.dialog,
        "fault": fault, "dumps": dumps, "where": dump_places(), "errors": errors,
    }))
}

fn summary(r: &Value) -> String {
    let mut s = format!("your game {} ({})", r["kind"].as_str().unwrap_or("crashed"), r["how"].as_str().unwrap_or(""));
    if let Some(c) = r["code"].as_str() {
        s.push_str(&format!(", exit code {c}"));
    }
    if let Some(f) = r["fault"].as_str() {
        s.push_str(&format!(", in {f}"));
    }
    if let Some(d) = r["dumps"].as_array().filter(|d| !d.is_empty()) {
        s.push_str(&format!(", {} crash file(s)", d.len()));
    }
    s
}

fn path() -> PathBuf {
    crate::sys::app_dir().join(FILE)
}

fn save(r: Value) {
    let mut all = recent();
    all.insert(0, r);
    all.truncate(KEEP);
    let _ = crate::sys::write_atomic(&path(), serde_json::to_string_pretty(&all).unwrap_or_default().as_bytes());
}

/// The game's crashes kept, newest first
pub fn recent() -> Vec<Value> {
    std::fs::read_to_string(path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// The report's lines for the newest few
pub fn report_lines(max: usize) -> Vec<String> {
    let at = |t: u64| crate::diagnostics::ago(now().saturating_sub(t));
    recent()
        .iter()
        .take(max)
        .flat_map(|r| {
            let mut l = vec![format!("  {}: {}", at(r["at"].as_u64().unwrap_or(0)), summary(r))];
            if let Some(d) = r["dialog"].as_str() {
                l.push(format!("    dialog: {d}"));
            }
            for e in r["errors"].as_array().into_iter().flatten().filter_map(|e| e.as_str()).take(3) {
                l.push(format!("    console: {e}"));
            }
            for d in r["dumps"].as_array().into_iter().flatten().filter_map(|e| e.as_str()).take(4) {
                l.push(format!("    file: {d}"));
            }
            if r["dumps"].as_array().is_some_and(|d| !d.is_empty()) {
                l.push(format!("    look in: {}", r["where"].as_str().unwrap_or("")));
            }
            l
        })
        .collect()
}

/// Where the crash files are (said once, for the person sending them)
fn dump_places() -> String {
    if cfg!(windows) {
        r"%LOCALAPPDATA%\CrashDumps, %LOCALAPPDATA%\Microsoft\Windows\WER\ReportArchive, %ProgramData%\Microsoft\Windows\WER\ReportArchive, the Half-Life folder, Steam\dumps".into()
    } else if cfg!(target_os = "linux") {
        "/tmp/dumps, /var/crash, coredumpctl, the Half-Life folder".into()
    } else {
        "~/Library/Logs/DiagnosticReports, the Half-Life folder".into()
    }
}

/// Windows' word on the newest hl.exe crash since `since`: its faulting module and exception code
/// from the report's Report.wer ("atioglxx.dll 0xc0000005": AMD's OpenGL driver)
fn fault_module(since: u64) -> Option<String> {
    #[cfg(windows)]
    {
        let mut roots = vec![];
        if let Some(l) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
            roots.push(l.join(r"Microsoft\Windows\WER"));
        }
        if let Some(p) = std::env::var_os("ProgramData").map(PathBuf::from) {
            roots.push(p.join(r"Microsoft\Windows\WER"));
        }
        let mut best: Option<(u64, PathBuf)> = None;
        for r in roots {
            for sub in ["ReportArchive", "ReportQueue"] {
                for e in std::fs::read_dir(r.join(sub)).into_iter().flatten().flatten() {
                    let n = e.file_name().to_string_lossy().to_ascii_lowercase();
                    let t = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                    if n.starts_with("appcrash_hl.exe") && t >= since && best.as_ref().is_none_or(|(b, _)| t > *b) {
                        best = Some((t, e.path().join("Report.wer")));
                    }
                }
            }
        }
        let bytes = std::fs::read(best?.1).ok()?;
        return wer_fault(&bytes);
    }
    #[allow(unreachable_code)]
    {
        let _ = since;
        None
    }
}

/// Report.wer (UTF-16 or UTF-8 text): "module exception-code" from its signature lines (Sig[3] the
/// faulting module, Sig[6] the exception code, by their names)
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn wer_fault(bytes: &[u8]) -> Option<String> {
    let text = if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        String::from_utf16_lossy(&bytes[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>())
    } else {
        String::from_utf8_lossy(bytes).to_string()
    };
    let mut names = std::collections::HashMap::new();
    let mut values = std::collections::HashMap::new();
    for l in text.lines() {
        let Some((k, v)) = l.trim().split_once('=') else { continue };
        if let Some(i) = k.strip_prefix("Sig[").and_then(|r| r.split_once(']')) {
            match i.1 {
                ".Name" => names.insert(i.0.to_string(), v.to_string()),
                ".Value" => values.insert(i.0.to_string(), v.to_string()),
                _ => None,
            };
        }
    }
    let by = |want: &str| names.iter().find(|(_, n)| n.eq_ignore_ascii_case(want)).and_then(|(i, _)| values.get(i)).cloned();
    let module = by("Fault Module Name")?;
    Some(match by("Exception Code") {
        Some(c) => format!("{module} 0x{}", c.trim_start_matches("0x")),
        None => module,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_report_names_the_faulting_module() {
        let text = "Version=1\r\nEventType=APPCRASH\r\nSig[0].Name=Application Name\r\nSig[0].Value=hl.exe\r\nSig[3].Name=Fault Module Name\r\nSig[3].Value=atioglxx.dll\r\nSig[6].Name=Exception Code\r\nSig[6].Value=c0000005\r\n";
        let mut utf16 = vec![0xFF, 0xFE];
        for u in text.encode_utf16() {
            utf16.extend(u.to_le_bytes());
        }
        assert_eq!(wer_fault(&utf16).as_deref(), Some("atioglxx.dll 0xc0000005"));
        assert_eq!(wer_fault(b"Sig[3].Name=Fault Module Name\nSig[3].Value=hw.dll\n").as_deref(), Some("hw.dll"));
        assert_eq!(wer_fault(b"nothing here"), None);
    }

    #[test]
    fn a_plain_close_isnt_kept_and_a_crash_is() {
        let closed = crate::career::crash::Watch { code: Some(0), ..Default::default() };
        assert!(record("play", 1, &closed, vec![], false, vec![], None).is_none());
        let crashed = crate::career::crash::Watch { code: Some(0xC000_0005), ..Default::default() };
        let r = record("play", 1, &crashed, vec!["AppCrash_hl.exe_abc".into()], false, vec![], Some("atioglxx.dll 0xc0000005".into())).unwrap();
        assert_eq!(r["code"], "0xC0000005");
        assert_eq!(r["kind"], "crashed");
        assert_eq!(summary(&r), "your game crashed (play), exit code 0xC0000005, in atioglxx.dll 0xc0000005, 1 crash file(s)");
        // closed by Windows while not responding: a freeze
        let killed = crate::career::crash::Watch { code: Some(1), ..Default::default() };
        let r = record("join", 1, &killed, vec!["AppHang_hl.exe_def".into()], true, vec![], None).unwrap();
        assert_eq!(r["kind"], "froze (closed while not responding)");
    }
}
