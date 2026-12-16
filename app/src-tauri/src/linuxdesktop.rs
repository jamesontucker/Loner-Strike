#![cfg_attr(not(target_os = "linux"), allow(dead_code))]
//! The app on a Linux desktop: its window matched to its menu entry, and loner-strike:// links.
//!
//! Window and entry (c13 Arch bench W1): Wayland names a window by its app_id, which GTK takes from
//! the program's name, and the desktop matches it to a menu entry of that name for the icon. The
//! .deb, .rpm and AUR package install Loner-Strike.desktop, so the app calls itself "Loner-Strike"
//! (and the entry's StartupWMClass says the same, for X11). The AppImage installs nothing: its own
//! entry (below) is loner-strike-appimage.desktop, so it calls itself that.
//!
//! Links (A4, U4): a package's entry carries the loner-strike:// scheme itself. Only the AppImage
//! has to register it, in the person's own applications folder, with the person's own programs
//! (update-desktop-database, xdg-mime) run without the AppImage's libraries (sys::host_command).
//! Remove everything takes it away again, with its icon and its line in mimeapps.list. An older
//! version registered the scheme from a package install too (the deep-link plugin's
//! loner-strike-handler.desktop): that file is taken away when a package install starts, and by
//! Remove everything.

use std::path::{Path, PathBuf};

pub const SCHEME_MIME: &str = "x-scheme-handler/loner-strike";
/// The AppImage's own entry (and its window's app_id).
pub const APPIMAGE_ENTRY: &str = "loner-strike-appimage.desktop";
/// What the deep-link plugin named its entry in versions up to c13.
pub const OLD_HANDLER: &str = "loner-strike-handler.desktop";
/// The packages' entry, and the app_id that matches it.
pub const PACKAGE_APP_ID: &str = "Loner-Strike";
/// Marks an entry the app wrote (so only those are ever taken away).
const MARK: &str = "X-Loner-Strike-Entry=true";
const ICON: &[u8] = include_bytes!("../icons/128x128.png");

/// The program name GTK gives the window (Wayland's app_id, X11's WM_CLASS): the entry's name.
pub fn app_id(appimage: bool) -> &'static str {
    if appimage {
        "loner-strike-appimage"
    } else {
        PACKAGE_APP_ID
    }
}

/// Sets the program name before GTK starts (it only takes argv[0] when none is set).
#[cfg(target_os = "linux")]
pub fn set_program_name() {
    extern "C" {
        fn g_set_prgname(name: *const std::os::raw::c_char);
    }
    let name = std::ffi::CString::new(app_id(crate::sys::appimage_dir().is_some())).unwrap_or_default();
    // SAFETY: GLib copies the string; called once, before GTK or any other thread starts.
    unsafe { g_set_prgname(name.as_ptr()) }
}

fn applications_dir() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("applications"))
}

fn icon_path() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("icons/hicolor/128x128/apps/loner-strike-appimage.png"))
}

/// A path for a desktop entry's Exec line: in double quotes, with ", `, $ and \ escaped (the
/// Desktop Entry spec's quoting).
pub fn exec_quote(path: &str) -> String {
    let mut out = String::from("\"");
    for c in path.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

/// The AppImage's entry: not in the menu (the AppImage is started from its file), the app's
/// icon and window name, and the scheme.
pub fn appimage_entry(appimage: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=Loner-Strike\nComment=Solo Counter-Strike with bots that play like people.\nExec={} %u\nIcon=loner-strike-appimage\nTerminal=false\nNoDisplay=true\nStartupWMClass={}\nMimeType={SCHEME_MIME};\nCategories=Game;\n{MARK}\n",
        exec_quote(appimage),
        app_id(true)
    )
}

/// Whether an entry in the person's applications folder is one the app wrote: ours by its mark,
/// or the deep-link plugin's (its file name, and it starts this app).
pub fn ours(file_name: &str, text: &str) -> bool {
    if text.lines().any(|l| l.trim() == MARK) {
        return true;
    }
    file_name == OLD_HANDLER && text.lines().any(|l| l.trim() == format!("MimeType={SCHEME_MIME}") || l.trim() == format!("MimeType={SCHEME_MIME};"))
}

/// mimeapps.list without `entry` as the scheme's handler (None: nothing to change). Other
/// handlers on the same line, and every other line, stay as they are.
pub fn without_handler(text: &str, entry: &str) -> Option<String> {
    let mut changed = false;
    let mut out = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix(SCHEME_MIME).and_then(|r| r.strip_prefix('=')) else {
            out.push(line.to_string());
            continue;
        };
        let kept: Vec<&str> = rest.split(';').filter(|e| !e.is_empty() && *e != entry).collect();
        if kept.len() == rest.split(';').filter(|e| !e.is_empty()).count() {
            out.push(line.to_string());
            continue;
        }
        changed = true;
        if !kept.is_empty() {
            out.push(format!("{SCHEME_MIME}={};", kept.join(";")));
        }
    }
    changed.then(|| {
        let mut s = out.join("\n");
        if text.ends_with('\n') {
            s.push('\n');
        }
        s
    })
}

fn quietly(program: &str, args: &[&str]) {
    let mut c = crate::sys::host_command(program);
    c.args(args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    match c.status() {
        Ok(s) if s.success() => {}
        // (not every desktop has these: the entry alone still works on most)
        Ok(s) => eprintln!("{program} {}: exit {s}", args.join(" ")),
        Err(e) => eprintln!("{program}: {e}"),
    }
}

fn refresh(apps: &Path) {
    quietly("update-desktop-database", &[&apps.to_string_lossy()]);
}

/// Takes `entry` out of mimeapps.list (the person's config folder).
fn forget_default(entry: &str) {
    let Some(path) = dirs::config_dir().map(|d| d.join("mimeapps.list")) else { return };
    if let Some(new) = std::fs::read_to_string(&path).ok().and_then(|t| without_handler(&t, entry)) {
        let _ = crate::sys::write_atomic(&path, new.as_bytes());
    }
}

/// At start: the AppImage registers loner-strike:// (its entry, icon, and the default handler);
/// a package install takes away an entry an older version or an AppImage left that no longer
/// starts anything here. Errors are only printed: links are a convenience.
pub fn register() {
    let Some(apps) = applications_dir() else { return };
    match std::env::var("APPIMAGE").ok().filter(|_| crate::sys::appimage_dir().is_some()) {
        Some(appimage) => {
            let entry = apps.join(APPIMAGE_ENTRY);
            let want = appimage_entry(&appimage);
            if std::fs::read_to_string(&entry).ok().as_deref() != Some(want.as_str()) {
                if let Some(icon) = icon_path() {
                    if let Some(d) = icon.parent() {
                        let _ = std::fs::create_dir_all(d);
                    }
                    let _ = crate::sys::write_atomic(&icon, ICON);
                }
                let _ = std::fs::create_dir_all(&apps);
                if let Err(e) = crate::sys::write_atomic(&entry, want.as_bytes()) {
                    eprintln!("couldn't register loner-strike:// links: {e}");
                    return;
                }
                refresh(&apps);
                quietly("xdg-mime", &["default", APPIMAGE_ENTRY, SCHEME_MIME]);
            }
            // (the deep-link plugin's entry from before: this one replaces it)
            take_away(&apps, OLD_HANDLER);
        }
        None => {
            // a package: its own entry has the scheme; per-person ones are leftovers
            let mut gone = take_away(&apps, OLD_HANDLER);
            let stale = std::fs::read_to_string(apps.join(APPIMAGE_ENTRY)).ok().and_then(|t| exec_target(&t)).is_some_and(|p| !Path::new(&p).is_file());
            if stale {
                gone |= take_away(&apps, APPIMAGE_ENTRY);
            }
            if gone {
                refresh(&apps);
            }
        }
    }
}

/// The program an entry's Exec line starts (its first word, unquoted).
pub fn exec_target(text: &str) -> Option<String> {
    let exec = text.lines().find_map(|l| l.strip_prefix("Exec="))?.trim();
    if let Some(rest) = exec.strip_prefix('"') {
        let mut out = String::new();
        let mut chars = rest.chars();
        while let Some(c) = chars.next() {
            match c {
                '\\' => out.extend(chars.next()),
                '"' => return Some(out),
                c => out.push(c),
            }
        }
        None
    } else {
        exec.split_whitespace().next().map(String::from)
    }
}

/// Removes `name` from the applications folder if the app wrote it, and forgets it as the
/// scheme's handler. Whether it was there.
fn take_away(apps: &Path, name: &str) -> bool {
    let path = apps.join(name);
    let Ok(text) = std::fs::read_to_string(&path) else { return false };
    if !ours(name, &text) {
        return false;
    }
    forget_default(name);
    std::fs::remove_file(&path).is_ok()
}

/// Remove everything: the app's entries, the AppImage's icon, and their lines in mimeapps.list.
pub fn unregister() {
    let Some(apps) = applications_dir() else { return };
    let mut gone = false;
    for name in [APPIMAGE_ENTRY, OLD_HANDLER] {
        gone |= take_away(&apps, name);
    }
    if let Some(icon) = icon_path() {
        let _ = std::fs::remove_file(icon);
    }
    if gone {
        refresh(&apps);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_names_match_the_entries() {
        // the packages' entry is Loner-Strike.desktop (tauri.conf productName), the AppImage's its own
        assert_eq!(format!("{}.desktop", app_id(false)), "Loner-Strike.desktop");
        assert_eq!(format!("{}.desktop", app_id(true)), APPIMAGE_ENTRY);
        let template = include_str!("../linux/loner-strike.desktop");
        assert!(template.contains(&format!("StartupWMClass={PACKAGE_APP_ID}\n")), "{template}");
        assert!(template.contains("Exec={{exec}} %u") && template.contains(&format!("MimeType={SCHEME_MIME};")));
        let e = appimage_entry("/home/p/Apps/Loner Strike $1.AppImage");
        assert!(e.contains("Exec=\"/home/p/Apps/Loner Strike \\$1.AppImage\" %u\n"), "{e}");
        assert!(e.contains("StartupWMClass=loner-strike-appimage\n") && e.contains("NoDisplay=true") && e.contains("Icon=loner-strike-appimage\n"));
        assert_eq!(exec_target(&e).as_deref(), Some("/home/p/Apps/Loner Strike $1.AppImage"));
        assert_eq!(exec_target("Exec=/usr/bin/loner-strike %u\n").as_deref(), Some("/usr/bin/loner-strike"));
    }

    #[test]
    fn only_the_apps_own_entries_are_taken_away() {
        assert!(ours(APPIMAGE_ENTRY, &appimage_entry("/a.AppImage")));
        // the deep-link plugin's, from before (c13's Arch bench left this after an uninstall)
        let old = "[Desktop Entry]\nType=Application\nName=Loner-Strike\nExec=\"/usr/bin/loner-strike\" %u\nTerminal=false\nMimeType=x-scheme-handler/loner-strike\nNoDisplay=true\n";
        assert!(ours(OLD_HANDLER, old));
        // a file of that name that isn't a loner-strike:// handler, or someone's own entry
        assert!(!ours(OLD_HANDLER, "[Desktop Entry]\nName=Something\nMimeType=text/plain\n"));
        assert!(!ours("my-loner.desktop", old));
    }

    #[test]
    fn mimeapps_loses_only_our_handler() {
        let text = "[Default Applications]\nx-scheme-handler/loner-strike=loner-strike-handler.desktop;\ntext/html=firefox.desktop\n\n[Added Associations]\nx-scheme-handler/loner-strike=other.desktop;loner-strike-handler.desktop;\n";
        let new = without_handler(text, OLD_HANDLER).unwrap();
        assert_eq!(new, "[Default Applications]\ntext/html=firefox.desktop\n\n[Added Associations]\nx-scheme-handler/loner-strike=other.desktop;\n");
        assert_eq!(without_handler(&new, OLD_HANDLER), None);
        assert_eq!(without_handler("x-scheme-handler/loner-strike=other.desktop;\n", APPIMAGE_ENTRY), None);
    }
}
