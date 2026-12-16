//! Whose line is made next: one line at a time (the model's batch is its takes), and of the lines waiting,
//! the shortest first, so an answer to an order ("ok", "omw", "1 sec") isn't made after a long chat
//! reply that came in just before it; but a line whose time is nearly up goes next whatever its length
//! (the earliest deadline first among those), so a long line is never kept waiting by short ones until
//! it's too late to make. A line that can't start in time anymore gives up its place (the game types it),
//! and so does one whose game stopped waiting for it (it closed the connection).

use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

/// A line can't usefully start with less than this left before its deadline
pub const START_BY: Duration = Duration::from_millis(600);

#[derive(Clone, Copy, Debug)]
pub struct Waiting {
    pub id: u64,
    /// how long the line is (words; a script without spaces counts its letters, a few to a word)
    pub size: usize,
    pub deadline: Instant,
}

/// Time a line of `size` needs to be made, about (and the margin before START_BY): when no more than this is
/// left before its deadline, the line is urgent and goes next
pub fn urgent_within(size: usize) -> Duration {
    START_BY + Duration::from_millis((150 + 45 * size as u64).min(1900))
}

/// The waiting line to make next: the urgent ones (their time nearly up) by deadline, else the shortest
/// (then the earliest deadline, then the first to come)
pub fn next(waiting: &[Waiting], now: Instant) -> Option<usize> {
    let urgent = |w: &Waiting| w.deadline.saturating_duration_since(now) <= urgent_within(w.size);
    if let Some((i, _)) = waiting.iter().enumerate().filter(|(_, w)| urgent(w)).min_by_key(|(_, w)| (w.deadline, w.id)) {
        return Some(i);
    }
    waiting.iter().enumerate().min_by_key(|(_, w)| (w.size, w.deadline, w.id)).map(|(i, _)| i)
}

/// A line's size for next(): its words, or for a script written without spaces its letters, four to a word
pub fn size_of(text: &str) -> usize {
    let words = text.split_whitespace().count();
    let letters = text.chars().filter(|c| c.is_alphanumeric()).count();
    words.max(letters / 4).max(1)
}

#[derive(Default)]
struct State {
    running: bool,
    waiting: Vec<Waiting>,
    seq: u64,
}

#[derive(Default)]
pub struct Turns {
    state: Mutex<State>,
    turn: Condvar,
}

/// The line's turn: making it; dropping it lets the next one in
pub struct Turn<'a>(&'a Turns);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        let mut s = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        s.running = false;
        self.0.turn.notify_all();
    }
}

impl Turns {
    /// Waits for this line's turn; None when it can't start before `deadline - START_BY` anymore
    #[cfg(test)]
    pub fn take(&self, size: usize, deadline: Instant) -> Option<Turn<'_>> {
        self.take_unless(size, deadline, &|| false)
    }

    /// take, and None as soon as `gone` says the line isn't wanted anymore (its game closed the
    /// connection: nobody would hear it, and the lines behind it shouldn't wait for it). Looked at each
    /// time it wakes (a line ending, or every 40 ms at most).
    pub fn take_unless(&self, size: usize, deadline: Instant, gone: &dyn Fn() -> bool) -> Option<Turn<'_>> {
        let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner());
        s.seq += 1;
        let id = s.seq;
        s.waiting.push(Waiting { id, size, deadline });
        loop {
            let now = Instant::now();
            let me = s.waiting.iter().position(|w| w.id == id).expect("a waiting line stays until it leaves");
            let gave_up = gone();
            if !gave_up && !s.running && next(&s.waiting, now) == Some(me) {
                s.waiting.remove(me);
                s.running = true;
                return Some(Turn(self));
            }
            let start_by = deadline.checked_sub(START_BY).unwrap_or(now);
            if gave_up || now >= start_by {
                s.waiting.remove(me);
                // (the one after it may be next now)
                self.turn.notify_all();
                return None;
            }
            // (woken when a line ends; and now and then anyway: who's urgent changes as time passes)
            let nap = start_by.saturating_duration_since(now).min(Duration::from_millis(40));
            s = self.turn.wait_timeout(s, nap).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn w(id: u64, size: usize, left_ms: u64, now: Instant) -> Waiting {
        Waiting { id, size, deadline: now + Duration::from_millis(left_ms) }
    }

    #[test]
    fn the_shortest_goes_first_when_none_is_urgent() {
        let now = Instant::now();
        let q = [w(1, 25, 4000, now), w(2, 2, 4000, now), w(3, 6, 4000, now)];
        assert_eq!(next(&q, now), Some(1));
        // (the same length: the earlier deadline, then the first to come)
        let q = [w(1, 2, 3500, now), w(2, 2, 3000, now)];
        assert_eq!(next(&q, now), Some(1));
        assert_eq!(next(&[], now), None);
    }

    #[test]
    fn a_line_near_its_deadline_goes_before_shorter_ones() {
        let now = Instant::now();
        // the long one has 1.5 s left: under what a 25-word line needs (urgent), so it goes before the ack
        let long_left = urgent_within(25).as_millis() as u64 - 50;
        let q = [w(1, 25, long_left, now), w(2, 2, 3900, now)];
        assert_eq!(next(&q, now), Some(0));
        // two urgent: the earlier deadline first
        let q = [w(1, 25, long_left, now), w(2, 2, 700, now)];
        assert_eq!(next(&q, now), Some(1));
        // the same long line with time to spare waits for the ack
        let q = [w(1, 25, 3900, now), w(2, 2, 3900, now)];
        assert_eq!(next(&q, now), Some(1));
    }

    #[test]
    fn a_stream_of_short_lines_doesnt_starve_a_long_one() {
        // a new short line every step: the long one still gets its turn before its time is up
        let t0 = Instant::now();
        let long = w(1, 30, 4000, t0);
        let mut made_long_at = None;
        let mut q = vec![long];
        let mut now = t0;
        for step in 0..40u64 {
            q.push(w(100 + step, 2, 4000, now));
            let i = next(&q, now).unwrap();
            let picked = q.remove(i);
            if picked.id == 1 {
                made_long_at = Some(now);
                break;
            }
            now += Duration::from_millis(200); // each short line takes 0.2 s
        }
        let at = made_long_at.expect("the long line was made");
        assert!(long.deadline.saturating_duration_since(at) >= START_BY, "started with time to make it");
    }

    #[test]
    fn turns_one_at_a_time_shortest_first_and_late_ones_give_up() {
        let t = Arc::new(Turns::default());
        let first = t.take(10, Instant::now() + Duration::from_secs(5)).unwrap();
        let order = Arc::new(Mutex::new(Vec::new()));
        let mut hs = Vec::new();
        for (name, size, after_ms) in [("long", 25usize, 0u64), ("ack", 2, 30)] {
            let (t, order) = (t.clone(), order.clone());
            hs.push(std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(after_ms));
                let turn = t.take(size, Instant::now() + Duration::from_secs(5));
                order.lock().unwrap().push(name);
                std::thread::sleep(Duration::from_millis(20));
                drop(turn);
            }));
        }
        std::thread::sleep(Duration::from_millis(150));
        drop(first);
        for h in hs {
            h.join().unwrap();
        }
        assert_eq!(*order.lock().unwrap(), ["ack", "long"]);
        // one whose time runs out while another line is made gives up its place
        let busy = t.take(5, Instant::now() + Duration::from_secs(5)).unwrap();
        let started = Instant::now();
        assert!(t.take(5, Instant::now() + Duration::from_millis(800)).is_none());
        assert!(started.elapsed() < Duration::from_millis(500));
        drop(busy);
        assert!(t.take(5, Instant::now() + Duration::from_secs(2)).is_some());
    }

    /// S-025: a line whose game closed the connection gives up its place at once, and the one behind it
    /// gets the turn, not after the gone one's whole wait
    #[test]
    fn a_line_nobody_waits_for_gives_up_its_place() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let t = Arc::new(Turns::default());
        let busy = t.take(5, Instant::now() + Duration::from_secs(5)).unwrap();
        let gone = Arc::new(AtomicBool::new(false));
        let (t2, g2) = (t.clone(), gone.clone());
        let waiter = std::thread::spawn(move || {
            let at = Instant::now();
            let got = t2.take_unless(2, Instant::now() + Duration::from_secs(5), &|| g2.load(Ordering::SeqCst)).is_some();
            (got, at.elapsed())
        });
        std::thread::sleep(Duration::from_millis(100));
        gone.store(true, Ordering::SeqCst);
        let (got, took) = waiter.join().unwrap();
        assert!(!got, "the gone line isn't made");
        assert!(took < Duration::from_millis(1000), "left within a nap or two, not at its deadline: {took:?}");
        // a gone line never takes a free turn either
        drop(busy);
        assert!(t.take_unless(2, Instant::now() + Duration::from_secs(5), &|| true).is_none());
        // and the queue is free for the next
        assert!(t.take(2, Instant::now() + Duration::from_secs(2)).is_some());
    }

    #[test]
    fn sizes() {
        assert_eq!(size_of("ok"), 1);
        assert_eq!(size_of("cant, bomb"), 2);
        assert_eq!(size_of("こんにちは、みんな元気"), 2);
    }
}
