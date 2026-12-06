//! Quitting with unsaved work in a tool: the window's close button, Quit in the menu (Cmd+Q)
//! and the update's restart ask the page first. The page (App.tsx, QuitGuard) answers at once
//! when nothing is unsaved; otherwise it says it's asking, shows Save / Don't save / Cancel,
//! and answers with what was picked (POST /api/app/quit-answer).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Set once the page said yes: the window closes and the app quits without asking again.
static LEAVING: AtomicBool = AtomicBool::new(false);
/// The question being asked now (its number) and the page's answer to it so far.
static ASKING: Mutex<Option<(u64, Answer)>> = Mutex::new(None);
static NEXT: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, PartialEq)]
enum Answer {
    None,
    /// the question is up (the person is deciding)
    Asking,
    Yes,
    No,
}

/// The page's answer (from /api/app/quit-answer): "asking", "yes" or "no".
pub fn answer(id: u64, what: &str) {
    let mut a = ASKING.lock().unwrap();
    if let Some((n, ans)) = a.as_mut() {
        if *n == id {
            *ans = match what {
                "asking" => Answer::Asking,
                "yes" => Answer::Yes,
                _ => Answer::No,
            };
        }
    }
}

/// Whether the app is on its way out (the page agreed): a close request then goes through.
pub fn leaving() -> bool {
    LEAVING.load(Ordering::SeqCst)
}

/// Asks the page whether it's fine to quit (`why`: "quit", "close" or "update"). True when
/// nothing is unsaved, the person saved or chose Don't save, or the page doesn't answer at all
/// (a page that's stuck mustn't keep the app from closing). False on Cancel, and while another
/// question is already up.
pub async fn page_allows(app: &tauri::AppHandle, why: &str) -> bool {
    use tauri::Manager;
    if leaving() {
        return true;
    }
    let Some(w) = app.get_webview_window("main") else { return true };
    if !crate::page_loaded() {
        return true;
    }
    let id = NEXT.fetch_add(1, Ordering::SeqCst);
    {
        let mut a = ASKING.lock().unwrap();
        if a.is_some() {
            // already asking: bring the question forward
            drop(a);
            let _ = w.unminimize();
            let _ = w.show();
            let _ = w.set_focus();
            return false;
        }
        *a = Some((id, Answer::None));
    }
    let _ = w.unminimize();
    let _ = w.show();
    let _ = w.set_focus();
    let why = if why.chars().all(|c| c.is_ascii_alphanumeric()) { why } else { "quit" };
    let _ = w.eval(&format!("window.dispatchEvent(new CustomEvent('ls-quit-ask', {{ detail: {{ id: {id}, why: '{why}' }} }}))"));
    let start = Instant::now();
    let result = loop {
        tokio::time::sleep(Duration::from_millis(40)).await;
        let now = ASKING.lock().unwrap().as_ref().map(|(_, a)| *a).unwrap_or(Answer::No);
        match now {
            Answer::Yes => break true,
            Answer::No => break false,
            Answer::Asking => {}
            // no word from the page in 4 seconds: it isn't listening (an old page, or stuck)
            Answer::None if start.elapsed() > Duration::from_secs(4) => break true,
            Answer::None => {}
        }
    };
    *ASKING.lock().unwrap() = None;
    if result {
        LEAVING.store(true, Ordering::SeqCst);
    }
    result
}

/// Quits the app once the page agrees (the window's close button, Quit in the menu).
pub fn quit_when_allowed(app: &tauri::AppHandle, why: &'static str) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if page_allows(&app, why).await {
            app.exit(0);
        }
    });
}

/// The quit didn't happen after all (an update that failed to install): ask again next time.
pub fn stay() {
    LEAVING.store(false, Ordering::SeqCst);
}
