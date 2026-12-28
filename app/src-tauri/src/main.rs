// Loner-Strike desktop app: a window showing the control panel, served by a
// small local web server (which phones on the same Wi-Fi can use too).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod admins;
mod adopt; // 2.0: taking over Loner-Strike servers already running on a Linux machine
mod app_api;
mod gamecrash; // 2.0.1: your game's crashes and freezes in Play and Join, for Copy diagnostics
mod gamevideo; // 2.0.1: the game's resolution (Video and HUD), and Play's borderless window around it
mod linuxdesktop; // the app on a Linux desktop: its menu entry, its window name, loner-strike:// links
mod botfriends; // 2.0.0: bot friends (docs/notes/BotFriends.md)
mod botvoice; // 2.0.0: bots talk on the game's voice chat in invented voices (the pack, live lines)
mod botmemory; // 2.0.0: what bots remember about you (memory step 1; the What bots remember page)
mod modetables; // 2.0: the Rules page's tables (Zombie Plague classes and item costs, SuperHero heroes, BR loot)
mod savedbases; // 2.0: Base Builder bases saved in Play, on your hosted servers ("Bring my saved bases")
mod career; // 2.0.0: Career mode (run a CS clan; its nights are real matches)
mod connect;
#[cfg(test)]
mod devupdates; // the integration harness's app API over a test game (serve_updates_dev)
mod archive;
mod caps; // [Caps]
mod backup;
mod creations; // what people make in the studios, in a backup
mod browser;
mod chatwords; // the host's own words for chat commands
mod community;
mod consolehints;
mod control;
mod content;
mod crashes; // MCP: crash tracking for the player's servers
mod deeplink; // P5: loner-strike:// links (Open in Loner-Strike on the website)
mod localdata; // MCP: big folders in Local AppData on Windows, moved once from Roaming
mod roles; // MCP: community roles, the host's side (claim, /link relay, supporters, moderator invites)
mod hamguard; // MCP: the fixed Ham Sandwich kept in place before Play and local starts
mod procmatch; // MCP: a leftover process is ended only if it's still the one the app started
mod diagnostics;
mod downloads; // 2.0 onboarding: every model download, resumable and pausable, held while the disk is short
mod features; // 2.0 onboarding: setup's chooser and Settings › Downloads & features
mod aispecs; // C13: what each AI feature needs, and what this computer gets
mod compat; // W2: format versions across 1.x (docs/notes/Compat.md)
mod extras;
mod fastdl; // W2: fast downloads from Loner-Strike's mirror (dl.lonerstrike.com/fastdl/<server>)
mod game;
mod gamelimits; // what the app does in a Linux server's folder, with the game's own limits
mod gamesecrets; // secret files in game folders, under names the engine never serves
mod datafile; // F7: one sanitizer for every value written into the plugins' data files
mod gamebin; // the game's binaries by system: .dll (Windows game, CrossOver too) or .so (native Linux game)
mod gamebanana;
mod hltv;
mod i18n; // messages the panel can translate (docs/TRANSLATING.md)
mod lanaddr; // this computer's LAN address, for friends joining a server here (every OS)
mod lists;
mod maps;
mod zm_escape;
mod mcp;
mod mapcopy;
mod modevote;
mod notify;
mod careernotify; // Career's desktop notifications (career/alerts.rs decides which)
mod notifyperm; // whether the system lets the app notify (macOS asks)
mod tray; // keep running in the tray / menu bar while a Real time career is on (opt-in)
mod orders; // the order model: comes with voice commands and AI Conversation
mod overlay; // 2.0.0: the app over the game, our own always-on-top window
mod panel_api;
mod playvoice; // voice commands to bots from the host's microphone in Play
mod pluginpack;
mod plugins;
mod prefs;
mod deck; // 2.0.0: the Steam Deck and Game Mode (Steam's keyboard for text boxes)
mod quitguard; // 1.2: asks before quitting with unsaved work in a tool
mod rcon;
mod remote;
mod reunion; // Reunion on our dedicated servers (ReHLDS): other clients, under VALVE_ IDs
mod scrim;
mod server;
mod navs;
mod goldsrc;
mod hlmodels;
mod hostwatch; // when a game counts as hosting for the helpers that run with it (from its start; a blip isn't an end)
pub mod editor;
mod tools;
mod navpack;
mod servercontent;
mod botsprays;
mod servers;
mod webstatus;
mod uninstall; // the Windows uninstaller's cleanup: the game put back, the firewall rules removed
mod winfirewall; // Windows' firewall rule for the servers the player hosts
mod welcome;
mod setup;
mod setup_api;
mod sharing;
#[cfg(test)]
mod shippedgz; // (build.rs gzips with it; its tests check the Linux bundle: B2)
mod share; // share cards: pictures of matches, plays, Career moments and creations to post
mod smartchat;
mod practice; // 2.0.0: Play > Practice (drills, lineups, sessions, Career off-nights)
mod playcoach; // 2.0.0: Play > Match reviews (the coach after a Quick play game)
mod saved;
mod safety;
mod sounds;
mod steam;
mod sys;
mod updateswap; // a server's update: prepared in a copy, then swapped in (or put back)
mod voice;

use std::sync::{Arc, Mutex, OnceLock, RwLock};
use tauri::{WebviewUrl, WebviewWindowBuilder};

const PORT: u16 = 8027;

fn main() {
    // `loner-strike --uninstall-cleanup [--keep-game | --firewall]`: the Windows uninstaller's, no window (uninstall.rs)
    if let Some(what) = uninstall::wanted() {
        std::process::exit(uninstall::run(what));
    }
    // `loner-strike --mcp-stdio`: the AI agents bridge only (mcp/stdio.rs), no window
    if mcp::stdio::wanted() {
        return mcp::stdio::run();
    }

    // Linux: a Wayland desktop runs the app through XWayland, so the overlay can stay over the game
    // and take the focus (linuxdesktop.rs; first: it sets GDK_BACKEND before anything starts)
    #[cfg(target_os = "linux")]
    linuxdesktop::use_xwayland();
    // Linux: the window's name matches its menu entry, for its icon on Wayland (linuxdesktop.rs)
    #[cfg(target_os = "linux")]
    linuxdesktop::set_program_name();
    // Windows: crashed servers exit at once instead of waiting behind a dialog (sys.rs)
    sys::quiet_crash_dialogs();
    // and a server kept running after it closes doesn't hold on to the app's output (sys.rs)
    sys::keep_std_handles();
    // Windows: the big folders move from Roaming to Local AppData once (localdata.rs)
    localdata::start();

    // Bind before opening the window so the page never loads too early.
    // If the Python panel already has 8027, take any free port.
    let listener = std::net::TcpListener::bind(("127.0.0.1", PORT))
        .or_else(|_| std::net::TcpListener::bind(("127.0.0.1", 0)))
        .expect("couldn't open a local port");
    let port = listener.local_addr().unwrap().port();
    let settings = app_api::load_settings();
    // the player's own game (servers are reached per request, see server::with_target)
    let game = servers::game_for("local", || app_api::pick_game(&settings));
    let state = Arc::new(server::AppState {
        current: RwLock::new(None),
        hosts: RwLock::new(vec![format!("127.0.0.1:{port}"), format!("localhost:{port}")]),
        lan_hosts: RwLock::new(Vec::new()),
        token: RwLock::new(settings.token.clone()),
        app: OnceLock::new(),
        phone: Mutex::new(app_api::Phone::default()),
    });
    state.set_game(game);
    let state_at_exit = state.clone();

    tauri::Builder::default()
        // one copy at a time (on Windows a second double-click would start another, with
        // its own background work and port): opening it again brings the window forward
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // (also from the tray: hidden, the window comes back)
            tray::show_main(app);
        }))
        // P5: loner-strike:// links (after single-instance, which hands a second launch's link here)
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        // the window opens where and how big it was last time (but not shown by the plugin: the
        // app shows it once the page is up, see show_when_loaded)
        .plugin(tauri_plugin_window_state::Builder::default().with_state_flags(tauri_plugin_window_state::StateFlags::all() & !tauri_plugin_window_state::StateFlags::VISIBLE).with_denylist(&[overlay::LABEL]).build())
        .plugin(tauri_plugin_notification::init())
        .on_menu_event(|app, event| menu_clicked(app, event.id().as_ref()))
        // 1.2: closing the window with unsaved work in a tool asks first (quitguard.rs)
        .on_window_event(|window, event| {
            use tauri::Manager;
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                // keep running in the tray (the person's choice, Settings › Notifications): the
                // window hides, the app goes on until Quit
                if window.label() == "main" && !quitguard::leaving() && tray::keeps_running(window.app_handle()) {
                    api.prevent_close();
                    tray::hide_main(window.app_handle());
                    return;
                }
                if window.label() == "main" && !quitguard::leaving() {
                    api.prevent_close();
                    quitguard::quit_when_allowed(window.app_handle(), "close");
                }
            }
        })
        .setup(move |app| {
            let _ = state.app.set(app.handle().clone());
            deep_links(app);
            tauri::async_runtime::spawn(server::serve(state.clone(), listener));
            // friends helping run a shared server reach this app here (control/)
            control::listen(&state);
            // and the ones running on Linux servers kept at this app's version
            control::refresh_agents(&state);
            if settings.phone {
                app_api::start_phone(&state);
            }
            if !settings.manual_updates {
                tauri::async_runtime::spawn(check_for_update(app.handle().clone()));
            }
            connect::renew_loop();
            // dedicated servers' daily restarts (Server extras, Schedule)
            servers::schedule_restarts();
            // bans for a set time, put back after restarts, updates and crashes (admins.rs)
            admins::keep_timed_bans(state.clone());
            servers::sync_loop();
            // P5 (QA4-F F5): servers made before 1.0 get the panel's RCON password file
            servers::migrate_panel_rcon();
            // a server's update the app was closed in the middle of: settled, and started again
            setup_api::settle_at_open();
            // voice for servers kept running while the app was closed
            servers::resume_voice();
            // MCP: community roles: the /link relay and supporters for claimed servers here
            roles::start();
            // servers' Loner-Strike updates, once nobody is playing
            setup_api::auto_update_loop(state.clone());
            // Linux servers' bans, admins and settings kept here too, once a day
            backup::auto_backup_loop(state.clone());
            // ready-made bot navigation for the maps this computer's game has (navpack.rs)
            navpack::start_loop();
            // radars for maps that have none, a while after the start, gently (tools/autoradar.rs)
            tools::autoradar::start(state.clone());
            // model downloads a feature wants that didn't finish: started again while the app is open (downloads.rs)
            downloads::watch(features::restart);
            notify::watch(app.handle().clone(), state.clone());
            // a mode switched in game on a server here: its rotation's maps it lacks, from your game (mapcopy.rs)
            mapcopy::watch_modes(state.clone());
            // Career's notifications, and the tray icon while a Real time career wants it
            careernotify::watch(app.handle().clone());
            tray::start(app.handle().clone());
            // crash alerts to Discord, for servers that asked for them
            crashes::watch();
            // this run of the app, for Career's crash check (a run that never closed cleanly: the
            // app crashed, or the computer went down, during a night)
            career::crash::app_started();
            // where the fixed Ham Sandwich is, for putting it back before Play and local starts
            if let Some(res) = tauri::Manager::path(app).resolve("catalog", tauri::path::BaseDirectory::Resource).ok().and_then(|p| p.parent().map(std::path::Path::to_path_buf)) {
                botvoice::pack::init(res.clone());
                hamguard::init(res);
            }
            // a clip the app was quit in the middle of making: the game's settings put back
            tools::clip::tidy_at_start();
            // AI Conversation's llama-server: only while it's on and a game is hosted here
            smartchat::watch(state.clone());
            orders::watch(state.clone());
            // bot voices: the pack into hosted games, and live lines' ls-tts while it's wanted
            botvoice::live::watch(state.clone());
            botvoice::linux::watch();
            // Play voice: the host's microphone, only while it's on and the game hosts a map
            playvoice::watch(state.clone());
            // voice commands on the servers here: one whose ls-voice ended by itself is started again
            voice::watch();
            // the overlay, asked for from inside the game (say /overlay, or a key bound to ls_overlay)
            overlay::watch(state.clone());
            // AI agents (MCP), if turned on in Settings
            mcp::start(&state);
            #[cfg(target_os = "macos")]
            app.set_menu(mac_menu(app.handle())?)?;
            // LONER_UI_URL points the window at the React dev server while working on the UI
            let dev_ui = std::env::var("LONER_UI_URL").ok();
            let url: tauri::Url = dev_ui.clone().unwrap_or_else(|| format!("http://127.0.0.1:{port}/")).parse().unwrap();
            // (2.0) this run's key for the local listener: the window starts at the sign-in address,
            // which keeps it as a cookie and goes on to the page (server.rs LOCAL_KEY). A dev UI on
            // another port isn't asked for one.
            let window_url: tauri::Url = if dev_ui.is_none() {
                let key = control::random_hex(16);
                server::set_local_key(key.clone());
                format!("http://127.0.0.1:{port}{}?k={key}", server::SIGNIN).parse().unwrap()
            } else {
                url.clone()
            };
            // a little roomier than before, but never taller or wider than the screen
            // (a 13" laptop is about 900 points tall, menu bar and Dock included)
            let (mut w, mut h) = (1320.0, 980.0);
            // a small screen (the Steam Deck's 1280 x 800, its taskbar and the title bar take
            // the rest): the window opens maximized, which the desktop fits between its panels
            let mut small = false;
            // the smallest the window may be: never more than the screen (a Deck's desktop scaled
            // to 125% is 1024 x 640 points, under the usual 820 x 600 once its taskbar is counted)
            let (mut min_w, mut min_h) = (820.0, 600.0);
            if let Ok(Some(m)) = app.primary_monitor() {
                let screen = m.size().to_logical::<f64>(m.scale_factor());
                let work = m.work_area().size.to_logical::<f64>(m.scale_factor());
                (w, h, small) = window_size((screen.width, screen.height), (work.width, work.height));
                (min_w, min_h) = (f64::min(min_w, w), f64::min(min_h, h));
            }
            // P5: the map editor's "Open in its own window" panels: window.open("") from the
            // app's page gets a real window sharing the page (so it can draw the panel into it);
            // anything else asked of window.open is refused here (outside links go through
            // /api/app/open-url to the browser).
            let handle = app.handle().clone();
            let next_panel = std::sync::atomic::AtomicU32::new(1);
            let start_url = window_url.clone();
            let _ = overlay::BASE.set(url.to_string());
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(window_url))
                .on_new_window(move |url, features| {
                    if url.as_str() != "about:blank" {
                        return tauri::webview::NewWindowResponse::Deny;
                    }
                    let label = format!("panel-{}", next_panel.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
                    let Ok(blank) = "about:blank".parse() else { return tauri::webview::NewWindowResponse::Deny };
                    // (P5: the page's own drag and drop, as in the main window)
                    match WebviewWindowBuilder::new(&handle, label, WebviewUrl::External(blank)).window_features(features).title("Loner-Strike").min_inner_size(260.0, 200.0).disable_drag_drop_handler().enable_clipboard_access().build() {
                        Ok(window) => tauri::webview::NewWindowResponse::Create { window },
                        Err(_) => tauri::webview::NewWindowResponse::Deny,
                    }
                })
                .title("Loner-Strike")
                // P5: Tauri's own file-drop handling swallows the page's HTML drag and drop (on
                // Windows always, on a Mac too): the editor drags prefabs, components, models,
                // sprites, sounds and textures onto the map, and nothing in the app takes files
                // dropped from the desktop
                .disable_drag_drop_handler()
                // (Windows: WebView2 asks the person before a page reads the clipboard; the editor
                // and the Studio paste .map text and nodes from other programs)
                .enable_clipboard_access()
                .inner_size(w, h)
                .min_inner_size(min_w, min_h) // the sidebar scrolls when it doesn't fit
                .center()
                // 1.0.3: made hidden, in the app's own color, and shown once the page is up. Shown
                // at once, the window was resized (last size, then fit_on_screen) while WebView2
                // was still starting, and on Windows the page could stay a white square on black
                // until a restart (a tester, after updating)
                .visible(false)
                .background_color(tauri::window::Color(0x3e, 0x46, 0x37, 0xff))
                .on_page_load(move |w, p| {
                    if p.event() == tauri::webview::PageLoadEvent::Started {
                        quitguard::page_loading();
                    }
                    if p.event() == tauri::webview::PageLoadEvent::Finished {
                        PAGE_LOADED.store(true, std::sync::atomic::Ordering::SeqCst);
                        let _ = w.show();
                        // (a small screen: maximized once it's shown, the first time only (a page
                        // reload doesn't undo the person's own size); the Deck's desktop ignores
                        // maximizing a window that's still hidden)
                        if small && !MAXIMIZED.swap(true, std::sync::atomic::Ordering::SeqCst) {
                            let _ = w.maximize();
                        }
                        let _ = w.set_focus();
                    }
                })
                .build()?;
            fit_on_screen(&window);
            show_when_loaded(window, start_url, small);
            Ok(())
        })
        .build(context())
        .expect("Loner-Strike couldn't start")
        .run(move |app, event| {
            // 1.2: a quit by the person from outside the window (the Dock's Quit, the system's
            // Cmd+Q, the last window going) asks about unsaved work first (quitguard.rs). Only
            // those (code None): the app's own exits and restarts carry a code and have asked
            // already, and a restart from another thread waits on its exit, so holding it would
            // hang. Once the page agrees, quit_when_allowed exits with a code: no loop.
            if let tauri::RunEvent::ExitRequested { code: None, api, .. } = &event {
                if !quitguard::leaving() {
                    api.prevent_exit();
                    quitguard::quit_when_allowed(app, "quit");
                    return;
                }
            }
            // stop dedicated servers and close the router port when the app quits
            if let tauri::RunEvent::Exit = event {
                smartchat::shutdown(&state_at_exit);
                orders::shutdown(&state_at_exit);
                botvoice::live::shutdown(&state_at_exit);
                playvoice::stop_all();
                // except the ones set to keep running (each server's own setting)
                servers::stop_on_exit();
                if connect::DIRECT.lock().map(|d| d.on).unwrap_or(false) {
                    connect::close_direct();
                }
                // shared control's router forwarding too
                control::shutdown();
                // (the app closed cleanly: Career's crash check doesn't blame it)
                career::crash::app_exiting();
            }
        });
}

/// The app's Tauri context (tauri.conf.json, the icons): the app's, and careernotify's test window's
fn context() -> tauri::Context<tauri::Wry> {
    tauri::generate_context!()
}

/// The main window's page has finished loading at least once.
static PAGE_LOADED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The main window was maximized once for a small screen (main's setup)
static MAXIMIZED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The main window's first size, in points, from the screen's and its work area's (the screen
/// without panels, docks and menu bars): 1320 x 980 at most, never bigger than the screen
/// with some room around it, nor than the work area less a title bar; and whether it's a
/// small screen (under 900 points tall, like the Steam Deck's 1280 x 800), which opens it maximized.
fn window_size(screen: (f64, f64), work: (f64, f64)) -> (f64, f64, bool) {
    let mut w = f64::min(1320.0, screen.0 - 40.0);
    let mut h = f64::min(980.0, screen.1 - 60.0);
    if work.0 >= 320.0 && work.1 >= 240.0 {
        w = f64::min(w, work.0);
        h = f64::min(h, work.1 - 30.0);
    }
    (w.max(320.0), h.max(240.0), screen.1 < 900.0)
}

pub fn page_loaded() -> bool {
    PAGE_LOADED.load(std::sync::atomic::Ordering::SeqCst)
}

/// The window shows when its page has loaded (on_page_load), else after 2 s anyway (a dark window
/// beats none: people start the app again); a page still not loaded after 8 s is reloaded, once
/// (a WebView2 start that hung, or security software holding it up: Microsoft's WebView2 notes).
fn show_when_loaded(window: tauri::WebviewWindow, url: tauri::Url, small: bool) {
    use std::sync::atomic::Ordering;
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(2));
        if !PAGE_LOADED.load(Ordering::SeqCst) {
            let _ = window.show();
            // (shown early on a small screen: maximized here, as the page's own show would)
            if small && !MAXIMIZED.swap(true, Ordering::SeqCst) {
                let _ = window.maximize();
            }
            let _ = window.set_focus();
        }
        std::thread::sleep(std::time::Duration::from_secs(6));
        if !PAGE_LOADED.load(Ordering::SeqCst) {
            crate::diagnostics::log_error("app start", "the page hadn't loaded 8 seconds after starting: loading it again");
            // (navigating, not reload(): with no page loaded yet there's nothing to reload; and
            // a new address, since the same one still loading is ignored)
            let mut again = url;
            again.query_pairs_mut().append_pair("retry", "1");
            let _ = window.navigate(again);
        }
    });
}

/// The window comes back where and how big it was last time, which may be on a bigger
/// monitor than this one (a laptop away from its desk): too big for the screen it's on,
/// or mostly off it, it's made to fit and centred.
fn fit_on_screen(window: &tauri::WebviewWindow) {
    let Ok(Some(m)) = window.current_monitor().or_else(|_| window.primary_monitor()) else { return };
    let (Ok(pos), Ok(size)) = (window.outer_position(), window.outer_size()) else { return };
    let (area, scale) = (m.work_area(), m.scale_factor());
    let (ax, ay, aw, ah) = (area.position.x, area.position.y, area.size.width as i32, area.size.height as i32);
    let (w, h) = (size.width as i32, size.height as i32);
    let too_big = w > aw || h > ah;
    // less than half of it on this screen
    let seen_w = (pos.x + w).min(ax + aw) - pos.x.max(ax);
    let seen_h = (pos.y + h).min(ay + ah) - pos.y.max(ay);
    let off = seen_w < w / 2 || seen_h < h / 2 || pos.y < ay;
    if !too_big && !off {
        return;
    }
    if too_big {
        // a little room around it, never under the minimum
        let fit = tauri::PhysicalSize::new(w.min(aw - (40.0 * scale) as i32).max(1) as u32, h.min(ah - (40.0 * scale) as i32).max(1) as u32);
        let _ = window.set_size(tauri::Size::Physical(fit));
    }
    let _ = window.center();
}

/// On Windows the updater ends the app itself to run the installer, so the usual clean-up on
/// quitting never runs: the same, first.
pub fn before_update_exit() {
    playvoice::stop_all();
    servers::stop_on_exit();
    if connect::DIRECT.lock().map(|d| d.on).unwrap_or(false) {
        connect::close_direct();
    }
    control::shutdown();
}

/// Looks for a newer release on GitHub and offers to install it.
/// Updates are signed; the updater refuses anything not signed with Loner-Strike's key.
async fn check_for_update(app: tauri::AppHandle) {
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
    use tauri_plugin_updater::UpdaterExt;

    let Ok(updater) = app.updater_builder().on_before_exit(before_update_exit).build() else { return };
    // (answered, with or without an update: Settings says when it last looked, B11)
    let answer = app_api::update_answer(updater.check().await);
    if answer.is_some() {
        use tauri::Manager;
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.eval("window.dispatchEvent(new CustomEvent('ls-app-changed'))");
        }
    }
    let Some(Some(update)) = answer else { return };
    // the app shows it too (a line at the top and Settings), so "Later" isn't the last word on it
    *app_api::PENDING.lock().unwrap() = Some(update.clone());
    {
        use tauri::Manager;
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.eval("window.dispatchEvent(new CustomEvent('ls-app-changed'))");
        }
    }
    // (the same rule as Settings' Install: never in the middle of a setup or a restore, which
    // the exit would cut off)
    let busy = || crate::setup::current().state == "running" || crate::backup::restoring_any();
    if busy() {
        return;
    }
    // 1.2: asked in the page, in the player's language, once it's up (App.tsx AppUpdateBar;
    // its Install asks about unsaved work in a tool first). The dialog below is for a page
    // that never loaded.
    for _ in 0..60 {
        if page_loaded() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }
    if page_loaded() {
        use tauri::Manager;
        let safe = |v: &str| v.chars().filter(|c| c.is_ascii_alphanumeric() || ".+-".contains(*c)).collect::<String>();
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.eval(&format!(
                "window.dispatchEvent(new CustomEvent('ls-update-offer', {{ detail: {{ version: '{}', current: '{}' }} }}))",
                safe(&update.version),
                safe(&update.current_version)
            ));
            return;
        }
    }
    let install = app
        .dialog()
        .message(format!(
            "Loner-Strike {} is out (you have {}). Install it now? The app restarts when it's done.",
            update.version, update.current_version
        ))
        .title("Update available")
        .buttons(MessageDialogButtons::OkCancelCustom("Install".into(), "Later".into()))
        .blocking_show();
    if install && busy() {
        app.dialog().message("Something is being set up or restored. Update from Settings once it's finished.").title("Update later").blocking_show();
        return;
    }
    // 1.2: unsaved work in a tool: Save / Don't save / Cancel first (Cancel: install it later
    // from Settings; the update stays offered there)
    if install && !quitguard::page_allows(&app, "update").await {
        return;
    }
    // (the download takes a while: what's edited meanwhile is asked about again before the restart)
    quitguard::stay();
    if install {
        match app_api::install_update(&app, &update).await {
            app_api::Update::Installed => app.restart(),
            app_api::Update::Busy => {
                app.dialog().message("Something is being set up or restored. Update from Settings once it's finished.").title("Update later").blocking_show();
            }
            app_api::Update::Later | app_api::Update::Failed(_) => {}
        }
    }
    quitguard::stay();
}

/// The macOS menu bar: the usual app, Edit and Window menus, plus the panel's sections.
#[cfg(target_os = "macos")]
fn mac_menu(app: &tauri::AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{AboutMetadata, MenuBuilder, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder};
    let about = AboutMetadata {
        name: Some("Loner-Strike".into()),
        version: Some(app.package_info().version.to_string()),
        comments: Some("Play Counter-Strike like it's 2004, alone or with the friends you don't have.".into()),
        website: Some("https://lonerstrike.com".into()),
        website_label: Some("lonerstrike.com".into()),
        ..Default::default()
    };
    let app_menu = SubmenuBuilder::new(app, "Loner-Strike")
        .item(&PredefinedMenuItem::about(app, Some("About Loner-Strike"), Some(about))?)
        .item(&MenuItemBuilder::with_id("updates", "Check for Updates…").build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("section:settings", "Settings…").accelerator("CmdOrCtrl+,").build(app)?)
        .separator()
        .services()
        .separator()
        .hide()
        .hide_others()
        .show_all()
        .separator()
        // 1.2: the app's own Quit, so unsaved work in a tool is asked about first (quitguard.rs)
        .item(&MenuItemBuilder::with_id("app:quit", "Quit Loner-Strike").accelerator("CmdOrCtrl+Q").build(app)?)
        .build()?;
    let edit = SubmenuBuilder::new(app, "Edit").undo().redo().separator().cut().copy().paste().select_all().build()?;
    // 2.0: ⌘1-⌘6 open the six hubs (each on its last page), the same as the keys in the window
    // (App.tsx, hubs.ts), then every page under its hub
    let hubs = [("career", "Career"), ("play", "Play"), ("host", "Host"), ("create", "Create"), ("library", "Library"), ("community", "Community")];
    let mut view = SubmenuBuilder::new(app, "Go");
    for (n, (id, label)) in hubs.iter().enumerate() {
        view = view.item(&MenuItemBuilder::with_id(format!("hub:{id}"), *label).accelerator(format!("CmdOrCtrl+{}", n + 1)).build(app)?);
    }
    let pages: [&[(&str, &str)]; 3] = [
        &[("play", "Quick play"), ("practice", "Practice"), ("reviews", "Match reviews"), ("bots", "Bots"), ("memory", "Bot memory"), ("match", "Rules"), ("fun", "Effects"), ("addons", "Add-ons"), ("extras", "Rotation & extras"), ("players", "Players"), ("friends", "Play with friends"), ("browser", "Find servers")],
        &[("servers", "Servers"), ("yourgame", "Your game"), ("moderation", "Moderation"), ("stats", "Stats"), ("admins", "Admins"), ("welcome", "Welcome page")],
        &[("maps", "Maps"), ("mods", "Mods"), ("skins", "Skins & models"), ("sounds", "Sounds"), ("more", "Get maps & more")],
    ];
    for group in pages {
        view = view.separator();
        for (id, label) in group {
            view = view.item(&MenuItemBuilder::with_id(format!("section:{id}"), *label).build(app)?);
        }
    }
    let view = view.build()?;
    let window = SubmenuBuilder::new(app, "Window").minimize().maximize().separator().fullscreen().separator().close_window().build()?;
    let help = SubmenuBuilder::new(app, "Help")
        .item(&MenuItemBuilder::with_id("link:site", "Loner-Strike website").build(app)?)
        .item(&MenuItemBuilder::with_id("link:discord", "Loner-Strike Discord").build(app)?)
        .item(&MenuItemBuilder::with_id("link:github", "Loner-Strike on GitHub").build(app)?)
        .build()?;
    MenuBuilder::new(app).items(&[&app_menu, &edit, &view, &window, &help]).build()
}

/// P5: loner-strike:// links: the scheme registered where the app needs to do it itself
/// (Windows, and Linux for the AppImage, which has no installed .desktop file; macOS reads it
/// from the bundle's Info.plist, the .deb from its own .desktop file), the link that started the app and
/// the ones that come while it runs. Each is checked (deeplink.rs), kept for the page, and the
/// page nudged to ask for it (it also asks when it loads).
fn deep_links(app: &tauri::App) {
    use tauri::Manager;
    use tauri_plugin_deep_link::DeepLinkExt;
    #[cfg(windows)]
    if let Err(e) = app.deep_link().register_all() {
        eprintln!("couldn't register {}:// links: {e}", deeplink::SCHEME);
    }
    // (Linux: only the AppImage registers, with the computer's own programs: linuxdesktop.rs)
    #[cfg(target_os = "linux")]
    std::thread::spawn(linuxdesktop::register);
    let nudge = |h: &tauri::AppHandle, links: Vec<String>| {
        if deeplink::open(&links) {
            // (hidden in the tray: back first; a Career notification's link lands here too)
            tray::show_main(h);
            if let Some(w) = h.get_webview_window("main") {
                let _ = w.eval("window.dispatchEvent(new CustomEvent('ls-open'))");
            }
        }
    };
    if let Ok(Some(urls)) = app.deep_link().get_current() {
        nudge(app.handle(), urls.iter().map(|u| u.to_string()).collect());
    }
    let h = app.handle().clone();
    app.deep_link().on_open_url(move |event| nudge(&h, event.urls().iter().map(|u| u.to_string()).collect()));
}

/// A menu item for the page: it listens for "ls-menu" (hub:<id>, section:<id>, updates).
fn menu_clicked(app: &tauri::AppHandle, id: &str) {
    use tauri::Manager;
    // the Help menu's links, opened in the browser
    let link = match id {
        "link:site" => Some("https://lonerstrike.com"),
        "link:discord" => Some("https://discord.gg/K9eBHVVwZE"),
        "link:github" => Some("https://github.com/jamesontucker/Loner-Strike"),
        _ => None,
    };
    if id == "app:quit" {
        quitguard::quit_when_allowed(app, "quit");
        return;
    }
    if let Some(url) = link {
        #[cfg(target_os = "macos")]
        let _ = crate::sys::host_command("open").arg(url).spawn().map(crate::sys::reap);
        let _ = url;
        return;
    }
    if !(id == "updates" || id.starts_with("section:") || id.starts_with("hub:")) || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == ':') {
        return;
    }
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.eval(&format!("window.dispatchEvent(new CustomEvent('ls-menu', {{ detail: '{id}' }}))"));
    }
}

#[cfg(test)]
mod window_tests {
    use super::window_size;

    #[test]
    fn the_first_window_fits_small_screens() {
        // a big monitor: the usual size, not maximized
        assert_eq!(window_size((2560.0, 1440.0), (2560.0, 1400.0)), (1320.0, 980.0, false));
        // the Steam Deck's desktop at 100% (KDE's taskbar 44 high): fits, and opens maximized
        let (w, h, small) = window_size((1280.0, 800.0), (1280.0, 756.0));
        assert!(w <= 1280.0 && h <= 756.0 - 30.0 && small, "{w} x {h}");
        // the Deck at 125%: 1024 x 640 points, under the usual 820 x 600 minimum once the taskbar counts
        let (w, h, small) = window_size((1024.0, 640.0), (1024.0, 604.0));
        assert!(w <= 1024.0 && h <= 574.0 && small, "{w} x {h}");
        // no work area known: the screen less some room
        assert_eq!(window_size((1366.0, 768.0), (0.0, 0.0)), (1320.0, 708.0, true));
    }
}
