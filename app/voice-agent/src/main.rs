//! ls-voice: players' voice to text for the bots (the app's Advanced Bot Interaction).
//!
//! The game server (Loner-Strike's engine, sv_ls_voice_feed) hands every voice packet a player
//! sends to 127.0.0.1:<feed port>. Each player's talking is cut into lines at a short pause,
//! turned into text with Whisper (on this machine: nothing leaves it), tidied, and given to the
//! bots as if typed in team chat, through the server's console (gm_botchat_ask).
//!
//!   ls-voice --feed <port> --rcon-port <port> --rcon-password-file <file> --model <ggml model>
//!            [--threads <n>] [--language <code>]
//!
//! --language: what people talk in (en, de, es, lv, pl, pt, ru, tr, uk, zh; the app's codes like
//! pt-BR work too), English when left out. Whisper is told it rather than guessing it each line
//! (a guess on a two-word line is often wrong). A language other than English needs a
//! multilingual model (ggml-base.bin or the like, not base.en).
//!
//! What was heard goes to the bots as said: the bot chat does the understanding (gm_botchat, and
//! the order model next to it: app/intent-agent).
//!
//! `ls-voice --mic ...` is Play voice instead: the host's own microphone, for a game hosted from
//! the game itself (mic.rs). `ls-voice --files ...` hears recordings and prints what each one
//! became, for testing models and languages (files()).

mod clean;
mod game;
mod lang;
mod lines;
mod mic;
mod segment;
mod steam;

use std::collections::{HashMap, HashSet};
use std::net::UdpSocket;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// Quiet this long and a line is over.
const PAUSE: Duration = Duration::from_millis(600);
/// After the packet that says the key was let go (steam::ends_talk), this long for a late one, then the
/// line is over without waiting out PAUSE
const KEY_UP: Duration = Duration::from_millis(80);
/// A line this long is sent on even mid-talk (someone holding the key and rambling).
const LONGEST: Duration = Duration::from_secs(12);
/// Fewer packets than this is a key tap, not speech.
const FEWEST: usize = 4;
/// A key held this long (0.6 s at 16 kHz) with nothing heard in it: the player's told so.
const MISS_SAMPLES: usize = 9600;
/// One player's talk kept at most (SC-1): far over a real 12 s line (the game's packets are ~100 bytes
/// each 60 ms, 20 KB for 12 s), far under what 4 KB packets as fast as they come could pile up
const TALK_BYTES: usize = 256 * 1024;
const TALK_PACKETS: usize = 1024;

struct Args {
    feed: u16,
    rcon_port: u16,
    rcon_password_file: String,
    model: String,
    threads: i32,
    language: String,
}

fn args() -> Args {
    let mut a = Args { feed: 0, rcon_port: 27015, rcon_password_file: String::new(), model: String::new(), threads: 2, language: String::new() };
    let v: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i + 1 < v.len() {
        let val = v[i + 1].clone();
        match v[i].as_str() {
            "--feed" => a.feed = val.parse().unwrap_or(0),
            "--rcon-port" => a.rcon_port = val.parse().unwrap_or(27015),
            "--rcon-password-file" => a.rcon_password_file = val,
            "--model" => a.model = val,
            "--threads" => a.threads = val.parse().unwrap_or(2),
            // (a 1.1 server's service may still say these: not used any more)
            "--intent" | "--intent-model" => {}
            "--language" => a.language = val,
            _ => {
                eprintln!("ls-voice: unknown option {}", v[i]);
                std::process::exit(2);
            }
        }
        i += 2;
    }
    if a.feed == 0 || a.rcon_password_file.is_empty() || a.model.is_empty() {
        eprintln!("ls-voice --feed <port> --rcon-port <port> --rcon-password-file <file> --model <ggml model> [--threads <n>]");
        std::process::exit(2);
    }
    a
}

/// One player's talking so far.
struct Talk {
    packets: Vec<Vec<u8>>,
    first: Instant,
    last: Instant,
    /// the last packet said the key was let go
    key_up: bool,
    /// the bytes kept
    bytes: usize,
}

impl Talk {
    /// Keeps a packet, unless the talk already holds TALK_BYTES or TALK_PACKETS (false: dropped)
    fn keep(&mut self, p: &[u8]) -> bool {
        if self.packets.len() >= TALK_PACKETS || self.bytes + p.len() > TALK_BYTES {
            return false;
        }
        self.bytes += p.len();
        self.packets.push(p.to_vec());
        true
    }

    /// Over: the key let go (and nothing more since), a pause, or a very long talk
    fn over(&self) -> bool {
        (self.key_up && self.last.elapsed() >= KEY_UP) || self.last.elapsed() > PAUSE || self.first.elapsed() > LONGEST
    }
}

/// A finished line, waiting to be heard: who said it ("<userid>", or "host" for Play voice,
/// which the plugin turns into the host's userid) and the sound.
pub(crate) struct Clip {
    pub who: String,
    pub sound: Sound,
    /// said with a key held (push to talk, or a player's voice on a server): nothing heard in it
    /// is worth saying so
    pub key: bool,
    /// when it started waiting to be heard (lines.rs sets it)
    pub queued: Instant,
}

pub(crate) enum Sound {
    /// a player's voice packets from the server
    Packets(Vec<Vec<u8>>),
    /// the host's microphone, already 16 kHz mono
    Pcm16k(Vec<f32>),
}

/// Whether its server is still there, by the plugin's answers (status.txt fresh), looked at every()
#[derive(Default)]
struct ServerWatch {
    /// looks in a row without an answer
    unanswered: u32,
    /// the server answered since it started
    answered_once: bool,
}

impl ServerWatch {
    fn every(&self) -> Duration {
        Duration::from_secs(if self.unanswered > 0 && self.answered_once { 10 } else { 30 })
    }

    /// One look: Some(why) once it's time to go.
    fn look(&mut self, answered: bool) -> Option<&'static str> {
        if answered {
            self.unanswered = 0;
            self.answered_once = true;
            return None;
        }
        self.unanswered += 1;
        if self.answered_once && self.unanswered >= 2 {
            return Some("the server is gone (its plugin stopped answering)");
        }
        (self.unanswered >= 6).then_some("the server hasn't answered for 3 minutes")
    }
}

fn main() {
    let v: Vec<String> = std::env::args().collect();
    match v.get(1).map(String::as_str) {
        Some("--mic") => return mic::run(&v[2..]),
        Some("--mic-test") => return mic::test(&v[2..]),
        Some("--list-mics") => return mic::list(),
        Some("--files") => return files(&v[2..]),
        _ => {}
    }
    let a = args();
    // (the password file only says where the server's data folder is: requests go through files
    // there, not RCON, so its password never lands in the server's console log; game.rs)
    if let Err(e) = std::fs::metadata(&a.rcon_password_file) {
        eprintln!("ls-voice: can't find the server's data folder ({}): {e}", a.rcon_password_file);
        std::process::exit(1);
    }
    let feed = match UdpSocket::bind(("127.0.0.1", a.feed)) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("ls-voice: can't listen on 127.0.0.1:{}: {e}", a.feed);
            std::process::exit(1);
        }
    };
    // (short: a line that's over is seen within 20 ms, not on the next packet or a 100 ms wait)
    feed.set_read_timeout(Some(Duration::from_millis(20))).ok();

    // the hearing: one thread, one line at a time, so voice keeps coming in while it works; what
    // waits for it is bounded and never old (lines.rs)
    let lines = Arc::new(lines::Lines::default());
    let data = a.rcon_password_file.clone();
    let how = Hearing::new(&a.model, a.threads, &a.language);
    game::Game::beside(std::path::Path::new(&data)).send("state starting");
    let worker = {
        let lines = lines.clone();
        thread::spawn(move || hear(&lines, how, game::Game::beside(std::path::Path::new(&data)), false))
    };

    let console = game::Game::beside(std::path::Path::new(&a.rcon_password_file));
    let mut told: Option<Instant> = None;
    // It lives and dies with its server, not with the app: a server kept running when the app quits
    // keeps its voice. The app stops it with its server; when the app isn't there (closed, crashed) and
    // the server ends, it goes by itself. Once the server has answered: when the plugin's status.txt is
    // stale (60 s; it's written every 10 s, so a map change never gets there) twice in a row, 10 s
    // apart: 70-100 s after the server ends. A server that never answered (still starting, or older
    // plugins) gets three minutes, as before.
    let mut watch = ServerWatch::default();
    let mut talking: HashMap<u32, Talk> = HashMap::new();
    // (who has been heard at all: said once each, so the log shows voice is arriving)
    let mut heard_from: HashSet<u32> = HashSet::new();
    // (said once each: a player whose talk outgrew TALK_BYTES / TALK_PACKETS)
    let mut overflowed: HashSet<u32> = HashSet::new();
    // (said once: whether this game's voice marks the key let go, so lines are heard without the pause)
    let mut key_up_said = false;
    let mut buf = [0u8; 8192];
    println!("ls-voice: listening on 127.0.0.1:{} for the server on port {}", a.feed, a.rcon_port);
    loop {
        // (the server is told where to send, and again now and then: after a restart it has forgotten)
        if due(told, watch.every()) {
            // (the plugin's status.txt, fresh, says the server is up and how the feed is set)
            let sent = console.send(&format!("feed {}", a.feed));
            if sent && console.status().is_some() {
                if watch.unanswered > 0 || console.feed() != Some(a.feed as i64) {
                    println!("ls-voice: the server answers; voice feed {}", console.feed().map(|f| f.to_string()).unwrap_or_else(|| "not set yet".into()));
                }
                watch.look(true);
            } else {
                if watch.unanswered == 0 && sent {
                    println!("ls-voice: the game isn't answering through its files: the server is starting or stopped, or its \
                              Loner-Strike plugins are older than this (gm_extras with the lsvoice channel). Update the server's files.");
                }
                console.sweep();
                if let Some(why) = watch.look(false) {
                    println!("ls-voice: {why}; stopping");
                    std::process::exit(0);
                }
            }
            told = Some(Instant::now());
        }
        if let Ok((n, from)) = feed.recv_from(&mut buf) {
            // "LSV1", slot, userid (4, little-endian), the packet. (Any sender: the socket is on
            // 127.0.0.1, so only this machine reaches it, and a server bound to its LAN address
            // sends from that address on Linux.)
            let _ = from;
            if n > 9 && &buf[..4] == b"LSV1" {
                let userid = u32::from_le_bytes([buf[5], buf[6], buf[7], buf[8]]);
                if heard_from.insert(userid) {
                    println!("ls-voice: voice coming in from #{userid}");
                }
                let now = Instant::now();
                let t = talking.entry(userid).or_insert_with(|| Talk { packets: Vec::new(), first: now, last: now, key_up: false, bytes: 0 });
                if !t.keep(&buf[9..n]) && overflowed.insert(userid) {
                    println!("ls-voice: #{userid} sent more voice in one line than a player can ({} packets, {} KB): the rest of it is dropped", t.packets.len(), t.bytes / 1024);
                }
                t.last = now;
                t.key_up = steam::ends_talk(&buf[9..n]);
                if t.key_up && !key_up_said {
                    key_up_said = true;
                    println!("ls-voice: #{userid}'s voice marks the key let go: lines are heard as soon as it's up");
                }
            }
        }
        let done: Vec<u32> = talking
            .iter()
            .filter(|(_, t)| t.over())
            .map(|(u, _)| *u)
            .collect();
        for userid in done {
            if let Some(t) = talking.remove(&userid) {
                if t.packets.len() >= FEWEST {
                    lines.push(Clip { who: userid.to_string(), sound: Sound::Packets(t.packets), key: true, queued: Instant::now() });
                }
            }
        }
        if worker.is_finished() {
            eprintln!("ls-voice: the hearing stopped");
            let _ = worker.join();
            std::process::exit(1);
        }
    }
}

/// Whisper's audio context for a line `samples` long at 16 kHz: 50 steps a second, a margin, at
/// least 384 (much less and it starts making things up), at most the full 1500 (30 s).
/// Whether `every` has gone by since `last` (None: never yet, so it's due now). "Never" isn't an Instant
/// set back an hour: an Instant counts from the computer's start on Windows, so subtracting an hour from
/// now panics in its first hour (2026-12-18: a server's ls-voice died at every start 17 minutes after a
/// reboot, three times, and its server had no voice orders from then on).
pub(crate) fn due(last: Option<Instant>, every: Duration) -> bool {
    last.map_or(true, |t| t.elapsed() > every)
}

fn audio_ctx(samples: usize) -> i32 {
    ((samples / 320) as i32 + 128).clamp(384, 1500)
}

/// How lines are heard: the model, its threads, the language.
pub(crate) struct Hearing {
    pub model: String,
    pub threads: i32,
    /// Whisper's code (lang.rs)
    pub lang: &'static str,
}

impl Hearing {
    pub fn new(model: &str, threads: i32, language: &str) -> Hearing {
        Hearing { model: model.to_string(), threads, lang: lang::whisper(language) }
    }
}

/// Whisper, loaded: sound in, words out.
struct Ear {
    _ctx: whisper_rs::WhisperContext,
    state: whisper_rs::WhisperState,
    threads: i32,
    lang: &'static str,
    /// the prompt's form (lang::hint_as): "full" except when testing others
    hint: String,
}

/// The exit code that tells the app Whisper couldn't start on the graphics card (the ls-voice-vk build):
/// the app then uses the processor's build. Every other ending (the server gone: 0; a microphone or
/// start-up problem: 1, 2) leaves the card alone (S-024). (voice.rs CARD_INIT_FAILED)
const CARD_INIT_FAILED: i32 = 3;

/// Why Whisper didn't load, and whether the graphics card is to blame
#[derive(Debug)]
struct LoadError {
    why: String,
    card: bool,
}

/// A load that failed with the model file there: on the card's build, the card couldn't take it
fn card_to_blame(model: &str) -> bool {
    cfg!(feature = "vulkan") && std::fs::metadata(model).is_ok_and(|m| m.is_file() && m.len() > 0)
}

impl Ear {
    fn load(how: &Hearing) -> Result<Ear, LoadError> {
        whisper_rs::install_logging_hooks();
        let ctx = whisper_rs::WhisperContext::new_with_params(&how.model, whisper_rs::WhisperContextParameters::default())
            .map_err(|e| LoadError { why: format!("can't load the model {}: {e:?}", how.model), card: card_to_blame(&how.model) })?;
        // (base.en and the like know English only: told another language, they'd still write English)
        if how.lang != "en" && !ctx.is_multilingual() {
            return Err(LoadError { why: format!("the model {} knows English only, not {}", how.model, how.lang), card: false });
        }
        let state = ctx.create_state().map_err(|e| LoadError { why: format!("can't start the model: {e:?}"), card: card_to_blame(&how.model) })?;
        Ok(Ear { _ctx: ctx, state, threads: how.threads, lang: how.lang, hint: "full".into() })
    }

    /// What Whisper hears in a line (16 kHz mono), as it wrote it.
    fn hear(&mut self, audio: &[f32], names: &[String]) -> Result<String, String> {
        let hint = lang::hint_as(self.lang, names, &self.hint);
        let mut p = whisper_rs::FullParams::new(whisper_rs::SamplingStrategy::Greedy { best_of: 1 });
        p.set_n_threads(self.threads);
        p.set_language(Some(self.lang));
        p.set_no_timestamps(true);
        p.set_single_segment(true);
        p.set_no_context(true);
        p.set_suppress_blank(true);
        p.set_print_special(false);
        p.set_print_progress(false);
        p.set_print_realtime(false);
        p.set_print_timestamps(false);
        p.set_initial_prompt(&hint);
        // Whisper hears 30 s at a time, padding a short line with silence, and that padding is
        // most of the work: told how long the line really is (in its 20 ms steps, with room to
        // spare), a 2 s line takes a fraction of the time.
        p.set_audio_ctx(audio_ctx(audio.len()));
        self.state.full(p, audio).map_err(|e| format!("couldn't hear a line: {e:?}"))?;
        let mut heard = String::new();
        for seg in self.state.as_iter() {
            if let Ok(s) = seg.to_str_lossy() {
                heard.push_str(&s);
            }
        }
        Ok(heard)
    }
}

/// The exit code for a load that failed: CARD_INIT_FAILED when the card is to blame, else 1
fn load_exit(e: &LoadError) -> i32 {
    if e.card {
        CARD_INIT_FAILED
    } else {
        1
    }
}

/// What a line Whisper heard becomes: the cleaned words; None for silence and made-up lines.
fn understand(heard: &str, names: &[String], lang: &'static str) -> Option<String> {
    if clean::junk(heard, lang) {
        return None;
    }
    Some(clean::clean(heard, names, lang).replace('"', "'").replace(';', ",")).filter(|l| !l.is_empty())
}

/// Lines in, text out to the bots. `app`: Play voice, telling the app what's going on (mic.rs).
pub(crate) fn hear(lines: &lines::Lines, how: Hearing, console: game::Game, app: bool) {
    let mut ear = match Ear::load(&how) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("ls-voice: {}", e.why);
            if e.card {
                eprintln!("ls-voice: Whisper couldn't start on the graphics card");
            }
            std::process::exit(load_exit(&e));
        }
    };
    // (one short quiet line first: Whisper's first run sets up its buffers, so the host's first line
    // isn't the slow one)
    let t0 = Instant::now();
    let _ = ear.hear(&vec![0.0f32; 16000], &[]);
    println!("ls-voice: model loaded and warmed up ({} ms warm-up)", t0.elapsed().as_millis());
    if app {
        println!("@ready");
    }
    console.send("state ready");
    println!("ls-voice: hearing {}", how.lang);
    // who's on the server (bot names), looked up now and then
    let mut names: Vec<String> = Vec::new();
    let mut looked: Option<Instant> = None;
    let mut undecoded = 0;
    // (said once each: a player whose packets claimed more sound than real ones carry, SC-1)
    let mut cut_said: HashSet<String> = HashSet::new();
    let mut dropped_said: Option<Instant> = None;
    loop {
        // (what fell behind, said at most every 10 s)
        if due(dropped_said, Duration::from_secs(10)) {
            let d = lines.take_dropped();
            if d.any() {
                println!(
                    "ls-voice: hearing fell behind: {} lines dropped unheard ({} waited over {} s, {} had a newer line from the same player, {} for room)",
                    d.stale + d.replaced + d.full,
                    d.stale,
                    lines::STALE.as_secs(),
                    d.replaced,
                    d.full
                );
                dropped_said = Some(Instant::now());
            }
        }
        let Some(clip) = lines.next(Duration::from_secs(1)) else { continue };
        let t0 = Instant::now();
        let (audio, dumped) = match clip.sound {
            Sound::Pcm16k(a) => {
                let s16: Vec<i16> = a.iter().map(|x| (x.clamp(-1.0, 1.0) * 32767.0) as i16).collect();
                let dumped = dump_clip(&s16, 16000, &a);
                (a, dumped)
            }
            Sound::Packets(packets) => {
                let d = steam::decode(&packets);
                let rate = d.rate;
                if d.cut() && cut_said.insert(clip.who.clone()) {
                    println!(
                        "ls-voice: #{}'s voice claimed {:.1}s of sound in {} packets, more than real packets carry: cut to {:.1}s",
                        clip.who,
                        d.claimed as f64 / rate as f64,
                        packets.len(),
                        d.pcm.len() as f64 / rate as f64
                    );
                }
                let pcm = d.pcm;
                if pcm.len() < rate as usize / 4 {
                    // (said the first few times: voice arriving that never turns into sound is a format problem)
                    if undecoded < 3 && pcm.len() < rate as usize / 50 {
                        undecoded += 1;
                        eprintln!("ls-voice: #{}: {} voice packets that didn't decode (not the Steam/Opus voice it knows?)", clip.who, packets.len());
                    }
                    continue;
                }
                // (a line that's mostly silence never reaches Whisper: it makes words up in it. Play
                // voice's lines are cut from the microphone by segment.rs, which has its own measure)
                let Some(sound) = steam::sound_only(&pcm, rate) else {
                    if clip.key && pcm.len() as u64 * 16000 >= MISS_SAMPLES as u64 * rate as u64 {
                        console.send(&format!("miss {}", clip.who));
                    }
                    continue;
                };
                let audio = steam::to_16k(&sound, rate);
                let dumped = dump_clip(&sound, rate, &audio);
                (audio, dumped)
            }
        };
        if due(looked, Duration::from_secs(10)) {
            let (bots, _) = console.status().unwrap_or_default();
            names = clean::name_parts(&bots);
            looked = Some(Instant::now());
        }
        let heard = match ear.hear(&audio, &names) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("ls-voice: {e}");
                continue;
            }
        };
        let Some(line) = understand(&heard, &names, how.lang) else {
            // (a tap of the key isn't worth a "didn't catch that")
            if clip.key && audio.len() >= MISS_SAMPLES {
                console.send(&format!("miss {}", clip.who));
            }
            continue;
        };
        println!("ls-voice: #{} ({:.1}s of talk, heard in {} ms): {}", clip.who, audio.len() as f32 / 16000.0, t0.elapsed().as_millis(), line);
        // (LS_VOICE_DUMP set: Whisper's own words too, and where the sound went)
        if let Some(d) = &dumped {
            println!("ls-voice:   whisper heard: {:?} sound: {}", heard.trim(), d);
        }
        // (what was heard, shown to whoever said it alone; then to the bots)
        console.send(&format!("heard {} {}", clip.who, line));
        console.send(&format!("ask {} {}", clip.who, line));
        if app {
            println!("@heard {line}");
        }
    }
}

/// `ls-voice --files --model <ggml> [--language <code>] [--threads <n>] [--names "Derek S.,Gill"]
/// [--hint full|terms|none] <wav>...`: each recording heard as a line from the game would be, one
/// tab-separated line each: the file, how long hearing it took (ms), Whisper's words, and what would
/// go to the bots ("-" for a line dropped as junk).
fn files(v: &[String]) {
    let (mut model, mut language, mut threads, mut bots) = (String::new(), String::new(), 4, String::new());
    let mut wavs = Vec::new();
    let mut hint = "full".to_string();
    let mut i = 0;
    while i < v.len() {
        let val = v.get(i + 1).cloned().unwrap_or_default();
        match v[i].as_str() {
            "--model" => model = val,
            "--language" => language = val,
            "--threads" => threads = val.parse().unwrap_or(4),
            "--names" => bots = val,
            "--hint" => hint = val,
            f => {
                wavs.push(f.to_string());
                i += 1;
                continue;
            }
        }
        i += 2;
    }
    let mut how = Hearing::new(&model, threads, &language);
    // (any language Whisper knows, for measuring ones the app doesn't ship: "kk", "mn")
    let raw = language.trim().to_ascii_lowercase();
    if how.lang == "en" && raw.len() == 2 && raw != "en" && raw.chars().all(|c| c.is_ascii_lowercase()) {
        how.lang = Box::leak(raw.into_boxed_str());
    }
    let mut ear = Ear::load(&how).unwrap_or_else(|e| {
        eprintln!("ls-voice: {}", e.why);
        std::process::exit(load_exit(&e));
    });
    ear.hint = hint;
    let names = clean::name_parts(&bots.split(',').map(|b| b.trim().to_string()).filter(|b| !b.is_empty()).collect::<Vec<_>>());
    for w in wavs {
        let Some((pcm, rate)) = std::fs::read(&w).ok().and_then(|b| segment::read_wav(&b)) else {
            println!("{w}\t0\t(not a wav it can read)\t-");
            continue;
        };
        let audio = if rate == 16000 {
            pcm
        } else {
            let mut out = Vec::new();
            segment::Resampler::new(rate).push(&pcm, &mut out);
            out
        };
        let t0 = Instant::now();
        let heard = ear.hear(&audio, &names).unwrap_or_default();
        let whisper_ms = t0.elapsed().as_millis();
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ").trim().to_string();
        let line = understand(&heard, &names, how.lang).map(|l| flat(&l)).unwrap_or("-".into());
        println!("{w}\t{whisper_ms}\t{}\t{line}", flat(&heard));
    }
}

/// With LS_VOICE_DUMP=<folder>: each line's sound as WAV files there, as it came (`-in.wav`, at
/// its own rate) and as Whisper got it (`-16k.wav`), for checking what it really heard.
fn dump_clip(pcm: &[i16], rate: u32, audio: &[f32]) -> Option<String> {
    let dir = std::env::var_os("LS_VOICE_DUMP")?;
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).ok()?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_millis();
    let a = dir.join(format!("{stamp}-in.wav"));
    let b = dir.join(format!("{stamp}-16k.wav"));
    write_wav(&a, pcm, rate).ok()?;
    let s16: Vec<i16> = audio.iter().map(|x| (x.clamp(-1.0, 1.0) * 32767.0) as i16).collect();
    write_wav(&b, &s16, 16000).ok()?;
    Some(b.display().to_string())
}

fn write_wav(path: &std::path::Path, s: &[i16], rate: u32) -> std::io::Result<()> {
    use std::io::Write;
    let data = (s.len() * 2) as u32;
    let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
    f.write_all(b"RIFF")?;
    f.write_all(&(36 + data).to_le_bytes())?;
    f.write_all(b"WAVEfmt ")?;
    f.write_all(&16u32.to_le_bytes())?;
    f.write_all(&1u16.to_le_bytes())?;
    f.write_all(&1u16.to_le_bytes())?;
    f.write_all(&rate.to_le_bytes())?;
    f.write_all(&(rate * 2).to_le_bytes())?;
    f.write_all(&2u16.to_le_bytes())?;
    f.write_all(&16u16.to_le_bytes())?;
    f.write_all(b"data")?;
    f.write_all(&data.to_le_bytes())?;
    for x in s {
        f.write_all(&x.to_le_bytes())?;
    }
    f.flush()
}

#[cfg(test)]
mod server_watch_tests {
    use super::ServerWatch;
    use std::time::Duration;

    #[test]
    fn a_server_that_answered_and_went_ends_it_within_two_looks() {
        let mut w = ServerWatch::default();
        assert_eq!(w.every(), Duration::from_secs(30));
        assert!(w.look(true).is_none());
        // (one look without an answer: a stale status.txt, looked at again 10 s later)
        assert!(w.look(false).is_none());
        assert_eq!(w.every(), Duration::from_secs(10));
        assert!(w.look(false).is_some());
    }

    #[test]
    fn one_missed_look_then_an_answer_keeps_it() {
        let mut w = ServerWatch::default();
        w.look(true);
        assert!(w.look(false).is_none());
        assert!(w.look(true).is_none());
        assert_eq!(w.every(), Duration::from_secs(30));
        assert!(w.look(false).is_none());
    }

    #[test]
    fn a_server_that_never_answered_gets_three_minutes() {
        let mut w = ServerWatch::default();
        for _ in 0..5 {
            assert!(w.look(false).is_none());
            assert_eq!(w.every(), Duration::from_secs(30));
        }
        assert!(w.look(false).is_some());
    }
}

#[cfg(test)]
mod card_exit_tests {
    use super::{card_to_blame, load_exit, LoadError, CARD_INIT_FAILED};

    /// S-024: only a load the card is to blame for ends with the card's code; the app keeps Whisper on
    /// the card for every other ending
    #[test]
    fn only_the_card_failing_ends_with_the_card_code() {
        assert_eq!(load_exit(&LoadError { why: String::new(), card: true }), CARD_INIT_FAILED);
        assert_eq!(load_exit(&LoadError { why: String::new(), card: false }), 1);
        // (no model file: never the card's fault)
        assert!(!card_to_blame("no/such/model.bin"));
        // the model there: the card's fault only on the card's build
        let f = std::env::temp_dir().join(format!("ls-voice-model-{}.bin", std::process::id()));
        std::fs::write(&f, b"ggml").unwrap();
        assert_eq!(card_to_blame(&f.to_string_lossy()), cfg!(feature = "vulkan"));
        let _ = std::fs::remove_file(&f);
        // (the server gone, a microphone problem: other codes)
        assert!(![0, 1, 2].contains(&CARD_INIT_FAILED));
    }
}

#[cfg(test)]
mod due_tests {
    use super::due;
    use std::time::{Duration, Instant};

    #[test]
    fn never_yet_is_due_however_long_the_wait_and_however_young_the_clock() {
        // (no Instant earlier than the computer's start is needed: this held at any uptime)
        assert!(due(None, Duration::from_secs(3600)));
        assert!(due(None, Duration::from_secs(u64::MAX / 4)));
        assert!(!due(Some(Instant::now()), Duration::from_secs(60)));
        let then = Instant::now();
        std::thread::sleep(Duration::from_millis(30));
        assert!(due(Some(then), Duration::from_millis(10)));
    }

    #[test]
    fn no_instant_is_set_back_by_subtracting() {
        // (subtracting d from now panics when the computer has been up less than d (Windows counts from its
        // start)): every source file of ls-voice, read as written
        for (name, src) in [("main.rs", include_str!("main.rs")), ("mic.rs", include_str!("mic.rs")), ("game.rs", include_str!("game.rs")),
            ("segment.rs", include_str!("segment.rs")), ("steam.rs", include_str!("steam.rs")), ("clean.rs", include_str!("clean.rs")),
            ("lang.rs", include_str!("lang.rs")), ("lines.rs", include_str!("lines.rs"))]
        {
            let bad = ["Instant", "::now() - "].concat();
            assert!(!src.contains(&bad), "{name} sets an Instant back by subtracting");
        }
    }
}

#[cfg(test)]
mod talk_tests {
    use super::{Talk, TALK_BYTES, TALK_PACKETS};
    use std::time::Instant;

    /// SC-1: a player's talk is kept up to a size, however many 4 KB packets come before it ends
    #[test]
    fn a_talk_holds_only_so_much() {
        let now = Instant::now();
        let mut t = Talk { packets: Vec::new(), first: now, last: now, key_up: false, bytes: 0 };
        let big = vec![0u8; 4096];
        let kept = (0..5000).filter(|_| t.keep(&big)).count();
        assert!(t.bytes <= TALK_BYTES && kept == TALK_BYTES / 4096, "{kept} kept, {} bytes", t.bytes);
        // (small packets: up to TALK_PACKETS)
        let mut t = Talk { packets: Vec::new(), first: now, last: now, key_up: false, bytes: 0 };
        let kept = (0..5000).filter(|_| t.keep(&[0u8; 20])).count();
        assert_eq!(kept, TALK_PACKETS);
        // (the game's own: 12 s of 60 ms packets of ~110 bytes, all kept)
        let mut t = Talk { packets: Vec::new(), first: now, last: now, key_up: false, bytes: 0 };
        assert!((0..200).all(|_| t.keep(&[0u8; 110])));
    }
}
