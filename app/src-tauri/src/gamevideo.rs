//! The game's resolution (Crosshair and Config › Video and HUD › Resolution, 2.0.1): the size
//! and fullscreen or windowed that Counter-Strike and Condition Zero start in, and how Play and
//! Join start the game around it. The player's resolution always wins.
//!
//! - **Where the game keeps it**: one place for both games (Half-Life's own settings, not the
//!   mod's): Windows HKCU\Software\Valve\Half-Life\Settings (ScreenWidth, ScreenHeight,
//!   ScreenWindowed, DWORDs; the mods' own Half-Life\<mod>\Settings keys hold no video values);
//!   a Mac: the same key in the CrossOver bottle's user.reg (read here, never written: Wine keeps
//!   the registry in memory while the bottle runs and writes it back over any change); Linux:
//!   hl.conf in the Half-Life folder, when it has those keys. The game reads them when it starts
//!   and when its video mode changes (Options › Video), and writes them when the player changes
//!   it there. ScreenWidth isn't there until the player has picked a size once.
//! - **Borderless (Settings › Overlay)** starts the game as a frameless window over the whole
//!   screen, so the overlay window can sit on top. It's used only when the game is set to the
//!   screen's size (or to no size yet): a frameless window can't stretch a 4:3 800x600 picture,
//!   so a player who picked another size gets the game the way they set it (800x600 fullscreen
//!   is the classic look). The overlay can't show over true fullscreen; the page says so.
//!   When the game knows the size, the borderless window gets no -w/-h: changing the resolution
//!   in the game reloads the engine, which runs the command line again, so a -w/-h there would
//!   undo the player's change. With no size saved yet the screen's size is saved first (Windows,
//!   Linux) so the same holds; a Mac's borderless window is the screen without the menu bar and
//!   the Dock (overlay::screen_size), so it keeps its -w/-h as before.
//! - **Steam launch options** with -w, -h, -window, -fullscreen and the like win over all of
//!   this (Steam adds them to every start): the app adds none of its own then, and the row says
//!   which options to take out in Steam. Steam's files are never changed.
//! - **The game open**: a size picked then waits (settings.json game_video_pending) and goes in
//!   before the next start (the game writes its settings as it quits, over anything written
//!   while it ran). Linux without hl.conf's keys: the app keeps the pick and starts the game at
//!   it (-w/-h and -window or -fullscreen).
//!
//!   GET  /api/tools/playercfg/video  {store, can_set, current, pending, screen, sizes, running,
//!                                     borderless, borderless_used, steam}
//!   POST /api/tools/playercfg/video  {w, h, windowed}: saves it where the game reads it (or for
//!                                     the next start while the game is open)

use crate::server::Shared;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The game's settings key (HKCU), shared by Counter-Strike and Condition Zero (under test, a key
/// of the tests' own: a test that starts Play never reads or writes the person's game settings)
#[cfg(not(test))]
pub const KEY: &str = "Software\\Valve\\Half-Life\\Settings";
#[cfg(test)]
pub const KEY: &str = "Software\\Loner-Strike-Test\\Half-Life\\Settings";
const MIN: (u32, u32) = (640, 480);
const MAX: (u32, u32) = (7680, 4320);

/// A resolution the player picked
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mode {
    pub w: u32,
    pub h: u32,
    pub windowed: bool,
}

/// What the game has saved: its size (None: never picked) and fullscreen or windowed (None: not saved)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Saved {
    pub size: Option<(u32, u32)>,
    pub windowed: Option<bool>,
}

/// Where this computer's game keeps its resolution (each platform makes only its own)
#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code)]
pub enum Store {
    /// Windows' registry (KEY)
    Registry,
    /// a Mac: the bottle's user.reg (read only)
    Bottle(PathBuf),
    /// Linux: hl.conf, with the keys in it
    Conf(PathBuf),
    /// nowhere the app can read: the app's own pick, passed on the command line
    App,
}

impl Store {
    fn name(&self) -> &'static str {
        match self {
            Store::Registry => "registry",
            Store::Bottle(_) => "bottle",
            Store::Conf(_) => "conf",
            Store::App => "app",
        }
    }
    fn can_set(&self) -> bool {
        !matches!(self, Store::Bottle(_))
    }
}

fn ok_size(w: u32, h: u32) -> bool {
    (MIN.0..=MAX.0).contains(&w) && (MIN.1..=MAX.1).contains(&h)
}

// ---- the stores ---------------------------------------------------------------------------

#[cfg(windows)]
pub fn reg_read_at(key: &str) -> Saved {
    use winreg::enums::HKEY_CURRENT_USER;
    let Ok(k) = winreg::RegKey::predef(HKEY_CURRENT_USER).open_subkey(key) else { return Saved::default() };
    let n = |name: &str| k.get_value::<u32, _>(name).ok();
    let size = match (n("ScreenWidth"), n("ScreenHeight")) {
        (Some(w), Some(h)) if ok_size(w, h) => Some((w, h)),
        _ => None,
    };
    Saved { size, windowed: n("ScreenWindowed").map(|v| v != 0) }
}

/// The size (and fullscreen or windowed, when given) into the key; nothing else there changes
#[cfg(windows)]
pub fn reg_write_at(key: &str, size: (u32, u32), windowed: Option<bool>) -> Result<(), String> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
    let (k, _) = winreg::RegKey::predef(HKEY_CURRENT_USER).create_subkey_with_flags(key, KEY_READ | KEY_WRITE).map_err(|e| e.to_string())?;
    k.set_value("ScreenWidth", &size.0).map_err(|e| e.to_string())?;
    k.set_value("ScreenHeight", &size.1).map_err(|e| e.to_string())?;
    if let Some(w) = windowed {
        k.set_value("ScreenWindowed", &(w as u32)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// A bottle's user.reg: the values in [Software\\Valve\\Half-Life\\Settings]
pub fn user_reg_saved(text: &str) -> Saved {
    let mut inside = false;
    let (mut w, mut h, mut windowed) = (None, None, None);
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            inside = l.to_ascii_lowercase().starts_with("[software\\\\valve\\\\half-life\\\\settings]");
            continue;
        }
        if !inside {
            continue;
        }
        let Some((name, value)) = l.split_once('=') else { continue };
        let v = value.trim().strip_prefix("dword:").and_then(|d| u32::from_str_radix(d.trim(), 16).ok());
        match name.trim().trim_matches('"') {
            "ScreenWidth" => w = v,
            "ScreenHeight" => h = v,
            "ScreenWindowed" => windowed = v.map(|v| v != 0),
            _ => {}
        }
    }
    let size = w.zip(h).filter(|(w, h)| ok_size(*w, *h));
    Saved { size, windowed }
}

/// One of hl.conf's lines as name and number, however it's written: `"ScreenWidth" "1920"`,
/// `ScreenWidth=1920` or `ScreenWidth 1920`
fn conf_value(line: &str) -> Option<(&str, u32)> {
    let l = line.trim();
    let l = l.strip_prefix('"').unwrap_or(l);
    let end = l.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))?;
    let (name, rest) = l.split_at(end);
    let v = rest.trim_start_matches(|c: char| c == '"' || c == '=' || c == ':' || c.is_whitespace());
    let digits: String = v.chars().take_while(|c| c.is_ascii_digit()).collect();
    Some((name, digits.parse().ok()?))
}

/// hl.conf's values (Linux); None when it has none of them
pub fn conf_saved(text: &str) -> Option<Saved> {
    let (mut w, mut h, mut windowed, mut any) = (None, None, None, false);
    for line in text.lines() {
        match conf_value(line) {
            Some(("ScreenWidth", v)) => (w, any) = (Some(v), true),
            Some(("ScreenHeight", v)) => (h, any) = (Some(v), true),
            Some(("ScreenWindowed", v)) => (windowed, any) = (Some(v != 0), true),
            _ => {}
        }
    }
    any.then(|| Saved { size: w.zip(h).filter(|(w, h)| ok_size(*w, *h)), windowed })
}

/// hl.conf with the size (and windowed, when given) in it: its own lines changed in place, a
/// missing one added in the layout of one that's there. None: no line to follow.
pub fn conf_with(text: &str, size: (u32, u32), windowed: Option<bool>) -> Option<String> {
    let want: Vec<(&str, u32)> = [("ScreenWidth", Some(size.0)), ("ScreenHeight", Some(size.1)), ("ScreenWindowed", windowed.map(|w| w as u32))].into_iter().filter_map(|(n, v)| v.map(|v| (n, v))).collect();
    let mut model: Option<String> = None;
    let mut done = vec![false; want.len()];
    let mut out: Vec<String> = Vec::new();
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    for line in text.lines() {
        let Some((name, old)) = conf_value(line) else {
            out.push(line.to_string());
            continue;
        };
        if ["ScreenWidth", "ScreenHeight", "ScreenWindowed"].contains(&name) {
            model.get_or_insert_with(|| line.replacen(name, "{name}", 1).replacen(&old.to_string(), "{value}", 1));
        }
        match want.iter().position(|(n, _)| *n == name) {
            Some(i) => {
                // (the number after the name, the rest of the line as it was)
                let at = line.find(name).unwrap_or(0) + name.len();
                let (head, tail) = line.split_at(at);
                out.push(format!("{head}{}", tail.replacen(&old.to_string(), &want[i].1.to_string(), 1)));
                done[i] = true;
            }
            None => out.push(line.to_string()),
        }
    }
    if done.iter().any(|d| !d) {
        let model = model?;
        for ((n, v), _) in want.iter().zip(&done).filter(|(_, d)| !**d) {
            out.push(model.replace("{name}", n).replace("{value}", &v.to_string()));
        }
    }
    let mut s = out.join(nl);
    if text.ends_with('\n') {
        s.push_str(nl);
    }
    Some(s)
}

/// Where the game at `hl` keeps its resolution, and what it says now (None: nothing readable)
pub fn store_of(hl: &Path) -> (Store, Option<Saved>) {
    #[cfg(windows)]
    {
        let _ = hl;
        (Store::Registry, Some(reg_read_at(KEY)))
    }
    #[cfg(target_os = "macos")]
    {
        let Some(b) = crate::overlay::bottle_of(hl) else { return (Store::App, None) };
        let reg = b.join("user.reg");
        let saved = std::fs::read(&reg).ok().map(|r| user_reg_saved(&String::from_utf8_lossy(&r)));
        (Store::Bottle(reg), saved)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let conf = hl.join("hl.conf");
        match crate::sys::read_latin1(&conf).ok().and_then(|t| conf_saved(&t)) {
            Some(s) => (Store::Conf(conf), Some(s)),
            None => (Store::App, None),
        }
    }
}

/// The size into the store (the game isn't running)
fn write_store(store: &Store, size: (u32, u32), windowed: Option<bool>) -> Result<(), String> {
    match store {
        #[cfg(windows)]
        Store::Registry => reg_write_at(KEY, size, windowed),
        Store::Conf(p) => {
            let text = crate::sys::read_latin1_for_change(p).map_err(|e| e.to_string())?;
            let new = conf_with(&text, size, windowed).ok_or_else(|| "hl.conf".to_string())?;
            crate::sys::write_atomic(p, &new.chars().map(|c| c as u8).collect::<Vec<u8>>()).map_err(|e| e.to_string())
        }
        Store::App => {
            crate::app_api::edit_settings(|s| s.game_video = Some(Mode { w: size.0, h: size.1, windowed: windowed.unwrap_or(false) }));
            Ok(())
        }
        _ => Err("read only".into()),
    }
}

/// A resolution picked while the game was open, saved now that it's closed
pub fn apply_pending(hl: &Path) {
    let Some(m) = crate::app_api::load_settings().game_video_pending else { return };
    if crate::sys::game_running() {
        return;
    }
    let (store, _) = store_of(hl);
    match write_store(&store, (m.w, m.h), Some(m.windowed)) {
        Ok(()) => {
            crate::app_api::edit_settings(|s| s.game_video_pending = None);
        }
        Err(e) => crate::diagnostics::log_error("game resolution", &e),
    }
}

// ---- Steam's launch options ---------------------------------------------------------------

/// The value of apps › <appid> › LaunchOptions in a localconfig.vdf
pub fn launch_options_in(vdf: &str, appid: &str) -> Option<String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut it = vdf.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' => {
                let mut s = String::new();
                while let Some(c) = it.next() {
                    match c {
                        '\\' => {
                            if let Some(n) = it.next() {
                                s.push(match n {
                                    'n' => '\n',
                                    't' => '\t',
                                    n => n,
                                });
                            }
                        }
                        '"' => break,
                        c => s.push(c),
                    }
                }
                tokens.push(s);
            }
            '{' => tokens.push("{".into()),
            '}' => tokens.push("}".into()),
            '/' if it.peek() == Some(&'/') => {
                for c in it.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    // (tokens of a block are "{" and "}"; a quoted "{" can't be told apart, and Steam doesn't write one)
    let mut path: Vec<String> = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let t = &tokens[i];
        if t == "}" {
            path.pop();
            i += 1;
            continue;
        }
        match tokens.get(i + 1).map(String::as_str) {
            Some("{") => {
                path.push(t.to_ascii_lowercase());
                i += 2;
            }
            Some(v) => {
                let n = path.len();
                if t.eq_ignore_ascii_case("LaunchOptions") && n >= 2 && path[n - 2] == "apps" && path[n - 1] == appid {
                    return Some(v.to_string());
                }
                i += 2;
            }
            None => break,
        }
    }
    None
}

/// The video switches in launch options ("-w 1280 -window"), in the order given
pub fn video_switches(opts: &str) -> Vec<String> {
    let words: Vec<&str> = opts.split_whitespace().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let w = words[i].to_ascii_lowercase();
        match w.as_str() {
            "-w" | "-h" | "-width" | "-height" => {
                let v = words.get(i + 1).filter(|v| v.chars().all(|c| c.is_ascii_digit()));
                out.push(match v {
                    Some(v) => format!("{w} {v}"),
                    None => w.clone(),
                });
                i += 1 + v.is_some() as usize;
                continue;
            }
            "-window" | "-windowed" | "-full" | "-fullscreen" | "-noborder" | "-startwindowed" => out.push(w),
            _ => {}
        }
        i += 1;
    }
    out
}

/// This computer's Steam's launch options for a game (10: Counter-Strike, 80: Condition Zero):
/// the most recent Steam account's, from the Steam that has the game first
pub fn steam_launch_options(hl: &Path, appid: &str) -> Option<String> {
    let mut roots: Vec<PathBuf> = hl.ancestors().nth(3).map(Path::to_path_buf).into_iter().collect();
    roots.extend(crate::steam::steam_roots_here());
    for r in roots {
        let Some(id) = std::fs::read_to_string(r.join("config").join("loginusers.vdf")).ok().and_then(|t| crate::steam::steamid_in(&t)) else { continue };
        // STEAM_0:x:y -> account y * 2 + x
        let mut p = id.rsplit(':');
        let (Some(y), Some(x)) = (p.next().and_then(|v| v.parse::<u64>().ok()), p.next().and_then(|v| v.parse::<u64>().ok())) else { continue };
        let f = r.join("userdata").join((y * 2 + x).to_string()).join("config").join("localconfig.vdf");
        if let Ok(t) = std::fs::read_to_string(&f) {
            return launch_options_in(&t, appid);
        }
    }
    None
}

// ---- how Play and Join start the game -----------------------------------------------------

/// What decides the start options
#[derive(Clone, Debug, Default)]
pub struct Facts {
    /// Settings › Overlay's borderless switch
    pub borderless_on: bool,
    /// Steam's launch options for this game have video switches
    pub steam_switches: bool,
    /// the game's own saved mode; None: nowhere to read it
    pub saved: Option<Saved>,
    /// the app's own pick, for a game whose saved mode can't be read
    pub chosen: Option<Mode>,
    /// the screen's size in the game's units
    pub screen: Option<(u32, u32)>,
    /// the borderless window's size: the screen's (a Mac: without the menu bar and the Dock)
    pub window: Option<(u32, u32)>,
}

/// The start options for the game's window, and whether it starts borderless
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub args: Vec<String>,
    pub borderless: bool,
}

/// The size the game will start at, as far as it's known
fn size_of(f: &Facts) -> Option<(u32, u32)> {
    match f.saved {
        Some(s) => s.size,
        None => f.chosen.map(|m| (m.w, m.h)),
    }
}

/// Whether a size is the screen's (or the borderless window's)
fn screen_sized(f: &Facts, size: Option<(u32, u32)>) -> bool {
    size.is_none_or(|s| Some(s) == f.screen || Some(s) == f.window)
}

pub fn plan(f: &Facts) -> Plan {
    if f.steam_switches {
        return Plan { args: vec![], borderless: false };
    }
    let size = size_of(f);
    if f.borderless_on && screen_sized(f, size) {
        let mut args = vec!["-window".to_string(), "-noborder".to_string()];
        // (no -w/-h when the game itself starts at that size: a change in the game then sticks)
        let known = f.saved.is_some() && size.is_some() && size == f.window;
        if let Some((w, h)) = f.window.filter(|(w, h)| !known && ok_size(*w, *h)) {
            args.extend(["-w".into(), w.to_string(), "-h".into(), h.to_string()]);
        }
        return Plan { args, borderless: true };
    }
    // the game the way the player set it: from its own settings, or the app's pick when it has none
    let args = match (f.saved, f.chosen) {
        (None, Some(m)) => vec!["-w".into(), m.w.to_string(), "-h".into(), m.h.to_string(), if m.windowed { "-window" } else { "-fullscreen" }.into()],
        _ => vec![],
    };
    Plan { args, borderless: false }
}

/// The screen and the borderless window's size for the game at `game_dir`
fn screens(app: Option<&tauri::AppHandle>, game_dir: &Path) -> (Option<(u32, u32)>, Option<(u32, u32)>) {
    let Some(app) = app else { return (None, None) };
    (crate::overlay::full_screen_size(app, game_dir), crate::overlay::screen_size(app, game_dir))
}

/// The steam app id of a game folder name
fn appid_of(game: &str) -> &'static str {
    if game == "czero" {
        "80"
    } else {
        "10"
    }
}

fn facts(app: Option<&tauri::AppHandle>, hl: &Path, game_dir: &Path, saved: Option<Saved>) -> Facts {
    let s = crate::app_api::load_settings();
    let game = game_dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let steam_switches = steam_launch_options(hl, appid_of(&game)).is_some_and(|o| !video_switches(&o).is_empty());
    let (screen, window) = screens(app, game_dir);
    Facts { borderless_on: s.overlay_borderless, steam_switches, saved, chosen: s.game_video, screen, window }
}

/// Before Play or Join starts the game at `game_dir`: a pick made while the game was open goes
/// in, a game with no size yet gets the screen's when it starts borderless (Windows, Linux), and
/// the start options for its window
pub fn before_start(app: Option<&tauri::AppHandle>, hl: &Path, game_dir: &Path) -> Plan {
    apply_pending(hl);
    let (store, saved) = store_of(hl);
    let mut f = facts(app, hl, game_dir, saved);
    let no_size = matches!(saved, Some(Saved { size: None, .. }));
    if f.borderless_on && !f.steam_switches && no_size && !cfg!(target_os = "macos") && !crate::sys::game_running() {
        if let Some(win) = f.window.filter(|(w, h)| ok_size(*w, *h)) {
            if matches!(store, Store::Registry | Store::Conf(_)) && write_store(&store, win, None).is_ok() {
                f.saved = Some(Saved { size: Some(win), windowed: saved.and_then(|s| s.windowed) });
            }
        }
    }
    plan(&f)
}

/// Whether Play would start the game borderless now (nothing written)
pub fn would_be_borderless(app: Option<&tauri::AppHandle>, hl: &Path, game_dir: &Path) -> bool {
    let (_, saved) = store_of(hl);
    let pending = crate::app_api::load_settings().game_video_pending;
    let saved = match (saved, pending) {
        (Some(_), Some(m)) => Some(Saved { size: Some((m.w, m.h)), windowed: Some(m.windowed) }),
        (s, _) => s,
    };
    plan(&facts(app, hl, game_dir, saved)).borderless
}

// ---- the page -----------------------------------------------------------------------------

/// Sizes to pick from: the usual 4:3, 5:4, 16:10 and 16:9 ones that fit the screen, the screen's
/// own, and the current one whatever it is
pub fn sizes(screen: Option<(u32, u32)>, current: Option<(u32, u32)>) -> Vec<(u32, u32)> {
    const COMMON: &[(u32, u32)] = &[
        (640, 480), (800, 600), (1024, 768), (1152, 864), (1280, 960), (1400, 1050), (1600, 1200),
        (1280, 1024),
        (1280, 800), (1440, 900), (1680, 1050), (1920, 1200), (2560, 1600),
        (1280, 720), (1366, 768), (1600, 900), (1920, 1080), (2560, 1440), (3840, 2160),
    ];
    let mut out: Vec<(u32, u32)> = COMMON.iter().copied().filter(|(w, h)| screen.is_none_or(|(sw, sh)| *w <= sw && *h <= sh)).collect();
    out.extend(screen.into_iter().chain(current).filter(|(w, h)| ok_size(*w, *h)));
    out.sort();
    out.dedup();
    out
}

fn status(st: &Shared) -> Result<Value, String> {
    let g = st.local_game().ok_or("Set up the game on this computer first.")?;
    if g.remote.is_some() {
        return Err(crate::i18n::Msg::new("tools.playercfg.ownGameIsntComputer", "Your own game isn't on this computer.").en().into());
    }
    apply_pending(&g.hl);
    let (store, saved) = store_of(&g.hl);
    let s = crate::app_api::load_settings();
    let current = match (&store, saved) {
        (Store::App, _) => s.game_video.map(|m| json!({"w": m.w, "h": m.h, "windowed": m.windowed})),
        (_, Some(sv)) => sv.size.map(|(w, h)| json!({"w": w, "h": h, "windowed": sv.windowed})),
        _ => None,
    };
    let (screen, _) = screens(st.app.get(), &g.dir);
    let cur = current.as_ref().and_then(|c| Some((c["w"].as_u64()? as u32, c["h"].as_u64()? as u32)));
    let steam: Vec<Value> = [("cstrike", "Counter-Strike"), ("czero", "Condition Zero")]
        .into_iter()
        .filter(|(dir, _)| g.hl.join(dir).is_dir())
        .filter_map(|(dir, label)| {
            let sw = video_switches(&steam_launch_options(&g.hl, appid_of(dir))?);
            (!sw.is_empty()).then(|| json!({"game": label, "switches": sw.join(" ")}))
        })
        .collect();
    Ok(json!({
        "store": store.name(),
        "can_set": store.can_set(),
        "current": current,
        "pending": s.game_video_pending,
        "screen": screen.map(|(w, h)| json!([w, h])),
        "sizes": sizes(screen, cur).into_iter().map(|(w, h)| json!([w, h])).collect::<Vec<_>>(),
        "running": crate::sys::game_running(),
        "borderless": s.overlay_borderless,
        "borderless_used": would_be_borderless(st.app.get(), &g.hl, &g.dir),
        "steam": steam,
    }))
}

fn set(st: &Shared, m: Mode) -> Result<Value, String> {
    let g = st.local_game().ok_or("Set up the game on this computer first.")?;
    if g.remote.is_some() {
        return Err(crate::i18n::Msg::new("tools.playercfg.ownGameIsntComputer", "Your own game isn't on this computer.").en().into());
    }
    if !ok_size(m.w, m.h) {
        return Err(crate::i18n::Msg::new("gamevideo.badSize", "Pick a resolution from the list.").en().into());
    }
    let (store, _) = store_of(&g.hl);
    if !store.can_set() {
        return Err(crate::i18n::Msg::new("gamevideo.macInGame", "On a Mac, change the resolution in the game's Options › Video.").en().into());
    }
    let message = if crate::sys::game_running() && store != Store::App {
        crate::app_api::edit_settings(|s| s.game_video_pending = Some(m));
        crate::i18n::Msg::new("gamevideo.nextStart", "Saved. The game is open, so it starts at {{w}} × {{h}} next time.").arg("w", &m.w).arg("h", &m.h).en()
    } else {
        write_store(&store, (m.w, m.h), Some(m.windowed)).map_err(|e| crate::i18n::Msg::new("gamevideo.couldntSave", "Couldn't save the resolution ({{reason}}).").arg("reason", &e).en())?;
        crate::app_api::edit_settings(|s| s.game_video_pending = None);
        crate::i18n::Msg::new("gamevideo.saved", "Saved. The game starts at {{w}} × {{h}} next time.").arg("w", &m.w).arg("h", &m.h).en()
    };
    let mut v = status(st)?;
    v["ok"] = json!(true);
    v["message"] = json!(message);
    Ok(v)
}

fn answer(r: Result<Value, String>) -> Response {
    match r {
        Ok(v) => Json(v).into_response(),
        Err(e) => Json(json!({"error": e})).into_response(),
    }
}

async fn api_status(State(st): State<Shared>) -> Response {
    answer(tokio::task::spawn_blocking(move || status(&st)).await.unwrap_or_else(|_| Err("internal".into())))
}

async fn api_set(State(st): State<Shared>, h: HeaderMap, Json(m): Json<Mode>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))).into_response();
    }
    answer(tokio::task::spawn_blocking(move || set(&st, m)).await.unwrap_or_else(|_| Err("internal".into())))
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/tools/playercfg/video", get(api_status).post(api_set))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Option<(u32, u32)> = Some((1920, 1080));

    fn facts(borderless_on: bool, saved: Option<Saved>) -> Facts {
        Facts { borderless_on, saved, screen: SCREEN, window: SCREEN, ..Facts::default() }
    }
    fn saved(size: Option<(u32, u32)>, windowed: Option<bool>) -> Option<Saved> {
        Some(Saved { size, windowed })
    }
    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn borderless_never_overrides_the_players_size() {
        // the screen's size saved: borderless, and no -w/-h (a change in the game sticks)
        let p = plan(&facts(true, saved(SCREEN, Some(false))));
        assert_eq!(p, Plan { args: args(&["-window", "-noborder"]), borderless: true });
        // 800x600 fullscreen: the game as set (classic 4:3), not a small frameless box
        let p = plan(&facts(true, saved(Some((800, 600)), Some(false))));
        assert_eq!(p, Plan { args: vec![], borderless: false });
        // 1280x720 windowed: a framed window as set
        assert_eq!(plan(&facts(true, saved(Some((1280, 720)), Some(true)))), Plan { args: vec![], borderless: false });
        // no size saved yet (and it couldn't be saved first): the screen's, as before
        let p = plan(&facts(true, saved(None, Some(true))));
        assert_eq!(p.args, args(&["-window", "-noborder", "-w", "1920", "-h", "1080"]));
        assert!(p.borderless);
        // borderless off: never any video option
        for s in [saved(SCREEN, Some(false)), saved(Some((800, 600)), Some(false)), saved(None, None)] {
            assert_eq!(plan(&facts(false, s)), Plan { args: vec![], borderless: false });
        }
    }

    #[test]
    fn steam_launch_options_win() {
        let mut f = facts(true, saved(SCREEN, Some(false)));
        f.steam_switches = true;
        assert_eq!(plan(&f), Plan { args: vec![], borderless: false });
    }

    #[test]
    fn a_mac_keeps_its_borderless_window_size() {
        // CrossOver: the screen in points, the window without the menu bar and the Dock
        let f = Facts { borderless_on: true, saved: saved(None, Some(true)), screen: Some((1512, 982)), window: Some((1512, 912)), ..Facts::default() };
        assert_eq!(plan(&f).args, args(&["-window", "-noborder", "-w", "1512", "-h", "912"]));
        let f = Facts { saved: saved(Some((1512, 982)), Some(false)), ..f };
        assert_eq!(plan(&f).args, args(&["-window", "-noborder", "-w", "1512", "-h", "912"]), "the screen's size: the window as before");
        let f = Facts { saved: saved(Some((1024, 768)), Some(false)), ..f };
        assert_eq!(plan(&f), Plan { args: vec![], borderless: false }, "another size: as set, as with borderless off");
    }

    #[test]
    fn the_apps_own_pick_when_the_game_says_nothing() {
        let m = Mode { w: 800, h: 600, windowed: false };
        let f = Facts { chosen: Some(m), ..facts(true, None) };
        assert_eq!(plan(&f), Plan { args: args(&["-w", "800", "-h", "600", "-fullscreen"]), borderless: false });
        let f = Facts { chosen: Some(Mode { windowed: true, ..m }), ..facts(false, None) };
        assert_eq!(plan(&f).args, args(&["-w", "800", "-h", "600", "-window"]));
        let f = Facts { chosen: Some(Mode { w: 1920, h: 1080, windowed: false }), ..facts(true, None) };
        assert_eq!(plan(&f), Plan { args: args(&["-window", "-noborder", "-w", "1920", "-h", "1080"]), borderless: true });
        assert_eq!(plan(&facts(true, None)).args, args(&["-window", "-noborder", "-w", "1920", "-h", "1080"]), "nothing known: as before");
    }

    #[test]
    fn sizes_fit_the_screen_and_keep_the_current_one() {
        let s = sizes(SCREEN, Some((1366, 768)));
        assert!(s.contains(&(640, 480)) && s.contains(&(800, 600)) && s.contains(&(1024, 768)) && s.contains(&(1280, 960)) && s.contains(&(1920, 1080)));
        assert!(!s.contains(&(2560, 1440)) && !s.contains(&(1920, 1200)), "nothing bigger than the screen");
        // an odd saved size stays the current choice, even past the screen
        assert!(sizes(SCREEN, Some((1720, 1300))).contains(&(1720, 1300)));
        assert!(sizes(Some((2560, 1080)), None).contains(&(2560, 1080)), "the screen's own");
        assert!(!sizes(SCREEN, Some((320, 200))).contains(&(320, 200)), "not a size the game takes");
        let mut sorted = s.clone();
        sorted.sort();
        assert_eq!(s, sorted);
    }

    #[test]
    fn a_bottles_saved_mode() {
        let reg = "[Software\\\\Valve\\\\Half-Life\\\\cstrike\\\\Settings] 1\n\"ScreenWidth\"=dword:00000400\n\n[Software\\\\Valve\\\\Half-Life\\\\Settings] 1796839678\n#time=1dd88083902db1a\n\"DisplayWidth\"=dword:00000780\n\"ScreenHeight\"=dword:00000258\n\"ScreenWidth\"=dword:00000320\n\"ScreenWindowed\"=dword:00000000\n\n[Software\\\\Valve\\\\Source\\\\Settings] 1\n\"ScreenWidth\"=dword:00000780\n";
        assert_eq!(user_reg_saved(reg), Saved { size: Some((800, 600)), windowed: Some(false) });
        // (a real bottle's: windowed, no size picked yet)
        let none = "[Software\\\\Valve\\\\Half-Life\\\\Settings] 1\n\"DisplayWidth\"=dword:00000780\n\"ScreenWindowed\"=dword:00000001\n";
        assert_eq!(user_reg_saved(none), Saved { size: None, windowed: Some(true) });
    }

    #[test]
    fn hl_conf_read_and_written_in_its_own_layout() {
        let quoted = "\"EngineDLL\"\t\"hw.so\"\n\"ScreenWidth\"\t\"1920\"\n\"ScreenHeight\"\t\"1080\"\n\"ScreenWindowed\"\t\"0\"\n";
        assert_eq!(conf_saved(quoted), Some(Saved { size: Some((1920, 1080)), windowed: Some(false) }));
        let out = conf_with(quoted, (800, 600), Some(true)).unwrap();
        assert_eq!(out, "\"EngineDLL\"\t\"hw.so\"\n\"ScreenWidth\"\t\"800\"\n\"ScreenHeight\"\t\"600\"\n\"ScreenWindowed\"\t\"1\"\n");
        assert_eq!(conf_saved(&out), Some(Saved { size: Some((800, 600)), windowed: Some(true) }));
        // only ScreenWindowed there: the size lines added like it
        let eq = "ScreenWindowed=1\r\nOther=5\r\n";
        let out = conf_with(eq, (1024, 768), None).unwrap();
        assert_eq!(out, "ScreenWindowed=1\r\nOther=5\r\nScreenWidth=1024\r\nScreenHeight=768\r\n");
        assert_eq!(conf_saved(&out), Some(Saved { size: Some((1024, 768)), windowed: Some(true) }));
        // no line to follow: not written; no keys: nothing known
        assert_eq!(conf_with("Other=5\n", (800, 600), None), None);
        assert_eq!(conf_saved("Other=5\n"), None);
    }

    #[test]
    fn steam_launch_options_found() {
        let vdf = "\"UserLocalConfigStore\"\n{\n\t\"Software\"\n\t{\n\t\t\"Valve\"\n\t\t{\n\t\t\t\"Steam\"\n\t\t\t{\n\t\t\t\t\"apps\"\n\t\t\t\t{\n\t\t\t\t\t\"10\"\n\t\t\t\t\t{\n\t\t\t\t\t\t\"LastPlayed\"\t\t\"1\"\n\t\t\t\t\t\t\"LaunchOptions\"\t\t\"-w 1280 -h 720 -novid \\\"x\\\"\"\n\t\t\t\t\t}\n\t\t\t\t\t\"80\"\n\t\t\t\t\t{\n\t\t\t\t\t\t\"LaunchOptions\"\t\t\"-console\"\n\t\t\t\t\t}\n\t\t\t\t}\n\t\t\t}\n\t\t}\n\t}\n\t\"LaunchOptions\"\t\"-w 9\"\n}\n";
        assert_eq!(launch_options_in(vdf, "10").as_deref(), Some("-w 1280 -h 720 -novid \"x\""));
        assert_eq!(launch_options_in(vdf, "80").as_deref(), Some("-console"));
        assert_eq!(launch_options_in(vdf, "70"), None);
        assert_eq!(video_switches("-w 1280 -h 720 -novid \"x\""), vec!["-w 1280", "-h 720"]);
        assert_eq!(video_switches("-console -Window +fps_max 100 -noborder -full"), vec!["-window", "-noborder", "-full"]);
        assert!(video_switches("-console -novid +exec x.cfg").is_empty());
    }

    /// The registry read and write, on a test key (never the game's)
    #[cfg(windows)]
    #[test]
    fn registry_read_and_write_on_a_test_key() {
        use winreg::enums::HKEY_CURRENT_USER;
        let key = format!("Software\\Loner-Strike-Test\\gamevideo-{}", std::process::id());
        let hk = winreg::RegKey::predef(HKEY_CURRENT_USER);
        assert_eq!(reg_read_at(&key), Saved::default(), "not there: nothing saved");
        reg_write_at(&key, (800, 600), Some(false)).unwrap();
        assert_eq!(reg_read_at(&key), Saved { size: Some((800, 600)), windowed: Some(false) });
        reg_write_at(&key, (1920, 1080), None).unwrap();
        assert_eq!(reg_read_at(&key), Saved { size: Some((1920, 1080)), windowed: Some(false) }, "windowed kept");
        let (k, _) = hk.create_subkey(&key).unwrap();
        k.set_value("ScreenWidth", &5u32).unwrap();
        assert_eq!(reg_read_at(&key).size, None, "a size the game can't use");
        let _ = hk.delete_subkey_all(&key);
        let _ = hk.delete_subkey(format!("Software\\Loner-Strike-Test"));
    }
}
