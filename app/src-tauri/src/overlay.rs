//! The overlay (CAREER-PLAN.md 8b): Loner-Strike over the game, for players without a second
//! monitor. Never anything inside the game process: our own window, always on top, with the app's
//! compact (phone-width) layout, so everything the Play and Bots pages do and Career are there.
//!
//! - **The window**: "overlay", no frame, always on top, off the taskbar, on every desktop (a Mac:
//!   over CrossOver's window), 440 x 720 at the right edge of the screen. It's the app's own page
//!   with ?overlay=1 (App.tsx: a slim bar to drag it and close it).
//! - **Opening it**: the app's Overlay button, or from inside the game: the overlay key (F9 unless
//!   changed: Settings › Overlay), say /overlay, or any key bound to `ls_overlay` (gm_extras writes
//!   data/gamemodes/lsoverlay/toggle.cmd; looked at three times a second here). A key on the computer
//!   isn't used: it would take the key from the game, and on a Mac it needs Input Monitoring.
//! - **The overlay key**: on by default, the app binds it in the game for you, in its own block of
//!   userconfig.cfg (the game runs it after config.cfg every start), before every Play start and at
//!   once in a game that's hosting. Never over a key the player uses: a key bound to something else
//!   (config.cfg or their own userconfig lines) isn't taken, and the setting says so. Turned off or
//!   moved, the block unbinds the key until config.cfg no longer has ours (playvoice.rs does the
//!   same for push to talk).
//! - **Open = the mouse**: opening takes the focus from the game, so the game lets go of the cursor
//!   (GoldSrc, SDL2: relative mouse mode only holds while its window has the focus; Windows needs
//!   tao's force-to-front, a Mac the app activated, CrossOver's window losing key focus). The window
//!   that had the focus (the game) is remembered.
//! - **Back to the game**: the key again (the page hears it while it has the focus; the game's own
//!   key otherwise), or Back to game: the overlay hides (kept, so it opens again at once where it was)
//!   and the game gets the focus back, so it takes the mouse again (Windows: SetForegroundWindow, and
//!   restored when it was minimized; a Mac: the game's program activated; Linux: the window manager
//!   gives it back as the overlay hides).
//! - **Moved and sized** by its bar (the overlay capability lets the page start a drag) and edges;
//!   where it was is kept while the app runs and, through the window-state plugin, after.
//! - Over a game in true fullscreen a window can't show on Windows (the game owns the screen; it
//!   minimizes when the overlay takes the focus): the overlay says so once, with how to switch to
//!   borderless (Play starts it borderless; or the game's own video settings). Seen from the game's
//!   video settings (Windows: HKCU\Software\Valve\Half-Life\Settings ScreenWindowed) or from the
//!   game minimizing as the overlay opened.
//!
//! - **What it shows** (views/overlay): a panel with the Game, Bots, Orders and Maps tabs, and a
//!   Career tab during a Career night (mode, map and bots are the league's then); the whole app is
//!   a click away in its bar.
//! - **Settings, the whole app's**: Play starts the game as a borderless window (the screen's
//!   size), and the menu setting: /overlay or the key opens the Loner-Strike menu in the game
//!   (gamemodes' lsmenu, for true fullscreen) instead of this window (lsoverlay/menu.on).
//!
//!   POST /api/app/overlay   {on?: bool}: opens or closes it (no "on": the other way round)
//!   GET/POST /api/app/overlay/settings  {borderless, menu, key_on, key, told_fullscreen}; the GET
//!   also says the keys that can be picked, a key already used in the game (conflict) and whether
//!   the game looks to be in true fullscreen

use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use crate::tools::playercfg;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use tauri::Manager;

/// The app page's address (main.rs), for the overlay's own copy of it
pub static BASE: OnceLock<String> = OnceLock::new();
pub const LABEL: &str = "overlay";
/// The game's request to open or close it (gm_extras)
pub const FILE: &str = "lsoverlay/toggle.cmd";

/// The overlay's address: the app's page with ?overlay=1 (and its section after #, kept)
pub fn url_for(base: &str) -> String {
    let (path, hash) = match base.split_once('#') {
        Some((p, h)) => (p, format!("#{h}")),
        None => (base, String::new()),
    };
    let sep = if path.contains('?') { '&' } else { '?' };
    format!("{path}{sep}overlay=1{hash}")
}

/// Shown now (a hidden one is kept, to open again at once where it was)
pub fn is_open(app: &tauri::AppHandle) -> bool {
    app.get_webview_window(LABEL).is_some_and(|w| w.is_visible().unwrap_or(false))
}

/// The window that had the focus when the overlay opened (the game's), to give it back
static BEFORE: Mutex<Option<focus::Prev>> = Mutex::new(None);
/// The game minimized as the overlay took the focus: it's in true fullscreen
static SEEN_FULLSCREEN: AtomicBool = AtomicBool::new(false);
/// Play started the game borderless this time (so its saved video mode doesn't count)
pub static STARTED_BORDERLESS: AtomicBool = AtomicBool::new(false);

/// Opens it with the focus (or brings it forward), or hides it and gives the focus back to the game.
/// On the app's main thread.
pub fn set(app: &tauri::AppHandle, on: bool) -> Result<bool, String> {
    if let Some(w) = app.get_webview_window(LABEL) {
        if on {
            let was_shown = w.is_visible().unwrap_or(false);
            if !was_shown {
                remember_front();
            }
            let _ = w.show();
            let _ = w.set_always_on_top(true);
            let _ = w.set_focus();
            if !was_shown && from_game() {
                cursor_onto(&w);
            }
            watch_fullscreen();
            return Ok(true);
        }
        let had_focus = w.is_focused().unwrap_or(false);
        save_place(&w);
        w.hide().map_err(|e| e.to_string())?;
        give_back(had_focus);
        return Ok(false);
    }
    if !on {
        give_back(false);
        return Ok(false);
    }
    remember_front();
    let base = BASE.get().cloned().ok_or("the app's page isn't up yet")?;
    let url = tauri::Url::parse(&url_for(&base)).map_err(|e| e.to_string())?;
    let (w, h) = (440.0, 720.0);
    let mut b = tauri::WebviewWindowBuilder::new(app, LABEL, tauri::WebviewUrl::External(url))
        .title("Loner-Strike overlay")
        .inner_size(w, h)
        .min_inner_size(320.0, 360.0)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible_on_all_workspaces(true)
        .resizable(true)
        .focused(true)
        .disable_drag_drop_handler();
    // (at the right edge of the screen, a little down from the top)
    if let Ok(Some(m)) = app.primary_monitor() {
        let size = m.size().to_logical::<f64>(m.scale_factor());
        b = b.position((size.width - w - 16.0).max(0.0), 60.0);
    }
    let w = b.build().map_err(|e| e.to_string())?;
    // (where it was last time, when that's still on a screen)
    if let Some([x, y, pw, ph]) = saved_place(app) {
        let _ = w.set_position(tauri::PhysicalPosition::new(x, y));
        let _ = w.set_size(tauri::PhysicalSize::new(pw.max(200) as u32, ph.max(200) as u32));
    }
    let _ = w.set_focus();
    if from_game() {
        cursor_onto(&w);
    }
    watch_fullscreen();
    Ok(true)
}

/// It was opened over another program (the game), not from the app's own window
fn from_game() -> bool {
    BEFORE.lock().unwrap_or_else(|e| e.into_inner()).is_some()
}

/// Notes the window with the focus now, when it isn't one of ours (the game, as its key opened it)
fn remember_front() {
    let f = focus::front();
    *BEFORE.lock().unwrap_or_else(|e| e.into_inner()) = f;
}

/// The focus back to the window that had it before the overlay opened (when the overlay had it:
/// a game that already took it back keeps it)
fn give_back(had_focus: bool) {
    let prev = BEFORE.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(p) = prev.filter(|_| had_focus || focus::ours_in_front()) {
        focus::back_to(p);
    }
}

/// A moment after opening: the game that had the focus minimized, so it's in true fullscreen
fn watch_fullscreen() {
    let Some(p) = *BEFORE.lock().unwrap_or_else(|e| e.into_inner()) else { return };
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(900));
        if focus::minimized(p) {
            SEEN_FULLSCREEN.store(true, Ordering::SeqCst);
        }
    });
}

/// Giving the focus to another program's window and back (the game's).
mod focus {
    #[cfg(windows)]
    pub type Prev = isize;
    #[cfg(target_os = "macos")]
    pub type Prev = i32;
    #[cfg(not(any(windows, target_os = "macos")))]
    pub type Prev = ();

    #[cfg(windows)]
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, IsIconic, IsWindow, SetForegroundWindow, ShowWindow, SW_RESTORE};

    /// Whose window it is
    #[cfg(windows)]
    fn pid_of(h: isize) -> u32 {
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(h as _, &mut pid) };
        pid
    }

    /// The window with the focus, when it's another program's (Windows: the window; a Mac: the program)
    #[cfg(windows)]
    pub fn front() -> Option<Prev> {
        let h = unsafe { GetForegroundWindow() } as isize;
        (h != 0 && pid_of(h) != std::process::id()).then_some(h)
    }
    #[cfg(target_os = "macos")]
    pub fn front() -> Option<Prev> {
        use objc2::runtime::AnyObject;
        use objc2::{class, msg_send};
        unsafe {
            let ws: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
            if ws.is_null() {
                return None;
            }
            let app: *mut AnyObject = msg_send![ws, frontmostApplication];
            if app.is_null() {
                return None;
            }
            let pid: i32 = msg_send![app, processIdentifier];
            (pid > 0 && pid as u32 != std::process::id()).then_some(pid)
        }
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    pub fn front() -> Option<Prev> {
        None
    }

    /// One of the app's own windows has the focus (so giving it away is ours to do)
    #[cfg(windows)]
    pub fn ours_in_front() -> bool {
        let h = unsafe { GetForegroundWindow() } as isize;
        h != 0 && pid_of(h) == std::process::id()
    }
    #[cfg(target_os = "macos")]
    pub fn ours_in_front() -> bool {
        front().is_none()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    pub fn ours_in_front() -> bool {
        false
    }

    /// The focus to it (restored first when it was minimized)
    #[cfg(windows)]
    pub fn back_to(h: Prev) {
        unsafe {
            if IsWindow(h as _) == 0 {
                return;
            }
            if IsIconic(h as _) != 0 {
                ShowWindow(h as _, SW_RESTORE);
            }
            SetForegroundWindow(h as _);
        }
    }
    #[cfg(target_os = "macos")]
    pub fn back_to(pid: Prev) {
        use objc2::runtime::AnyObject;
        use objc2::{class, msg_send};
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSRunningApplication), runningApplicationWithProcessIdentifier: pid];
            if !app.is_null() {
                // (NSApplicationActivateIgnoringOtherApps: needed before macOS 14, ignored after)
                let _: bool = msg_send![app, activateWithOptions: 2usize];
            }
        }
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    pub fn back_to(_: Prev) {}

    /// Minimized now
    #[cfg(windows)]
    pub fn minimized(h: Prev) -> bool {
        unsafe { IsWindow(h as _) != 0 && IsIconic(h as _) != 0 }
    }
    #[cfg(not(windows))]
    pub fn minimized(_: Prev) -> bool {
        false
    }
}

// ---- the overlay key -------------------------------------------------------------------

pub const KEY_START: &str = "// >>> Loner-Strike: overlay key (start)";
pub const KEY_END: &str = "// <<< Loner-Strike: overlay key (end)";
const CMD: &str = "ls_overlay";
pub const DEFAULT_KEY: &str = "f9";
/// The keys it can be: ones nobody types with (the overlay's page hears it too, and a letter would
/// close it while you type in it)
pub const KEYS: &[&str] = &["f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "f11", "f12", "ins", "del", "home", "end", "pgup", "pgdn", "pause"];

/// The overlay's own settings (the app's settings.json `overlay`): its key, where it was, the note
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Prefs {
    /// no key bound for it (it's bound by default)
    pub off: bool,
    /// the game's name for the key ("f9"); empty: F9
    pub key: String,
    /// per game folder: the keys this bound and what they did before ("" nothing)
    pub bound: BTreeMap<String, BTreeMap<String, String>>,
    /// the true-fullscreen note was shown (once)
    pub told_fullscreen: bool,
    /// where it was last, on screen pixels: x, y, width, height
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<[i32; 4]>,
}

impl Prefs {
    /// The key: the one picked, F9 otherwise
    pub fn key(&self) -> String {
        playercfg::key_name(&self.key).filter(|k| KEYS.contains(&k.as_str())).unwrap_or_else(|| DEFAULT_KEY.into())
    }
}

/// Keeps where it is now, for the next time it's made (the window-state plugin leaves it alone:
/// main.rs; a hidden overlay is only kept while the app runs)
fn save_place(w: &tauri::WebviewWindow) {
    if let (Ok(p), Ok(sz)) = (w.outer_position(), w.inner_size()) {
        if sz.width >= 200 && sz.height >= 200 {
            let place = [p.x, p.y, sz.width as i32, sz.height as i32];
            crate::app_api::edit_settings(|s| s.overlay.place = Some(place));
        }
    }
}

/// The saved place, when it's still on one of the screens (a monitor unplugged since: the default)
fn saved_place(app: &tauri::AppHandle) -> Option<[i32; 4]> {
    let p = crate::app_api::load_settings().overlay.place?;
    let on_screen = app.available_monitors().ok()?.iter().any(|m| {
        let (mp, ms) = (m.position(), m.size());
        let (cx, cy) = (p[0] + 40, p[1] + 15);
        cx >= mp.x && cy >= mp.y && cx < mp.x + ms.width as i32 && cy < mp.y + ms.height as i32
    });
    on_screen.then_some(p)
}

/// Opened from the game: the mouse onto the overlay, where it shows (over the game's window the
/// game keeps it hidden even once it has let go of it). Again a moment later: the game may still
/// put it back in its middle until it has seen that it lost the focus.
fn cursor_onto(w: &tauri::WebviewWindow) {
    let place = |w: &tauri::WebviewWindow| {
        if let Ok(sz) = w.inner_size() {
            let _ = w.set_cursor_position(tauri::PhysicalPosition::new(sz.width as i32 / 2, (sz.height as i32 / 5).clamp(60, 160)));
        }
    };
    place(w);
    let w = w.clone();
    std::thread::spawn(move || {
        for ms in [150, 400] {
            std::thread::sleep(std::time::Duration::from_millis(ms));
            if !w.is_visible().unwrap_or(false) || !w.is_focused().unwrap_or(false) {
                return;
            }
            // (already on it, maybe moved there by the player: left alone)
            let inside = match (w.cursor_position(), w.outer_position(), w.outer_size()) {
                (Ok(c), Ok(p), Ok(sz)) => c.x >= p.x as f64 && c.y >= p.y as f64 && c.x < (p.x + sz.width as i32) as f64 && c.y < (p.y + sz.height as i32) as f64,
                _ => false,
            };
            if !inside {
                place(&w);
            }
        }
    });
}

fn key_prefs() -> Prefs {
    crate::app_api::load_settings().overlay
}

fn ours(c: &str) -> bool {
    c.trim().eq_ignore_ascii_case(CMD)
}

fn quotable(c: &str) -> bool {
    !c.is_empty() && !c.contains('"') && crate::rcon::wire_safe(c)
}

/// The block's lines and the keys we've bound that are still remembered, and the command already on
/// the key when it's the player's (then it isn't taken). `binds`: the game's binds without our block
/// (config.cfg, then the player's userconfig lines); `cfg_binds`: config.cfg's own (it keeps ours
/// until the game saves it again).
pub fn plan_key(key: Option<&str>, binds: &BTreeMap<String, String>, cfg_binds: &BTreeMap<String, String>, bound: &BTreeMap<String, String>) -> (Vec<String>, BTreeMap<String, String>, Option<String>) {
    // the key is the player's: someone else's command on it
    let conflict = key.and_then(|k| binds.get(k)).filter(|c| !ours(c) && !c.trim().is_empty()).cloned();
    let key = key.filter(|_| conflict.is_none());
    let mut keep = bound.clone();
    // a key config.cfg no longer has on ours is back to normal: forgotten
    keep.retain(|k, _| key == Some(k.as_str()) || cfg_binds.get(k).is_some_and(|c| ours(c)));
    // ours that we don't remember (settings lost): unbound
    for (k, c) in cfg_binds {
        if ours(c) && !keep.contains_key(k) && key != Some(k.as_str()) {
            keep.insert(k.clone(), String::new());
        }
    }
    if let Some(k) = key {
        keep.entry(k.to_string()).or_default();
    }
    let lines = keep
        .iter()
        .map(|(k, was)| {
            if key == Some(k.as_str()) {
                format!("bind \"{k}\" \"{CMD}\"")
            } else if quotable(was) && !ours(was) {
                format!("bind \"{k}\" \"{was}\"")
            } else {
                format!("unbind \"{k}\"")
            }
        })
        .collect();
    (lines, keep, conflict)
}

/// The game's binds without our block, and config.cfg's own
fn game_binds(dir: &Path) -> (BTreeMap<String, String>, BTreeMap<String, String>) {
    game_binds_with(dir, &crate::sys::read_latin1(&dir.join(playercfg::FILE)).unwrap_or_default())
}

/// The same with userconfig.cfg's text already read.
fn game_binds_with(dir: &Path, userconfig: &str) -> (BTreeMap<String, String>, BTreeMap<String, String>) {
    let mut cfg = playercfg::Sets::default();
    cfg.read(&crate::sys::read_latin1(&dir.join("config.cfg")).unwrap_or_default());
    let mut all = cfg.clone();
    all.read(&crate::playvoice::strip_block_of(userconfig, KEY_START, KEY_END).0);
    (all.binds, cfg.binds)
}

/// The key already used for something else in `dir`'s game (its command), with the settings now
fn conflict_in(dir: &Path, p: &Prefs) -> Option<String> {
    if p.off {
        return None;
    }
    let (binds, _) = game_binds(dir);
    binds.get(&p.key()).filter(|c| !ours(c) && !c.trim().is_empty()).cloned()
}

/// Brings `dir`'s userconfig.cfg in line with the settings (and remembers the keys it bound). The
/// block's lines (for a game that's running), and the player's command on the key when it's taken.
pub fn sync_userconfig(dir: &Path) -> Result<(Vec<String>, Option<String>), String> {
    // (read first, byte for byte: a file that can't be read is never rewritten as if it were empty,
    // and nothing else changes)
    let path = dir.join(playercfg::FILE);
    let old = crate::sys::read_latin1_for_change(&path).map_err(|e| crate::i18n::Msg::new("overlay.couldntReadUserconfig", "Couldn't read userconfig.cfg ({{reason}}), so the overlay key wasn't changed.").arg("reason", &e).en())?;
    let p = key_prefs();
    let id = dir.to_string_lossy().into_owned();
    let bound = p.bound.get(&id).cloned().unwrap_or_default();
    let (binds, cfg_binds) = game_binds_with(dir, &old);
    let key = (!p.off).then(|| p.key());
    let (lines, keep, conflict) = plan_key(key.as_deref(), &binds, &cfg_binds, &bound);
    let new = crate::playvoice::with_block_of(&old, &lines, KEY_START, KEY_END);
    if new != old && !(old.is_empty() && lines.is_empty()) {
        crate::safety::before("Overlay", "Changed userconfig.cfg", &path);
        crate::sys::make_writable(&path);
        crate::sys::write_latin1_atomic(&path, &new).map_err(|e| crate::i18n::Msg::new("overlay.couldntSaveKey", "Couldn't save the overlay key in userconfig.cfg ({{reason}}).").arg("reason", &e).en())?;
    }
    if keep != bound {
        crate::app_api::edit_settings(|s| {
            if keep.is_empty() {
                s.overlay.bound.remove(&id);
            } else {
                s.overlay.bound.insert(id.clone(), keep.clone());
            }
        });
    }
    Ok((lines, conflict))
}

/// Before Play starts the game: the key's lines in place for this start (and whether it's borderless)
pub fn before_play(dir: &Path, borderless: bool) {
    STARTED_BORDERLESS.store(borderless, Ordering::SeqCst);
    if let Err(e) = sync_userconfig(dir) {
        crate::diagnostics::log_error("overlay key", &e);
    }
}

/// Whether the game looks to be in true fullscreen: it minimized as the overlay opened, or (Windows)
/// its saved video mode is fullscreen and Play didn't start it borderless
fn fullscreen() -> bool {
    if SEEN_FULLSCREEN.load(Ordering::SeqCst) {
        return true;
    }
    #[cfg(windows)]
    {
        if STARTED_BORDERLESS.load(Ordering::SeqCst) {
            return false;
        }
        let k = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey("Software\\Valve\\Half-Life\\Settings");
        if let Ok(v) = k.and_then(|k| k.get_value::<u32, _>("ScreenWindowed")) {
            return v == 0;
        }
    }
    false
}

/// gm_extras looks for this one: /overlay opens the Loner-Strike menu in the game instead
pub const MENU_FILE: &str = "lsoverlay/menu.on";

/// The game's start options for a borderless window (the screen's size when known)
pub fn borderless_args(size: Option<(u32, u32)>) -> Vec<String> {
    let mut a = vec!["-window".to_string(), "-noborder".to_string()];
    if let Some((w, h)) = size.filter(|(w, h)| *w >= 640 && *h >= 480) {
        a.extend(["-w".into(), w.to_string(), "-h".into(), h.to_string()]);
    }
    a
}

/// The main screen's size as the game sees it, for its borderless window: pixels on Windows and
/// Linux. On a Mac the game runs in CrossOver: Wine sees the screen in points (half the pixels on a
/// Retina screen) unless the bottle is set to high resolution, so a window sized in pixels would be
/// twice the screen; and a window that covers the whole screen is a full-screen window to Wine, which
/// lifts it over everything (the overlay too) while the game is in front. So on a Mac the game gets the
/// screen without the menu bar and the Dock.
pub fn screen_size(app: &tauri::AppHandle, game_dir: &std::path::Path) -> Option<(u32, u32)> {
    let m = app.primary_monitor().ok().flatten()?;
    let px = (m.size().width, m.size().height);
    if !cfg!(target_os = "macos") {
        return Some(px);
    }
    let wa = m.work_area().size;
    let px = if wa.width >= 640 && wa.height >= 480 && (wa.width, wa.height) != px { (wa.width, wa.height) } else { (px.0, px.1.saturating_sub((40.0 * m.scale_factor()) as u32)) };
    let retina = bottle_of(game_dir).and_then(|b| std::fs::read(b.join("user.reg")).ok()).is_some_and(|r| retina_mode(&String::from_utf8_lossy(&r)));
    Some(wine_screen(px, m.scale_factor(), retina))
}

/// A CrossOver bottle's folder from a path inside its drive_c
fn bottle_of(p: &std::path::Path) -> Option<std::path::PathBuf> {
    p.ancestors().find(|a| a.file_name().is_some_and(|n| n == "drive_c")).and_then(|d| d.parent()).map(|b| b.to_path_buf())
}

/// Whether a bottle's user.reg turns on Wine's high resolution (Retina) mode on a Mac:
/// [Software\\Wine\\Mac Driver] "RetinaMode"="y"
fn retina_mode(user_reg: &str) -> bool {
    let mut in_mac = false;
    for line in user_reg.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            in_mac = l.to_ascii_lowercase().starts_with("[software\\\\wine\\\\mac driver]");
        } else if in_mac {
            if let Some(v) = l.strip_prefix("\"RetinaMode\"=") {
                let v = v.trim_matches('"').to_ascii_lowercase();
                return matches!(v.as_str(), "y" | "yes" | "true" | "1");
            }
        }
    }
    false
}

/// The screen in the units Wine uses: points, or pixels in high resolution mode
fn wine_screen(px: (u32, u32), scale: f64, retina: bool) -> (u32, u32) {
    if retina || scale <= 1.0 {
        return px;
    }
    ((px.0 as f64 / scale).round() as u32, (px.1 as f64 / scale).round() as u32)
}

/// The menu setting into the game's data folder (only when it changed)
fn sync_menu(data: &std::path::Path, on: bool) {
    let f = data.join(MENU_FILE);
    if f.exists() == on {
        return;
    }
    if on {
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(&f, b"on\n");
    } else {
        let _ = std::fs::remove_file(&f);
    }
}

/// The game asking for it (say /overlay, or a key bound to ls_overlay), three times a second
pub fn watch(st: Shared) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(330));
        let Some(g) = st.local_game() else { continue };
        sync_menu(&g.data, crate::app_api::load_settings().overlay_menu);
        let file = g.data.join(FILE);
        if !file.exists() {
            continue;
        }
        let _ = std::fs::remove_file(&file);
        if let Some(app) = st.app.get() {
            let a2 = app.clone();
            // (windows are shown and given the focus on the app's main thread)
            let _ = app.run_on_main_thread(move || {
                let open = is_open(&a2);
                let _ = set(&a2, !open);
            });
        }
    });
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Req {
    on: Option<bool>,
}

async fn api_overlay(State(st): State<Shared>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, Json(req): Json<Req>) -> (StatusCode, Json<Value>) {
    // (on this computer only: a phone has its own page)
    if !from_panel(&headers) || on.is_none() {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(app) = st.app.get().cloned() else {
        return (StatusCode::OK, Json(json!({"ok": false, "error": crate::i18n::Msg::new("overlay.noWindow", "The overlay opens from the app's window.").en()})));
    };
    let want = req.on.unwrap_or(!is_open(&app));
    let (tx, rx) = std::sync::mpsc::channel();
    let a2 = app.clone();
    // (windows are made on the app's main thread)
    let _ = app.run_on_main_thread(move || {
        let _ = tx.send(set(&a2, want));
    });
    match rx.recv_timeout(std::time::Duration::from_secs(5)) {
        Ok(Ok(open)) => (StatusCode::OK, Json(json!({"ok": true, "open": open}))),
        Ok(Err(e)) => (StatusCode::OK, Json(json!({"ok": false, "error": crate::i18n::Msg::new("overlay.couldntOpen", "Couldn't open the overlay ({{reason}}).").arg("reason", &e).en()}))),
        Err(_) => (StatusCode::OK, Json(json!({"ok": false, "error": crate::i18n::Msg::new("overlay.couldntOpen", "Couldn't open the overlay ({{reason}}).").arg("reason", "timed out").en()}))),
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SettingsReq {
    borderless: Option<bool>,
    menu: Option<bool>,
    key_on: Option<bool>,
    key: Option<String>,
    told_fullscreen: Option<bool>,
}

fn settings_json(st: &Shared, s: &crate::app_api::Settings) -> Value {
    let k = &s.overlay;
    let conflict = st.local_game().filter(|g| !g.dedicated && g.remote.is_none()).and_then(|g| conflict_in(&g.dir, k));
    json!({"borderless": s.overlay_borderless, "menu": s.overlay_menu, "key_on": !k.off, "key": k.key(), "keys": KEYS, "conflict": conflict,
           "fullscreen": fullscreen() && !s.overlay_borderless, "told_fullscreen": k.told_fullscreen})
}

/// The overlay's settings, for the whole app (the Career page's Overlay page shows them)
///   GET  /api/app/overlay/settings   {borderless, menu, key_on, key, keys, conflict, fullscreen, told_fullscreen}
///   POST /api/app/overlay/settings   {borderless?, menu?, key_on?, key?, told_fullscreen?}
async fn api_settings_get(State(st): State<Shared>) -> Json<Value> {
    Json(tokio::task::spawn_blocking(move || settings_json(&st, &crate::app_api::load_settings())).await.unwrap_or_default())
}

async fn api_settings_set(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<SettingsReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    if let Some(k) = req.key.as_deref() {
        if !playercfg::key_name(k).is_some_and(|k| KEYS.contains(&k.as_str())) {
            return (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("overlay.keyNotOne", "Pick one of the keys in the list (F1-F12, Insert, Delete, Home, End, Page Up, Page Down or Pause).").en()})));
        }
    }
    let res = tokio::task::spawn_blocking(move || {
        let s = crate::app_api::edit_settings(|s| {
            if let Some(v) = req.borderless {
                s.overlay_borderless = v;
            }
            if let Some(v) = req.menu {
                s.overlay_menu = v;
            }
            if let Some(v) = req.key_on {
                s.overlay.off = !v;
            }
            if let Some(k) = req.key.as_deref().and_then(playercfg::key_name) {
                s.overlay.key = k;
            }
            if let Some(v) = req.told_fullscreen {
                s.overlay.told_fullscreen = v;
            }
        });
        if let Some(g) = st.local_game().filter(|g| !g.dedicated && g.remote.is_none()) {
            sync_menu(&g.data, s.overlay_menu);
            // the key in the game's files now, and in the game if it's hosting
            if req.key_on.is_some() || req.key.is_some() {
                let (lines, _) = sync_userconfig(&g.dir)?;
                if g.state()["online"] == true {
                    for l in &lines {
                        let _ = g.rcon.send(l);
                    }
                }
            }
        }
        Ok::<Value, String>(settings_json(&st, &crate::app_api::load_settings()))
    })
    .await;
    match res {
        Ok(Ok(v)) => (StatusCode::OK, Json(v)),
        Ok(Err(e)) => (StatusCode::OK, Json(json!({"error": e}))),
        Err(e) => (StatusCode::OK, Json(json!({"error": e.to_string()}))),
    }
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/app/overlay", post(api_overlay))
        .route("/api/app/overlay/settings", get(api_settings_get).post(api_settings_set))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A userconfig.cfg that can't be read (here a folder in its place) is never rewritten as if it
    /// were empty: the change stops with a message and nothing is written
    #[test]
    fn an_unreadable_userconfig_is_left_alone() {
        let d = std::env::temp_dir().join(format!("ls-r2b2-overlay-unreadable-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("userconfig.cfg")).unwrap();
        let e = sync_userconfig(&d).unwrap_err();
        assert!(e.contains("userconfig.cfg") && e.contains("overlay key wasn't changed"), "{e}");
        assert!(d.join("userconfig.cfg").is_dir());
        // the player's binds are read from the text given (a Latin-1 one too), our block left out
        let user = crate::playvoice::with_block_of("bind \"q\" \"say J\u{f6}rg\"\r\n", &["bind \"F9\" \"ls_overlay\"".into()], KEY_START, KEY_END);
        let (all, _) = game_binds_with(&d, &user);
        assert_eq!(all.get("q").map(String::as_str), Some("say J\u{f6}rg"));
        assert!(!all.contains_key("f9"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn borderless_start_options() {
        assert_eq!(borderless_args(None), vec!["-window", "-noborder"]);
        assert_eq!(borderless_args(Some((2560, 1440))), vec!["-window", "-noborder", "-w", "2560", "-h", "1440"]);
        assert_eq!(borderless_args(Some((0, 0))), vec!["-window", "-noborder"], "no size: the game's own");
    }

    #[test]
    fn a_mac_game_window_is_sized_in_wines_units() {
        // Retina screen, CrossOver's default: points
        assert_eq!(wine_screen((3024, 1964), 2.0, false), (1512, 982));
        // high resolution mode on in the bottle: pixels
        assert_eq!(wine_screen((3024, 1964), 2.0, true), (3024, 1964));
        assert_eq!(wine_screen((1920, 1080), 1.0, false), (1920, 1080));
        let reg = "WINE REGISTRY Version 2\n\n[Software\\\\Wine\\\\Mac Driver] 1733900000\n#time=1db\n\"RetinaMode\"=\"y\"\n\n[Software\\\\Wine\\\\X11 Driver] 1\n\"RetinaMode\"=\"n\"\n";
        assert!(retina_mode(reg));
        assert!(!retina_mode("[Software\\\\Wine\\\\Mac Driver] 1\n\"RetinaMode\"=\"n\"\n"));
        assert!(!retina_mode("[Software\\\\Wine\\\\X11 Driver] 1\n\"RetinaMode\"=\"y\"\n"));
        assert!(!retina_mode(""));
        let game = std::path::Path::new("/Users/x/Library/Application Support/CrossOver/Bottles/Steam/drive_c/Program Files (x86)/Steam/steamapps/common/Half-Life/cstrike");
        assert_eq!(bottle_of(game).unwrap(), std::path::Path::new("/Users/x/Library/Application Support/CrossOver/Bottles/Steam"));
        assert_eq!(bottle_of(std::path::Path::new("/home/x/.steam/Half-Life")), None);
    }

    #[test]
    fn the_menu_setting_is_a_file_for_the_game() {
        let d = std::env::temp_dir().join(format!("ls-ovmenu-{}", std::process::id()));
        sync_menu(&d, true);
        assert!(d.join(MENU_FILE).exists());
        sync_menu(&d, false);
        assert!(!d.join(MENU_FILE).exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    fn m(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn the_key_is_bound_without_taking_the_players_keys() {
        // a free key: bound, remembered as having had nothing
        let (lines, keep, conflict) = plan_key(Some("f9"), &m(&[("f5", "snapshot")]), &m(&[("f5", "snapshot")]), &m(&[]));
        assert_eq!(lines, vec!["bind \"f9\" \"ls_overlay\""]);
        assert_eq!((keep, conflict), (m(&[("f9", "")]), None));
        // the player's key: not taken, and said
        let (lines, keep, conflict) = plan_key(Some("f5"), &m(&[("f5", "snapshot")]), &m(&[("f5", "snapshot")]), &m(&[]));
        assert!(lines.is_empty() && keep.is_empty());
        assert_eq!(conflict.as_deref(), Some("snapshot"));
        // config.cfg saved ours: still ours, not a conflict
        let (lines, _, conflict) = plan_key(Some("f9"), &m(&[("f9", "ls_overlay")]), &m(&[("f9", "ls_overlay")]), &m(&[("f9", "")]));
        assert_eq!((lines, conflict), (vec!["bind \"f9\" \"ls_overlay\"".to_string()], None));
        // moved to F8 while config.cfg still has F9 on ours: F9 unbound, F8 bound
        let (lines, keep, _) = plan_key(Some("f8"), &m(&[("f9", "ls_overlay")]), &m(&[("f9", "ls_overlay")]), &m(&[("f9", "")]));
        assert_eq!(lines, vec!["bind \"f8\" \"ls_overlay\"".to_string(), "unbind \"f9\"".to_string()]);
        assert_eq!(keep, m(&[("f8", ""), ("f9", "")]));
        // turned off, config.cfg no longer has ours: nothing left
        let (lines, keep, _) = plan_key(None, &m(&[]), &m(&[]), &m(&[("f9", "")]));
        assert!(lines.is_empty() && keep.is_empty());
        // the player rebound F9 in the game's Options since: theirs wins
        let (lines, _, conflict) = plan_key(Some("f9"), &m(&[("f9", "screenshot")]), &m(&[("f9", "screenshot")]), &m(&[("f9", "")]));
        assert!(lines.is_empty());
        assert_eq!(conflict.as_deref(), Some("screenshot"));
    }

    #[test]
    fn userconfig_keeps_the_players_lines_and_the_voice_block() {
        let d = std::env::temp_dir().join(format!("ls-ovkey-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("config.cfg"), "bind \"F5\" \"snapshot\"\r\nexec userconfig.cfg\r\n").unwrap();
        let mine = "bind \"q\" \"lastinv\"\r\n// >>> Loner-Strike: Play voice push to talk (start)\r\nalias +ls_talk \"+voicerecord\"\r\n// <<< Loner-Strike: Play voice push to talk (end)\r\n";
        std::fs::write(d.join("userconfig.cfg"), mine).unwrap();
        let (lines, conflict) = sync_userconfig(&d).unwrap();
        assert_eq!((lines, conflict), (vec!["bind \"f9\" \"ls_overlay\"".to_string()], None));
        let text = std::fs::read_to_string(d.join("userconfig.cfg")).unwrap();
        assert!(text.starts_with(mine), "the player's lines and the voice block stay as they were: {text}");
        assert!(text.contains(&format!("{KEY_START}\r\nbind \"f9\" \"ls_overlay\"\r\n{KEY_END}")));
        // again: the same file (one block, not two)
        sync_userconfig(&d).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("userconfig.cfg")).unwrap(), text);
        assert_eq!(conflict_in(&d, &Prefs::default()), None);
        assert_eq!(conflict_in(&d, &Prefs { key: "F5".into(), ..Default::default() }).as_deref(), Some("snapshot"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_key_is_one_nobody_types_with() {
        assert_eq!(Prefs::default().key(), "f9");
        assert_eq!(Prefs { key: "F11".into(), ..Default::default() }.key(), "f11");
        assert_eq!(Prefs { key: "q".into(), ..Default::default() }.key(), "f9", "a letter would close it while you type in it");
    }

    #[test]
    fn the_overlay_is_the_app_page_marked() {
        assert_eq!(url_for("http://127.0.0.1:27500/"), "http://127.0.0.1:27500/?overlay=1");
        assert_eq!(url_for("http://127.0.0.1:27500/?t=1"), "http://127.0.0.1:27500/?t=1&overlay=1");
        assert_eq!(url_for("http://localhost:5173/#career"), "http://localhost:5173/?overlay=1#career");
    }
}
