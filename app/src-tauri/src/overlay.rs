//! The overlay (CAREER-PLAN.md 8b): Loner-Strike over the game, for players without a second
//! monitor. Never anything inside the game process: our own window, always on top, with the app's
//! compact (phone-width) layout, so everything the Play and Bots pages do and Career are there.
//!
//! - **The window**: "overlay", no frame, always on top, off the taskbar, on every desktop (a Mac:
//!   over CrossOver's window), 440 x 720 at the right edge of the screen. It's the app's own page
//!   with ?overlay=1 (App.tsx: a slim bar to drag it and close it).
//! - **Opening it**: the app's Overlay button, or from inside the game: the overlay key (F9 unless
//!   changed: Settings › Overlay), say /overlay, or any key bound to `ls_overlay`. Two ways reach the
//!   app, looked at three times a second here: the game's own server (a listen server: gm_extras
//!   writes data/gamemodes/lsoverlay/toggle.cmd), and the game's console (the key's alias echoes
//!   CONSOLE_MARK and this install's nonce, and the game started by the app writes its console to
//!   qconsole.log: -condebug), so the key works in a game joined on another server too (a co-op
//!   night's hidden server, a friend's). The nonce is only in userconfig.cfg on this computer (the
//!   alias's name has it too, and it changes with each start): a server can print to your console
//!   or run your aliases, but it can't make the key's line without it.
//!   The same press seen both ways counts once (ASK_GAP); a request older than a few seconds (written
//!   while the app was closed) is dropped. A key on the computer isn't used: it would take the key
//!   from the game, and on a Mac it needs Input Monitoring.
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
//!   key otherwise), Esc, Alt+F4, or Back to game: the game gets the focus back first, so it takes the
//!   mouse again (Windows: SetForegroundWindow, and restored when it was minimized; a Mac: the game's
//!   program activated; Linux: the window manager gives it back as the overlay hides), then the
//!   overlay hides (kept, so it opens again at once where it was; hidden first, Windows would give
//!   the focus to the app's main window for a moment, over the game). A click in the game (or Alt-Tab
//!   to it) hides it too: the game it was opened over took the focus back (Windows and a Mac).
//! - **Moved** by its bar (the overlay capability lets the page start a drag) and **sized** by its
//!   corner: its width is the player's, its height fits what it shows (the page says it: POST
//!   {fit}), up to the bottom of its screen, so there's never a tall empty window. Where it was is
//!   kept while the app runs and, through the app's settings (overlay.place), after.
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
//!   size) when the game is set to the screen's size or no size yet; at another size the player
//!   picked, it starts the way they set it (gamevideo.rs); and the menu setting: /overlay or the
//!   key opens the Loner-Strike menu in the game (gamemodes' lsmenu, for true fullscreen) instead
//!   of this window (lsoverlay/menu.on).
//!
//!   POST /api/app/overlay   {on?: bool, pin?: bool, close?: true, fit?: px, bar?: px}: opens it, or
//!   back to the game (no "on": the other way round, a shown one hidden); pin: pins it over the game
//!   (back to the game) or unpins; close: hidden whatever the pin (the bar's ×); fit and bar (the
//!   page, nothing else): the height of what it shows and of its bar, in the page's pixels
//!   GET /api/app/overlay    {open, pinned}
//! - **Pinned** (the bar's pin, for this run of the app only: never pinned after a restart): back in
//!   the game (Back to game, its key or Esc in it, a click in the game, Alt-Tab) it stays showing
//!   over the game, the clicks going through it (Windows, a Mac, Linux on X11) and the keys to the
//!   game. Its bar alone stays clickable (a window takes clicks everywhere or nowhere, so the mouse
//!   is watched: over the bar, the window takes clicks; anywhere else, they go through), and the
//!   bar says how to get it back: a click on the bar, or the key from the game (the focus and the
//!   mouse to it). Its × (or Alt+F4, or Unpin) closes it. The game holds the mouse while you play,
//!   so the bar is for when it's free (the game's menu or console, Alt-Tab); the key works always.
//!   GET/POST /api/app/overlay/settings  {borderless, menu, key_on, key, told_fullscreen}; the GET
//!   also says the keys that can be picked, a key already used in the game (conflict) and whether
//!   the game looks to be in true fullscreen

use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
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
/// When it was last shown (a focus change just after is the opening itself, not the player)
static SHOWN_AT: Mutex<Option<std::time::Instant>> = Mutex::new(None);
/// Pinned (its bar's pin, for this run of the app): back in the game it stays showing over it, the
/// clicks and keys going to the game; the key from the game makes it clickable at once, and only
/// Alt+F4 or Unpin close it
static PINNED: AtomicBool = AtomicBool::new(false);
/// Pinned over the game now: showing, its clicks going through to the game but its bar's (the
/// mouse watched: BAR_OPEN while it's over the bar)
static PASS: AtomicBool = AtomicBool::new(false);
static BAR_OPEN: AtomicBool = AtomicBool::new(false);
/// Each time it goes pinned over the game, a new watch of the mouse (the old one stops)
static PASS_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// The height of its bar, in the page's pixels (the page says it; 34 until it has)
static BAR_H: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(34);
/// The game the pinned overlay is showing over: the focus goes back to it from a click on the bar
static OVER: Mutex<Option<focus::Prev>> = Mutex::new(None);
/// The lowest it fits to, in the page's pixels (the bar and a line or two)
const MIN_H: f64 = 120.0;

pub fn pinned() -> bool {
    PINNED.load(Ordering::SeqCst)
}

/// How it closes: back to the game (Back to game, its key or Esc in it: pinned, it stays showing
/// over the game), or hidden whatever the pin (Alt+F4, Unpin; unpinned, the key from the game and
/// the app's button)
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Close {
    ToGame,
    Hide,
}

/// Opens it with the focus (or brings it forward), or back to the game. On the app's main thread.
pub fn set(app: &tauri::AppHandle, on: bool) -> Result<bool, String> {
    if on {
        open(app)
    } else {
        close(app, Close::ToGame)
    }
}

/// The other way round, from the game (its key) or the app's button: a shown one hides, but a
/// pinned one showing over the game becomes clickable (the focus and the mouse to it)
pub fn toggle(app: &tauri::AppHandle) -> Result<bool, String> {
    if is_open(app) && !pinned() {
        close(app, Close::Hide)
    } else {
        open(app)
    }
}

/// Pins it (back to the game, the overlay staying over it) or unpins it (it closes: back to the game,
/// hidden)
pub fn set_pin(app: &tauri::AppHandle, on: bool) -> Result<bool, String> {
    PINNED.store(on, Ordering::SeqCst);
    if !is_open(app) {
        return Ok(false);
    }
    close(app, if on { Close::ToGame } else { Close::Hide })
}

/// Back to the game: the game gets the focus first, then it hides; pinned (and closed back to the
/// game) it stays showing, clicks going through it to the game where the system allows
pub fn close(app: &tauri::AppHandle, how: Close) -> Result<bool, String> {
    let Some(w) = app.get_webview_window(LABEL) else {
        give_back(false);
        return Ok(false);
    };
    let had_focus = w.is_focused().unwrap_or(false);
    save_place(&w);
    let stays = how == Close::ToGame && pinned() && w.is_visible().unwrap_or(false);
    if stays {
        let game = *BEFORE.lock().unwrap_or_else(|e| e.into_inner());
        if game.is_some() {
            *OVER.lock().unwrap_or_else(|e| e.into_inner()) = game;
        }
    }
    // (the game first: hidden first, Windows gives the focus to the next window, often the
    // app's own, which comes up over the game for a moment)
    give_back(had_focus);
    if stays {
        pass_through(&w, true);
        return Ok(true);
    }
    w.hide().map_err(|e| e.to_string())?;
    pass_through(&w, false);
    Ok(false)
}

/// Opens it with the focus (or brings it forward, clickable again when it was pinned over the game)
fn open(app: &tauri::AppHandle) -> Result<bool, String> {
    if let Some(w) = app.get_webview_window(LABEL) {
        // (shown but without the focus: pinned over the game, now made clickable; the game is the
        // window to give the focus back to, as for one opened from hidden)
        let taking = !w.is_visible().unwrap_or(false) || !w.is_focused().unwrap_or(false);
        let from_game = taking && remember_front();
        pass_through(&w, false);
        let _ = w.show();
        let _ = w.set_always_on_top(true);
        let _ = w.set_focus();
        focus_now_linux(&w);
        if taking {
            shown_now();
            if from_game {
                cursor_onto(&w);
            }
        }
        watch_fullscreen();
        return Ok(true);
    }
    let from_game = remember_front();
    let base = BASE.get().cloned().ok_or("the app's page isn't up yet")?;
    let url = tauri::Url::parse(&url_for(&base)).map_err(|e| e.to_string())?;
    // (its height fits what it shows as soon as the page says it: POST {fit})
    let (w, h) = (440.0, 520.0);
    let mut b = tauri::WebviewWindowBuilder::new(app, LABEL, tauri::WebviewUrl::External(url))
        .title("Loner-Strike overlay")
        .inner_size(w, h)
        .min_inner_size(320.0, MIN_H)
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
    shown_now();
    on_events(app, &w);
    release_keys_on_leave(&w);
    // (where it was last time, when that's still on a screen)
    if let Some([x, y, pw, ph]) = saved_place(app) {
        let _ = w.set_position(tauri::PhysicalPosition::new(x, y));
        // (no wider or taller than its screen: a size kept from a bigger screen, or from before the
        // height fitted, never leaves its bar or its × off the screen)
        let (mw, mh) = w.current_monitor().ok().flatten().map(|m| (m.work_area().size.width, m.work_area().size.height)).unwrap_or((u32::MAX, u32::MAX));
        let _ = w.set_size(tauri::PhysicalSize::new((pw.max(200) as u32).min(mw), (ph.max(120) as u32).min(mh)));
    }
    let _ = w.set_focus();
    focus_now_linux(&w);
    if from_game {
        cursor_onto(&w);
    }
    watch_fullscreen();
    Ok(true)
}

/// Linux: the focus for the overlay over the game. tao's set_focus is dropped while the window
/// isn't visible yet (show() above is only queued), and GNOME turns down the app's own request
/// (gtk present, even with the X server's time) for a window shown again over the game the player
/// is pressing keys in: it only "demanded attention", and the game kept the mouse and keys
/// (linuxchk, Ubuntu 22.04 GNOME on X11). So: presented on the app's thread, then, once GTK has
/// mapped it, activated as a pager or taskbar asks (_NET_ACTIVE_WINDOW, source 2), which window
/// managers honor. Native Wayland (LS_WAYLAND=1): no X11 window, the plain present only.
#[cfg(target_os = "linux")]
fn focus_now_linux(w: &tauri::WebviewWindow) {
    let w2 = w.clone();
    let _ = w.run_on_main_thread(move || {
        use gtk::prelude::*;
        let Ok(win) = w2.gtk_window() else { return };
        win.present();
        gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(120), move || {
            if let Some(x) = win.window().and_then(|g| g.downcast::<gdkx11::X11Window>().ok()) {
                activate_x11(x.xid());
            }
        });
    });
}

/// _NET_ACTIVE_WINDOW for an X11 window, as a pager asks it (source 2, CurrentTime), on a
/// connection of its own
#[cfg(target_os = "linux")]
fn activate_x11(xid: std::os::raw::c_ulong) {
    use x11_dl::xlib;
    let Ok(x) = xlib::Xlib::open() else { return };
    // SAFETY: a display of our own, opened and closed here; the event is fully initialized
    unsafe {
        let d = (x.XOpenDisplay)(std::ptr::null());
        if d.is_null() {
            return;
        }
        let mut ev: xlib::XClientMessageEvent = std::mem::zeroed();
        ev.type_ = xlib::ClientMessage;
        ev.window = xid;
        ev.message_type = (x.XInternAtom)(d, c"_NET_ACTIVE_WINDOW".as_ptr(), 0);
        ev.format = 32;
        ev.data.set_long(0, 2);
        ev.data.set_long(1, 0);
        let mut e = xlib::XEvent { client_message: ev };
        (x.XSendEvent)(d, (x.XDefaultRootWindow)(d), 0, xlib::SubstructureRedirectMask | xlib::SubstructureNotifyMask, &mut e);
        (x.XFlush)(d);
        (x.XCloseDisplay)(d);
    }
}
#[cfg(not(target_os = "linux"))]
fn focus_now_linux(_: &tauri::WebviewWindow) {}

/// Linux: the release of each key that went down in the overlay and hadn't come up when it lost
/// the focus. WebKitGTK tells a key held down from one pressed again by remembering the last key
/// that went down until its release comes, not by the system's own repeat flag. The overlay hides
/// as Esc (or its own key) goes down, so that release went to the game and the page never had it:
/// the next time the overlay opened, the first press of that same key reached the page as a key
/// held down (KeyboardEvent.repeat), which the overlay's bar leaves alone, and only a second press
/// closed it (linuxesc-120: each miss on the Ubuntu bench came the round after a release that went
/// to the game). So the web view is given those releases itself as the focus leaves: the page hears
/// a keyup, and the next press is a press.
#[cfg(target_os = "linux")]
fn release_keys_on_leave(w: &tauri::WebviewWindow) {
    let _ = w.with_webview(|wv| {
        use gtk::glib::Propagation;
        use gtk::prelude::*;
        use std::{cell::RefCell, rc::Rc};
        let v = wv.inner();
        // (the key events as they came, by hardware key: a release is made from its own press)
        let down: Rc<RefCell<Vec<gtk::gdk::EventKey>>> = Rc::default();
        let d = down.clone();
        v.connect_key_press_event(move |_, e| {
            let mut d = d.borrow_mut();
            if !d.iter().any(|k| k.hardware_keycode() == e.hardware_keycode()) {
                d.push(e.clone());
            }
            Propagation::Proceed
        });
        let d = down.clone();
        v.connect_key_release_event(move |_, e| {
            d.borrow_mut().retain(|k| k.hardware_keycode() != e.hardware_keycode());
            Propagation::Proceed
        });
        v.connect_focus_out_event(move |v, _| {
            let keys = std::mem::take(&mut *down.borrow_mut());
            for k in keys {
                let mut ev: gtk::gdk::Event = (*k).clone();
                // SAFETY: ev is our own copy of the press (gdk_event_copy); only its type changes,
                // to a release (GdkEventKey is the same struct for both)
                unsafe {
                    use gtk::glib::translate::ToGlibPtrMut;
                    let p: *mut gtk::gdk::ffi::GdkEvent = ev.to_glib_none_mut().0;
                    (*p).type_ = gtk::gdk::ffi::GDK_KEY_RELEASE;
                }
                let _ = v.event(&ev);
            }
            Propagation::Proceed
        });
    });
}
#[cfg(not(target_os = "linux"))]
fn release_keys_on_leave(_: &tauri::WebviewWindow) {}

fn shown_now() {
    *SHOWN_AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::time::Instant::now());
}

/// Its window's own events: Alt+F4 (or the system closing it) goes back to the game like Back to
/// game; the focus going back to the game it was opened over (a click in the game, Alt-Tab) hides it,
/// so it never sits over the game you're playing
fn on_events(app: &tauri::AppHandle, w: &tauri::WebviewWindow) {
    let app = app.clone();
    w.on_window_event(move |e| match e {
        tauri::WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            let a2 = app.clone();
            let _ = app.run_on_main_thread(move || {
                let _ = close(&a2, Close::Hide);
            });
        }
        // (pinned over the game and clicked, its bar or Alt-Tab: clickable all over again, and
        // Back to game gives the focus to the game it shows over)
        tauri::WindowEvent::Focused(true) => {
            if PASS.load(Ordering::SeqCst) {
                if let Some(w) = app.get_webview_window(LABEL) {
                    let mut before = BEFORE.lock().unwrap_or_else(|e| e.into_inner());
                    if before.is_none() {
                        *before = *OVER.lock().unwrap_or_else(|e| e.into_inner());
                    }
                    drop(before);
                    shown_now();
                    pass_through(&w, false);
                }
            }
        }
        tauri::WindowEvent::Focused(false) => {
            let app = app.clone();
            // (a moment later: the system says who has the focus once it moved)
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(200));
                let a2 = app.clone();
                let _ = app.run_on_main_thread(move || left_for_game(&a2));
            });
        }
        _ => {}
    });
}

/// Hidden when the focus went to the game it was opened over (not to another program, or to the
/// app's main window: then it stays where it is); pinned, it stays over the game, clicks going through
fn left_for_game(app: &tauri::AppHandle) {
    let Some(w) = app.get_webview_window(LABEL) else { return };
    if !w.is_visible().unwrap_or(false) || w.is_focused().unwrap_or(false) {
        return;
    }
    // (just opened: the focus still settling, not the player's click)
    if SHOWN_AT.lock().unwrap_or_else(|e| e.into_inner()).is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(800)) {
        return;
    }
    let Some(p) = *BEFORE.lock().unwrap_or_else(|e| e.into_inner()) else { return };
    if !focus::is_front(p) {
        return;
    }
    save_place(&w);
    if pinned() {
        *OVER.lock().unwrap_or_else(|e| e.into_inner()) = Some(p);
        pass_through(&w, true);
        return;
    }
    let _ = w.hide();
    BEFORE.lock().unwrap_or_else(|e| e.into_inner()).take();
}

/// Pinned over the game (on) or not: the clicks through it to the game, but over its bar the mouse
/// is watched ten times a second, and the window takes clicks while the mouse is over its bar
/// (a window takes clicks everywhere or nowhere: no part of one can). On the app's main thread.
fn pass_through(w: &tauri::WebviewWindow, on: bool) {
    let was = PASS.swap(on, Ordering::SeqCst);
    BAR_OPEN.store(false, Ordering::SeqCst);
    let _ = w.set_ignore_cursor_events(on);
    if !on || was {
        return;
    }
    let gen = PASS_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let app = w.app_handle().clone();
    std::thread::spawn(move || {
        while PASS.load(Ordering::SeqCst) && PASS_GEN.load(Ordering::SeqCst) == gen {
            std::thread::sleep(std::time::Duration::from_millis(100));
            let a2 = app.clone();
            // (on the app's main thread, as the pin's own changes: one that came first always wins)
            if app.run_on_main_thread(move || bar_hover(&a2, gen)).is_err() {
                break;
            }
        }
    });
}

/// The mouse over the pinned overlay's bar: the window takes clicks; anywhere else, they go through
fn bar_hover(app: &tauri::AppHandle, gen: u64) {
    if !PASS.load(Ordering::SeqCst) || PASS_GEN.load(Ordering::SeqCst) != gen {
        return;
    }
    let Some(w) = app.get_webview_window(LABEL) else { return };
    if !w.is_visible().unwrap_or(false) {
        return;
    }
    let (Ok(c), Ok(p), Ok(sz), Ok(scale)) = (w.cursor_position(), w.outer_position(), w.outer_size(), w.scale_factor()) else { return };
    let bar = BAR_H.load(Ordering::SeqCst) as f64 * scale;
    let over = over_bar((c.x, c.y), (p.x, p.y), sz.width, bar);
    if over != BAR_OPEN.swap(over, Ordering::SeqCst) {
        let _ = w.set_ignore_cursor_events(!over);
    }
}

/// A point on the screen is over the top `bar` pixels of a window at `pos`, `width` wide
fn over_bar(c: (f64, f64), pos: (i32, i32), width: u32, bar: f64) -> bool {
    let (x, y) = (pos.0 as f64, pos.1 as f64);
    c.0 >= x && c.0 < x + width as f64 && c.1 >= y && c.1 < y + bar
}

/// Its height to what it shows (`css_h`, the page's pixels): at least MIN_H, and on its screen:
/// moved up as far as it must when it would run off the bottom, and no taller than the screen
/// (the page scrolls then, its bar staying at the top). Its width is left as it is.
fn fit(app: &tauri::AppHandle, css_h: f64) -> bool {
    let Some(w) = app.get_webview_window(LABEL) else { return false };
    let (Ok(sz), Ok(pos), Ok(scale)) = (w.inner_size(), w.outer_position(), w.scale_factor()) else { return false };
    let want = (css_h.clamp(MIN_H, 8000.0) * scale).ceil() as i32;
    let screen = w.current_monitor().ok().flatten().map(|m| {
        let wa = m.work_area();
        (wa.position.y, wa.position.y + wa.size.height as i32)
    });
    let (h, y) = fit_on_screen(want, pos.y, screen, (8.0 * scale) as i32, (MIN_H * scale) as i32);
    if y != pos.y {
        let _ = w.set_position(tauri::PhysicalPosition::new(pos.x, y));
    }
    if (h - sz.height as i32).abs() > 1 {
        let _ = w.set_size(tauri::PhysicalSize::new(sz.width, h as u32));
    }
    true
}

/// The height and top for a window that wants `want` pixels, its top at `y`, on a screen from
/// `screen.0` to `screen.1` (none known: as it wants), `gap` from the screen's bottom
fn fit_on_screen(want: i32, y: i32, screen: Option<(i32, i32)>, gap: i32, min: i32) -> (i32, i32) {
    let Some((top, bottom)) = screen else { return (want.max(min), y) };
    let room = (bottom - top - gap).max(min);
    let h = want.max(min).min(room);
    // (running off the bottom: up, never above the screen's top)
    let y = if y + h > bottom - gap { (bottom - gap - h).max(top) } else { y };
    (h, y)
}

/// Notes the window with the focus now, when it isn't one of ours (the game, as its key opened it):
/// whether it was. One of ours in front while it's pinned over the game (its bar clicked, the app's
/// button): the game it shows over, so Back to game still goes back to the game.
fn remember_front() -> bool {
    let f = focus::front();
    let over = if pinned() { *OVER.lock().unwrap_or_else(|e| e.into_inner()) } else { None };
    *BEFORE.lock().unwrap_or_else(|e| e.into_inner()) = f.or(over);
    f.is_some()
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

    /// It (or another window of the same program: the game may make its window again) has the focus now
    #[cfg(windows)]
    pub fn is_front(h: Prev) -> bool {
        let f = unsafe { GetForegroundWindow() } as isize;
        if f == 0 {
            return false;
        }
        let pid = if unsafe { IsWindow(h as _) } != 0 { pid_of(h) } else { 0 };
        f == h || (pid != 0 && pid_of(f) == pid)
    }
    #[cfg(target_os = "macos")]
    pub fn is_front(pid: Prev) -> bool {
        front() == Some(pid)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    pub fn is_front(_: Prev) -> bool {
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
/// What the key is bound to: an alias (this prefix and the nonce) that prints CONSOLE_MARK and the
/// nonce in the game's console (read by the app wherever the game plays) and sends ls_overlay to the
/// server (gm_extras on the game's own server, and its in-game menu)
const KEY_CMD: &str = "ls_ovk_";
/// The alias's name before the nonce (a build of 2.0 before it): still ours in config.cfg
const OLD_KEY_CMD: &str = "ls_overlay_key";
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
    /// games started with the key's hint in them (gm_extras says it once a game, for the first HINTS)
    #[serde(skip_serializing_if = "is_zero")]
    pub hints: u32,
    /// the key's secret (hex): in its alias's name and in the line it prints, never sent anywhere;
    /// a new one for each game start
    #[serde(skip_serializing_if = "String::is_empty")]
    pub nonce: String,
}

/// A nonce as made here (and only that: it goes into userconfig.cfg)
fn nonce_ok(n: &str) -> bool {
    (8..=32).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_hexdigit())
}

fn new_nonce() -> String {
    crate::control::random_hex(8)
}

/// The key's line in the console for this nonce
fn mark_for(nonce: &str) -> String {
    format!("{CONSOLE_MARK} {nonce}")
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// The overlay key is said in the game (once, a moment after you're in) for a player's first games
pub const HINTS: u32 = 8;
/// gm_extras reads the key's name from it
const HINT_FILE: &str = "lsoverlay/hint.txt";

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

/// A key's command that's ours (the alias with any nonce, its name before the nonce, or ls_overlay
/// itself as before the alias)
fn ours(c: &str) -> bool {
    let c = c.trim().to_ascii_lowercase();
    c == CMD || c == OLD_KEY_CMD || c.strip_prefix(KEY_CMD).is_some_and(nonce_ok)
}

/// The alias the key runs
fn alias_line(nonce: &str) -> String {
    format!("alias {KEY_CMD}{nonce} \"echo {};{CMD}\"", mark_for(nonce))
}

fn quotable(c: &str) -> bool {
    !c.is_empty() && !c.contains('"') && crate::rcon::wire_safe(c)
}

/// The block's lines and the keys we've bound that are still remembered, and the command already on
/// the key when it's the player's (then it isn't taken). `binds`: the game's binds without our block
/// (config.cfg, then the player's userconfig lines); `cfg_binds`: config.cfg's own (it keeps ours
/// until the game saves it again).
pub fn plan_key(key: Option<&str>, binds: &BTreeMap<String, String>, cfg_binds: &BTreeMap<String, String>, bound: &BTreeMap<String, String>, nonce: &str) -> (Vec<String>, BTreeMap<String, String>, Option<String>) {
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
    let lines = key
        .map(|_| alias_line(nonce))
        .into_iter()
        .chain(keep.iter().map(|(k, was)| {
            if key == Some(k.as_str()) {
                format!("bind \"{k}\" \"{KEY_CMD}{nonce}\"")
            } else if quotable(was) && !ours(was) {
                format!("bind \"{k}\" \"{was}\"")
            } else {
                format!("unbind \"{k}\"")
            }
        }))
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
    let mut p = key_prefs();
    if !nonce_ok(&p.nonce) {
        p = crate::app_api::edit_settings(|s| s.overlay.nonce = new_nonce()).overlay;
    }
    let id = dir.to_string_lossy().into_owned();
    let bound = p.bound.get(&id).cloned().unwrap_or_default();
    let (binds, cfg_binds) = game_binds_with(dir, &old);
    let key = (!p.off).then(|| p.key());
    let (lines, keep, conflict) = plan_key(key.as_deref(), &binds, &cfg_binds, &bound, &p.nonce);
    let new = crate::playvoice::with_block_of(&old, &lines, KEY_START, KEY_END);
    if new != old && !(old.is_empty() && lines.is_empty()) {
        crate::safety::before("Overlay", &crate::i18n::Msg::new("tools.playercfg.history.changed", "Changed userconfig.cfg").en(), &path);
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

/// Before Play starts the game: the key's lines in place for this start (and whether it's borderless),
/// and the key's hint for the game to say while it's one of the player's first games
pub fn before_play(dir: &Path, borderless: bool) {
    before_start(dir, borderless, Start::Play);
}

/// Before the game starts to join a server (servers.rs launch_join: a dedicated server, a friend's,
/// a co-op night): the key's lines as for Play, but no hint (STAB L5). Only the player's own Play
/// game says it (gm_extras on a listen server reads the hint file), so a join would use one of the
/// first HINTS starts up without ever showing it.
pub fn before_join(dir: &Path, borderless: bool) {
    before_start(dir, borderless, Start::Join);
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Start {
    Play,
    Join,
}

/// The key's hint for this start, if it says one (and so counts one of the first HINTS): Play's
/// own game only, the key on and bound
fn hint_for(p: &Prefs, conflict: &Option<String>, start: Start) -> Option<String> {
    (start == Start::Play && !p.off && conflict.is_none() && p.hints < HINTS).then(|| key_label(&p.key()))
}

fn before_start(dir: &Path, borderless: bool, start: Start) {
    STARTED_BORDERLESS.store(borderless, Ordering::SeqCst);
    // (a new nonce for this start; not while the game is open: it still has the old alias)
    if !crate::sys::game_running() {
        crate::app_api::edit_settings(|s| s.overlay.nonce = new_nonce());
    }
    let conflict = match sync_userconfig(dir) {
        Ok((_, c)) => c,
        Err(e) => {
            crate::diagnostics::log_error("overlay key", &e);
            Some(String::new())
        }
    };
    let p = key_prefs();
    let say = hint_for(&p, &conflict, start);
    let f = dir.join("addons/amxmodx/data/gamemodes").join(HINT_FILE);
    if let Some(label) = say {
        if f.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) && std::fs::write(&f, format!("{label}\n")).is_ok() {
            crate::app_api::edit_settings(|s| s.overlay.hints = s.overlay.hints.saturating_add(1));
        }
    } else if f.exists() {
        let _ = std::fs::remove_file(&f);
    }
}

/// How a key is named to the player (OverlaySettings.tsx keyLabel): F9, Insert, Page Up
pub fn key_label(k: &str) -> String {
    match k {
        "ins" => "Insert".into(),
        "del" => "Delete".into(),
        "home" => "Home".into(),
        "end" => "End".into(),
        "pgup" => "Page Up".into(),
        "pgdn" => "Page Down".into(),
        "pause" => "Pause".into(),
        k => k.to_uppercase(),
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

/// The whole main screen's size as the game sees it (a Mac: the menu bar and the Dock in too), to
/// tell whether the game is set to the screen's size (gamevideo.rs)
pub fn full_screen_size(app: &tauri::AppHandle, game_dir: &std::path::Path) -> Option<(u32, u32)> {
    let m = app.primary_monitor().ok().flatten()?;
    let px = (m.size().width, m.size().height);
    if !cfg!(target_os = "macos") {
        return Some(px);
    }
    let retina = bottle_of(game_dir).and_then(|b| std::fs::read(b.join("user.reg")).ok()).is_some_and(|r| retina_mode(&String::from_utf8_lossy(&r)));
    Some(wine_screen(px, m.scale_factor(), retina))
}

/// A CrossOver bottle's folder from a path inside its drive_c
pub(crate) fn bottle_of(p: &std::path::Path) -> Option<std::path::PathBuf> {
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

/// The line the overlay key's alias prints in the game's console, before the nonce
pub const CONSOLE_MARK: &str = "[Loner-Strike] overlay key";
/// The game's console log (-condebug: beside hl.exe, and in the game folder on some systems)
const CONSOLE_LOG: &str = "qconsole.log";
/// One press can reach the app both ways (console and file): asks this close together are one. A
/// second real press can't be this quick: the overlay has the keyboard once it opened.
const ASK_GAP: std::time::Duration = std::time::Duration::from_millis(700);
/// A request file older than this was written while the app wasn't watching (closed): dropped
const ASK_STALE: std::time::Duration = std::time::Duration::from_secs(4);

/// The game's request file, taken (removed): whether it was there and fresh
fn take_request(file: &Path) -> bool {
    let Ok(m) = std::fs::metadata(file) else { return false };
    let _ = std::fs::remove_file(file);
    // (a file that says no time counts: only a stale one from before is dropped)
    m.modified().ok().and_then(|t| t.elapsed().ok()).is_none_or(|age| age <= ASK_STALE)
}

/// The game's console logs read as they grow, for the overlay key's line and the server the game
/// is in (JOINED)
#[derive(Default)]
struct ConsoleTail {
    /// per log: how far it's been read (0 for one that wasn't there: read from its start once made)
    at: BTreeMap<std::path::PathBuf, u64>,
}

impl ConsoleTail {
    /// Whether the overlay key's line was written since the last look. A log seen for the first
    /// time is read from its end (what's in it already is from before), but the server the game
    /// joined is read from its last 1 MB then (the app started with the game already in one).
    fn asked(&mut self, logs: &[std::path::PathBuf], mark: &str) -> bool {
        let mut asked = false;
        for (i, p) in logs.iter().enumerate() {
            if logs[..i].contains(p) {
                continue;
            }
            let Ok(len) = std::fs::metadata(p).map(|m| m.len()) else {
                self.at.insert(p.clone(), 0);
                continue;
            };
            let Some(&from) = self.at.get(p) else {
                if let Some(j) = joined_in(&read_from(p, len.saturating_sub(1024 * 1024), len)) {
                    set_joined(j);
                }
                self.at.insert(p.clone(), len);
                continue;
            };
            // (shorter: emptied as the game started again, in no server yet)
            let from = if len < from {
                set_joined(None);
                0
            } else {
                from
            };
            if len > from {
                let text = read_from(p, from.max(len.saturating_sub(256 * 1024)), len);
                asked |= has_mark(&text, mark);
                if let Some(j) = joined_in(&text) {
                    set_joined(j);
                }
            }
            self.at.insert(p.clone(), len);
        }
        asked
    }
}

/// The address of the server the game last joined, as its console said it ("Connection accepted
/// by 192.168.1.20:27016"), so the overlay's Game tab can show that server when it's one of yours
/// (joined from the game's own server list, its console, Steam or the app's Join): None before a
/// join, and while it's connecting somewhere else (linuxfix2-120).
static JOINED: Mutex<Option<String>> = Mutex::new(None);

fn set_joined(addr: Option<String>) {
    *JOINED.lock().unwrap_or_else(|e| e.into_inner()) = addr;
}

/// What a stretch of the game's console says about the server it's in, by its last such line:
/// Some(Some(address)) joined there (GoldSrc's "Connection accepted by <address>"), Some(None)
/// connecting somewhere ("Connecting to …", "Commencing connection retry to …": not in a server
/// until it's accepted) or hosting its own game ("loopback", "localhost"), None nothing said.
fn joined_in(text: &str) -> Option<Option<String>> {
    let mut out = None;
    for l in text.lines() {
        let l = l.trim();
        if let Some(a) = l.strip_prefix("Connection accepted by ") {
            let a = a.trim();
            let own = a.is_empty() || a.eq_ignore_ascii_case("loopback") || a.to_ascii_lowercase().starts_with("localhost");
            out = Some((!own).then(|| a.to_string()));
        } else if l.starts_with("Connecting to ") || l.starts_with("Commencing connection retry to ") {
            out = Some(None);
        }
    }
    out
}

/// Which of your servers an address the game joined is: one on this computer by its port, when
/// the address is this computer's (127.0.0.1, any of its adapters', or the one the server
/// listens on); one on another machine by its host or public address and port, or by what the
/// name resolves to (`resolve`). Running servers first, then any.
fn server_at(addr: &str, entries: &[crate::servers::Entry], here: &[std::net::IpAddr], running: impl Fn(&str) -> bool, resolve: impl Fn(&str) -> Vec<std::net::IpAddr>) -> Option<String> {
    let (host, port) = match addr.rsplit_once(':') {
        Some((h, p)) => (h, p.parse::<u16>().ok()?),
        None => (addr, 27015),
    };
    let ip = host.parse::<std::net::IpAddr>().ok();
    let ours = |e: &crate::servers::Entry| -> bool {
        match &e.remote {
            None => e.port == port && ip.is_some_and(|ip| ip.is_loopback() || ip.is_unspecified() || here.contains(&ip) || e.bind_ip().is_some_and(|b| b == host)),
            Some(r) => {
                let names = [Some(r.host.as_str()), e.public_address.as_deref().map(crate::servers::public_host)];
                let port_ok = e.port == port || e.public_address.as_deref().is_some_and(|a| a.rsplit_once(':').and_then(|(_, p)| p.parse::<u16>().ok()) == Some(port));
                port_ok && names.into_iter().flatten().any(|n| n.eq_ignore_ascii_case(host) || ip.is_some_and(|ip| resolve(n).contains(&ip)))
            }
        }
    };
    let found: Vec<&crate::servers::Entry> = entries.iter().filter(|e| ours(e)).collect();
    found.iter().find(|e| running(&e.id)).or(found.first()).map(|e| e.id.clone())
}

/// GET /api/app/overlay/game: the server of yours the game is in, when it isn't hosting its own
/// game: {server: id, name, steamid, player} or {server: null, game_open, elsewhere: in someone
/// else's}. The overlay's Game tab
/// then shows and changes that server instead of saying no game runs (linuxfix2-120).
async fn api_overlay_game(State(st): State<Shared>, headers: HeaderMap) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let v = tokio::task::spawn_blocking(move || {
        let none = |open: bool| json!({"server": null, "game_open": open});
        let Some(g) = st.local_game() else { return none(false) };
        // hosting its own game: that's the one
        if g.state()["online"] == true {
            return none(true);
        }
        if !crate::sys::game_running() {
            set_joined(None);
            return none(false);
        }
        let Some(addr) = JOINED.lock().unwrap_or_else(|e| e.into_inner()).clone() else { return none(true) };
        let here: Vec<std::net::IpAddr> = if_addrs::get_if_addrs().unwrap_or_default().into_iter().map(|i| i.ip()).collect();
        let resolve = |n: &str| -> Vec<std::net::IpAddr> {
            use std::net::ToSocketAddrs;
            (n, 0u16).to_socket_addrs().map(|a| a.map(|s| s.ip()).collect()).unwrap_or_default()
        };
        let entries = crate::servers::load();
        // (in a server that isn't one of yours: a friend's, a public one)
        let Some(id) = server_at(&addr, &entries, &here, crate::servers::running, resolve) else { return json!({"server": null, "game_open": true, "elsewhere": true}) };
        let e = entries.iter().find(|e| e.id == id);
        json!({
            "server": id,
            "name": e.map(|e| e.name.clone()),
            // (to find you among its players: your SteamID, or on a LAN server your name)
            "steamid": crate::steam::own_steamid(Some(&g.hl)),
            "player": crate::steam::player_name(),
        })
    })
    .await
    .unwrap_or_else(|_| json!({"server": null}));
    (StatusCode::OK, Json(v))
}

fn read_from(p: &Path, from: u64, to: u64) -> String {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(p) else { return String::new() };
    let mut b = Vec::new();
    if f.seek(SeekFrom::Start(from)).is_ok() {
        let _ = f.take(to - from).read_to_end(&mut b);
    }
    String::from_utf8_lossy(&b).into_owned()
}

/// The overlay key's own line, with this install's nonce (a whole line: a chat line that says it
/// has the name before it; one with another nonce, or none, isn't from the key)
fn has_mark(text: &str, mark: &str) -> bool {
    !mark.is_empty() && text.lines().any(|l| l.trim() == mark)
}

/// The game asking for it (its overlay key, say /overlay, or a key bound to ls_overlay), three
/// times a second
pub fn watch(st: Shared) {
    std::thread::spawn(move || {
        let mut tail = ConsoleTail::default();
        let mut last_ask: Option<std::time::Instant> = None;
        // (the app's settings read every 2 s here, not three times a second: the menu setting and
        // the key's line with the nonce)
        let mut menu = (false, None::<std::time::Instant>);
        let mut mark = String::new();
        loop {
            std::thread::sleep(std::time::Duration::from_millis(330));
            let Some(g) = st.local_game() else { continue };
            if menu.1.is_none_or(|t| t.elapsed() >= std::time::Duration::from_secs(2)) {
                let s = crate::app_api::load_settings();
                menu = (s.overlay_menu, Some(std::time::Instant::now()));
                mark = if nonce_ok(&s.overlay.nonce) { mark_for(&s.overlay.nonce) } else { String::new() };
                sync_menu(&g.data, menu.0);
            }
            let from_file = take_request(&g.data.join(FILE));
            // (with the in-game menu on, a game that's its own server opened the menu instead)
            let from_console = tail.asked(&[g.hl.join(CONSOLE_LOG), g.dir.join(CONSOLE_LOG)], &mark) && !(menu.0 && g.state()["online"] == true);
            if !from_file && !from_console {
                continue;
            }
            if last_ask.is_some_and(|t| t.elapsed() < ASK_GAP) {
                continue;
            }
            last_ask = Some(std::time::Instant::now());
            if let Some(app) = st.app.get() {
                let a2 = app.clone();
                // (windows are shown and given the focus on the app's main thread)
                let _ = app.run_on_main_thread(move || {
                    let _ = toggle(&a2);
                });
            }
        }
    });
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Req {
    on: Option<bool>,
    pin: Option<bool>,
    /// hidden whatever the pin (the bar's ×)
    close: Option<bool>,
    /// the page: the height of what it shows, and of its bar (its pixels)
    fit: Option<f64>,
    bar: Option<f64>,
}

async fn api_overlay(State(st): State<Shared>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, Json(req): Json<Req>) -> (StatusCode, Json<Value>) {
    // (on this computer only: a phone has its own page)
    if !from_panel(&headers) || on.is_none() {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(app) = st.app.get().cloned() else {
        return (StatusCode::OK, Json(json!({"ok": false, "error": crate::i18n::Msg::new("overlay.noWindow", "The overlay opens from the app's window.").en()})));
    };
    let (tx, rx) = std::sync::mpsc::channel();
    let a2 = app.clone();
    // (windows are made on the app's main thread)
    let _ = app.run_on_main_thread(move || {
        if let Some(b) = req.bar.filter(|b| b.is_finite() && *b > 0.0) {
            BAR_H.store(b.clamp(20.0, 200.0).ceil() as u32, Ordering::SeqCst);
        }
        let _ = tx.send(if req.close == Some(true) {
            close(&a2, Close::Hide)
        } else {
            match (req.pin, req.on, req.fit.filter(|h| h.is_finite())) {
                (Some(p), _, _) => set_pin(&a2, p),
                (None, Some(on), _) => set(&a2, on),
                // (the page's size only: never opens or closes it)
                (None, None, Some(h)) => Ok(fit(&a2, h) && is_open(&a2)),
                (None, None, None) if req.bar.is_some() => Ok(is_open(&a2)),
                (None, None, None) => toggle(&a2),
            }
        });
    });
    match rx.recv_timeout(std::time::Duration::from_secs(5)) {
        Ok(Ok(open)) => (StatusCode::OK, Json(json!({"ok": true, "open": open, "pinned": pinned()}))),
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
    // (borderless is used only when the game is set to the screen's size: gamevideo.rs)
    let own = st.local_game().filter(|g| !g.dedicated && g.remote.is_none());
    let used = match &own {
        Some(g) => crate::gamevideo::would_be_borderless(st.app.get(), &g.hl, &g.dir),
        None => s.overlay_borderless,
    };
    let size = own.and_then(|g| crate::gamevideo::store_of(&g.hl).1).and_then(|v| v.size).map(|(w, h)| json!([w, h]));
    json!({"borderless": s.overlay_borderless, "menu": s.overlay_menu, "key_on": !k.off, "key": k.key(), "keys": KEYS, "conflict": conflict,
           "fullscreen": fullscreen() && !used, "told_fullscreen": k.told_fullscreen, "borderless_used": used, "game_size": size})
}

/// The overlay's settings, for the whole app (the Career page's Overlay page shows them)
///   GET  /api/app/overlay/settings   {borderless, menu, key_on, key, keys, conflict, fullscreen, told_fullscreen,
///                                     borderless_used (Play would start it borderless now), game_size}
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
                // (the player's own choice from here on: app_api::platform_defaults leaves it)
                s.overlay_borderless_chosen = true;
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

/// GET /api/app/overlay: {open, pinned}
async fn api_overlay_get(State(st): State<Shared>) -> Json<Value> {
    let open = st.app.get().is_some_and(is_open);
    Json(json!({"open": open, "pinned": pinned()}))
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/app/overlay", get(api_overlay_get).post(api_overlay))
        .route("/api/app/overlay/settings", get(api_settings_get).post(api_settings_set))
        .route("/api/app/overlay/game", get(api_overlay_game))
}

#[cfg(test)]
mod stab_tests {
    use super::*;

    /// STAB L5: joining a server never says (nor counts) the overlay key's hint: only Play's own game
    /// shows it, so the first HINTS starts are Play's
    #[test]
    fn joins_dont_use_up_the_hints() {
        let p = Prefs::default();
        assert!(!p.off && p.hints < HINTS);
        assert!(hint_for(&p, &None, Start::Play).is_some());
        assert_eq!(hint_for(&p, &None, Start::Join), None);
        assert_eq!(hint_for(&p, &Some("Bound to something else".into()), Start::Play), None);
        assert_eq!(hint_for(&Prefs { hints: HINTS, ..Prefs::default() }, &None, Start::Play), None);
    }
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
        let n = "0123456789abcdef";
        let alias = "alias ls_ovk_0123456789abcdef \"echo [Loner-Strike] overlay key 0123456789abcdef;ls_overlay\"".to_string();
        let bind = |k: &str| format!("bind \"{k}\" \"ls_ovk_0123456789abcdef\"");
        // a free key: bound to the alias, remembered as having had nothing
        let (lines, keep, conflict) = plan_key(Some("f9"), &m(&[("f5", "snapshot")]), &m(&[("f5", "snapshot")]), &m(&[]), n);
        assert_eq!(lines, vec![alias.clone(), bind("f9")]);
        assert_eq!((keep, conflict), (m(&[("f9", "")]), None));
        // the player's key: not taken, and said
        let (lines, keep, conflict) = plan_key(Some("f5"), &m(&[("f5", "snapshot")]), &m(&[("f5", "snapshot")]), &m(&[]), n);
        assert!(lines.is_empty() && keep.is_empty());
        assert_eq!(conflict.as_deref(), Some("snapshot"));
        // config.cfg saved ours (the alias with an older nonce, its name before the nonce, or
        // ls_overlay from before the alias): still ours, not a conflict
        for saved in ["ls_ovk_fedcba9876543210", "ls_overlay_key", "ls_overlay"] {
            let (lines, _, conflict) = plan_key(Some("f9"), &m(&[("f9", saved)]), &m(&[("f9", saved)]), &m(&[("f9", "")]), n);
            assert_eq!((lines, conflict), (vec![alias.clone(), bind("f9")], None), "{saved}");
        }
        // a command that only looks like ours is the player's
        let (_, _, conflict) = plan_key(Some("f9"), &m(&[("f9", "ls_ovk_nothex!")]), &m(&[]), &m(&[]), n);
        assert_eq!(conflict.as_deref(), Some("ls_ovk_nothex!"));
        // moved to F8 while config.cfg still has F9 on ours: F9 unbound, F8 bound
        let (lines, keep, _) = plan_key(Some("f8"), &m(&[("f9", "ls_ovk_fedcba9876543210")]), &m(&[("f9", "ls_ovk_fedcba9876543210")]), &m(&[("f9", "")]), n);
        assert_eq!(lines, vec![alias.clone(), bind("f8"), "unbind \"f9\"".to_string()]);
        assert_eq!(keep, m(&[("f8", ""), ("f9", "")]));
        // turned off while config.cfg still has ours: unbound, no alias
        let (lines, _, _) = plan_key(None, &m(&[("f9", "ls_overlay_key")]), &m(&[("f9", "ls_overlay_key")]), &m(&[("f9", "")]), n);
        assert_eq!(lines, vec!["unbind \"f9\"".to_string()]);
        // turned off, config.cfg no longer has ours: nothing left
        let (lines, keep, _) = plan_key(None, &m(&[]), &m(&[]), &m(&[("f9", "")]), n);
        assert!(lines.is_empty() && keep.is_empty());
        // the player rebound F9 in the game's Options since: theirs wins
        let (lines, _, conflict) = plan_key(Some("f9"), &m(&[("f9", "screenshot")]), &m(&[("f9", "screenshot")]), &m(&[("f9", "")]), n);
        assert!(lines.is_empty());
        assert_eq!(conflict.as_deref(), Some("screenshot"));
        // the alias's line is one the game reads as one command: echo the mark, then ls_overlay
        assert!(crate::rcon::wire_safe(&alias));
        // nonces: made as 16 hex, different each time; anything else isn't one
        let (a, b) = (new_nonce(), new_nonce());
        assert!(nonce_ok(&a) && nonce_ok(&b) && a != b && a.len() == 16);
        assert!(!nonce_ok("") && !nonce_ok("abc") && !nonce_ok("0123456789abcdeg") && !nonce_ok("01234567;ls_kill"));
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
        // (a nonce made for it when there was none)
        let n = key_prefs().nonce;
        assert!(nonce_ok(&n));
        let bind = format!("bind \"f9\" \"ls_ovk_{n}\"");
        assert_eq!((lines, conflict), (vec![alias_line(&n), bind.clone()], None));
        let text = std::fs::read_to_string(d.join("userconfig.cfg")).unwrap();
        assert!(text.starts_with(mine), "the player's lines and the voice block stay as they were: {text}");
        assert!(text.contains(&format!("{KEY_START}\r\n{}\r\n{bind}\r\n{KEY_END}", alias_line(&n))));
        // again: the same file (one block, not two)
        sync_userconfig(&d).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("userconfig.cfg")).unwrap(), text);
        assert_eq!(conflict_in(&d, &Prefs::default()), None);
        assert_eq!(conflict_in(&d, &Prefs { key: "F5".into(), ..Default::default() }).as_deref(), Some("snapshot"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The key's press reaches the app from the game's console: only lines written after the app
    /// first looked, only the key's own whole line with this install's nonce (a server can print
    /// to your console: the plain mark, or another nonce, isn't the key), and a log emptied by a new
    /// start read again
    #[test]
    fn the_console_tells_of_the_key() {
        let d = std::env::temp_dir().join(format!("ls-ovtail-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let log = d.join("qconsole.log");
        let logs = [log.clone(), log.clone(), d.join("cstrike").join("qconsole.log")];
        let mark = mark_for("0123456789abcdef");
        let add = |t: &str| {
            use std::io::Write;
            std::fs::OpenOptions::new().create(true).append(true).open(&log).unwrap().write_all(t.as_bytes()).unwrap();
        };
        add(&format!("old game\n{mark}\n"));
        let mut tail = ConsoleTail::default();
        assert!(!tail.asked(&logs, &mark), "what was there before the app looked is from before");
        add(&format!("Fudge :  {mark}\n"));
        assert!(!tail.asked(&logs, &mark), "a chat line saying it isn't the key");
        add("[Loner-Strike] overlay key\n[Loner-Strike] overlay key fedcba9876543210\n");
        assert!(!tail.asked(&logs, &mark), "a server's line without the nonce, or with a stale or foreign one, isn't the key");
        add(&format!("Can't \"ls_overlay\", not connected\r\n{mark}\r\n"));
        assert!(!tail.asked(&logs, ""), "no nonce yet: nothing counts");
        add(&format!("{mark}\r\n"));
        assert!(tail.asked(&logs, &mark));
        assert!(!tail.asked(&logs, &mark), "once");
        // a new start empties it
        std::fs::write(&log, format!("{mark}\n")).unwrap();
        assert!(tail.asked(&logs, &mark));
        // a log made after the app first looked is read from its start
        let other = d.join("cstrike").join("qconsole.log");
        std::fs::create_dir_all(other.parent().unwrap()).unwrap();
        std::fs::write(&other, format!("{mark}\n")).unwrap();
        assert!(tail.asked(&logs, &mark));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The listen server's request file: taken once; one written while the app was closed is dropped
    #[test]
    fn a_stale_request_from_the_game_is_dropped() {
        let d = std::env::temp_dir().join(format!("ls-ovask-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("toggle.cmd");
        assert!(!take_request(&f));
        std::fs::write(&f, "toggle\n").unwrap();
        assert!(take_request(&f));
        assert!(!f.exists() && !take_request(&f));
        std::fs::write(&f, "toggle\n").unwrap();
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
        std::fs::File::options().write(true).open(&f).unwrap().set_modified(old).unwrap();
        assert!(!take_request(&f), "from a game played while the app was closed");
        assert!(!f.exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_key_is_one_nobody_types_with() {
        assert_eq!(Prefs::default().key(), "f9");
        assert_eq!(Prefs { key: "F11".into(), ..Default::default() }.key(), "f11");
        assert_eq!(Prefs { key: "q".into(), ..Default::default() }.key(), "f9", "a letter would close it while you type in it");
        assert_eq!((key_label("f9"), key_label("pgup"), key_label("ins")), ("F9".into(), "Page Up".into(), "Insert".into()));
    }

    /// Pinned over the game, only its bar takes clicks: the mouse is over the bar only inside the
    /// window's width and the bar's height from its top
    #[test]
    fn the_pinned_bar_is_where_the_mouse_is_watched() {
        let (pos, width, bar) = ((1460, 60), 440, 34.0);
        assert!(over_bar((1461.0, 61.0), pos, width, bar));
        assert!(over_bar((1899.0, 93.5), pos, width, bar));
        assert!(!over_bar((1900.0, 70.0), pos, width, bar), "right of it");
        assert!(!over_bar((1500.0, 94.0), pos, width, bar), "below the bar: the panel, clicks go to the game");
        assert!(!over_bar((1500.0, 59.0), pos, width, bar), "above it");
        assert!(!over_bar((960.0, 540.0), pos, width, bar), "the game's own cursor, in its middle");
    }

    /// Its height fits what it shows, on its screen: never taller than the screen, never off its
    /// bottom (moved up as far as it must, never above its top), never below the least
    #[test]
    fn the_height_fits_what_it_shows_on_its_screen() {
        let screen = Some((0, 1040));
        // short content: the window is short, where it was
        assert_eq!(fit_on_screen(300, 60, screen, 8, 120), (300, 60));
        // less than the least: the least
        assert_eq!(fit_on_screen(40, 60, screen, 8, 120), (120, 60));
        // tall content low on the screen: up as far as it must
        assert_eq!(fit_on_screen(700, 600, screen, 8, 120), (700, 332));
        // taller than the screen: the screen's height (the page scrolls), at its top
        assert_eq!(fit_on_screen(3000, 60, screen, 8, 120), (1032, 0));
        // a second screen above the first (negative): its own top and bottom
        assert_eq!(fit_on_screen(500, -900, Some((-1080, 0)), 8, 120), (500, -900));
        assert_eq!(fit_on_screen(500, -300, Some((-1080, 0)), 8, 120), (500, -508));
        // no screen known: as it wants
        assert_eq!(fit_on_screen(500, 60, None, 8, 120), (500, 60));
    }

    #[test]
    fn the_overlay_is_the_app_page_marked() {
        assert_eq!(url_for("http://127.0.0.1:27500/"), "http://127.0.0.1:27500/?overlay=1");
        assert_eq!(url_for("http://127.0.0.1:27500/?t=1"), "http://127.0.0.1:27500/?t=1&overlay=1");
        assert_eq!(url_for("http://localhost:5173/#career"), "http://localhost:5173/?overlay=1#career");
    }
}

#[cfg(test)]
mod joined_tests {
    use super::*;

    /// linuxfix2-120: the overlay knew only the game's own (listen) server, so in your own
    /// dedicated server it said "No game running". The game's console says where it is.
    #[test]
    fn the_console_says_which_server_the_game_is_in() {
        // GoldSrc's own lines, as the Ubuntu bench's qconsole.log has them
        let joined = "Connecting to 127.0.0.1:27016...\nConnection accepted by 127.0.0.1:27016\nnoob connectednoob is joining the Terrorist force\n";
        assert_eq!(joined_in(joined), Some(Some("127.0.0.1:27016".into())));
        let retry = "Commencing connection retry to 127.0.0.1:27016\nConnecting to 127.0.0.1:27016...\nConnection accepted by 127.0.0.1:27016\n";
        assert_eq!(joined_in(retry), Some(Some("127.0.0.1:27016".into())));
        // off to another server, not in yet: in none of yours
        assert_eq!(joined_in(&format!("{joined}Connecting to 203.0.113.9:27015...\n")), Some(None));
        // hosting its own game
        assert_eq!(joined_in("Connection accepted by loopback\n"), Some(None));
        // nothing about it: what was known stays
        assert_eq!(joined_in("Rocket killed Falcon with ak47\n"), None);
        assert_eq!(joined_in("say Connection accepted by 1.2.3.4:27015"), None, "a chat line isn't the game's own line");
    }

    #[test]
    fn the_address_is_matched_to_your_server() {
        let local: crate::servers::Entry = serde_json::from_str(r#"{"id":"s1","name":"Dust2 only","game":"cstrike","port":27016,"dir":"/x","kind":"windows","bottle":null,"visibility":"lan"}"#).unwrap();
        let mut other_port = local.clone();
        other_port.id = "s2".into();
        other_port.port = 27017;
        let mut vps = local.clone();
        vps.id = "s3".into();
        vps.port = 27015;
        vps.remote = serde_json::from_value(json!({"host": "203.0.113.10", "key": "/k"})).unwrap();
        vps.public_address = Some("surf.example.net".into());
        let all = [local, other_port, vps];
        let here: Vec<std::net::IpAddr> = vec!["192.168.1.20".parse().unwrap()];
        let up = |_: &str| true;
        let no_dns = |_: &str| Vec::new();
        // joined on this computer: by 127.0.0.1, or by its LAN address from the game's server list
        assert_eq!(server_at("127.0.0.1:27016", &all, &here, up, no_dns).as_deref(), Some("s1"));
        assert_eq!(server_at("192.168.1.20:27016", &all, &here, up, no_dns).as_deref(), Some("s1"));
        assert_eq!(server_at("192.168.1.20:27017", &all, &here, up, no_dns).as_deref(), Some("s2"));
        // another computer on the LAN with the same port isn't yours
        assert_eq!(server_at("192.168.1.33:27016", &all, &here, up, no_dns), None);
        // a machine of yours: by its address, its public name, or what that name resolves to
        assert_eq!(server_at("203.0.113.10:27015", &all, &here, up, no_dns).as_deref(), Some("s3"));
        assert_eq!(server_at("surf.example.net:27015", &all, &here, up, no_dns).as_deref(), Some("s3"));
        assert_eq!(server_at("198.51.100.7:27015", &all, &here, up, |n: &str| if n == "surf.example.net" { vec!["198.51.100.7".parse().unwrap()] } else { vec![] }).as_deref(), Some("s3"));
        assert_eq!(server_at("203.0.113.10:27016", &all, &here, up, no_dns), None, "another port there");
        // a friend's server
        assert_eq!(server_at("198.51.100.99:27015", &all, &here, up, no_dns), None);
        assert_eq!(server_at("nonsense", &all, &here, up, no_dns), None);
    }
}
