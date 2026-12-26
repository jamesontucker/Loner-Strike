//! Play voice: the host's own microphone, for a game hosted from Play (the game's own listen
//! server has no voice feed: that's in Loner-Strike's server engine only).
//!
//!   ls-voice --mic --data <game's data/gamemodes folder> --model <ggml model> [--listen always|ptt]
//!            [--device <microphone name>] [--threads <n>] [--language <code>]
//!            [--wav <file>]
//!   ls-voice --mic-test [--device <name>]     the level only, for the settings' meter
//!   ls-voice --list-mics                      the microphones, one per line ("*" before the default)
//!
//! The app starts it while Play hosts a map with voice on, and ends it by closing its stdin
//! (so it also ends when the app does, however that happens). Lines for the app on stdout:
//!   @mic <name>    the microphone it opened        @ready        the model is loaded
//!   @level <0..1>  ten times a second              @talk 1|0     a line is being heard, or not
//!   @ptt 1|0       the push-to-talk key            @heard <line> what went to the bots
//!   @error <text>  why it can't listen
//! Everything else is its log.
//!
//! Lines go to the game the same way as from a server's voice: files in the data folder's
//! lsvoice/ that gm_extras reads twenty times a second ("ask host <words>": the plugin puts in the
//! host's userid). Push to talk comes back the same way: the host's voice key runs `ls_ptt 1` /
//! `ls_ptt 0` (an alias the app writes into userconfig.cfg), and gm_extras writes lsvoice/ptt.txt.
//!
//! --wav reads a recording in place of the microphone, in real time (the end-to-end test hook);
//! with --listen ptt the key is still read from ptt.txt.

use crate::segment::{self, Mode, Segmenter, FRAME};
use crate::{game, Clip, Sound};
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How long a line heard before the game answers is kept for it, and how many
const HOLD: Duration = Duration::from_secs(20);
const HOLD_MAX: usize = 4;

pub struct Args {
    pub data: String,
    pub model: String,
    pub mode: Mode,
    pub device: String,
    pub threads: i32,
    pub wav: String,
    /// what the host talks in (lang.rs); English when left out
    pub language: String,
}

pub fn parse(v: &[String]) -> Result<Args, String> {
    let mut a = Args { data: String::new(), model: String::new(), mode: Mode::Always, device: String::new(), threads: 2, wav: String::new(), language: String::new() };
    let mut i = 0;
    while i < v.len() {
        let val = v.get(i + 1).cloned().ok_or_else(|| format!("{} needs a value", v[i]))?;
        match v[i].as_str() {
            "--data" => a.data = val,
            "--model" => a.model = val,
            "--listen" => {
                a.mode = match val.as_str() {
                    "always" => Mode::Always,
                    "ptt" => Mode::PushToTalk,
                    _ => return Err(format!("--listen is always or ptt, not {val}")),
                }
            }
            "--device" => a.device = val,
            "--threads" => a.threads = val.parse().unwrap_or(2),
            "--wav" => a.wav = val,
            "--language" => a.language = val,
            other => return Err(format!("unknown option {other}")),
        }
        i += 2;
    }
    Ok(a)
}

/// The push-to-talk key as the plugin last wrote it (lsvoice/ptt.txt: "1" or "0"). None while
/// the file isn't there (between the plugin's delete and rename): no change.
pub fn read_ptt(dir: &Path) -> Option<bool> {
    let t = std::fs::read_to_string(dir.join("ptt.txt")).ok()?;
    match t.trim() {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

/// The app closed its end: time to go (the microphone is never left open behind it).
fn end_with_stdin() {
    std::thread::spawn(|| {
        let stdin = std::io::stdin();
        let mut line = String::new();
        while let Ok(n) = stdin.lock().read_line(&mut line) {
            if n == 0 {
                break;
            }
            line.clear();
        }
        std::process::exit(0);
    });
}

/// Sound from somewhere, a piece at a time, mono at its own rate.
enum Input {
    #[cfg(any(windows, target_os = "macos", feature = "mic"))]
    /// (no stream on Linux through the sound server: its reader thread feeds `rx`)
    Mic { _stream: Option<cpal::Stream>, rx: mpsc::Receiver<Vec<f32>> },
    Wav { samples: Vec<f32>, at: usize, started: Instant },
}

impl Input {
    /// The next pieces (waits up to 20 ms for the microphone).
    fn next(&mut self, rate: u32) -> Result<Vec<f32>, String> {
        match self {
            #[cfg(any(windows, target_os = "macos", feature = "mic"))]
            Input::Mic { rx, .. } => match rx.recv_timeout(Duration::from_millis(20)) {
                Ok(v) => Ok(v),
                Err(mpsc::RecvTimeoutError::Timeout) => Ok(Vec::new()),
                Err(mpsc::RecvTimeoutError::Disconnected) => Err("the microphone stopped".into()),
            },
            Input::Wav { samples, at, started, .. } => {
                std::thread::sleep(Duration::from_millis(10));
                // in real time, then quiet (so the last line gets its pause)
                let due = (started.elapsed().as_secs_f64() * rate as f64) as usize;
                let mut out = Vec::new();
                while *at < due {
                    out.push(samples.get(*at).copied().unwrap_or(0.0));
                    *at += 1;
                }
                Ok(out)
            }
        }
    }
}

#[cfg(any(windows, target_os = "macos", feature = "mic"))]
fn open_mic(name: &str) -> Result<(Input, u32, String), String> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let host = cpal::default_host();
    // (Linux: the sound server's microphones through it, the sound cards' through ALSA: linux::choose)
    #[cfg(target_os = "linux")]
    let (device, label) = {
        let c = linux::choose(name);
        if let Some(source) = &c.pulse {
            match linux::pulse::open(source.as_deref()) {
                Ok(rx) => return Ok((Input::Mic { _stream: None, rx }, linux::pulse::RATE, c.label.unwrap_or_else(|| "microphone".into()))),
                // (one of the server's microphones, picked by name: said, not swapped for another)
                Err(e) if source.is_some() => return Err(format!("the microphone can't be opened ({e})")),
                Err(e) => eprintln!("ls-voice: no sound server ({e}): ALSA's default"),
            }
        }
        (c.alsa.and_then(|n| host.input_devices().ok().and_then(|mut l| l.find(|d| d.name().is_ok_and(|x| x == n)))), c.label)
    };
    #[cfg(not(target_os = "linux"))]
    let (device, label) = if name.is_empty() {
        (None, None)
    } else {
        (host.input_devices().ok().and_then(|mut l| l.find(|d| d.name().is_ok_and(|n| n == name))), None::<String>)
    };
    // (a microphone that's gone: the default one, said in @mic)
    let device = device.or_else(|| host.default_input_device()).ok_or("no microphone found")?;
    let dev_name = label.unwrap_or_else(|| device.name().unwrap_or_else(|_| "microphone".into()));
    let config = device.default_input_config().map_err(|e| format!("the microphone can't be opened ({e}){}", open_hint()))?;
    let rate = config.sample_rate().0;
    let channels = config.channels() as usize;
    let (tx, rx) = mpsc::sync_channel::<Vec<f32>>(256);
    let err = |e: cpal::StreamError| eprintln!("ls-voice: microphone: {e}");
    let cfg: cpal::StreamConfig = config.clone().into();
    // (never blocks the audio thread: a piece is dropped if the reader falls behind)
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device.build_input_stream(&cfg, move |d: &[f32], _: &_| drop(tx.try_send(segment::mono(d, channels))), err, None),
        cpal::SampleFormat::I16 => device.build_input_stream(
            &cfg,
            move |d: &[i16], _: &_| {
                let f: Vec<f32> = d.iter().map(|s| *s as f32 / 32768.0).collect();
                drop(tx.try_send(segment::mono(&f, channels)))
            },
            err,
            None,
        ),
        cpal::SampleFormat::U16 => device.build_input_stream(
            &cfg,
            move |d: &[u16], _: &_| {
                let f: Vec<f32> = d.iter().map(|s| (*s as f32 - 32768.0) / 32768.0).collect();
                drop(tx.try_send(segment::mono(&f, channels)))
            },
            err,
            None,
        ),
        cpal::SampleFormat::I32 => device.build_input_stream(
            &cfg,
            move |d: &[i32], _: &_| {
                let f: Vec<f32> = d.iter().map(|s| *s as f32 / 2_147_483_648.0).collect();
                drop(tx.try_send(segment::mono(&f, channels)))
            },
            err,
            None,
        ),
        other => return Err(format!("the microphone's format ({other:?}) isn't supported")),
    }
    .map_err(|e| format!("the microphone can't be opened ({e}){}", open_hint()))?;
    stream.play().map_err(|e| format!("the microphone can't be started ({e})"))?;
    Ok((Input::Mic { _stream: Some(stream), rx }, rate, dev_name))
}

#[cfg(not(any(windows, target_os = "macos", feature = "mic")))]
fn open_mic(_: &str) -> Result<(Input, u32, String), String> {
    Err("listening to a microphone isn't in this build (a server's build has none)".into())
}

fn open(a_device: &str, wav: &str) -> Result<(Input, u32, String), String> {
    if wav.is_empty() {
        return open_mic(a_device);
    }
    let bytes = std::fs::read(wav).map_err(|e| format!("can't read {wav}: {e}"))?;
    let (samples, rate) = segment::read_wav(&bytes).ok_or_else(|| format!("{wav} isn't a 16-bit or float WAV file"))?;
    let name = format!("recording {}", Path::new(wav).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    Ok((Input::Wav { samples, at: 0, started: Instant::now() }, rate, name))
}

/// What to add to "can't be opened" (Linux: a sound server ALSA can't reach)
#[cfg(any(windows, target_os = "macos", feature = "mic"))]
fn open_hint() -> &'static str {
    #[cfg(target_os = "linux")]
    return linux::open_hint();
    #[cfg(not(target_os = "linux"))]
    ""
}

pub fn list() {
    // (Linux: the sound server's microphones by their names, or the sound cards', not ALSA's dozens of
    // ways into each card)
    #[cfg(all(target_os = "linux", feature = "mic"))]
    for m in linux::mics() {
        println!("{}{}", if m.default { "*" } else { " " }, m.label);
    }
    #[cfg(any(windows, target_os = "macos"))]
    {
        use cpal::traits::{DeviceTrait, HostTrait};
        let host = cpal::default_host();
        let default = host.default_input_device().and_then(|d| d.name().ok());
        for d in host.input_devices().into_iter().flatten() {
            if let Ok(n) = d.name() {
                println!("{}{}", if Some(&n) == default.as_ref() { "*" } else { " " }, n);
            }
        }
    }
}

/// Cuts the input into 20 ms frames at 16 kHz, with the level said ten times a second.
struct Frames {
    rs: segment::Resampler,
    buf: Vec<f32>,
    peak: f32,
    said: Instant,
    /// the loudest it's been (all quiet for seconds: a Mac that wasn't allowed the microphone)
    loudest: f32,
    since: Instant,
}

impl Frames {
    fn new(rate: u32) -> Frames {
        Frames { rs: segment::Resampler::new(rate), buf: Vec::new(), peak: -100.0, said: Instant::now(), loudest: -100.0, since: Instant::now() }
    }

    fn push(&mut self, piece: &[f32]) -> Vec<Vec<f32>> {
        let mut out16 = Vec::new();
        self.rs.push(piece, &mut out16);
        self.buf.extend(out16);
        let mut frames = Vec::new();
        while self.buf.len() >= FRAME {
            let f: Vec<f32> = self.buf.drain(..FRAME).collect();
            let db = segment::frame_db(&f);
            self.peak = self.peak.max(db);
            self.loudest = self.loudest.max(db);
            frames.push(f);
        }
        if self.said.elapsed() >= Duration::from_millis(100) {
            println!("@level {:.2}", segment::meter(self.peak));
            self.peak = -100.0;
            self.said = Instant::now();
        }
        frames
    }

    /// Nothing at all for 4 s (exact zeros): the system isn't letting this program hear.
    fn silent(&self) -> bool {
        self.loudest <= -99.0 && self.since.elapsed() > Duration::from_secs(4)
    }
}

/// The meter alone (the settings page, before voice is on).
pub fn test(v: &[String]) {
    end_with_stdin();
    let device = v.iter().position(|x| x == "--device").and_then(|i| v.get(i + 1)).cloned().unwrap_or_default();
    let (mut input, rate, name) = match open(&device, "") {
        Ok(x) => x,
        Err(e) => {
            println!("@error {e}");
            std::process::exit(1);
        }
    };
    println!("@mic {name}");
    let mut frames = Frames::new(rate);
    let mut warned = false;
    loop {
        match input.next(rate) {
            Ok(p) => {
                frames.push(&p);
            }
            Err(e) => {
                println!("@error {e}");
                std::process::exit(1);
            }
        }
        if !warned && frames.silent() {
            warned = true;
            println!("@error silent");
        }
    }
}

pub fn run(v: &[String]) {
    let a = match parse(v) {
        Ok(a) if !a.data.is_empty() && !a.model.is_empty() => a,
        Ok(_) => {
            eprintln!("ls-voice --mic --data <game's data/gamemodes folder> --model <ggml model> [--listen always|ptt] [--device <name>]");
            std::process::exit(2);
        }
        Err(e) => {
            eprintln!("ls-voice: {e}");
            std::process::exit(2);
        }
    };
    end_with_stdin();
    let data = PathBuf::from(&a.data);
    let console = game::Game::in_dir(&data);
    let vdir = data.join("lsvoice");
    // (a key left down by a game that closed while it was held)
    let _ = std::fs::remove_file(vdir.join("ptt.txt"));
    let (mut input, rate, name) = match open(&a.device, &a.wav) {
        Ok(x) => x,
        Err(e) => {
            println!("@error {e}");
            std::process::exit(1);
        }
    };
    println!("@mic {name}");
    println!("ls-voice: listening to {name} ({} Hz), {}", rate, if a.mode == Mode::Always { "always on" } else { "push to talk" });

    console.send("state starting");
    let lines = std::sync::Arc::new(crate::lines::Lines::default());
    let how = crate::Hearing::new(&a.model, a.threads, &a.language);
    let worker = {
        let lines = lines.clone();
        std::thread::spawn(move || crate::hear(&lines, how, game::Game::in_dir(&data), true))
    };

    let mut seg = Segmenter::new(a.mode);
    let mut frames = Frames::new(rate);
    let mut key = false;
    let mut looked: Option<Instant> = None;
    let mut talking = false;
    let mut warned_silent = false;
    let mut warned_game: Option<Instant> = None;
    // lines heard before the game answers (the map still loading, or its first status.txt not written
    // yet): kept a little while and sent once it does, not dropped
    let mut held: Vec<(Instant, Vec<f32>)> = Vec::new();
    loop {
        let piece = match input.next(rate) {
            Ok(p) => p,
            Err(e) => {
                println!("@error {e}");
                std::process::exit(1);
            }
        };
        // the key, as the plugin last wrote it (a stat and a tiny read, 50 times a second)
        if a.mode == Mode::PushToTalk && crate::due(looked, Duration::from_millis(20)) {
            looked = Some(Instant::now());
            if let Some(k) = read_ptt(&vdir) {
                if k != key {
                    key = k;
                    println!("@ptt {}", key as u8);
                }
            }
        }
        // (held lines go as soon as the game answers; ones older than HOLD are dropped)
        if !held.is_empty() && console.status().is_some() {
            for (at, audio) in held.drain(..) {
                if at.elapsed() <= HOLD {
                    lines.push(Clip { who: "host".into(), sound: Sound::Pcm16k(audio), key: a.mode == Mode::PushToTalk, queued: Instant::now() });
                }
            }
        }
        held.retain(|(at, _)| at.elapsed() <= HOLD);
        for f in frames.push(&piece) {
            if let Some(audio) = seg.push(&f, key) {
                if console.status().is_none() {
                    // (said now and then: the game isn't there yet, so the line waits for it)
                    if crate::due(warned_game, Duration::from_secs(60)) {
                        println!("ls-voice: the game isn't answering through its files yet (the map still loading, not hosting a map, or its Loner-Strike plugins are older than this): the line waits for it");
                        warned_game = Some(Instant::now());
                    }
                    console.sweep();
                    if held.len() < HOLD_MAX {
                        held.push((Instant::now(), audio));
                    }
                    continue;
                }
                lines.push(Clip { who: "host".into(), sound: Sound::Pcm16k(audio), key: a.mode == Mode::PushToTalk, queued: Instant::now() });
                if worker.is_finished() {
                    eprintln!("ls-voice: the hearing stopped");
                    let _ = worker.join();
                    std::process::exit(1);
                }
            }
            if let Some(secs) = seg.take_dropped() {
                println!("ls-voice: the key was held ({secs:.1}s), but nothing was heard in it");
                // (that long, less the third of a second kept before and after: not just a tap)
                if secs >= 1.2 && console.status().is_some() {
                    console.send("miss host");
                }
            }
            if seg.talking() != talking {
                talking = seg.talking();
                println!("@talk {}", talking as u8);
                // (always on: the bots wait while the host talks to them; push to talk tells them by its key)
                if a.mode == Mode::Always && console.status().is_some() {
                    console.send(&format!("talk host {}", talking as u8));
                }
            }
        }
        if !warned_silent && a.wav.is_empty() && frames.silent() {
            warned_silent = true;
            println!("@error silent");
        }
    }
}

/// The microphone on a Linux desktop (the `mic` feature: the Linux app's builds). With a sound server
/// (PipeWire through its Pulse side, or PulseAudio: every desktop and SteamOS) the list is the server's
/// own microphones (`pactl`) and the sound comes from the server itself (libpulse-simple, loaded when
/// it's needed, so nothing more is required to start): ALSA's "default" reaches the server only with
/// its ALSA plugin installed (pipewire-alsa), which many PipeWire systems don't have. Without a sound
/// server it's each sound card that can record, through ALSA (cpal).
#[cfg(all(target_os = "linux", feature = "mic"))]
mod linux {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Via {
        /// the sound server's default microphone, or ALSA's "default" without one
        Default,
        /// a sound server's microphone, by its name there
        Source(String),
        /// an ALSA device ("sysdefault:CARD=PCH")
        Alsa(String),
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct Mic {
        pub label: String,
        pub via: Via,
        pub default: bool,
    }

    /// ALSA's PCM hints that can record: (name, the first line of its description)
    fn hints() -> Vec<(String, String)> {
        let Ok(it) = alsa::device_name::HintIter::new_str(None, "pcm") else { return Vec::new() };
        it.filter(|h| h.direction != Some(alsa::Direction::Playback))
            .filter_map(|h| {
                let desc = h.desc.unwrap_or_default();
                Some((h.name?, desc.lines().next().unwrap_or("").trim().to_string()))
            })
            .collect()
    }

    /// A short program's output (English, so its labels can be read), or None (not there, failed, or
    /// slower than two seconds: a sound server that's stuck)
    fn run(prog: &str, args: &[&str]) -> Option<String> {
        let mut c = Command::new(prog)
            .args(args)
            .env("LC_ALL", "C")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut out = c.stdout.take()?;
        let reader = std::thread::spawn(move || {
            let mut s = String::new();
            let _ = std::io::Read::read_to_string(&mut out, &mut s);
            s
        });
        let until = Instant::now() + Duration::from_secs(2);
        loop {
            match c.try_wait() {
                Ok(Some(st)) if st.success() => return reader.join().ok(),
                Ok(Some(_)) | Err(_) => return None,
                Ok(None) if Instant::now() > until => {
                    let _ = c.kill();
                    let _ = c.wait();
                    return None;
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            }
        }
    }

    /// `pactl list sources` as (name, description), monitors of outputs left out
    pub fn parse_sources(out: &str) -> Vec<(String, String)> {
        let mut v = Vec::new();
        let mut cur: Option<(String, String, bool)> = None;
        let done = |c: Option<(String, String, bool)>, v: &mut Vec<(String, String)>| {
            if let Some((n, d, monitor)) = c {
                if !n.is_empty() && !monitor && !n.ends_with(".monitor") {
                    v.push((n.clone(), if d.is_empty() { n } else { d }));
                }
            }
        };
        for line in out.lines() {
            if line.starts_with("Source #") {
                done(cur.take(), &mut v);
                cur = Some(Default::default());
                continue;
            }
            let Some(c) = cur.as_mut() else { continue };
            let t = line.trim();
            if let Some(x) = t.strip_prefix("Name: ") {
                c.0 = x.trim().to_string();
            } else if let Some(x) = t.strip_prefix("Description: ") {
                c.1 = x.trim().to_string();
            } else if let Some(x) = t.strip_prefix("Monitor of Sink: ") {
                c.2 = x.trim() != "n/a";
            }
        }
        done(cur, &mut v);
        v
    }

    /// A sound server for this login (PulseAudio, or PipeWire's Pulse side, both make this socket)
    fn server_here() -> bool {
        if std::env::var_os("PULSE_SERVER").is_some() {
            return true;
        }
        std::env::var_os("XDG_RUNTIME_DIR").is_some_and(|d| std::path::Path::new(&d).join("pulse/native").exists())
    }

    /// The list: the sound server's microphones, or the sound cards that record, with the default
    /// marked. Labels are made unique (the app picks by label).
    pub fn mics() -> Vec<Mic> {
        let info = run("pactl", &["info"]);
        let mut out: Vec<Mic> = Vec::new();
        if info.is_some() || server_here() {
            let sources = info.as_ref().and_then(|_| run("pactl", &["list", "sources"])).map(|o| parse_sources(&o)).unwrap_or_default();
            let default = info.as_deref().and_then(|o| o.lines().find_map(|l| l.strip_prefix("Default Source: ").map(|x| x.trim().to_string())));
            for (name, desc) in sources {
                let d = default.as_deref() == Some(name.as_str());
                out.push(Mic { label: desc, via: Via::Source(name), default: d });
            }
            if !out.iter().any(|m| m.default) {
                // (no pactl, or the default is an output's monitor: the server's own default)
                out.insert(0, Mic { label: "Sound server".into(), via: Via::Default, default: true });
            }
        } else {
            let hints = hints();
            let desc = hints.iter().find(|(n, _)| n == "default").map(|(_, d)| d.clone());
            out.push(Mic { label: desc.filter(|d| !d.is_empty()).unwrap_or_else(|| "Default".into()), via: Via::Default, default: true });
            for (name, desc) in hints.iter().filter(|(n, _)| n.starts_with("sysdefault:CARD=")) {
                // (a card that only plays, like a graphics card's HDMI, can't be opened to record)
                if alsa::PCM::new(name, alsa::Direction::Capture, true).is_err() {
                    continue;
                }
                let label = if desc.is_empty() { name.clone() } else { desc.clone() };
                out.push(Mic { label, via: Via::Alsa(name.clone()), default: false });
            }
        }
        let mut seen = std::collections::HashMap::<String, u32>::new();
        for m in out.iter_mut() {
            let n = seen.entry(m.label.clone()).or_insert(0);
            *n += 1;
            if *n > 1 {
                m.label = format!("{} ({})", m.label, n);
            }
        }
        out
    }

    /// How to open a name from the list (or an ALSA name typed by hand)
    pub struct Choice {
        /// through the sound server first: Some(None) its default, Some(Some(name)) that microphone
        pub pulse: Option<Option<String>>,
        /// an ALSA device by name (none: ALSA's default)
        pub alsa: Option<String>,
        /// what @mic says
        pub label: Option<String>,
    }

    /// No name, or one that's gone: the default (the server's, else ALSA's).
    pub fn choose(name: &str) -> Choice {
        let list = mics();
        let found = list.iter().find(|m| !name.is_empty() && (m.label == name || matches!(&m.via, Via::Source(n) | Via::Alsa(n) if n == name)));
        let label = found.or_else(|| list.iter().find(|m| m.default)).map(|m| m.label.clone());
        match found.map(|m| m.via.clone()) {
            Some(Via::Source(s)) => Choice { pulse: Some(Some(s)), alsa: None, label },
            Some(Via::Alsa(n)) => Choice { pulse: None, alsa: Some(n), label },
            None if name.contains(':') => Choice { pulse: None, alsa: Some(name.to_string()), label: Some(name.to_string()) },
            _ => Choice { pulse: Some(None), alsa: None, label },
        }
    }

    /// A desktop whose sound server couldn't be reached either way: said with the error
    pub fn open_hint() -> &'static str {
        if server_here() {
            "; the sound server couldn't be reached: its client library (libpulse, which PipeWire's Pulse side answers too) or pipewire-alsa is needed"
        } else {
            ""
        }
    }

    /// The sound server's recording, by libpulse-simple (dlopen: a desktop without it still starts,
    /// and uses ALSA)
    pub mod pulse {
        use std::ffi::{c_char, c_int, c_void, CStr, CString};
        use std::sync::mpsc;

        /// 16 kHz mono floats, Whisper's own (the server converts)
        pub const RATE: u32 = 16000;
        const FRAME: usize = 320;

        #[repr(C)]
        struct SampleSpec {
            format: c_int,
            rate: u32,
            channels: u8,
        }
        #[repr(C)]
        struct BufferAttr {
            maxlength: u32,
            tlength: u32,
            prebuf: u32,
            minreq: u32,
            fragsize: u32,
        }
        const PA_STREAM_RECORD: c_int = 2;
        const PA_SAMPLE_FLOAT32LE: c_int = 5;
        type New = unsafe extern "C" fn(*const c_char, *const c_char, c_int, *const c_char, *const c_char, *const SampleSpec, *const c_void, *const BufferAttr, *mut c_int) -> *mut c_void;
        type Read = unsafe extern "C" fn(*mut c_void, *mut c_void, usize, *mut c_int) -> c_int;
        type Free = unsafe extern "C" fn(*mut c_void);
        type StrError = unsafe extern "C" fn(c_int) -> *const c_char;

        struct Conn(*mut c_void);
        // (used by the one reader thread only)
        unsafe impl Send for Conn {}

        /// Connected and recording (the default microphone, or `source`), pieces of 20 ms on the receiver
        pub fn open(source: Option<&str>) -> Result<mpsc::Receiver<Vec<f32>>, String> {
            unsafe {
                let lib = libc::dlopen(c"libpulse-simple.so.0".as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
                if lib.is_null() {
                    return Err("libpulse-simple.so.0 isn't installed".into());
                }
                let sym = |n: &CStr| {
                    let p = libc::dlsym(lib, n.as_ptr());
                    (!p.is_null()).then_some(p)
                };
                let (Some(new), Some(read), Some(free), Some(strerror)) = (sym(c"pa_simple_new"), sym(c"pa_simple_read"), sym(c"pa_simple_free"), sym(c"pa_strerror")) else {
                    return Err("libpulse-simple.so.0 has no pa_simple_new".into());
                };
                let new: New = std::mem::transmute(new);
                let read: Read = std::mem::transmute(read);
                let free: Free = std::mem::transmute(free);
                let strerror: StrError = std::mem::transmute(strerror);
                let err_text = move |e: c_int| {
                    let p = strerror(e);
                    if p.is_null() { format!("error {e}") } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
                };
                let spec = SampleSpec { format: PA_SAMPLE_FLOAT32LE, rate: RATE, channels: 1 };
                // (20 ms pieces: without fragsize the server's default is up to two seconds of sound at a time)
                let attr = BufferAttr { maxlength: u32::MAX, tlength: u32::MAX, prebuf: u32::MAX, minreq: u32::MAX, fragsize: (FRAME * 4) as u32 };
                let dev = source.map(|s| CString::new(s).unwrap_or_default());
                let mut err: c_int = 0;
                let s = new(
                    std::ptr::null(),
                    c"Loner-Strike".as_ptr(),
                    PA_STREAM_RECORD,
                    dev.as_ref().map_or(std::ptr::null(), |d| d.as_ptr()),
                    c"Play voice".as_ptr(),
                    &spec,
                    std::ptr::null(),
                    &attr,
                    &mut err,
                );
                if s.is_null() {
                    return Err(err_text(err));
                }
                let conn = Conn(s);
                let (tx, rx) = mpsc::sync_channel::<Vec<f32>>(256);
                std::thread::spawn(move || {
                    let conn = conn;
                    let mut buf = vec![0f32; FRAME];
                    loop {
                        let mut e: c_int = 0;
                        if read(conn.0, buf.as_mut_ptr() as *mut c_void, FRAME * 4, &mut e) < 0 {
                            eprintln!("ls-voice: the sound server: {}", err_text(e));
                            break;
                        }
                        // (a piece is dropped if the reader falls behind; the receiver gone: done)
                        if let Err(mpsc::TrySendError::Disconnected(_)) = tx.try_send(buf.clone()) {
                            break;
                        }
                    }
                    free(conn.0);
                });
                Ok(rx)
            }
        }
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn pactl_sources() {
            let out = "Source #0\n\tState: SUSPENDED\n\tName: alsa_output.pci.analog-stereo.monitor\n\tDescription: Monitor of Built-in Audio\n\tMonitor of Sink: alsa_output.pci.analog-stereo\nSource #1\n\tState: RUNNING\n\tName: alsa_input.usb-HyperX.mono\n\tDescription: HyperX Cloud Mono\n\tMonitor of Sink: n/a\nSource #2\n\tName: ls_test_mic\n\tDescription: \n\tMonitor of Sink: n/a\n";
            assert_eq!(
                super::parse_sources(out),
                vec![("alsa_input.usb-HyperX.mono".into(), "HyperX Cloud Mono".into()), ("ls_test_mic".into(), "ls_test_mic".into())]
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options() {
        let v = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        let a = parse(&v("--data d --model m --listen ptt --device Mic (USB) --threads 4")).err();
        // (a name with spaces is one argument from the app; split here it's an unknown option)
        assert!(a.is_some());
        let a = parse(&["--data", "d", "--model", "m", "--listen", "ptt", "--device", "Mic (USB)", "--threads", "4"].map(String::from)).unwrap();
        assert_eq!((a.data.as_str(), a.model.as_str(), a.mode, a.device.as_str(), a.threads), ("d", "m", Mode::PushToTalk, "Mic (USB)", 4));
        assert_eq!(parse(&v("--data d --model m")).unwrap().mode, Mode::Always);
        assert_eq!(parse(&v("--data d --model m --language pt-BR")).unwrap().language, "pt-BR");
        assert!(parse(&v("--listen sometimes")).is_err());
        assert!(parse(&v("--data")).is_err());
    }

    #[test]
    fn the_key_through_the_plugins_file() {
        let d = std::env::temp_dir().join(format!("ls-voice-ptt-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(read_ptt(&d), None);
        std::fs::write(d.join("ptt.txt"), "1\n").unwrap();
        assert_eq!(read_ptt(&d), Some(true));
        std::fs::write(d.join("ptt.txt"), "0\r\n").unwrap();
        assert_eq!(read_ptt(&d), Some(false));
        std::fs::write(d.join("ptt.txt"), "").unwrap();
        assert_eq!(read_ptt(&d), None);
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// The whole path from sound to the plugin's folder, without Whisper: a recording cut into
    /// lines (push to talk, the key from ptt.txt), each one an "ask host" request in lsvoice/.
    #[test]
    fn recorded_talk_becomes_requests_for_the_host() {
        let d = std::env::temp_dir().join(format!("ls-voice-e2e-{}", std::process::id()));
        let vdir = d.join("lsvoice");
        std::fs::create_dir_all(&vdir).unwrap();
        let g = game::Game::in_dir(&d);
        // 48 kHz stereo-ish talk: quiet, 1 s of tone with the key down, quiet
        let rate = 48000;
        let tone = |secs: f32, amp: f32| (0..(rate as f32 * secs) as usize).map(move |k| amp * (k as f32 * 0.0576).sin());
        let quiet = |secs: f32| (0..(rate as f32 * secs) as usize).map(|k| ((k * 7919 % 1000) as f32 / 1000.0 - 0.5) * 0.002);
        let mut seg = Segmenter::new(Mode::PushToTalk);
        let mut frames = Frames::new(rate);
        let mut sent = 0;
        for (part, down) in [(quiet(1.0).collect::<Vec<_>>(), "0"), (tone(1.0, 0.1).collect(), "1"), (quiet(1.0).collect(), "0")] {
            std::fs::write(vdir.join("ptt.txt"), down).unwrap();
            let key = read_ptt(&vdir).unwrap();
            for piece in part.chunks(480) {
                for f in frames.push(piece) {
                    if let Some(audio) = seg.push(&f, key) {
                        assert!(audio.len() > 16000 && audio.len() < 16000 * 2, "{}", audio.len());
                        // (what hear() sends once Whisper has the words)
                        assert!(g.send(&format!("ask host {}", "rush b")));
                        sent += 1;
                    }
                }
            }
        }
        assert_eq!(sent, 1);
        let cmds: Vec<String> = std::fs::read_dir(&vdir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "cmd")).map(|p| std::fs::read_to_string(p).unwrap()).collect();
        assert_eq!(cmds, vec!["ask host rush b\n".to_string()]);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
