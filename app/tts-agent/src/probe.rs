//! The speed test's client (ls-tts --measure): the test lines asked of a running ls-tts, and a game-like
//! frame loop beside them, to see on this machine both how long a line takes and whether making one
//! slows a game's frames. It loads no model; the one being tested is the running service's.

use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The lines the app measures with (the same three as on a player's computer, botvoice/live.rs)
pub const LINES: [&str; 3] = ["nice one, that was clean", "anyone got a spare awp", "they are all rushing b, help me out"];
/// A line that took this long already decides it: the middle of three can't come in under the limit
const CLEARLY_SLOW_MS: u32 = 9000;
/// The frame loop: a game server's default rate (sys_ticrate 300), with a little work each frame
const HZ: f64 = 300.0;
const WORK: Duration = Duration::from_micros(400);

/// One line asked: (ms, made)
fn ask(port: u16, voice: &str, text: &str) -> (u32, bool) {
    let at = Instant::now();
    let ok = std::net::TcpStream::connect(("127.0.0.1", port)).and_then(|mut c| {
        c.set_read_timeout(Some(Duration::from_secs(40)))?;
        c.write_all(format!("TEST\t{voice}\tEnglish\t{text}\n").as_bytes())?;
        let mut s = String::new();
        c.read_to_string(&mut s)?;
        Ok(s.starts_with("OK\t"))
    });
    (at.elapsed().as_millis() as u32, ok.unwrap_or(false))
}

/// Frame times (ms) of a game-like loop until `stop`: sleep to the next frame, then a little work
fn frames(stop: &AtomicBool) -> Vec<f32> {
    let period = Duration::from_secs_f64(1.0 / HZ);
    let mut out = Vec::new();
    let mut last = Instant::now();
    let mut next = last + period;
    while !stop.load(Ordering::Relaxed) {
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        }
        let spin = Instant::now();
        let mut x = 0u64;
        while spin.elapsed() < WORK {
            x = std::hint::black_box(x.wrapping_mul(6364136223846793005).wrapping_add(1));
        }
        let now = Instant::now();
        out.push((now - last).as_secs_f32() * 1000.0);
        last = now;
        // (a frame that ran late isn't made up for with a burst: the next one is a period on)
        next = (next + period).max(now);
    }
    out
}

/// (p99, mean) of frame times
pub fn summary(v: &[f32]) -> (f32, f32) {
    if v.is_empty() {
        return (0.0, 0.0);
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    let p99 = s[((s.len() as f32 * 0.99) as usize).min(s.len() - 1)];
    (p99, s.iter().sum::<f32>() / s.len() as f32)
}

fn run_frames(stop: Arc<AtomicBool>) -> std::thread::JoinHandle<Vec<f32>> {
    std::thread::spawn(move || frames(&stop))
}

/// The test: 4 s of frames alone, then the lines with frames beside them. Exit code 0 when the lines
/// could be asked at all (their times say the rest), 1 when ls-tts didn't answer.
pub fn measure(port: u16, voice: &str) -> i32 {
    let stop = Arc::new(AtomicBool::new(false));
    let alone = run_frames(stop.clone());
    std::thread::sleep(Duration::from_secs(4));
    stop.store(true, Ordering::Relaxed);
    let alone = alone.join().unwrap_or_default();
    let stop = Arc::new(AtomicBool::new(false));
    let during = run_frames(stop.clone());
    let mut took = Vec::new();
    let mut answered = false;
    for l in LINES {
        let (ms, ok) = ask(port, voice, l);
        println!("@@LINE {ms} {}", if ok { "ok" } else { "err" });
        let _ = std::io::stdout().flush();
        answered |= ok;
        // (a line that failed counts as too slow)
        took.push(if ok { ms } else { 60_000 });
        if took.iter().filter(|t| **t >= CLEARLY_SLOW_MS).count() >= 2 || (took.len() == 1 && took[0] >= 2 * CLEARLY_SLOW_MS) {
            break;
        }
    }
    stop.store(true, Ordering::Relaxed);
    let during = during.join().unwrap_or_default();
    took.sort_unstable();
    // (the middle one; of two, the quicker: a test stopped early was slow either way)
    let ms = took[(took.len() - 1) / 2];
    let (a99, amean) = summary(&alone);
    let (d99, dmean) = summary(&during);
    println!("@@MS {ms}");
    println!("@@FRAMES {a99:.2} {d99:.2} {amean:.2} {dmean:.2}");
    if answered {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_summary() {
        let v: Vec<f32> = (0..100).map(|i| if i == 99 { 40.0 } else { 3.3 }).collect();
        let (p99, mean) = summary(&v);
        assert_eq!(p99, 40.0);
        assert!((mean - 3.667).abs() < 0.01);
        assert_eq!(summary(&[]), (0.0, 0.0));
    }

    #[test]
    fn the_frame_loop_keeps_its_rate() {
        let stop = Arc::new(AtomicBool::new(false));
        let h = run_frames(stop.clone());
        std::thread::sleep(Duration::from_millis(300));
        stop.store(true, Ordering::Relaxed);
        let f = h.join().unwrap();
        assert!(f.len() > 30, "{}", f.len());
        let (_, mean) = summary(&f);
        assert!(mean > 2.5 && mean < 10.0, "{mean}");
    }

    #[test]
    fn nobody_answering_is_a_failed_test() {
        // (a port nothing listens on: every line fails, the test says so with exit 1)
        let port = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port();
        assert_eq!(measure(port, "x"), 1);
    }
}
