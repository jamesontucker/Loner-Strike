//! ls-tts: a bot chat line the voice pack doesn't have, said in that bot's own voice (gm_botvoice's
//! live lines, gm_botvoice_live). Qwen3-TTS 1.7B CustomVoice (Apache 2.0) through qwentts.cpp (MIT,
//! ggml): each voice's baked fingerprint from the pack in place of a built-in speaker, a mood
//! instruction from the line's words and the made-ahead lines' quick pace, then the game's Opus voice
//! packets (.lsv). Only the pack's invented voices: it takes no recording of anyone, so it can't copy
//! a real person's voice. It listens on 127.0.0.1 only.
//!
//!   ls-tts --talker <gguf> --codec <gguf> --voices <pack folder> [--port <n>] [--device auto|cpu|<ggml device>]
//!          [--takes <n>] [--wait <ms>] [--parent-stdin]
//!
//! --voices: the pack (voices.ini, <voice>/voice.spk: 2048 little-endian floats; <voice>/voice.txt
//! "hz <pitch>" when the pack has it). --device auto: the first graphics card this build can use, else
//! the processor; a card that fails to load falls back to the processor. --takes: lines made at once,
//! the most ordinary kept (2 on a card costs about the same as 1). --wait: how long the game waits for
//! a line (gm_botvoice_live_wait); a line not done by then is stopped and answered ERR, and one that
//! couldn't start in time isn't started. --parent-stdin (the app): it ends when its stdin closes.
//!
//! One request per connection, as tts_live.py took them:
//!     SAY <tab> voice <tab> language <tab> text
//!     SAY@<ms> <tab> voice <tab> language <tab> text
//! SAY@<ms>: how long this game waits for the line (its gm_botvoice_live_wait, 2.5 to 4 s), the line's
//! deadline here, kept within 500 ms and --wait; plain SAY (a plugin before 2.0) gets --wait. A line
//! whose game closed the connection (it gave up and typed the line) is dropped, waiting or being made (so
//! a client keeps its side open until the answer comes: a half-close reads as giving up).
//! language: the game's code for the line's own language as bot chat wrote it ("en", "de", "pt-BR", "zh-TW":
//! gm_botchat's folders), never guessed from the line's letters: German typed without umlauts is plain ASCII
//! and still German. The model speaks en de es pt fr it ru zh ja ko; a line in any other language is answered
//! "ERR bots don't speak <code> aloud" (the bot types it). The line is said the way players say it on a mic
//! (speech.rs: text-speak in full, English game words as that language's players say them, laughs laughed);
//! the line in chat keeps how it was typed. (A plugin before 2.0 sent the voice's language name, "English":
//! the old guess then.)
//! answered
//!     OK <tab> base64 of the .lsv        or        ERR <tab> why
//! With no --port it reads requests from stdin and answers on stdout (tests). "PING" answers "OK<tab>pong".
//! "TEST" in place of "SAY" is the same request with up to 30 s to make the line (the app's speed test:
//! a slow machine's real time, not --wait's cut-off).
//!
//! Two small helpers for the app's speed test on a Linux server (botvoice/linux.rs), no model loaded:
//!   ls-tts --measure <port> <voice>     asks a running ls-tts for the test lines (TEST), and meanwhile
//!                                       keeps a game-like frame loop (300 a second, a little work each)
//!                                       to see whether making lines slows a game's frames here:
//!                                       "@@LINE <ms> ok|err" for each, then "@@MS <median>" and
//!                                       "@@FRAMES <p99 alone> <p99 while making lines> <mean alone> <mean while>" (ms)
//!   ls-tts --version                    "ls-tts <version>"
//!   ls-tts --spoken <language> <text>   the line as it would be said (no model): tests and checks

mod lines;
mod lsv;
mod probe;
mod qt;
mod speech;
mod turns;

use std::collections::HashMap;
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Args {
    talker: PathBuf,
    codec: PathBuf,
    voices: PathBuf,
    port: u16,
    device: String,
    takes: usize,
    wait: Duration,
    /// ends when stdin closes (the app keeps it open: a crashed app leaves no model behind)
    parent_stdin: bool,
    /// the warm-up lines before it listens (--warm 0: none)
    warm: bool,
}

fn usage(why: &str) -> ! {
    if !why.is_empty() {
        eprintln!("ls-tts: {why}");
    }
    eprintln!("ls-tts --talker <gguf> --codec <gguf> --voices <pack folder> [--port <n>] [--device auto|cpu|<name>] [--takes <n>] [--wait <ms>] [--warm 0|1]");
    std::process::exit(2);
}

fn args() -> Args {
    let mut a = Args { talker: PathBuf::new(), codec: PathBuf::new(), voices: PathBuf::new(), port: 0, device: "auto".into(), takes: 1, wait: Duration::from_millis(4000), parent_stdin: false, warm: true };
    let mut v: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = v.iter().position(|x| x == "--parent-stdin") {
        v.remove(i);
        a.parent_stdin = true;
    }
    for p in v.chunks(2) {
        let [k, x] = p else { usage("an option without a value") };
        match k.as_str() {
            "--talker" => a.talker = x.into(),
            "--codec" => a.codec = x.into(),
            "--voices" => a.voices = x.into(),
            "--port" => a.port = x.parse().unwrap_or_else(|_| usage("--port <n>")),
            "--device" => a.device = x.clone(),
            "--takes" => a.takes = x.parse::<usize>().unwrap_or(1).clamp(1, 4),
            "--wait" => a.wait = Duration::from_millis(x.parse::<u64>().unwrap_or(4000).clamp(500, 30000)),
            "--warm" => a.warm = x != "0",
            _ => usage(&format!("unknown option {k}")),
        }
    }
    if a.talker.as_os_str().is_empty() || a.codec.as_os_str().is_empty() || a.voices.as_os_str().is_empty() {
        usage("");
    }
    a
}

struct Voice {
    id: u32,
    language: String,
    fingerprint: Vec<f32>,
    hz: Option<f32>,
}

/// The pack's voices that have a fingerprint (voices.ini: name sex age language id)
fn load_voices(dir: &Path) -> HashMap<String, Voice> {
    let mut out = HashMap::new();
    let text = std::fs::read_to_string(dir.join("voices.ini")).unwrap_or_default();
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(';') && !l.starts_with('#')) {
        let f: Vec<&str> = l.split_whitespace().collect();
        if f.len() < 5 || !f[0].bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') {
            continue;
        }
        let Ok(id) = f[4].parse::<u32>() else { continue };
        let Ok(raw) = std::fs::read(dir.join(f[0]).join("voice.spk")) else { continue };
        if raw.len() != 2048 * 4 {
            continue;
        }
        let fingerprint: Vec<f32> = raw.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        if !fingerprint.iter().all(|x| x.is_finite()) {
            continue;
        }
        let hz = std::fs::read_to_string(dir.join(f[0]).join("voice.txt"))
            .ok()
            .and_then(|t| t.lines().find_map(|l| l.strip_prefix("hz ").and_then(|v| v.trim().parse::<f32>().ok())))
            .filter(|h| (60.0..400.0).contains(h));
        out.insert(f[0].to_string(), Voice { id, language: f[3].to_string(), fingerprint, hz });
    }
    out
}

struct Speaker {
    model: qt::Model,
    voices: HashMap<String, Voice>,
    takes: usize,
    /// one line at a time (the model's batch is its takes), the shortest waiting one next unless another's
    /// time is nearly up (turns.rs)
    turns: turns::Turns,
}

impl Speaker {
    /// The answer line for one request (without its newline), and a note for the log. `wait`: --wait,
    /// the most a game waits; `gone`: the game that asked closed the connection (nobody would hear it).
    fn answer(&self, asked: &str, at: Instant, wait: Duration, gone: &(dyn Fn() -> bool + Sync)) -> (String, String) {
        let asked = asked.trim_end_matches(['\r', '\n']);
        if asked == "PING" {
            return ("OK\tpong".into(), String::new());
        }
        let f: Vec<&str> = asked.splitn(4, '\t').collect();
        let Some(wait) = f.first().and_then(|w| line_wait(w, wait)).filter(|_| f.len() == 4) else {
            return ("ERR\tbad request".into(), "bad request".into());
        };
        let Some(v) = self.voices.get(f[1]) else {
            return ("ERR\tno such voice".into(), format!("no voice {}", f[1]));
        };
        let text = lines::clean(f[3]);
        if text.is_empty() || !text.chars().any(char::is_alphanumeric) {
            return ("ERR\tnothing to say".into(), String::new());
        }
        let lang = match lines::told(f[2], &text, &v.language) {
            Ok(l) => l,
            Err(e) => return (format!("ERR\t{e}"), format!("{}: {e}", f[1])),
        };
        // (what's said: the line in its language's spoken form; a plugin before 2.0, as typed)
        let said = speech::lang(f[2]).map_or_else(|| text.clone(), |l| lines::clean(&speech::spoken(&text, l)));
        if !said.chars().any(char::is_alphanumeric) {
            return ("ERR\tnothing to say".into(), String::new());
        }
        let deadline = at + wait.saturating_sub(Duration::from_millis(150));
        // (waited for another line: not started when it can't be done in time)
        let Some(guard) = self.turns.take_unless(turns::size_of(&said), deadline, gone) else {
            if gone() {
                return ("ERR\tgone".into(), format!("{}: the game stopped waiting", f[1]));
            }
            return ("ERR\tbusy".into(), format!("{}: busy", f[1]));
        };
        let started = Instant::now();
        let instruct = format!("{}{}", lines::mood(&format!("{text} {said}")), lines::PACE);
        let seed0 = (at.elapsed().as_nanos() as i64 ^ 0x5DEECE66D) & 0x7FFF_FFFF;
        let stop = move || Instant::now() >= deadline || gone();
        let takes: Vec<Result<Vec<f32>, String>> = std::thread::scope(|s| {
            let hs: Vec<_> = (0..self.takes)
                .map(|k| {
                    let (text, instruct, stop) = (&said, &instruct, &stop);
                    s.spawn(move || {
                        self.model.say(&qt::Ask { text, lang, instruct, fingerprint: &v.fingerprint, seed: seed0 + k as i64 * 7919, max_frames: lines::max_frames(text), stop })
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("crashed".into()))).collect()
        });
        drop(guard);
        let made = started.elapsed();
        if gone() {
            return ("ERR\tgone".into(), format!("{}: the game stopped waiting after {} ms", f[1], made.as_millis()));
        }
        let mut best: Option<(f32, Vec<f32>)> = None;
        let mut why = String::new();
        for t in takes {
            match t {
                Ok(clip) => {
                    let clip = lines::tighten(&clip);
                    match lines::take_score(&clip, &said, v.hz) {
                        Some(s) if best.as_ref().map_or(true, |b| s < b.0) => best = Some((s, clip)),
                        Some(_) => {}
                        None => why = "no usable take".into(),
                    }
                }
                Err(e) => why = e,
            }
        }
        let Some((_, mut clip)) = best else {
            let why = if why.is_empty() { "no usable take".to_string() } else { why };
            return (format!("ERR\t{}", why.replace(['\t', '\n', '\r'], " ")), format!("{}: {why} after {} ms", f[1], made.as_millis()));
        };
        // (a take that clips is brought under full scale; otherwise as made, like the pack's lines)
        let peak = clip.iter().fold(0f32, |m, x| m.max(x.abs()));
        if peak > 0.98 {
            clip.iter_mut().for_each(|x| *x *= 0.98 / peak);
        }
        match lsv::encode(&clip, v.id) {
            Ok(data) => {
                let note = format!("{}: {:?} ({}) {:.2} s of voice in {} ms ({} in all)", f[1], said, lang.unwrap_or("auto"), clip.len() as f32 / 24000.0, made.as_millis(), at.elapsed().as_millis());
                (format!("OK\t{}", lsv::base64(&data)), note)
            }
            Err(e) => (format!("ERR\t{e}"), format!("{}: {e}", f[1])),
        }
    }
}

/// How long a request's line may take, from its command word: SAY@<ms> (the game's own wait, within
/// 500 ms and `ceiling`, --wait), SAY (`ceiling`: a plugin from before the game said its wait), TEST (the
/// app's speed test: the line's real time, however long, up to 30 s). None: not a request.
fn line_wait(word: &str, ceiling: Duration) -> Option<Duration> {
    match word {
        "SAY" => Some(ceiling),
        "TEST" => Some(Duration::from_secs(30)),
        w => {
            let ms = w.strip_prefix("SAY@")?;
            // (a wait it can't read: the ceiling, as from an older plugin, never the line refused)
            let ms = ms.parse::<u64>().map_or(ceiling.as_millis() as u64, |m| m.clamp(500, (ceiling.as_millis() as u64).max(500)));
            Some(Duration::from_millis(ms))
        }
    }
}

/// The game that asked has closed the connection: it gave up on the line (and typed it). Its stream is
/// non-blocking while the line is made, so this never waits: nothing to read is "still there".
fn client_gone(c: &std::net::TcpStream) -> bool {
    let mut b = [0u8; 1];
    match c.peek(&mut b) {
        Ok(0) => true,
        Ok(_) => false,
        Err(e) => !matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted | std::io::ErrorKind::TimedOut),
    }
}

/// The device to load on: a named one, the processor, or the first card this build sees
fn pick_device(want: &str) -> Option<String> {
    match want {
        "cpu" | "CPU" => Some("CPU".into()),
        "auto" | "" | "gpu" => qt::cards().into_iter().next().map(|c| c.name),
        named => Some(named.to_string()),
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.first().map(String::as_str) == Some("--version") {
        println!("ls-tts {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if raw.first().map(String::as_str) == Some("--spoken") {
        let (Some(code), Some(text)) = (raw.get(1), raw.get(2)) else { usage("--spoken <language> <text>") };
        match speech::lang(code) {
            Some(l) => println!("{}", lines::clean(&speech::spoken(text, l))),
            None => {
                eprintln!("ls-tts: bots don't speak {code} aloud");
                std::process::exit(1);
            }
        }
        return;
    }
    if raw.first().map(String::as_str) == Some("--measure") {
        let (Some(port), Some(voice)) = (raw.get(1).and_then(|p| p.parse::<u16>().ok()), raw.get(2)) else { usage("--measure <port> <voice>") };
        std::process::exit(probe::measure(port, voice));
    }
    let a = args();
    let voices = load_voices(&a.voices);
    if voices.is_empty() {
        eprintln!("ls-tts: no voices with a fingerprint in {}", a.voices.display());
        std::process::exit(1);
    }
    // (watched from the start: loading the model and warming it up takes a while, and a model loaded
    // for an app that's gone would stay until then)
    if a.parent_stdin && a.port != 0 {
        std::thread::spawn(|| {
            let mut buf = [0u8; 256];
            while matches!(std::io::stdin().read(&mut buf), Ok(n) if n > 0) {}
            std::process::exit(0);
        });
    }
    let device = pick_device(&a.device).unwrap_or_else(|| "CPU".into());
    let on_card = device != "CPU";
    let (model, on_card) = match qt::Model::load(&a.talker, &a.codec, Some(&device), a.takes as i32) {
        Ok(m) => (m, on_card),
        Err(e) if on_card => {
            eprintln!("ls-tts: the graphics card didn't take the model ({e}); using the processor");
            match qt::Model::load(&a.talker, &a.codec, Some("CPU"), a.takes as i32) {
                Ok(m) => (m, false),
                Err(e) => {
                    eprintln!("ls-tts: can't load the model: {e}");
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("ls-tts: can't load the model: {e}");
            std::process::exit(1);
        }
    };
    let where_ = if on_card {
        let c = qt::cards().into_iter().find(|c| c.name == device);
        format!("gpu: {}, {} MB free", c.as_ref().map_or(device.clone(), |c| c.description.clone()), c.map_or(0, |c| c.free_mb))
    } else {
        "cpu".into()
    };
    let sp = Arc::new(Speaker { model, voices, takes: a.takes, turns: turns::Turns::default() });
    // (the first lines load every weight onto the device and build the graphics card's programs for
    // short, middling and long lines: a card's first real line took 4.9 s without it, then 0.5 s; the
    // processor has no programs to build: one short line pages its weights in)
    // (--warm 0: started again mid-match, the app skips them so the card isn't busy while the game plays)
    if let Some(first) = sp.voices.keys().min().cloned().filter(|_| a.warm) {
        let warm: &[&str] = if on_card { &["okay.", "they are all rushing b, help me out", "i need to eat something, brb after this round, that guy has been camping all game"] } else { &["okay."] };
        for l in warm {
            let _ = sp.answer(&format!("SAY\t{first}\ten\t{l}"), Instant::now(), Duration::from_secs(60), &|| false);
        }
    }
    if a.port == 0 {
        let mut out = std::io::stdout().lock();
        for l in std::io::stdin().lock().lines() {
            let Ok(l) = l else { break };
            let (ans, note) = sp.answer(&l, Instant::now(), a.wait, &|| false);
            if !note.is_empty() {
                eprintln!("ls-tts: {note}");
            }
            if writeln!(out, "{ans}").and_then(|_| out.flush()).is_err() {
                break;
            }
        }
        return;
    }
    let listener = std::net::TcpListener::bind(("127.0.0.1", a.port)).unwrap_or_else(|e| {
        eprintln!("ls-tts: can't listen on {}: {e}", a.port);
        std::process::exit(1);
    });
    println!("ls-tts: ready on 127.0.0.1:{} ({}), {} voices", a.port, where_, sp.voices.len());
    let _ = std::io::stdout().flush();
    for c in listener.incoming() {
        let Ok(mut c) = c else { continue };
        let sp = sp.clone();
        let wait = a.wait;
        std::thread::spawn(move || {
            let at = Instant::now();
            let Some(l) = read_asked(&c) else { return };
            // (looked at while the line waits and is made: a game that gave up has closed it)
            let watched = c.set_nonblocking(true).is_ok();
            let gone = || watched && client_gone(&c);
            let (ans, note) = sp.answer(&l, at, wait, &gone);
            if !note.is_empty() {
                eprintln!("ls-tts: {note}");
            }
            let _ = c.set_nonblocking(false);
            let _ = c.set_write_timeout(Some(Duration::from_millis(1000)));
            let _ = c.write_all(format!("{ans}\n").as_bytes());
        });
    }
}

/// The one line asked, however slowly it comes in pieces (the game sends it a bit at a time when its
/// side is busy): up to 2 s in all, 4 KB at most. None: nothing whole came.
fn read_asked(c: &std::net::TcpStream) -> Option<String> {
    let until = Instant::now() + Duration::from_millis(2000);
    let mut got = Vec::new();
    let mut buf = [0u8; 1024];
    loop {
        let left = until.checked_duration_since(Instant::now())?;
        c.set_read_timeout(Some(left.max(Duration::from_millis(1)))).ok()?;
        match (&*c).read(&mut buf) {
            Ok(0) => return None,
            Ok(n) => {
                got.extend_from_slice(&buf[..n]);
                if let Some(end) = got.iter().position(|b| *b == b'\n') {
                    got.truncate(end + 1);
                    return Some(String::from_utf8_lossy(&got).into_owned());
                }
                if got.len() > 4096 {
                    return None;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S-025: the game's own wait from SAY@<ms>, within 500 ms and --wait; plain SAY is --wait as before
    #[test]
    fn a_line_waits_as_long_as_its_game_does() {
        let ceiling = Duration::from_millis(4000);
        assert_eq!(line_wait("SAY", ceiling), Some(ceiling));
        assert_eq!(line_wait("SAY@2500", ceiling), Some(Duration::from_millis(2500)));
        assert_eq!(line_wait("SAY@9000", ceiling), Some(ceiling), "never past --wait");
        assert_eq!(line_wait("SAY@100", ceiling), Some(Duration::from_millis(500)), "never under 500 ms");
        assert_eq!(line_wait("SAY@", ceiling), Some(ceiling), "a wait it can't read: --wait");
        assert_eq!(line_wait("SAY@2.5", ceiling), Some(ceiling));
        assert_eq!(line_wait("TEST", ceiling), Some(Duration::from_secs(30)));
        for bad in ["", "say", "SAYX", "TEST@100", "PING@1"] {
            assert_eq!(line_wait(bad, ceiling), None, "{bad}");
        }
        // (--wait under 500 ms can't happen (args clamps it), but the clamp holds anyway)
        assert_eq!(line_wait("SAY@300", Duration::from_millis(400)), Some(Duration::from_millis(500)));
    }

    /// S-025: a game that closed the connection is seen at once; one still waiting is not
    #[test]
    fn a_game_that_hung_up_is_seen() {
        use std::net::{TcpListener, TcpStream};
        let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let mut client = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let (server, _) = l.accept().unwrap();
        client.write_all(b"SAY@2500\tv\ten\thi\n").unwrap();
        let asked = read_asked(&server).unwrap();
        assert!(asked.starts_with("SAY@2500\t"));
        server.set_nonblocking(true).unwrap();
        assert!(!client_gone(&server), "still waiting");
        drop(client);
        let until = Instant::now() + Duration::from_secs(5);
        while !client_gone(&server) {
            assert!(Instant::now() < until, "a closed connection was never seen");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
