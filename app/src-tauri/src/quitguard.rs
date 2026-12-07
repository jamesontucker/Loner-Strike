//! Quitting with unsaved work in a tool: the window's close button, Quit in the menu (Cmd+Q)
//! and the update's restart ask the page first. The page (App.tsx, QuitGuard) answers at once
//! when nothing is unsaved; otherwise it says it's asking, shows Save / Don't save / Cancel,
//! and answers with what was picked (POST /api/app/quit-answer).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Set once the page said yes: the window closes and the app quits without asking again.
static LEAVING: AtomicBool = AtomicBool::new(false);
/// The question being asked now.
static ASKING: Mutex<Option<Question>> = Mutex::new(None);
static NEXT: AtomicU64 = AtomicU64::new(1);

/// No word from the page in this long: it isn't listening (an old page, or stuck).
const NO_WORD: Duration = Duration::from_secs(4);
/// A page that had its question up, asked whether it still has (it may be busy saving).
const NO_WORD_AGAIN: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Answer {
    None,
    /// the question is up (the person is deciding)
    Asking,
    Yes,
    No,
}

/// A question to the page: its number, what it's about, and the page's answer so far.
struct Question {
    id: u64,
    why: String,
    answer: Answer,
    /// since when the page owes a word, and how long it gets
    since: Instant,
    limit: Duration,
}

impl Question {
    fn new(id: u64, why: &str, now: Instant) -> Question {
        Question { id, why: why.into(), answer: Answer::None, since: now, limit: NO_WORD }
    }

    /// Quit again while the question should be up: the page has to say it still has it. One
    /// that lost it (it reloaded) takes it as a new question, and one that's gone times out.
    fn again(&mut self, now: Instant) {
        if self.answer == Answer::Asking {
            self.answer = Answer::None;
            self.since = now;
            self.limit = NO_WORD_AGAIN;
        }
    }

    /// The page is loading again: whatever it was asking is gone with it. The app stays open,
    /// and the next quit asks the new page.
    fn page_gone(&mut self) {
        if self.answer != Answer::Yes {
            self.answer = Answer::No;
        }
    }

    /// Whether to quit, once that's known.
    fn result(&self, now: Instant) -> Option<bool> {
        match self.answer {
            Answer::Yes => Some(true),
            Answer::No => Some(false),
            Answer::Asking => None,
            Answer::None => (now.saturating_duration_since(self.since) > self.limit).then_some(true),
        }
    }
}

fn asking() -> std::sync::MutexGuard<'static, Option<Question>> {
    ASKING.lock().unwrap_or_else(|e| e.into_inner())
}

/// The page's answer (from /api/app/quit-answer): "asking", "yes" or "no".
pub fn answer(id: u64, what: &str) {
    if let Some(q) = asking().as_mut().filter(|q| q.id == id) {
        q.answer = match what {
            "asking" => Answer::Asking,
            "yes" => Answer::Yes,
            _ => Answer::No,
        };
    }
}

/// The main window's page starts loading (again): a question it had up is gone.
pub fn page_loading() {
    if let Some(q) = asking().as_mut() {
        q.page_gone();
    }
}

/// Whether the app is on its way out (the page agreed): a close request then goes through.
pub fn leaving() -> bool {
    LEAVING.load(Ordering::SeqCst)
}

/// Asks the page whether it's fine to quit (`why`: "quit", "close" or "update"). True when
/// nothing is unsaved, the person saved or chose Don't save, or the page doesn't answer at all
/// (a page that's stuck mustn't keep the app from closing). False on Cancel, when the page
/// reloads, and while another question is already up.
pub async fn page_allows(app: &tauri::AppHandle, why: &str) -> bool {
    use tauri::Manager;
    if leaving() {
        return true;
    }
    let Some(w) = app.get_webview_window("main") else { return true };
    if !crate::page_loaded() {
        return true;
    }
    let why = if why.chars().all(|c| c.is_ascii_alphanumeric()) { why } else { "quit" };
    let new = NEXT.fetch_add(1, Ordering::SeqCst);
    let (id, why, already) = {
        let mut a = asking();
        let now = match a.as_mut() {
            // already asking: bring the question forward, if the page still has it
            Some(q) => {
                q.again(Instant::now());
                (q.id, q.why.clone(), true)
            }
            None => {
                *a = Some(Question::new(new, why, Instant::now()));
                (new, why.to_string(), false)
            }
        };
        now
    };
    let _ = w.unminimize();
    let _ = w.show();
    let _ = w.set_focus();
    let _ = w.eval(&format!("window.dispatchEvent(new CustomEvent('ls-quit-ask', {{ detail: {{ id: {id}, why: '{why}' }} }}))"));
    if already {
        return false;
    }
    let result = loop {
        tokio::time::sleep(Duration::from_millis(40)).await;
        let r = asking().as_ref().map_or(Some(false), |q| q.result(Instant::now()));
        if let Some(r) = r {
            break r;
        }
    };
    *asking() = None;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    #[test]
    fn a_page_that_reloads_lets_go_of_its_question() {
        let t = Instant::now();
        let mut q = Question::new(1, "quit", t);
        q.answer = Answer::Asking;
        assert_eq!(q.result(t + secs(3600)), None, "the person has all the time they want");
        q.page_gone();
        assert_eq!(q.result(t), Some(false), "the app stays open: the next quit asks again");
        // it had said yes already: that stands
        q.answer = Answer::Yes;
        q.page_gone();
        assert_eq!(q.result(t), Some(true));
    }

    #[test]
    fn quitting_again_checks_the_question_is_still_up() {
        let t = Instant::now();
        let mut q = Question::new(1, "quit", t);
        q.answer = Answer::Asking;
        let later = t + secs(60);
        q.again(later);
        // the page still has it, and says so
        assert_eq!(q.result(later + secs(1)), None);
        q.answer = Answer::Asking;
        assert_eq!(q.result(later + secs(500)), None);
        // it doesn't answer at all: it's stuck, and the app can still be quit
        q.again(later);
        q.again(later + secs(9));
        assert_eq!(q.result(later + secs(9)), None);
        assert_eq!(q.result(later + secs(11)), Some(true), "clicking again doesn't start the wait over");
        // an answer given meanwhile is kept
        q.answer = Answer::No;
        q.again(later);
        assert_eq!(q.result(later), Some(false));
    }

    #[test]
    fn a_page_that_never_answers_doesnt_hold_the_app() {
        let t = Instant::now();
        let q = Question::new(1, "quit", t);
        assert_eq!(q.result(t + secs(3)), None);
        assert_eq!(q.result(t + secs(5)), Some(true));
    }
}
