//! The lines waiting to be heard, between whoever cuts them (the server's packets in main.rs, the host's
//! microphone in mic.rs) and the one hearing thread (SC-2, 2.0 review).
//!
//! Whisper can fall behind: several people talking at once on a 2-thread Linux server, the graphics card
//! busy with the game. Lines used to wait in an unbounded queue and were all heard in turn, so an order
//! reached the bots tens of seconds late as if just said, and everything after it was as late. Now:
//! - at most one line waits per speaker: a newer one from them takes its place;
//! - at most WAITING_MAX wait in all: the oldest goes when another comes;
//! - a line that waited more than STALE is dropped unheard (a stale order is worse than none).
//! What was dropped is counted and said in the log now and then (take_dropped).

use crate::Clip;
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

/// Lines waiting at most, from everyone
pub const WAITING_MAX: usize = 8;
/// A line that waited longer than this to be heard is dropped
pub const STALE: Duration = Duration::from_secs(5);

/// Lines dropped since the log last said so
#[derive(Default, Debug, PartialEq)]
pub struct Dropped {
    /// a newer line from the same speaker took its place
    pub replaced: usize,
    /// too many waiting: the oldest went
    pub full: usize,
    /// waited longer than STALE
    pub stale: usize,
}

impl Dropped {
    pub fn any(&self) -> bool {
        self.replaced + self.full + self.stale > 0
    }
}

#[derive(Default)]
struct Inner {
    waiting: VecDeque<Clip>,
    dropped: Dropped,
}

#[derive(Default)]
pub struct Lines {
    inner: Mutex<Inner>,
    came: Condvar,
}

impl Lines {
    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// A finished line to be heard (stamped now: its wait counts from here)
    pub fn push(&self, mut clip: Clip) {
        clip.queued = Instant::now();
        let mut g = self.lock();
        if let Some(i) = g.waiting.iter().position(|c| c.who == clip.who) {
            g.waiting.remove(i);
            g.dropped.replaced += 1;
        } else if g.waiting.len() >= WAITING_MAX {
            g.waiting.pop_front();
            g.dropped.full += 1;
        }
        g.waiting.push_back(clip);
        drop(g);
        self.came.notify_one();
    }

    /// The next line that hasn't waited too long, waiting up to `wait` for one (None: nothing came).
    /// Stale ones on the way are dropped.
    pub fn next(&self, wait: Duration) -> Option<Clip> {
        let until = Instant::now() + wait;
        let mut g = self.lock();
        loop {
            while let Some(c) = g.waiting.pop_front() {
                if c.queued.elapsed() > STALE {
                    g.dropped.stale += 1;
                    continue;
                }
                return Some(c);
            }
            let left = until.checked_duration_since(Instant::now())?;
            g = self.came.wait_timeout(g, left).unwrap_or_else(|e| e.into_inner()).0;
        }
    }

    /// What was dropped since the last call (for the log)
    pub fn take_dropped(&self) -> Dropped {
        std::mem::take(&mut self.lock().dropped)
    }

    #[cfg(test)]
    fn waiting(&self) -> Vec<String> {
        self.lock().waiting.iter().map(|c| c.who.clone()).collect()
    }

    /// (tests: a line that has waited `ago` already)
    #[cfg(test)]
    fn age_all(&self, ago: Duration) {
        for c in self.lock().waiting.iter_mut() {
            c.queued = Instant::now().checked_sub(ago).unwrap_or(c.queued);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Sound;

    fn clip(who: &str) -> Clip {
        Clip { who: who.into(), sound: Sound::Pcm16k(vec![0.0; 16]), key: true, queued: Instant::now() }
    }

    /// SC-2: six players talking faster than Whisper hears used to queue without end (60 lines, the last
    /// heard 40 s late); now one waits per player, the newest, and never more than WAITING_MAX
    #[test]
    fn one_line_waits_per_speaker_the_newest() {
        let l = Lines::default();
        for round in 0..10 {
            for p in 1..=6 {
                let mut c = clip(&p.to_string());
                c.key = round % 2 == 0;
                l.push(c);
            }
        }
        assert_eq!(l.waiting(), ["1", "2", "3", "4", "5", "6"]);
        assert_eq!(l.take_dropped(), Dropped { replaced: 54, full: 0, stale: 0 });
        // (the newest: round 9's)
        let first = l.next(Duration::ZERO).unwrap();
        assert!(first.who == "1" && !first.key);
        // more speakers than room: the oldest goes
        for p in 10..20 {
            l.push(clip(&p.to_string()));
        }
        assert_eq!(l.waiting().len(), WAITING_MAX);
        assert_eq!(l.waiting().last().unwrap(), "19");
        assert!(l.take_dropped().full > 0);
    }

    /// A line that waited longer than STALE is never heard
    #[test]
    fn stale_lines_are_dropped() {
        let l = Lines::default();
        l.push(clip("7"));
        l.push(clip("8"));
        l.age_all(STALE + Duration::from_millis(100));
        l.push(clip("9"));
        assert_eq!(l.next(Duration::ZERO).unwrap().who, "9");
        assert_eq!(l.take_dropped().stale, 2);
        // (nothing left: back after the wait, never stuck)
        let t = Instant::now();
        assert!(l.next(Duration::from_millis(50)).is_none());
        assert!(t.elapsed() < Duration::from_secs(2));
    }

    /// The hearing thread is woken by a new line
    #[test]
    fn a_waiting_hearer_gets_the_line() {
        let l = std::sync::Arc::new(Lines::default());
        let l2 = l.clone();
        let h = std::thread::spawn(move || l2.next(Duration::from_secs(10)).map(|c| c.who));
        std::thread::sleep(Duration::from_millis(50));
        l.push(clip("3"));
        assert_eq!(h.join().unwrap().as_deref(), Some("3"));
    }
}
