//! "Keep Loner-Strike running in the menu bar / tray while a Real time career is active"
//! (Settings › Notifications and the Real time setup; off by default). The person's standing rule:
//! nothing runs in the background unless they chose it, so this is never a login item or an
//! autostart: with it on, closing the window hides it instead of quitting, and the app keeps
//! running (Real time's reminders still come) until Quit, from the tray icon's menu or the app's.
//! The icon is only there while the setting is on and a Real time career is open; it shows the
//! next match night (a click opens it), Open Loner-Strike, and Quit.
//!
//! macOS: hidden, the app leaves the Dock (only the menu bar icon stays) and comes back with the
//! window. Linux: needs the AppIndicator library (libayatana-appindicator3); without it there's
//! no icon, `available()` says so and closing the window quits as before.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::menu::{MenuBuilder, MenuItem, MenuItemBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Wry};

const ID: &str = "ls-tray";
/// The next-night item and the page it opens
static NEXT: Mutex<Option<(MenuItem<Wry>, String)>> = Mutex::new(None);
static SOON: AtomicBool = AtomicBool::new(false);

/// Whether this system can show the icon
pub fn available() -> bool {
    #[cfg(target_os = "linux")]
    {
        let mut dirs: Vec<std::path::PathBuf> = ["/usr/lib", "/usr/lib64", "/usr/lib/x86_64-linux-gnu", "/usr/lib/aarch64-linux-gnu", "/lib/x86_64-linux-gnu", "/usr/local/lib"].iter().map(std::path::PathBuf::from).collect();
        // (the AppImage carries its own)
        if let Some(d) = std::env::var_os("APPDIR") {
            dirs.push(std::path::Path::new(&d).join("usr/lib"));
        }
        for v in std::env::var("LD_LIBRARY_PATH").unwrap_or_default().split(':').filter(|s| !s.is_empty()) {
            dirs.push(v.into());
        }
        return dirs.iter().any(|d| ["libayatana-appindicator3.so.1", "libappindicator3.so.1"].iter().any(|f| d.join(f).exists()));
    }
    #[allow(unreachable_code)]
    true
}

/// Whether closing the window hides it (the icon is up) instead of quitting
pub fn keeps_running(app: &AppHandle) -> bool {
    app.tray_by_id(ID).is_some()
}

/// The window back in front (from the icon, a notification, a second start)
pub fn show_main(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Closing the window with the icon up: hidden, the app keeps running
pub fn hide_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
}

/// Look again soon (a setting changed)
pub fn sync_soon() {
    SOON.store(true, Ordering::SeqCst);
}

/// Keeps the icon in step with the setting and the careers (once, with the app)
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let mut waited = 0u32;
        loop {
            std::thread::sleep(Duration::from_secs(2));
            waited += 2;
            if SOON.swap(false, Ordering::SeqCst) || waited >= 30 {
                waited = 0;
                sync(&app);
            }
        }
    });
}

/// "Fri 8:00 PM" for a unix time, in local time
fn when(at: u64) -> String {
    let local = at as i64 + crate::career::pace::offset(at as i64);
    let days = local.div_euclid(86_400);
    let secs = local.rem_euclid(86_400);
    // (1970-01-01 was a Thursday)
    let day = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][((days + 4).rem_euclid(7)) as usize];
    let (h, m) = (secs / 3600, secs % 3600 / 60);
    let (h12, ampm) = match h {
        0 => (12, "AM"),
        1..=11 => (h, "AM"),
        12 => (12, "PM"),
        _ => (h - 12, "PM"),
    };
    format!("{day} {h12}:{m:02} {ampm}")
}

/// The icon's first line and the page it opens
fn next_line() -> (String, String) {
    let next = crate::careernotify::next_nights().into_iter().find(|n| n["realtime"] == true && n["at"].is_u64());
    match next {
        Some(n) => {
            let text = crate::i18n::Msg::new("tray.next", "Next: {{when}} vs {{vs}} ({{map}})").arg("when", when(n["at"].as_u64().unwrap_or(0))).arg("vs", n["vs"].as_str().unwrap_or("")).arg("map", n["map"].as_str().unwrap_or("")).en();
            (text, n["open"].as_str().unwrap_or("career:").to_string())
        }
        None => (crate::i18n::Msg::new("tray.none", "No match night on the clock").en(), "career:".into()),
    }
}

fn sync(app: &AppHandle) {
    let want = crate::careernotify::load().tray && crate::careernotify::realtime_active() && available();
    let have = keeps_running(app);
    if want && !have {
        let h = app.clone();
        let _ = app.run_on_main_thread(move || {
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| build(&h))).is_err() {
                crate::diagnostics::log_error("tray", "couldn't make the tray icon");
            }
        });
    } else if !want && have {
        let h = app.clone();
        let _ = app.run_on_main_thread(move || {
            let _ = h.remove_tray_by_id(ID);
            *NEXT.lock().unwrap_or_else(|e| e.into_inner()) = None;
            // (never left running with no window and no icon)
            if h.get_webview_window("main").is_some_and(|w| !w.is_visible().unwrap_or(true)) {
                show_main(&h);
            }
        });
    } else if have {
        let (text, open) = next_line();
        let mut slot = NEXT.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((item, o)) = slot.as_mut() {
            let _ = item.set_text(&text);
            *o = open;
        }
        if let Some(t) = app.tray_by_id(ID) {
            let _ = t.set_tooltip(Some(format!("Loner-Strike\n{text}")));
        }
    }
}

fn build(app: &AppHandle) {
    if app.tray_by_id(ID).is_some() {
        return;
    }
    let (text, open) = next_line();
    let Ok(next) = MenuItemBuilder::with_id("tray:next", &text).build(app) else { return };
    let Ok(show) = MenuItemBuilder::with_id("tray:open", crate::i18n::Msg::new("tray.open", "Open Loner-Strike").en()).build(app) else { return };
    let Ok(quit) = MenuItemBuilder::with_id("tray:quit", crate::i18n::Msg::new("tray.quit", "Quit Loner-Strike").en()).build(app) else { return };
    let Ok(menu) = MenuBuilder::new(app).item(&next).separator().item(&show).item(&quit).build() else { return };
    let mut b = TrayIconBuilder::with_id(ID).menu(&menu).tooltip(format!("Loner-Strike\n{text}")).on_menu_event(|app, e| match e.id().as_ref() {
        "tray:next" => {
            let open = NEXT.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|(_, o)| o.clone()).unwrap_or_else(|| "career:".into());
            crate::deeplink::hand(&open);
            show_main(app);
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.eval("window.dispatchEvent(new CustomEvent('ls-open'))");
            }
        }
        "tray:open" => show_main(app),
        "tray:quit" => {
            // (the window comes back first, in case the page asks about unsaved work)
            show_main(app);
            crate::quitguard::quit_when_allowed(app, "quit");
        }
        _ => {}
    });
    if let Some(icon) = app.default_window_icon() {
        b = b.icon(icon.clone());
    }
    if b.build(app).is_ok() {
        *NEXT.lock().unwrap_or_else(|e| e.into_inner()) = Some((next, open));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn times_read_like_a_clock() {
        // (whatever the zone, it's a weekday, a 12-hour time and AM or PM)
        let s = super::when(1_765_000_000);
        let parts: Vec<&str> = s.split(' ').collect();
        assert_eq!(parts.len(), 3, "{s}");
        assert!(["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"].contains(&parts[0]));
        assert!(["AM", "PM"].contains(&parts[2]));
        let (h, m) = parts[1].split_once(':').unwrap();
        assert!((1..=12).contains(&h.parse::<u32>().unwrap()) && m.len() == 2);
    }
}
