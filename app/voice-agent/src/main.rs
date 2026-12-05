//! ls-voice: players' voice to text for the bots (the app's Advanced Bot Interaction).
//!
//! The game server (Loner-Strike's engine, sv_ls_voice_feed) hands every voice packet a player
//! sends to 127.0.0.1:<feed port>. Each player's talking is cut into lines at a short pause,
//! turned into text with Whisper (on this machine: nothing leaves it), tidied, and given to the
//! bots as if typed in team chat, through the server's console (gm_botchat_ask).
//!
//!   ls-voice --feed <port> --rcon-port <port> --rcon-password-file <file> --model <ggml model>
//!            [--threads <n>] [--intent <ls-intent program> --intent-model <gguf>]
//!
//! With --intent, each line is also given to ls-intent (the small model that turns loosely worded
//! lines into the commands the bots know); its answer is used when it's one of those.
//!
//! `ls-voice --mic ...` is Play voice instead: the host's own microphone, for a game hosted from
//! the game itself (mic.rs).

mod clean;
mod game;
mod mic;
mod segment;
mod steam;

use std::collections::{HashMap, HashSet};
use std::net::UdpSocket;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

/// Quiet this long and a line is over.
const PAUSE: Duration = Duration::from_millis(600);
/// A line this long is sent on even mid-talk (someone holding the key and rambling).
const LONGEST: Duration = Duration::from_secs(12);
/// Fewer packets than this is a key tap, not speech.
const FEWEST: usize = 4;

struct Args {
    feed: u16,
    rcon_port: u16,
    rcon_password_file: String,
    model: String,
    threads: i32,
    intent: String,
    intent_model: String,
}

fn args() -> Args {
    let mut a = Args { feed: 0, rcon_port: 27015, rcon_password_file: String::new(), model: String::new(), threads: 2, intent: String::new(), intent_model: String::new() };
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
            "--intent" => a.intent = val,
            "--intent-model" => a.intent_model = val,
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
}

/// A finished line, waiting to be heard: who said it ("<userid>", or "host" for Play voice,
/// which the plugin turns into the host's userid) and the sound.
pub(crate) struct Clip {
    pub who: String,
    pub sound: Sound,
}

pub(crate) enum Sound {
    /// a player's voice packets from the server
    Packets(Vec<Vec<u8>>),
    /// the host's microphone, already 16 kHz mono
    Pcm16k(Vec<f32>),
}

fn main() {
    let v: Vec<String> = std::env::args().collect();
    match v.get(1).map(String::as_str) {
        Some("--mic") => return mic::run(&v[2..]),
        Some("--mic-test") => return mic::test(&v[2..]),
        Some("--list-mics") => return mic::list(),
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
    feed.set_read_timeout(Some(Duration::from_millis(100))).ok();

    // the hearing: one thread, one line at a time, so voice keeps coming in while it works
    let (tx, rx) = mpsc::channel::<Clip>();
    let (model, threads, data) = (a.model.clone(), a.threads, a.rcon_password_file.clone());
    let intent = (!a.intent.is_empty() && !a.intent_model.is_empty()).then(|| (a.intent.clone(), a.intent_model.clone()));
    let worker = thread::spawn(move || hear(rx, &model, threads, game::Game::beside(std::path::Path::new(&data)), intent, false));

    let console = game::Game::beside(std::path::Path::new(&a.rcon_password_file));
    let mut told = Instant::now() - Duration::from_secs(3600);
    // (its server gone for a few minutes, and no app to stop it: a crash, or the server ended by hand)
    let mut unanswered = 0;
    let mut talking: HashMap<u32, Talk> = HashMap::new();
    // (who has been heard at all: said once each, so the log shows voice is arriving)
    let mut heard_from: HashSet<u32> = HashSet::new();
    let mut buf = [0u8; 8192];
    println!("ls-voice: listening on 127.0.0.1:{} for the server on port {}", a.feed, a.rcon_port);
    loop {
        // (the server is told where to send, and again now and then: after a restart it has forgotten)
        if told.elapsed() > Duration::from_secs(30) {
            // (the plugin's status.txt, fresh, says the server is up and how the feed is set)
            let sent = console.send(&format!("feed {}", a.feed));
            if sent && console.status().is_some() {
                if unanswered > 0 || console.feed() != Some(a.feed as i64) {
                    println!("ls-voice: the server answers; voice feed {}", console.feed().map(|f| f.to_string()).unwrap_or_else(|| "not set yet".into()));
                }
                unanswered = 0;
            } else {
                if unanswered == 0 && sent {
                    println!("ls-voice: the game isn't answering through its files: the server is starting or stopped, or its \
                              Loner-Strike plugins are older than this (gm_extras with the lsvoice channel). Update the server's files.");
                }
                console.sweep();
                unanswered += 1;
                if unanswered >= 6 {
                    println!("ls-voice: the server hasn't answered for 3 minutes; stopping");
                    std::process::exit(0);
                }
            }
            told = Instant::now();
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
                let t = talking.entry(userid).or_insert_with(|| Talk { packets: Vec::new(), first: now, last: now });
                t.packets.push(buf[9..n].to_vec());
                t.last = now;
            }
        }
        let done: Vec<u32> = talking
            .iter()
            .filter(|(_, t)| t.last.elapsed() > PAUSE || t.first.elapsed() > LONGEST)
            .map(|(u, _)| *u)
            .collect();
        for userid in done {
            if let Some(t) = talking.remove(&userid) {
                if t.packets.len() >= FEWEST && tx.send(Clip { who: userid.to_string(), sound: Sound::Packets(t.packets) }).is_err() {
                    eprintln!("ls-voice: the hearing stopped");
                    let _ = worker.join();
                    std::process::exit(1);
                }
            }
        }
    }
}

/// Whisper's audio context for a line `samples` long at 16 kHz: 50 steps a second, a margin, at
/// least 384 (much less and it starts making things up), at most the full 1500 (30 s).
fn audio_ctx(samples: usize) -> i32 {
    ((samples / 320) as i32 + 128).clamp(384, 1500)
}

/// ls-intent, running: a line in, its answer out.
struct Intent {
    child: std::process::Child,
    to: std::process::ChildStdin,
    from: std::io::BufReader<std::process::ChildStdout>,
}

impl Intent {
    fn start(program: &str, model: &str, threads: i32) -> Option<Intent> {
        use std::process::{Command, Stdio};
        let mut cmd = Command::new(program);
        // (no console window of its own on Windows)
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd
            .args(["--model", model, "--threads", &threads.to_string()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| eprintln!("ls-voice: ls-intent didn't start ({e}); lines go to the bots as heard"))
            .ok()?;
        let to = child.stdin.take()?;
        let from = std::io::BufReader::new(child.stdout.take()?);
        Some(Intent { child, to, from })
    }

    fn ask(&mut self, bots: &str, places: &str, heard: &str) -> Option<String> {
        use std::io::{BufRead, Write};
        let clean = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        writeln!(self.to, "{}\t{}\t{}", clean(bots), clean(places), clean(heard)).ok()?;
        self.to.flush().ok()?;
        let mut line = String::new();
        self.from.read_line(&mut line).ok()?;
        let line = line.trim().to_string();
        (!line.is_empty()).then_some(line)
    }
}

impl Drop for Intent {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

/// Lines in, text out to the bots. `app`: Play voice, telling the app what's going on (mic.rs).
pub(crate) fn hear(rx: mpsc::Receiver<Clip>, model: &str, threads: i32, console: game::Game, intent: Option<(String, String)>, app: bool) {
    let mut understanding = intent.as_ref().and_then(|(p, m)| Intent::start(p, m, threads));
    whisper_rs::install_logging_hooks();
    let ctx = match whisper_rs::WhisperContext::new_with_params(model, whisper_rs::WhisperContextParameters::default()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("ls-voice: can't load the model {model}: {e:?}");
            std::process::exit(1);
        }
    };
    let mut state = match ctx.create_state() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("ls-voice: can't start the model: {e:?}");
            std::process::exit(1);
        }
    };
    if app {
        println!("@ready");
    }
    // who's on the server (bot names, the map), looked up now and then
    let mut names: Vec<String> = Vec::new();
    let mut map = String::new();
    let mut looked = Instant::now() - Duration::from_secs(3600);
    let mut undecoded = 0;
    for clip in rx {
        let t0 = Instant::now();
        let (audio, dumped) = match clip.sound {
            Sound::Pcm16k(a) => {
                let s16: Vec<i16> = a.iter().map(|x| (x.clamp(-1.0, 1.0) * 32767.0) as i16).collect();
                let dumped = dump_clip(&s16, 16000, &a);
                (a, dumped)
            }
            Sound::Packets(packets) => {
                let pcm = steam::decode(&packets);
                let rate = steam::rate(&packets);
                if pcm.len() < rate as usize / 4 {
                    // (said the first few times: voice arriving that never turns into sound is a format problem)
                    if undecoded < 3 && pcm.len() < rate as usize / 50 {
                        undecoded += 1;
                        eprintln!("ls-voice: #{}: {} voice packets that didn't decode (not the Steam/Opus voice it knows?)", clip.who, packets.len());
                    }
                    continue;
                }
                let audio = steam::to_16k(&pcm, rate);
                let dumped = dump_clip(&pcm, rate, &audio);
                (audio, dumped)
            }
        };
        if looked.elapsed() > Duration::from_secs(10) {
            let (bots, m) = console.status().unwrap_or_default();
            names = clean::name_parts(&bots);
            map = m;
            looked = Instant::now();
        }
        let hint = format!(
            "Counter-Strike team voice. Players: {}. Places: A site, B site, long, short, mid, catwalk, tunnels, ct spawn, t spawn, \
             ramp, connector, banana, apartments, pit, heaven, vents, hostages. AWP, AK, M4, deagle, rotate, plant, defuse, rush, \
             eco, force, save, flash, smoke.",
            names.join(", ")
        );
        let mut p = whisper_rs::FullParams::new(whisper_rs::SamplingStrategy::Greedy { best_of: 1 });
        p.set_n_threads(threads);
        p.set_language(Some("en"));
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
        if let Err(e) = state.full(p, &audio) {
            eprintln!("ls-voice: couldn't hear a line: {e:?}");
            continue;
        }
        let mut heard = String::new();
        for seg in state.as_iter() {
            if let Ok(s) = seg.to_str_lossy() {
                heard.push_str(&s);
            }
        }
        if clean::junk(&heard) {
            continue;
        }
        let line = clean::clean(&heard, &names);
        if line.is_empty() {
            continue;
        }
        // (the understanding model, when it's there: a loosely worded line as the command it is)
        let answer = understanding.as_mut().and_then(|u| {
            let bots = names.iter().map(|n| n.to_lowercase()).collect::<Vec<_>>().join(", ");
            u.ask(&bots, clean::places(&map), &line)
        });
        if understanding.is_some() && answer.is_none() {
            eprintln!("ls-voice: ls-intent stopped answering; lines go to the bots as heard");
            understanding = None;
        }
        let raw = line.clone();
        let line = clean::with_intent(&line, answer.as_deref(), &names);
        println!("ls-voice: #{} ({:.1}s of talk, heard in {} ms): {}", clip.who, audio.len() as f32 / 16000.0, t0.elapsed().as_millis(), line);
        // (LS_VOICE_DUMP set: Whisper's own words too, and where the sound went, when the
        // understanding model changed them)
        if let Some(d) = &dumped {
            println!("ls-voice:   whisper heard: {:?} (before cleanup: {:?}) intent: {:?} sound: {}", raw, heard.trim(), answer, d);
        } else if raw != line {
            println!("ls-voice:   whisper heard: {:?}", raw);
        }
        console.send(&format!("ask {} {}", clip.who, line));
        if app {
            println!("@heard {line}");
        }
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
