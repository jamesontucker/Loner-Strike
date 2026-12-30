//! Finds Half-Life installs with czero (Condition Zero) and/or cstrike (CS 1.6).
//! Windows: every Steam library. Mac: Steam inside CrossOver bottles. Linux: every library of
//! the native Steam (its usual folder, and the Flatpak and Snap ones).

use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct Install {
    pub hl: PathBuf,
    /// "windows", "crossover" or "linux" (the native Linux game: hl_linux and .so files)
    pub kind: String,
    pub bottle: Option<String>,
    pub games: Vec<String>,
    /// A Loner-Strike dedicated server folder (servers.rs), not a Steam game
    pub dedicated: bool,
}

/// The first engine build of Valve's 2013 update (SDL2). Builds before it can't load Loner-Strike's mods (ReGameDLL, Metamod-P, AMX Mod X
/// 1.10).
pub const FIRST_2013_BUILD: u32 = 5971;
/// Builds from here on are the Half-Life 25th anniversary update (9884, November 2023, and
/// later). Before it: the 2020 build and older. Nothing came out between the two.
pub const HL25_BUILD: u32 = 9000;

/// A copy of the game from before Valve's 2013 update (an old retail or repacked one), which
/// Loner-Strike's mods (ReGameDLL, Metamod-P, AMX Mod X 1.10) can't load on. By its engine's
/// build when that can be read, else by its own game (hl.exe there) without the SDL2.dll that
/// update added. Dedicated server folders aren't asked.
pub fn too_old(hl: &Path) -> bool {
    let (exe, linux) = (find_ci(hl, "hl.exe").is_some(), find_ci(hl, "hl_linux").is_some());
    if !exe && !linux {
        return false;
    }
    match engine_build(hl) {
        Some(b) => b < FIRST_2013_BUILD,
        // (a Linux copy has hl_linux, and SDL2 under its own name)
        None => exe && find_ci(hl, "SDL2.dll").is_none() && !linux,
    }
}

/// `name` in `dir` whatever its letters' case (HL.EXE, Hw.dll, DLLS: copies of the game that
/// went through Windows or a zip come in any case, and Linux's file names are case-sensitive).
/// The exact name first. A file or a folder.
pub fn find_ci(dir: &Path, name: &str) -> Option<PathBuf> {
    let exact = dir.join(name);
    if exact.exists() {
        return Some(exact);
    }
    std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(name)))
}

pub const TOO_OLD: &str = "This copy of the game is older than Loner-Strike supports (from before Valve's 2013 update), so its mods can't load on it. Use an up-to-date copy of Counter-Strike 1.6 or Condition Zero.";
/// TOO_OLD as a template the reply middleware recognizes (i18n::annotate)
#[allow(dead_code)]
const TOO_OLD_MSG: crate::i18n::Msg = crate::i18n::Msg::new("steam.tooOld", "This copy of the game is older than Loner-Strike supports (from before Valve's 2013 update), so its mods can't load on it. Use an up-to-date copy of Counter-Strike 1.6 or Condition Zero.");

/// Whether this copy is started through Steam: one Steam installed, in a Steam library
/// (.../steamapps/common/Half-Life) whose steamapps folder has Steam's record of Half-Life,
/// Counter-Strike or Condition Zero (appmanifest_70/10/80.acf). Any other folder (chosen in
/// Settings, or a copy put into a steamapps folder by hand) is the player's own copy and is
/// started as its own program (launch).
pub fn via_steam(hl: &Path) -> bool {
    let Some(common) = hl.parent().filter(|c| c.file_name().is_some_and(|n| n.eq_ignore_ascii_case("common"))) else { return false };
    let Some(apps) = common.parent().filter(|a| a.file_name().is_some_and(|n| n.eq_ignore_ascii_case("steamapps"))) else { return false };
    ["appmanifest_70.acf", "appmanifest_10.acf", "appmanifest_80.acf"].iter().any(|m| find_ci(apps, m).is_some_and(|p| p.is_file()))
}

/// The engine's build number ("BUILD 10210" in the game's console), worked out the way the
/// engine does from the date it was compiled, which its library keeps as "Exe build: 19:06:31
/// Oct  7 2024 (%i)". From hw.dll (else sw.dll) on Windows and under CrossOver, hw.so on Linux.
/// None when it can't be read. Remembered per file (size and time).
pub fn engine_build(hl: &Path) -> Option<u32> {
    use std::collections::HashMap;
    use std::sync::Mutex;
    type Key = (PathBuf, u64, Option<std::time::SystemTime>);
    static CACHE: Mutex<Option<HashMap<Key, Option<u32>>>> = Mutex::new(None);
    let file = ["hw.dll", "sw.dll", "hw.so"].iter().filter_map(|f| find_ci(hl, f)).find(|p| p.is_file())?;
    let meta = std::fs::metadata(&file).ok()?;
    let key = (file.clone(), meta.len(), meta.modified().ok());
    if let Some(b) = CACHE.lock().ok().and_then(|c| c.as_ref().and_then(|m| m.get(&key).copied())) {
        return b;
    }
    // (an engine library is a few MB; anything far bigger isn't one)
    let b = if meta.len() > 64 << 20 { None } else { std::fs::read(&file).ok().and_then(|bytes| build_in(&bytes)) };
    if let Ok(mut c) = CACHE.lock() {
        c.get_or_insert_with(HashMap::new).insert(key, b);
    }
    b
}

/// The build from an engine library's bytes: the date after "Exe build: <time> ".
pub(crate) fn build_in(bytes: &[u8]) -> Option<u32> {
    const TAG: &[u8] = b"Exe build: ";
    let at = bytes.windows(TAG.len()).position(|w| w == TAG)? + TAG.len();
    let rest = &bytes[at..bytes.len().min(at + 40)];
    let text: String = rest.iter().take_while(|b| **b >= 0x20 && **b < 0x7f).map(|b| *b as char).collect();
    // "19:06:31 Oct  7 2024 (%i)"
    let mut w = text.split_whitespace();
    let _time = w.next()?;
    build_number(w.next()?, w.next()?.parse().ok()?, w.next()?.parse().ok()?)
}

/// The engine's build_number(): days from October 24, 1996 to the compile date.
pub(crate) fn build_number(month: &str, day: u32, year: u32) -> Option<u32> {
    const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    const DAYS: [u32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let m = MON.iter().position(|x| *x == month)?;
    if !(1..=31).contains(&day) || !(1997..=2200).contains(&year) {
        return None;
    }
    let y = year - 1900;
    let mut d = DAYS[..m].iter().sum::<u32>() + day - 1 + ((y - 1) as f64 * 365.25) as u32;
    if y % 4 == 0 && m > 1 {
        d += 1;
    }
    d.checked_sub(34995)
}

/// Whether this copy is the Half-Life 25th anniversary update or later (None: unknown).
pub fn is_hl25(hl: &Path) -> Option<bool> {
    engine_build(hl).map(|b| b >= HL25_BUILD)
}

fn games_in(hl: &Path) -> Vec<String> {
    ["czero", "cstrike"]
        .iter()
        .filter(|g| find_ci(&hl.join(g), "liblist.gam").is_some_and(|p| p.is_file()))
        .map(|g| g.to_string())
        .collect()
}

/// Library folders listed in Steam's libraryfolders.vdf, plus the main one.
fn libraries(steam_root: &Path) -> Vec<String> {
    let mut out = vec![steam_root.to_string_lossy().to_string()];
    if let Ok(text) = std::fs::read_to_string(steam_root.join("steamapps").join("libraryfolders.vdf")) {
        out.extend(library_paths(&text));
    }
    out
}

/// The library folders in libraryfolders.vdf's text: `"path" "D:\\Lib"` (Steam since 2021)
/// and the older `"1" "D:\\Lib"` (numbered keys whose value is a path).
pub fn library_paths(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for line in text.lines() {
        let t = line.trim();
        let mut q = t.split('"').skip(1).step_by(2);
        let (Some(k), Some(v)) = (q.next(), q.next()) else { continue };
        let numbered = !k.is_empty() && k.bytes().all(|c| c.is_ascii_digit());
        let looks_like_path = v.contains(":\\") || v.starts_with("\\\\") || v.starts_with('/');
        if k.eq_ignore_ascii_case("path") || (numbered && looks_like_path) {
            let v = v.replace("\\\\", "\\");
            if !out.contains(&v) {
                out.push(v);
            }
        }
    }
    out
}

#[cfg(test)]
mod library_tests {
    #[test]
    fn both_libraryfolders_formats() {
        let new = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t\t\"label\"\t\t\"\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\t}\n}";
        assert_eq!(super::library_paths(new), vec![r"C:\Program Files (x86)\Steam".to_string(), r"D:\SteamLibrary".to_string()]);
        let old = "\"LibraryFolders\"\n{\n\t\"TimeNextStatsReport\"\t\t\"1600000000\"\n\t\"ContentStatsID\"\t\t\"-123\"\n\t\"1\"\t\t\"E:\\\\Games\\\\Steam\"\n}";
        assert_eq!(super::library_paths(old), vec![r"E:\Games\Steam".to_string()]);
        let unicode = "\"1\"\n{\n\t\"path\"\t\t\"D:\\\\Игры\\\\Steam\"\n}";
        assert_eq!(super::library_paths(unicode), vec![r"D:\Игры\Steam".to_string()]);
    }
}

/// The scan, plus Half-Life folders added by hand in Settings.
pub fn find_installs() -> Vec<Install> {
    let mut found = scan();
    for dir in crate::app_api::load_settings().game_folders {
        if let Some(i) = crate::prefs::custom_install(&dir) {
            if !found.iter().any(|f| same_dir(&f.hl, &i.hl)) {
                found.push(i);
            }
        }
    }
    found
}

/// A folder for comparing: Windows paths match whatever their case and slashes (the
/// registry gives c:/program files (x86)/steam, Steam's own list C:\Program Files (x86)\Steam).
pub fn same_dir(a: &std::path::Path, b: &std::path::Path) -> bool {
    if cfg!(windows) {
        let key = |p: &std::path::Path| p.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_lowercase();
        key(a) == key(b)
    } else {
        a == b
    }
}

fn push(found: &mut Vec<Install>, hl: PathBuf, kind: &str, bottle: Option<String>) {
    if hl.is_dir() && !found.iter().any(|i| same_dir(&i.hl, &hl)) {
        let games = games_in(&hl);
        found.push(Install { hl, kind: kind.into(), bottle, games, dedicated: false });
    }
}

#[cfg(target_os = "macos")]
fn scan() -> Vec<Install> {
    let mut found = Vec::new();
    let Some(home) = dirs::home_dir() else { return found };
    let bottles = home.join("Library/Application Support/CrossOver/Bottles");
    let Ok(entries) = std::fs::read_dir(&bottles) else { return found };
    for entry in entries.flatten() {
        let bottle = entry.file_name().to_string_lossy().to_string();
        let drive_c = entry.path().join("drive_c");
        for steam in ["Program Files (x86)/Steam", "Program Files/Steam"] {
            let root = drive_c.join(steam);
            if !root.is_dir() {
                continue;
            }
            for lib in libraries(&root) {
                // Windows paths inside the bottle: only C: maps to drive_c
                let lib = if lib.len() > 3 && lib.as_bytes()[1] == b':' {
                    if !lib.to_lowercase().starts_with('c') {
                        continue;
                    }
                    drive_c.join(lib[3..].replace('\\', "/"))
                } else {
                    PathBuf::from(lib)
                };
                push(&mut found, lib.join("steamapps/common/Half-Life"), "crossover", Some(bottle.clone()));
            }
        }
    }
    found
}

#[cfg(windows)]
fn scan() -> Vec<Install> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::RegKey;
    let mut roots: Vec<PathBuf> = Vec::new();
    for (hive, key) in [(HKEY_CURRENT_USER, "Software\\Valve\\Steam"), (HKEY_LOCAL_MACHINE, "SOFTWARE\\WOW6432Node\\Valve\\Steam")] {
        if let Ok(k) = RegKey::predef(hive).open_subkey(key) {
            for name in ["SteamPath", "InstallPath"] {
                if let Ok(v) = k.get_value::<String, _>(name) {
                    // (SteamPath is written with forward slashes)
                    roots.push(PathBuf::from(v.replace('/', "\\")));
                }
            }
        }
    }
    roots.push(PathBuf::from("C:\\Program Files (x86)\\Steam"));
    let mut found = Vec::new();
    for root in roots {
        for lib in libraries(&root) {
            push(&mut found, PathBuf::from(lib).join("steamapps").join("common").join("Half-Life"), "windows", None);
        }
    }
    found
}

/// The Steam folders on Linux: the usual one (~/.steam/steam links to it), Flatpak's and
/// Snap's. The same folder reached two ways counts once.
#[cfg(target_os = "linux")]
pub fn linux_steam_roots() -> Vec<PathBuf> {
    let Some(home) = dirs::home_dir() else { return vec![] };
    let mut out: Vec<PathBuf> = vec![];
    for rel in [".steam/steam", ".local/share/Steam", ".steam/root", ".var/app/com.valvesoftware.Steam/.local/share/Steam", ".var/app/com.valvesoftware.Steam/.steam/steam", "snap/steam/common/.local/share/Steam"] {
        let p = home.join(rel);
        if !p.join("steamapps").is_dir() {
            continue;
        }
        let real = std::fs::canonicalize(&p).unwrap_or(p);
        if !out.contains(&real) {
            out.push(real);
        }
    }
    out
}

#[cfg(target_os = "linux")]
fn scan() -> Vec<Install> {
    let mut found = Vec::new();
    for root in linux_steam_roots() {
        for lib in libraries(&root) {
            let lib = std::fs::canonicalize(&lib).unwrap_or_else(|_| PathBuf::from(&lib));
            push(&mut found, lib.join("steamapps/common/Half-Life"), "linux", None);
        }
    }
    found
}

/// How Steam is started on Linux for a game in `hl`: Flatpak's Steam through flatpak, else the
/// `steam` command.
#[cfg(target_os = "linux")]
fn linux_steam_command(hl: &Path) -> std::process::Command {
    if hl.to_string_lossy().contains("/.var/app/com.valvesoftware.Steam/") {
        let mut c = crate::sys::host_command("flatpak");
        c.args(["run", "com.valvesoftware.Steam"]);
        c
    } else {
        crate::sys::host_command("steam")
    }
}

/// Starts the game through Steam: Steam inside CrossOver on a Mac, Steam on Windows.
/// `args` go to the game (e.g. +map de_dust2 to start a server straight away).
/// Hands Steam a steam:// link (in the game's bottle on a Mac). A running game is told
/// by Steam to act on it.
pub fn open_steam_url(hl: &Path, url: &str) -> Result<(), String> {
    // it goes through a shell on Windows: plain characters only
    if !url.starts_with("steam://") || !url.chars().all(|c| c.is_ascii_alphanumeric() || ":/._-".contains(c)) {
        return Err("That address can't be opened.".into());
    }
    #[cfg(target_os = "macos")]
    {
        let s = hl.to_string_lossy().to_string();
        let i = s.find("/Bottles/").ok_or("The game isn't in a CrossOver bottle.")?;
        let rest = &s[i + 9..];
        let bottle = rest.split('/').next().unwrap_or_default().to_string();
        let drive_c = format!("{}/drive_c/", &s[..i + 9 + bottle.len()]);
        let steam_root = hl.parent().and_then(|p| p.parent()).and_then(|p| p.parent()).ok_or("Couldn't find Steam.")?;
        let rel = steam_root.to_string_lossy().strip_prefix(&drive_c).map(String::from).ok_or("Couldn't find Steam.")?;
        let steam_exe = format!("C:\\{}\\steam.exe", rel.replace('/', "\\"));
        let mut cmd = crate::sys::host_command("/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine");
        cmd.args(["--bottle", &bottle, &steam_exe, url]);
        cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        cmd.spawn().map(crate::sys::reap).map_err(|e| format!("Couldn't start CrossOver ({e})."))
    }
    #[cfg(windows)]
    {
        let _ = hl;
        // (no console window flashing up: sys::command hides it)
        let mut cmd = crate::sys::command("cmd");
        cmd.args(["/C", "start", "", url]);
        cmd.spawn().map(crate::sys::reap).map_err(|e| format!("Couldn't start Steam ({e})."))
    }
    #[cfg(target_os = "linux")]
    {
        let mut cmd = linux_steam_command(hl);
        cmd.arg(url);
        cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        cmd.spawn().map(crate::sys::reap).map_err(|e| format!("Couldn't start Steam ({e})."))
    }
}

/// Tests only: the game's start goes here instead of Steam, with the same game folder, app id and
/// options (career/localrun.rs runs a server copy as the person's own game, a stand-in person
/// joining it). While it's set, sys::game_running answers TEST_GAME_UP.
#[cfg(test)]
pub type TestLaunch = Box<dyn Fn(&Path, &str, &[String]) -> Result<(), String> + Send>;
#[cfg(test)]
pub static TEST_LAUNCH: std::sync::Mutex<Option<TestLaunch>> = std::sync::Mutex::new(None);
#[cfg(test)]
pub static TEST_GAME_UP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn launch(hl: &Path, appid: &str, args: &[String]) -> Result<(), String> {
    // on Windows these go through a shell (Steam's URL handler): plain characters only
    if !appid.chars().all(|c| c.is_ascii_digit()) || !args.iter().all(|a| a.chars().all(|c| c.is_ascii_alphanumeric() || "+-_.:/".contains(c))) {
        return Err("Those launch options can't be used.".into());
    }
    #[cfg(test)]
    if let Some(f) = TEST_LAUNCH.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        return f(hl, appid, args);
    }
    if crate::backup::restoring_game(hl) {
        return Err(crate::backup::RESTORING_GAME.into());
    }
    // the game's secret files under names it never serves, before it can host with them
    for g in ["cstrike", "czero"] {
        crate::gamesecrets::ready_game(&hl.join(g));
    }
    // (and the last Join's code out of its config.cfg, which runs after these options)
    crate::servers::clear_join_secrets(hl);
    // a value with a "+" or "-" in it would arrive cut (the game's command line ends a +command
    // at the next "+" or "-" anywhere): those commands go through a one-shot cfg instead
    let (kept, lines) = cut_commands(args);
    if !lines.is_empty() {
        let game = if appid == "80" { "czero" } else { "cstrike" };
        // (never logged: it can hold a join password)
        let cfg = write_cmdline_cfg(&hl.join(game), &lines).map_err(|e| crate::i18n::Msg::new("tools.demos.couldntPrepareTheGame", "Couldn't prepare the game ({{reason}}).").arg("reason", &e).en())?;
        remove_when_up(cfg);
    }
    let args: &[String] = &kept;
    if !via_steam(hl) {
        return launch_direct(hl, if appid == "80" { "czero" } else { "cstrike" }, args);
    }
    #[cfg(target_os = "macos")]
    {
        // .../Bottles/<bottle>/drive_c/<steam>/steamapps/common/Half-Life
        let s = hl.to_string_lossy().to_string();
        let i = s.find("/Bottles/").ok_or("The game isn't in a CrossOver bottle.")?;
        let rest = &s[i + 9..];
        let bottle = rest.split('/').next().unwrap_or_default().to_string();
        let drive_c = format!("{}/drive_c/", &s[..i + 9 + bottle.len()]);
        let steam_root = hl.parent().and_then(|p| p.parent()).and_then(|p| p.parent()).ok_or("Couldn't find Steam.")?;
        let rel = steam_root.to_string_lossy().strip_prefix(&drive_c).map(String::from).ok_or("Couldn't find Steam.")?;
        let steam_exe = format!("C:\\{}\\steam.exe", rel.replace('/', "\\"));
        let mut cmd = crate::sys::host_command("/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine");
        cmd.args(["--bottle", &bottle, &steam_exe, "-applaunch", appid]).args(args);
        cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        cmd.spawn().map(crate::sys::reap).map_err(|e| format!("Couldn't start CrossOver ({e})."))
    }
    #[cfg(windows)]
    {
        let _ = hl;
        // Steam itself with -applaunch, like on a Mac (no shell, no console window, no
        // "launch with these options?" question); Steam's URL handler if it can't be found
        if let Some(steam) = steam_exe() {
            let mut cmd = crate::sys::command(&steam);
            cmd.arg("-applaunch").arg(appid).args(args);
            return cmd.spawn().map(crate::sys::reap).map_err(|e| format!("Couldn't start Steam ({e})."));
        }
        let mut cmd = crate::sys::command("cmd");
        let url = format!("steam://run/{}//{}", appid, args.join(" "));
        cmd.args(["/C", "start", "", &url]);
        cmd.spawn().map(crate::sys::reap).map_err(|e| format!("Couldn't start Steam ({e})."))
    }
    #[cfg(target_os = "linux")]
    {
        // Steam that's already running is handed the launch and this one quits
        let mut cmd = linux_steam_command(hl);
        cmd.arg("-applaunch").arg(appid).args(args);
        cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        cmd.spawn().map(crate::sys::reap).map_err(|e| format!("Couldn't start Steam ({e}). Is Steam installed?"))
    }
}

/// The one-shot cfg for a start's commands the command line would cut (cut_commands)
pub const CMDLINE_CFG: &str = "ls_cmdline.cfg";

/// The game's command line (Quake's stuffcmds) ends a "+command" at the next "+" or "-"
/// anywhere, not only after a space: `+connect my-server.net` arrives as `+connect my`, and a
/// join password or a value like `c-1-x` is cut the same way. The arguments to keep on the
/// command line, and the lines for a cfg: a +command with such a value and every +command after
/// it (so they still run in order), with `+exec` of the cfg in their place. Switches ("-novid",
/// "-w 1280") stay where they are.
pub fn cut_commands(args: &[String]) -> (Vec<String>, Vec<String>) {
    let mut kept = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let mut j = i + 1;
        while j < args.len() && !args[j].starts_with('+') && !args[j].starts_with('-') {
            j += 1;
        }
        let values = &args[i + 1..j];
        let cut = a.starts_with('+') && values.iter().any(|v| v.contains('-') || v.contains('+'));
        if a.starts_with('+') && (cut || !lines.is_empty()) {
            if lines.is_empty() {
                kept.extend(["+exec".to_string(), CMDLINE_CFG.to_string()]);
            }
            let quoted: Vec<String> = values.iter().map(|v| format!("\"{v}\"")).collect();
            lines.push(format!("{} {}", &a[1..], quoted.join(" ")).trim_end().to_string());
        } else {
            kept.extend(args[i..j].iter().cloned());
        }
        i = j;
    }
    (kept, lines)
}

/// The one-shot cfg in a game folder, readable by this user only (it can hold a join password).
/// A .cfg: the engine never serves one to players (its download filter), and gamesecrets treats
/// the name as a secret (never copied to a server, uploaded or listed).
pub fn write_cmdline_cfg(game_dir: &Path, lines: &[String]) -> std::io::Result<std::path::PathBuf> {
    let cfg = game_dir.join(CMDLINE_CFG);
    crate::sys::write_private(&cfg, format!("// Written by Loner-Strike for this start: the start's commands the command line would cut. Removed once the game is up.\r\n{}\r\n", lines.join("\r\n")).as_bytes())?;
    Ok(cfg)
}

/// One left behind (the app closed or crashed before removing it): gone at app start, when the
/// game isn't running (a running one read it when it started)
pub fn remove_cmdline_leftovers() {
    if crate::sys::game_running() {
        return;
    }
    for install in find_installs() {
        for g in ["cstrike", "czero"] {
            let _ = std::fs::remove_file(install.hl.join(g).join(CMDLINE_CFG));
        }
    }
}

/// Removes the one-shot cfg once the game is up and has read it, when the game closes sooner, or
/// after ten minutes when it never came up: it can hold a join password
fn remove_when_up(cfg: std::path::PathBuf) {
    std::thread::spawn(move || {
        let start = std::time::Instant::now();
        while start.elapsed() < std::time::Duration::from_secs(600) && !crate::sys::game_running() {
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
        // (the game runs its command line a little after it starts; one that closes sooner is done with it)
        let up = std::time::Instant::now();
        while up.elapsed() < std::time::Duration::from_secs(45) && crate::sys::game_running() {
            std::thread::sleep(std::time::Duration::from_secs(3));
        }
        let _ = std::fs::remove_file(&cfg);
    });
}

/// The program that starts a copy of the game on its own (not through Steam), with what goes
/// before the game's own arguments: hl.exe (under CrossOver's Wine on a Mac, under Wine on Linux
/// when the copy is the Windows one), or the native Linux game: hl_linux itself with the game
/// folder on the library path (what hl.sh does, without a shell script in between).
fn direct_command(hl: &Path) -> Result<std::process::Command, String> {
    let exe = find_ci(hl, "hl.exe");
    #[cfg(target_os = "macos")]
    {
        let exe = exe.ok_or_else(|| crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en())?;
        let not_bottle = || crate::i18n::Msg::new("steam.gameIsntInCrossoverBottle", "The game isn't in a CrossOver bottle.").en();
        let s = hl.to_string_lossy().to_string();
        let i = s.find("/Bottles/").ok_or_else(not_bottle)?;
        let bottle = s[i + 9..].split('/').next().unwrap_or_default().to_string();
        let drive_c = format!("{}/drive_c/", &s[..i + 9 + bottle.len()]);
        // as the bottle names it (C:\...), like Steam's own start above
        let win = exe.to_string_lossy().strip_prefix(&drive_c).map(|rel| format!("C:\\{}", rel.replace('/', "\\"))).ok_or_else(not_bottle)?;
        let mut cmd = crate::sys::host_command("/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine");
        cmd.args(["--bottle", &bottle, &win]);
        Ok(cmd)
    }
    #[cfg(windows)]
    {
        let exe = exe.ok_or_else(|| crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en())?;
        Ok(crate::sys::command(&exe))
    }
    #[cfg(target_os = "linux")]
    {
        if let Some(bin) = find_ci(hl, "hl_linux").filter(|p| p.is_file()) {
            make_executable(&bin)?;
            let mut cmd = crate::sys::host_command(&bin);
            cmd.env("LD_LIBRARY_PATH", library_path(hl, crate::sys::host_var("LD_LIBRARY_PATH").as_deref()));
            return Ok(cmd);
        }
        let exe = exe.ok_or_else(|| crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en())?;
        if !on_path("wine") {
            return Err(crate::i18n::Msg::new("steam.wineMissing", "This copy of the game is the Windows one, which needs Wine to run here. Install Wine (wine from your system's packages) and try again.").en());
        }
        let mut cmd = crate::sys::host_command("wine");
        cmd.arg(&exe);
        Ok(cmd)
    }
}

/// LD_LIBRARY_PATH for the native Linux game: its own folder first (hl.sh's way), then what was set
#[cfg(any(target_os = "linux", test))]
fn library_path(hl: &Path, old: Option<&str>) -> String {
    match old.filter(|o| !o.is_empty()) {
        Some(o) => format!("{}:{o}", hl.display()),
        None => hl.to_string_lossy().to_string(),
    }
}

/// hl_linux allowed to run (a copy unpacked from a zip often isn't); a clear message when it
/// can't be
#[cfg(target_os = "linux")]
fn make_executable(bin: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let meta = std::fs::metadata(bin).map_err(|e| e.to_string())?;
    let mode = meta.permissions().mode();
    if mode & 0o111 == 0o111 {
        return Ok(());
    }
    std::fs::set_permissions(bin, std::fs::Permissions::from_mode(mode | 0o755)).map_err(|e| {
        crate::i18n::Msg::new("steam.gameNotExecutable", "The game (hl_linux) isn't allowed to run, and Loner-Strike couldn't change that ({{reason}}). Run chmod +x on it in its folder.").arg("reason", &e).en()
    })
}

/// Whether a program is on PATH
#[cfg(any(target_os = "linux", test))]
fn on_path(program: &str) -> bool {
    crate::sys::host_var("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
}

/// Where a game started directly writes what it says on stderr (the app's folder): what went
/// wrong when it quits right away
fn direct_log() -> PathBuf {
    crate::sys::app_dir().join("game-direct.log")
}

/// Starts a copy of the game that isn't in a Steam library as its own program, in `game`
/// (cstrike or czero), with `args` (already checked by launch; never written anywhere, as they
/// may hold a password). Its stderr goes to direct_log; one that quits within about two seconds
/// with an error is said so.
fn launch_direct(hl: &Path, game: &str, args: &[String]) -> Result<(), String> {
    let mut cmd = direct_command(hl)?;
    cmd.arg("-game").arg(game).args(args).current_dir(hl);
    let log = direct_log();
    let err = std::fs::File::create(&log).map(std::process::Stdio::from).unwrap_or_else(|_| std::process::Stdio::null());
    cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(err);
    let child = match cmd.spawn() {
        Ok(c) => c,
        // Windows: hl.exe marked to run as administrator (ERROR_ELEVATION_REQUIRED): Windows
        // itself asks, through the shell
        #[cfg(windows)]
        Err(e) if e.raw_os_error() == Some(740) => return launch_elevated(hl, game, args),
        Err(e) => return Err(crate::i18n::Msg::new("steam.couldntStartTheGame", "Couldn't start the game ({{reason}}).").arg("reason", &e).en()),
    };
    check_started(child, std::time::Duration::from_secs(2), &log)
}

/// A game just started: still running after `wait` is fine (left to run); one that quit with
/// an error by then is said so, with the end of what it wrote (`log`).
fn check_started(mut child: std::process::Child, wait: std::time::Duration, log: &Path) -> Result<(), String> {
    let until = std::time::Instant::now() + wait;
    loop {
        match child.try_wait() {
            Ok(Some(st)) if st.success() => return Ok(()),
            Ok(Some(st)) => {
                let text = std::fs::read(log).map(|b| String::from_utf8_lossy(&b).to_string()).unwrap_or_default();
                let tail: String = text.lines().filter(|l| !l.trim().is_empty()).last().unwrap_or_default().chars().take(200).collect();
                let code = st.code().map(|c| c.to_string()).unwrap_or_else(|| "a signal".into());
                return Err(if tail.is_empty() {
                    crate::i18n::Msg::new("steam.gameQuitRightAway", "The game quit right after starting (exit {{code}}).").arg("code", &code).en()
                } else {
                    crate::i18n::Msg::new("steam.gameQuitRightAwaySaid", "The game quit right after starting (exit {{code}}): {{said}}").arg("code", &code).arg("said", &tail).en()
                });
            }
            Ok(None) if std::time::Instant::now() < until => std::thread::sleep(std::time::Duration::from_millis(100)),
            _ => {
                crate::sys::reap(child);
                return Ok(());
            }
        }
    }
}

/// What cmd runs for launch_elevated: the folders always in quotes (cmd reads & and ( in one as
/// its own, even with no space to make Rust quote it), the game's arguments only plain ones. None
/// when one can't be put safely: cmd reads " and % even inside quotes.
#[cfg(any(windows, test))]
fn start_line(hl: &str, exe: &str, game: &str, args: &[String]) -> Option<String> {
    let path = |p: &str| !p.is_empty() && !p.contains(['"', '%']) && !p.chars().any(char::is_control);
    let plain = |a: &str| !a.is_empty() && a.chars().all(|c| c.is_ascii_alphanumeric() || "+-_.:/".contains(c));
    if !path(hl) || !path(exe) || !plain(game) || !args.iter().all(|a| plain(a)) {
        return None;
    }
    let args: String = args.iter().map(|a| format!(" {a}")).collect();
    Some(format!("/V:OFF /C start \"\" /D \"{hl}\" \"{exe}\" -game {game}{args}"))
}

/// hl.exe that asks to run as administrator, started through the Windows shell (which asks
/// the player); a clear message when that doesn't work either
#[cfg(windows)]
fn launch_elevated(hl: &Path, game: &str, args: &[String]) -> Result<(), String> {
    let exe = find_ci(hl, "hl.exe").ok_or_else(|| crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en())?;
    use std::os::windows::process::CommandExt;
    // (start goes through ShellExecute)
    let ok = start_line(&hl.to_string_lossy(), &exe.to_string_lossy(), game, args).is_some_and(|line| crate::sys::command("cmd").raw_arg(line).status().is_ok_and(|s| s.success()));
    if ok {
        Ok(())
    } else {
        Err(crate::i18n::Msg::new("steam.gameNeedsAdmin", "Windows only starts this copy of the game as administrator. Turn off \"Run this program as an administrator\" in hl.exe's Properties (Compatibility), then try again.").en())
    }
}

/// The name the game here plays under, for a game started directly: its `name` setting in
/// config.cfg (cstrike's, else czero's), the engine's own save of it.
pub fn game_name_setting(hl: &Path) -> Option<String> {
    ["cstrike", "czero"].iter().find_map(|g| {
        let text = std::fs::read(hl.join(g).join("config.cfg")).ok()?;
        let text = String::from_utf8_lossy(&text);
        text.lines().find_map(|l| {
            let mut w = l.trim().splitn(2, char::is_whitespace);
            (w.next()? == "name").then(|| w.next().unwrap_or_default().trim().trim_matches('"').to_string())
        })
    })
    .map(|n| n.chars().filter(|c| !c.is_control()).take(32).collect::<String>().trim().to_string())
    .filter(|n| !n.is_empty())
}

/// The Steam name of who's signed in to Steam here, to fill in for shared control (they can
/// change it). Steam's own last-used name, else the most recent account's in loginusers.vdf.
#[cfg(windows)]
pub fn persona_name() -> Option<String> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Software\\Valve\\Steam").ok()?;
    let clean = |s: String| Some(s.trim().chars().filter(|c| !c.is_control()).take(32).collect::<String>()).filter(|s| !s.is_empty());
    if let Some(n) = key.get_value::<String, _>("LastGameNameUsed").ok().and_then(clean) {
        return Some(n);
    }
    let root = PathBuf::from(key.get_value::<String, _>("SteamPath").ok()?.replace('/', "\\"));
    let text = std::fs::read_to_string(root.join("config").join("loginusers.vdf")).ok()?;
    persona_in(&text).and_then(clean)
}

#[cfg(target_os = "linux")]
pub fn persona_name() -> Option<String> {
    let clean = |s: String| Some(s.trim().chars().filter(|c| !c.is_control()).take(32).collect::<String>()).filter(|s| !s.is_empty());
    linux_steam_roots().into_iter().find_map(|r| std::fs::read_to_string(r.join("config/loginusers.vdf")).ok().and_then(|t| persona_in(&t)).and_then(clean))
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn persona_name() -> Option<String> {
    None
}

/// The name of whoever plays here: for a game started directly (not in a Steam library) the name
/// set in the game, else their Steam name, else the game's.
pub fn player_name() -> Option<String> {
    match crate::navs::local_hl() {
        Some(hl) => player_name_at(&hl),
        None => persona_name(),
    }
}

/// player_name for the game at `hl` (the one Play starts).
pub fn player_name_at(hl: &Path) -> Option<String> {
    if !via_steam(hl) {
        if let Some(n) = game_name_setting(hl) {
            return Some(n);
        }
    }
    persona_name().or_else(|| game_name_setting(hl))
}

/// The Steam account this computer's Steam last signed in with, as an in-game SteamID
/// ("STEAM_0:0:12345"), from loginusers.vdf: the Steam that has the game at `hl` first
/// (.../steamapps/common/Half-Life), then this computer's usual Steam folders (Linux's,
/// Windows' from the registry, the Mac's CrossOver bottles).
pub fn own_steamid(hl: Option<&Path>) -> Option<String> {
    let mut roots: Vec<PathBuf> = hl.and_then(|h| h.ancestors().nth(3)).map(Path::to_path_buf).into_iter().collect();
    roots.extend(steam_roots_here());
    roots.into_iter().find_map(|r| std::fs::read_to_string(r.join("config").join("loginusers.vdf")).ok().and_then(|t| steamid_in(&t)))
}

/// The Steam sign-in names (AccountName) in this computer's loginusers.vdf files: private, so
/// share cards hide them wherever they appear (share/privacy.rs).
pub fn account_names() -> Vec<String> {
    let mut out: Vec<String> = steam_roots_here()
        .into_iter()
        .filter_map(|r| std::fs::read_to_string(r.join("config").join("loginusers.vdf")).ok())
        .flat_map(|t| account_names_in(&t))
        .collect();
    out.sort();
    out.dedup();
    out
}

pub(crate) fn account_names_in(vdf: &str) -> Vec<String> {
    vdf.lines().filter_map(|l| l.trim().strip_prefix("\"AccountName\"").map(|r| r.trim().trim_matches('"').to_string())).filter(|n| !n.is_empty()).collect()
}

pub(crate) fn steam_roots_here() -> Vec<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        linux_steam_roots()
    }
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey("Software\\Valve\\Steam")
            .ok()
            .and_then(|k| k.get_value::<String, _>("SteamPath").ok())
            .map(|p| PathBuf::from(p.replace('/', "\\")))
            .into_iter()
            .collect()
    }
    #[cfg(target_os = "macos")]
    {
        let Some(home) = dirs::home_dir() else { return Vec::new() };
        let Ok(entries) = std::fs::read_dir(home.join("Library/Application Support/CrossOver/Bottles")) else { return Vec::new() };
        entries
            .flatten()
            .flat_map(|b| ["Program Files (x86)/Steam", "Program Files/Steam"].map(|s| b.path().join("drive_c").join(s)))
            .filter(|p| p.is_dir())
            .collect()
    }
    #[cfg(not(any(target_os = "linux", windows, target_os = "macos")))]
    {
        Vec::new()
    }
}

/// The SteamID of the account marked MostRecent "1" (else the first) in loginusers.vdf, whose
/// accounts are keyed by their 64-bit id ("76561198...").
pub(crate) fn steamid_in(vdf: &str) -> Option<String> {
    let (mut first, mut current, mut recent) = (None, None::<u64>, None);
    for line in vdf.lines() {
        let t = line.trim();
        if let Some(id) = t.strip_prefix('"').and_then(|r| r.strip_suffix('"')).filter(|r| r.len() == 17 && r.bytes().all(|b| b.is_ascii_digit())).and_then(|r| r.parse::<u64>().ok()) {
            first.get_or_insert(id);
            current = Some(id);
        }
        let key = t.strip_prefix("\"MostRecent\"").map(|r| r.trim().trim_matches('"').to_string());
        if key.as_deref() == Some("1") {
            recent = current;
        }
    }
    steam2(recent.or(first)?)
}

/// 76561198056158890 -> STEAM_0:0:47946581
pub(crate) fn steam2(id64: u64) -> Option<String> {
    let account = id64.checked_sub(76_561_197_960_265_728).filter(|a| *a > 0 && *a <= u32::MAX as u64)?;
    Some(format!("STEAM_0:{}:{}", account & 1, account >> 1))
}

/// The PersonaName of the account marked MostRecent "1" (else the first) in loginusers.vdf.
#[cfg_attr(not(any(windows, target_os = "linux")), allow(dead_code))]
fn persona_in(vdf: &str) -> Option<String> {
    let value = |line: &str, key: &str| -> Option<String> {
        let rest = line.trim().strip_prefix(&format!("\"{key}\""))?.trim();
        Some(rest.trim_matches('"').to_string())
    };
    let (mut first, mut current, mut recent) = (None, None::<String>, None);
    for line in vdf.lines() {
        if let Some(n) = value(line, "PersonaName") {
            first.get_or_insert(n.clone());
            current = Some(n);
        }
        if value(line, "MostRecent").as_deref() == Some("1") {
            recent = current.clone();
        }
    }
    recent.or(first)
}

/// steam.exe, from the registry (SteamExe, or InstallPath\\steam.exe).
#[cfg(windows)]
fn steam_exe() -> Option<PathBuf> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::RegKey;
    let exe = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Software\\Valve\\Steam").ok().and_then(|k| k.get_value::<String, _>("SteamExe").ok()).map(|v| PathBuf::from(v.replace('/', "\\")));
    let exe = exe.or_else(|| {
        RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey("SOFTWARE\\WOW6432Node\\Valve\\Steam").ok().and_then(|k| k.get_value::<String, _>("InstallPath").ok()).map(|v| PathBuf::from(v).join("steam.exe"))
    });
    exe.filter(|p| p.is_file())
}

#[cfg(test)]
mod too_old_tests {

    /// The owner's SteamID from loginusers.vdf: the MostRecent account, else the first
    #[test]
    fn own_steamid_from_loginusers() {
        let vdf = "\"users\"\n{\n\t\"76561197960265729\"\n\t{\n\t\t\"PersonaName\"\t\t\"other\"\n\t\t\"MostRecent\"\t\t\"0\"\n\t}\n\t\"76561198056158890\"\n\t{\n\t\t\"PersonaName\"\t\t\"nanoshrine\"\n\t\t\"MostRecent\"\t\t\"1\"\n\t}\n}\n";
        assert_eq!(super::steamid_in(vdf).as_deref(), Some("STEAM_0:0:47946581"));
        assert_eq!(super::steamid_in(&vdf.replace("\"MostRecent\"\t\t\"1\"", "\"MostRecent\"\t\t\"0\"")).as_deref(), Some("STEAM_0:1:0"));
        assert_eq!(super::steamid_in("nothing here"), None);
        assert_eq!(super::steam2(76561197960265728), None);
    }
    #[test]
    fn engine_build_from_its_date() {
        // the PC's HL25 hw.dll: "Exe build: 19:06:31 Oct  7 2024 (%i)", the console's BUILD 10210
        let lib = b"\x00junk\x00Exe build: 19:06:31 Oct  7 2024 (%i)\x00more";
        assert_eq!(super::build_in(lib), Some(10210));
        assert_eq!(super::build_number("Aug", 3, 2020), Some(8684));
        assert_eq!(super::build_number("Nov", 16, 2023), Some(9884));
        assert!(super::build_number("Aug", 3, 2020).unwrap() < super::HL25_BUILD && super::HL25_BUILD < 9884);
        assert_eq!(super::build_in(b"no date here"), None);
        assert_eq!(super::build_in(b"Exe build: 19:06:31 Foo  7 2024"), None);
    }
    #[test]
    fn steam_library_or_own_copy() {
        let root = std::env::temp_dir().join(format!("ls-viasteam-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let hl = root.join("Steam/steamapps/common/Half-Life");
        std::fs::create_dir_all(&hl).unwrap();
        // a steamapps folder without Steam's record of the game: someone's own copy put there
        assert!(!super::via_steam(&hl));
        for m in ["appmanifest_10.acf", "APPMANIFEST_70.ACF", "appmanifest_80.acf"] {
            std::fs::write(root.join("Steam/steamapps").join(m), "\"AppState\"{}").unwrap();
            assert!(super::via_steam(&hl), "{m}");
            std::fs::remove_file(root.join("Steam/steamapps").join(m)).unwrap();
        }
        assert!(!super::via_steam(std::path::Path::new(r"C:\Games\Counter-Strike 1.6")));
        let other = root.join("Games/Counter-Strike 1.6");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(root.join("Games/appmanifest_10.acf"), "").unwrap();
        assert!(!super::via_steam(&other), "only in a steamapps/common folder");
        let _ = std::fs::remove_dir_all(&root);
    }
    #[test]
    fn files_found_whatever_their_case() {
        let d = std::env::temp_dir().join(format!("ls-findci-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("DLLS")).unwrap();
        std::fs::write(d.join("HL.EXE"), b"").unwrap();
        std::fs::write(d.join("Hw.dll"), b"x").unwrap();
        assert!(super::find_ci(&d, "hl.exe").is_some_and(|p| p.is_file()));
        assert!(super::find_ci(&d, "dlls").is_some_and(|p| p.is_dir()));
        assert!(super::find_ci(&d, "hw.dll").is_some());
        assert!(super::find_ci(&d, "sdl2.dll").is_none());
        // a copy with HL.EXE and no SDL2.dll: from before 2013, whatever the case
        assert!(super::too_old(&d));
        std::fs::write(d.join("sdl2.DLL"), b"").unwrap();
        assert!(!super::too_old(&d));
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn linux_game_library_path() {
        let hl = std::path::Path::new("/g/Half-Life");
        assert_eq!(super::library_path(hl, None), "/g/Half-Life");
        assert_eq!(super::library_path(hl, Some("")), "/g/Half-Life");
        assert_eq!(super::library_path(hl, Some("/usr/lib32")), "/g/Half-Life:/usr/lib32");
        assert!(!super::on_path("surely-not-a-program-ls"));
    }
    #[cfg(unix)]
    #[test]
    fn a_game_that_quits_right_away_is_said() {
        let d = std::env::temp_dir().join(format!("ls-launch-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let log = d.join("err.log");
        let run = |sh: &str| {
            let err = std::fs::File::create(&log).unwrap();
            crate::sys::host_command("sh").arg("-c").arg(sh).stderr(err).spawn().unwrap()
        };
        let e = super::check_started(run("echo 'libSDL2.so: not found' >&2; exit 127"), std::time::Duration::from_secs(2), &log).unwrap_err();
        assert!(e.contains("127") && e.contains("libSDL2.so: not found"), "{e}");
        assert!(super::check_started(run("exit 0"), std::time::Duration::from_secs(2), &log).is_ok(), "quit fine (a launcher)");
        let t = std::time::Instant::now();
        assert!(super::check_started(run("sleep 5"), std::time::Duration::from_millis(500), &log).is_ok(), "still running: fine");
        assert!(t.elapsed() < std::time::Duration::from_secs(2));
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn the_elevated_start_quotes_the_games_folder() {
        let line = |hl: &str, args: &[&str]| super::start_line(hl, &format!("{hl}\\hl.exe"), "cstrike", &args.iter().map(|a| a.to_string()).collect::<Vec<_>>());
        assert_eq!(line(r"C:\Games&calc\HL (x)", &["-console", "+connect", "1.2.3.4:27015"]).unwrap(), r#"/V:OFF /C start "" /D "C:\Games&calc\HL (x)" "C:\Games&calc\HL (x)\hl.exe" -game cstrike -console +connect 1.2.3.4:27015"#);
        for bad in [r#"C:\x" & calc ""#, r"C:\%TEMP%", "", "C:\\a\nb"] {
            assert!(line(bad, &[]).is_none(), "{bad}");
        }
        for bad in ["&calc", "a b", "\"x\"", "%x%", "", "x|y", "^"] {
            assert!(line(r"C:\HL", &[bad]).is_none(), "{bad}");
        }
    }
    #[test]
    fn name_from_config_cfg() {
        let d = std::env::temp_dir().join(format!("ls-name-{}", std::process::id()));
        std::fs::create_dir_all(d.join("cstrike")).unwrap();
        std::fs::write(d.join("cstrike/config.cfg"), "bind \"w\" \"+forward\"\nname \"Dave the Rave\"\nrate \"25000\"\n").unwrap();
        assert_eq!(super::game_name_setting(&d).as_deref(), Some("Dave the Rave"));
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn spots_a_pre_2013_copy() {
        let d = std::env::temp_dir().join(format!("ls-tooold-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        // a dedicated server's folder (no hl.exe): never asked
        assert!(!super::too_old(&d));
        std::fs::write(d.join("hl.exe"), b"").unwrap();
        assert!(super::too_old(&d), "the game without SDL2.dll: from before 2013");
        std::fs::write(d.join("SDL2.dll"), b"").unwrap();
        assert!(!super::too_old(&d));
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[cfg(test)]
mod cut_tests {
    use super::*;

    #[test]
    fn commands_the_command_line_would_cut_go_through_a_cfg() {
        let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // nothing to cut: as it was
        let plain = v(&["-condebug", "+setinfo", "lang", "de", "+exec", "loner_start.cfg"]);
        assert_eq!(cut_commands(&plain), (plain.clone(), vec![]));
        // a Career night's id, a host name, a password: those and every +command after, in order
        let (kept, lines) = cut_commands(&v(&["-condebug", "+localinfo", "ls_career", "c-1-scrim1-1", "+exec", "loner_start.cfg"]));
        assert_eq!(kept, v(&["-condebug", "+exec", CMDLINE_CFG]));
        assert_eq!(lines, ["localinfo \"ls_career\" \"c-1-scrim1-1\"", "exec \"loner_start.cfg\""]);
        let (kept, lines) = cut_commands(&v(&["+password", "ab-cd", "+setinfo", "_lsc", "x", "+connect", "my-server.net:27015"]));
        assert_eq!(kept, v(&["+exec", CMDLINE_CFG]));
        assert_eq!(lines, ["password \"ab-cd\"", "setinfo \"_lsc\" \"x\"", "connect \"my-server.net:27015\""]);
        // a switch's value and a +command before the cut stay on the command line
        let (kept, lines) = cut_commands(&v(&["-w", "1280", "+password", "x", "+connect", "my-host:27015", "-novid"]));
        assert_eq!(kept, v(&["-w", "1280", "+password", "x", "+exec", CMDLINE_CFG, "-novid"]));
        assert_eq!(lines, ["connect \"my-host:27015\""]);
    }

    #[test]
    fn the_one_shot_cfg_is_private_and_a_secret() {
        let d = std::env::temp_dir().join(format!("ls-cmdline-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let cfg = write_cmdline_cfg(&d, &["password \"ab-cd\"".to_string(), "connect \"my-host:27015\"".to_string()]).unwrap();
        assert_eq!(cfg, d.join(CMDLINE_CFG));
        let text = std::fs::read_to_string(&cfg).unwrap();
        assert!(text.contains("password \"ab-cd\"\r\nconnect \"my-host:27015\"\r\n"), "{text}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&cfg).unwrap().permissions().mode() & 0o777, 0o600, "this user only");
        }
        // a .cfg the engine never serves, and a name nothing copies, uploads or lists
        assert!(CMDLINE_CFG.ends_with(".cfg"));
        assert!(crate::gamesecrets::is_secret(CMDLINE_CFG) && crate::gamesecrets::is_secret("cstrike/ls_cmdline.cfg"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
