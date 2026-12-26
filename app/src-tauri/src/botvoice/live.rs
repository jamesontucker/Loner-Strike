//! Bot voices on this computer: the pack put into the games hosted here, and live lines.
//!
//! The pack (pack.rs) comes by itself while bot voices are on (the default): about 0.3 MB a voice,
//! once. Bots then say lines the pack has on the game's voice chat (gm_botvoice).
//!
//! Live lines (opt in, Settings): the voice model, Qwen3-TTS 1.7B CustomVoice by Alibaba Cloud's Qwen
//! team (Apache 2.0), downloaded into the app's folder: the official checkpoint (revision 0c0e3051)
//! converted to GGUF by qwentts.cpp's converter, Q8_0, which we checked builds byte for byte from it.
//! ls-tts (app/tts-agent, shipped with the app) runs it while a game with bot voices is hosted here,
//! and makes a line the pack doesn't have in that bot's own voice (its fingerprint in the pack), for
//! chat bot chat already writes (gm_botchat's filters have had it). The graphics card where there is
//! one (Vulkan; Metal on a Mac), else the processor. How long a line takes is measured once per place
//! (card or processor); too slow, the games aren't told, and bots keep to pack lines and typed chat.
//! Not installed, starting, failed or too slow: nothing shows in the game, the line is typed.
//!
//! The card's build that stops working while a game is hosted (it crashed twice, or never got ready) gives
//! way to the processor build only when the processor's time is already known to be usable: the model
//! isn't loaded and tested on the processor in the middle of a match. Otherwise live lines are paused
//! until no game is hosted (bots say pack lines or type), and the next game tries the card again.
//!
//! Tested before it's on: switching live lines on starts ls-tts right away (a game hosted or not) and
//! measures (TEST lines: a slow computer's real time, not the game's cut-off). Too slow, the switch goes
//! back off with the reason shown ("This computer made a line in 5.2 s …") and Test again. Once on, the
//! setting never flips by itself: a game that gets busy pauses live lines (gm_botvoice_live_state, the
//! plugin's frame watch) and the status says so until it's calm again.
//!
//! The games are told by cvar: gm_botvoice (on/off), gm_botvoice_live ("127.0.0.1:<port>" or
//! nothing) and gm_botvoice_live_wait (how long a line may take there, seconds).

use crate::app_api::{edit_settings, load_settings};
use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::pack;

/// One of the model's two files, pinned to a revision and checked by sha256
pub struct ModelFile {
    pub file: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
    pub bytes: u64,
}

/// The talker (the 1.7B language model with its code predictor), Q8_0
pub const TALKER: ModelFile = ModelFile {
    file: "qwen-talker-1.7b-customvoice-Q8_0.gguf",
    url: "https://huggingface.co/Serveurperso/Qwen3-TTS-GGUF/resolve/b7ee2e8c7459c3bea99da23e3d178125a7d1713c/qwen-talker-1.7b-customvoice-Q8_0.gguf",
    sha256: "cab2cff67a0a557310febe558dc83076b28ed790e491867eb2751759f4cd89fa",
    bytes: 2_042_834_304,
};
/// The 12 Hz speech codec (codes -> sound), Q8_0
pub const CODEC: ModelFile = ModelFile {
    file: "qwen-tokenizer-12hz-Q8_0.gguf",
    url: "https://huggingface.co/Serveurperso/Qwen3-TTS-GGUF/resolve/b7ee2e8c7459c3bea99da23e3d178125a7d1713c/qwen-tokenizer-12hz-Q8_0.gguf",
    sha256: "1883beeed99348fc35e23dd225e9082f93f6f8c109330a33d935baa8acdbfd94",
    bytes: 291_150_624,
};
const FILES: [&ModelFile; 2] = [&TALKER, &CODEC];
pub const MODEL_PAGE: &str = "https://huggingface.co/Qwen/Qwen3-TTS-12Hz-1.7B-CustomVoice";

/// A line the game may wait for at most (gm_botvoice_live_wait's ceiling), and the longest a line may
/// take here as measured for live lines to be used at all (a short chat line, the middle of a few)
pub(crate) const WAIT_MAX_MS: u32 = 4000;
pub(crate) const USABLE_MS: u32 = 3000;
/// ls-tts's --wait, the most any one line may be given: gm_botvoice lets a chat line (banter, a reply; never an
/// answer to an order) wait up to 6 s while the model is slow, as a real player's reply comes a few seconds late
pub(crate) const TTS_CEILING_MS: u32 = 6500;

impl ModelFile {
    fn path(&self) -> PathBuf {
        model_dir().join(self.file)
    }
    fn here(&self) -> bool {
        std::fs::metadata(self.path()).is_ok_and(|m| m.len() == self.bytes)
    }
}

fn model_dir() -> PathBuf {
    pack::dir().join("model")
}

/// LONER_STRIKE_TTS_DIR: a folder holding the two files (a test build's, used as they are)
fn local_dir() -> Option<PathBuf> {
    std::env::var_os("LONER_STRIKE_TTS_DIR").map(PathBuf::from).filter(|d| FILES.iter().all(|f| d.join(f.file).is_file()))
}

fn file_path(f: &ModelFile) -> PathBuf {
    local_dir().map(|d| d.join(f.file)).unwrap_or_else(|| f.path())
}

/// Both files are here
pub fn model_here() -> bool {
    local_dir().is_some() || FILES.iter().all(|f| f.here())
}

pub fn model_bytes() -> u64 {
    FILES.iter().map(|f| f.bytes).sum()
}

/// Bot voices are on (the default)
pub fn on() -> bool {
    load_settings().bot_voices.unwrap_or(true)
}

/// Where the model runs: "auto" (the graphics card when there is one) or "cpu"
fn device() -> &'static str {
    if load_settings().bot_voices_device.as_deref() == Some("cpu") {
        "cpu"
    } else {
        "auto"
    }
}

struct Running {
    child: Child,
    port: u16,
    /// the card build, asked for the card
    on_card: bool,
    ready: bool,
    started: Instant,
    /// what it was started with, so a change restarts it
    key: String,
}

#[derive(Default)]
struct Runner {
    run: Option<Running>,
    /// it didn't work (tried again with the next game)
    failed: Option<String>,
    /// games told, and what and when
    told: HashMap<String, (String, Instant)>,
    /// downloads going: "pack" or "model", and the bytes so far
    downloads: HashMap<&'static str, u64>,
    /// the pack's download is in and it's being unpacked (B-W5 on the c13 Windows bench: about 50 s
    /// at "Downloading… 100%")
    pack_unpacking: bool,
    /// the last download's error, by what
    errors: HashMap<&'static str, String>,
    /// where it runs, from its "ready" line: "gpu: <card>, N MB free" or "cpu"
    runs_on: Option<String>,
    /// games the pack is being put into
    installing: HashSet<String>,
    /// games the pack went into while they weren't answering: told to re-read it once they do
    reload: HashSet<String>,
    /// measuring the line time now
    measuring: bool,
    /// the card build didn't work out this session (it stopped twice once ready, ended or wasn't ready
    /// in time, or found no card it could use): the processor build, or no live lines (card_paused),
    /// until a game is hosted or no longer is; the next session tries the card again
    card_down: bool,
    /// card_down while a game is hosted and the processor's time isn't known to be usable: no ls-tts
    /// and no live lines until the session ends (the processor isn't loaded and tested mid-match)
    card_paused: bool,
    /// a game was hosted at the last tick (a session starting or ending tries the card again)
    hosting: bool,
    /// hosted games that paused live lines while they're busy: the frame time each said
    paused: HashMap<String, f32>,
    /// when ls-tts, once ready, ended by itself (the last 10 minutes): it's started again, up to RESTARTS_MAX
    deaths: Vec<Instant>,
    /// it ended by itself then (a game hosted): started again at a quiet moment in the game
    /// (hostwatch::may_restart), without its warm-up lines
    restart_from: Option<Instant>,
}

/// How often a ready ls-tts that ends by itself (a card driver that lost the device, an out-of-memory kill)
/// is started again within 10 minutes before it's given up on until no game is hosted
const RESTARTS_MAX: usize = 3;

/// The ls-tts asked for ended by itself: a ready one is started again (the games get no live address
/// meanwhile, so bots say pack lines or type: nothing goes unsaid), a card build that went down twice
/// as the processor build; one that never got ready, or kept ending, is given up on
fn reap_ended(r: &mut Runner, stop: &mut Vec<Child>, now: Instant) {
    let Some(x) = r.run.as_mut() else { return };
    let code = match x.child.try_wait() {
        Ok(None) => return,
        Ok(Some(st)) => st.code(),
        Err(_) => None,
    };
    let (was_ready, on_card) = (x.ready, x.on_card);
    crate::diagnostics::log_helper("ls-tts", &format!("ended by itself ({}, {}, {})", crate::smartchat::runtime::exit_text(code), if was_ready { "after it was ready" } else { "before it was ready" }, if on_card { "graphics card" } else { "processor" }), &crate::orders::log_tail(&pack::dir().join("ls-tts.log"), 20));
    // (it ended by itself: stop_child still unties it from the app)
    stop.extend(r.run.take().map(|x| x.child));
    r.runs_on = None;
    r.deaths.retain(|t| now.duration_since(*t) < Duration::from_secs(600));
    if was_ready && r.deaths.len() < RESTARTS_MAX {
        r.deaths.push(now);
        if on_card && r.deaths.len() >= 2 {
            r.card_down = true;
        }
        r.restart_from = Some(now);
        crate::hostwatch::mark("ls-tts ended by itself: started again at a quiet moment in the game");
    } else {
        r.failed = Some(last_log_line().unwrap_or_else(|| "it stopped".into()));
    }
}

/// Where the card stands this tick: a session starting or ending tries the card again (card_down
/// cleared), and the card's build down while a game is hosted pauses live lines unless the processor's
/// measured time is usable (`cpu_ok`). `auto`: the owner left the device on Automatic (on Processor the
/// card isn't used anyway).
fn card_session(r: &mut Runner, hosting: bool, cpu_ok: bool, auto: bool) {
    if r.hosting != hosting {
        r.hosting = hosting;
        r.card_down = false;
    }
    r.card_paused = hosting && auto && r.card_down && !cpu_ok;
}

static RUN: Mutex<Option<Runner>> = Mutex::new(None);

fn with_run<T>(f: impl FnOnce(&mut Runner) -> T) -> T {
    f(RUN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Runner::default))
}

/// The place a measurement is kept under: "gpu" or "cpu"
fn place_key(runs_on: Option<&str>) -> &'static str {
    if runs_on.is_some_and(|w| w.starts_with("gpu")) {
        "gpu"
    } else {
        "cpu"
    }
}

/// How long a line took where it runs now (ms), once measured
fn measured() -> Option<u32> {
    let k = place_key(with_run(|r| r.runs_on.clone()).as_deref());
    load_settings().bot_voices_ms.get(k).copied()
}

/// Where it would run now, before it says ("gpu" or "cpu")
fn place_guess() -> &'static str {
    match with_run(|r| r.runs_on.clone()) {
        Some(w) => place_key(Some(&w)),
        None if device() == "auto" && card_here() && !with_run(|r| r.card_down) => "gpu",
        None => "cpu",
    }
}

/// Switched on and not tested yet where it would run: it starts now to be tested, a game hosted or not
fn untested() -> bool {
    live_wanted() && !load_settings().bot_voices_ms.contains_key(place_guess())
}

/// Live lines are wanted here: on, downloaded, and the pack is here
pub(crate) fn live_wanted() -> bool {
    let s = load_settings();
    s.bot_voices.unwrap_or(true) && s.bot_voices_live && model_here() && pack::usable()
}

/// A graphics card the model can use (orders.rs's test: Vulkan's loader, or a Mac)
pub(crate) fn card_here() -> bool {
    if cfg!(target_os = "macos") {
        return true;
    }
    if cfg!(windows) {
        let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        return root.join("System32").join("vulkan-1.dll").is_file();
    }
    ["/usr/lib/x86_64-linux-gnu", "/lib/x86_64-linux-gnu", "/usr/lib64", "/usr/lib", "/lib64"].iter().any(|d| std::path::Path::new(d).join("libvulkan.so.1").exists())
}

/// Starts ls-tts (`card_down`: the card build didn't work out this session). Called without RUN held:
/// it spawns, and its reader thread locks RUN.
fn start(key: &str, card_down: bool, warm: bool) -> Result<Running, String> {
    let want_card = device() == "auto" && !card_down && card_here();
    // (the Vulkan build next to the processor one on Windows and Linux, where Vulkan's loader comes with
    // the card's driver; on a Mac the one build has Metal)
    let vk = (want_card && !cfg!(target_os = "macos")).then(|| crate::voice::program("ls-tts-vk", "tts-agent")).flatten();
    let on_card = want_card && (vk.is_some() || cfg!(target_os = "macos"));
    let exe = match vk {
        Some(e) => e,
        None => crate::voice::program("ls-tts", "tts-agent").ok_or("ls-tts isn't in this build")?,
    };
    let port = std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map_err(|e| e.to_string())?.port();
    let mut cmd = crate::sys::command(&exe);
    crate::sys::helper_priority(&mut cmd);
    cmd.arg("--talker").arg(file_path(&TALKER)).arg("--codec").arg(file_path(&CODEC)).arg("--voices").arg(pack::folder());
    cmd.args(["--port", &port.to_string(), "--device", if on_card { "auto" } else { "cpu" }]);
    // (two takes at once on a card cost about one, and the more ordinary is kept; one on the processor.
    // --wait is the ceiling: each game sends its own wait with the line, SAY@<ms>, so ls-tts schedules and
    // gives up by what that game really waits: 2.5 to 4 s, a chat line up to 6 s while the model is slow; a plugin
    // from before 2.0 gets the ceiling, and its lines end sooner as it closes the connection when it stops waiting)
    cmd.args(["--takes", if on_card { "2" } else { "1" }, "--wait", &TTS_CEILING_MS.to_string()]);
    cmd.arg("--parent-stdin");
    // (started again mid-match: no warm-up lines on the card while the game plays; its first lines
    // build what they warmed, and a line that comes too late is a pack line or typed)
    if !warm {
        cmd.args(["--warm", "0"]);
    }
    let log = pack::dir().join("ls-tts.log");
    let err = std::fs::File::create(&log).map(Stdio::from).unwrap_or_else(|_| Stdio::null());
    // (stdin stays open while the app runs: ls-tts ends when it closes, so a crashed app leaves no
    // model holding memory behind)
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(err);
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    crate::sys::tie_to_app(&child);
    if let Some(out) = child.stdout.take() {
        std::thread::spawn(move || {
            use std::io::BufRead;
            for l in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                if let Some(at) = l.find("ready on ") {
                    let place = l[at..].split_once(" (").and_then(|(_, w)| w.split_once(')')).map(|(w, _)| w.to_string()).unwrap_or_else(|| "cpu".into());
                    with_run(|r| r.runs_on = Some(place));
                }
            }
        });
    }
    Ok(Running { child, port, on_card, ready: false, started: Instant::now(), key: key.to_string() })
}

/// One line asked of ls-tts: (ok, ms)
fn ask(port: u16, voice: &str, text: &str, timeout: Duration) -> (bool, u32) {
    use std::io::{Read, Write};
    let at = Instant::now();
    let ok = std::net::TcpStream::connect(("127.0.0.1", port)).and_then(|mut c| {
        c.set_read_timeout(Some(timeout))?;
        // (TEST: the line's real time, up to 30 s, not the game's cut-off; the test lines are English)
        c.write_all(format!("TEST\t{voice}\ten\t{text}\n").as_bytes())?;
        let mut s = String::new();
        c.read_to_string(&mut s)?;
        Ok(s.starts_with("OK\t"))
    });
    (ok.unwrap_or(false), at.elapsed().as_millis() as u32)
}

/// How long a line takes here, once per place: a few short chat lines in a voice of the pack, the
/// middle one's time (a line that failed counts as too slow). A test that was cut short (the ls-tts it
/// asked was stopped or restarted: the app quit, live lines or the device changed, the card build gave
/// way to the processor one, it crashed) records nothing: it isn't a result, and the next start tests
/// again.
fn measure(port: u16) {
    let k = place_key(with_run(|r| r.runs_on.clone()).as_deref());
    if load_settings().bot_voices_ms.contains_key(k) {
        return;
    }
    let Some(voice) = super::cast(&pack::folder()).into_iter().find(|v| v.language == "English").map(|v| v.id) else { return };
    with_run(|r| r.measuring = true);
    let Some(ms) = test_lines(|l| ask(port, &voice, l, Duration::from_secs(40)), || still_measuring(port)) else {
        with_run(|r| r.measuring = false);
        return;
    };
    edit_settings(|s| record_time(&mut s.bot_voices_ms, &mut s.bot_voices_live, k, ms));
    with_run(|r| r.measuring = false);
}

/// A test's time kept for its place. Only the first test since the owner switched live lines on (api_set
/// empties the times then) can switch them back off when too slow, with the reason shown: it was never on
/// for the games. A later test (the processor's after the card's build stopped) only records its time:
/// live_addr keeps a too-slow place out of the games, and the owner's setting stays as they left it.
fn record_time(times: &mut std::collections::BTreeMap<String, u32>, live: &mut bool, place: &str, ms: u32) {
    let first = times.is_empty();
    times.insert(place.to_string(), ms.max(1));
    if first && ms > USABLE_MS {
        *live = false;
    }
}

/// The processor's measured time is usable: the card's build that stops mid-session may give way to it
fn cpu_usable() -> bool {
    load_settings().bot_voices_ms.get("cpu").is_some_and(|m| *m <= USABLE_MS)
}

/// The test lines asked one by one (`ask`: ok and ms), the middle time; a line that failed counts as
/// too slow (60 s). None when it was cut short: `still` (the same ls-tts, still wanted) said no after a
/// failed line or at the end.
fn test_lines(ask: impl Fn(&str) -> (bool, u32), still: impl Fn() -> bool) -> Option<u32> {
    let lines = ["nice one, that was clean", "anyone got a spare awp", "they are all rushing b, help me out"];
    let mut took: Vec<u32> = Vec::new();
    for l in lines {
        let (ok, ms) = ask(l);
        // (asked of one that's gone: not a result, and the rest would fail the same way)
        if !ok && !still() {
            return None;
        }
        took.push(if ok { ms } else { 60_000 });
    }
    if !still() {
        return None;
    }
    took.sort_unstable();
    Some(took[took.len() / 2])
}

/// The ls-tts on `port` is still the one running, up and ready, and live lines are still wanted: what
/// it said is a result (else the test was cut short)
fn still_measuring(port: u16) -> bool {
    load_settings().bot_voices_live && with_run(|r| r.run.as_mut().is_some_and(|x| x.port == port && x.ready && matches!(x.child.try_wait(), Ok(None))))
}

/// Live lines can go to the games now: running, ready, measured, and quick enough
fn live_addr() -> String {
    let ms = measured();
    with_run(|r| r.run.as_ref().filter(|x| x.ready && !r.measuring).map(|x| x.port))
        .filter(|_| ms.is_some_and(|m| m <= USABLE_MS))
        .map(|p| format!("127.0.0.1:{p}"))
        .unwrap_or_default()
}

/// The wait the games get: a little over what a line takes here, 2.5 to 4 s
fn live_wait() -> String {
    let ms = measured().unwrap_or(WAIT_MAX_MS);
    format!("{:.1}", (ms as f32 * 1.4 / 1000.0).clamp(2.5, WAIT_MAX_MS as f32 / 1000.0))
}

/// Starts, checks or stops ls-tts to match what's wanted now, puts the pack into the games, and tells
/// the games.
fn tick(st: &Shared) {
    let hosted = crate::smartchat::hosted(st);
    let on = on();
    // the pack into each game hosted here, if it isn't in yet (install_ahead puts it in before that)
    if on && pack::usable() {
        for (id, g) in &hosted {
            install(id, g);
        }
    }
    // (put in while the game wasn't answering: re-read now that it is)
    for (id, g) in &hosted {
        if with_run(|r| r.reload.contains(id)) && crate::hostwatch::answering(g) {
            let _ = g.rcon.send("gm_botvoice_reload");
            with_run(|r| r.reload.remove(id));
        }
    }
    // ls-tts while a game is hosted and live lines are wanted, or to be tested once switched on
    let want = on && live_wanted() && (!hosted.is_empty() || untested() || with_run(|r| r.measuring));
    let key = format!("{}|{}", device(), pack::folder().display());
    let (cpu_ok, auto) = (cpu_usable(), device() == "auto");
    // (one that ended by itself mid-match: started again at a quiet moment, asked outside the lock)
    let restart_ok = with_run(|r| r.restart_from).map(|at| crate::hostwatch::may_restart(at, !hosted.is_empty(), || crate::hostwatch::quiet(&hosted)));
    // (decided under the lock; stopping, probing and starting happen after it's released)
    let mut stop: Vec<Child> = Vec::new();
    let mut probe: Option<u16> = None;
    let mut start_now: Option<bool> = None;
    with_run(|r| {
        card_session(r, !hosted.is_empty(), cpu_ok, auto);
        if !want {
            stop.extend(r.run.take().map(|x| x.child));
            if hosted.is_empty() {
                r.failed = None;
            }
            return;
        }
        if r.run.as_ref().is_some_and(|x| x.key != key) {
            stop.extend(r.run.take().map(|x| x.child));
        }
        // (the card build that stopped, said it's on the processor after all, or wasn't ready in 2 min:
        // the processor build, or no live lines while a game is hosted (card_session), for this session)
        let card_out = r.run.as_mut().is_some_and(|x| {
            x.on_card && (!matches!(x.child.try_wait(), Ok(None)) && !x.ready || r.runs_on.as_deref().is_some_and(|w| !w.starts_with("gpu")) && !cfg!(target_os = "macos") || !x.ready && x.started.elapsed() > Duration::from_secs(120))
        });
        if card_out {
            stop.extend(r.run.take().map(|x| x.child));
            r.card_down = true;
            r.runs_on = None;
        }
        reap_ended(r, &mut stop, Instant::now());
        card_session(r, !hosted.is_empty(), cpu_ok, auto);
        if let Some(x) = r.run.as_mut() {
            if !x.ready {
                if x.started.elapsed() > Duration::from_secs(240) {
                    stop.extend(r.run.take().map(|x| x.child));
                    r.failed = Some("it didn't get ready in 4 minutes".into());
                } else if r.runs_on.is_some() {
                    // (it listens once the model is loaded and warmed up, and says so)
                    probe = Some(x.port);
                }
            }
        }
        if r.run.is_none() && r.failed.is_none() && !r.card_paused && restart_ok != Some(false) {
            r.runs_on = None;
            start_now = Some(r.card_down);
        }
    });
    for c in stop {
        crate::sys::stop_child(c, Duration::from_secs(1));
    }
    if let Some(port) = probe {
        if std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(200)).is_ok() {
            let first = with_run(|r| match r.run.as_mut().filter(|x| x.port == port && !x.ready) {
                Some(x) => {
                    x.ready = true;
                    crate::hostwatch::mark("ls-tts ready (the voice model loaded and warmed)");
                    true
                }
                None => false,
            });
            if first {
                std::thread::spawn(move || measure(port));
            }
        }
    }
    if let Some(card_down) = start_now {
        let again = with_run(|r| r.restart_from.take()).is_some() && !hosted.is_empty();
        let started = start(&key, card_down, !again);
        // (wanted still, and nothing else started one meanwhile: only this thread starts them)
        let extra = with_run(|r| match started {
            Ok(x) if r.run.is_none() => {
                crate::hostwatch::mark("ls-tts started");
                r.run = Some(x);
                None
            }
            Ok(x) => Some(x.child),
            Err(e) => {
                r.failed = Some(e);
                None
            }
        });
        if let Some(c) = extra {
            crate::sys::stop_child(c, Duration::from_secs(1));
        }
    }
    let live = if want { live_addr() } else { String::new() };
    let wait = live_wait();
    // the games: checked every 10 s (a map change may reset the cvars), told when they differ
    with_run(|r| {
        r.told.retain(|k, _| hosted.iter().any(|(id, _)| id == k));
        r.paused.retain(|k, _| hosted.iter().any(|(id, _)| id == k));
    });
    for (id, g) in &hosted {
        // (a game still loading its map is told once it answers: hostwatch.rs)
        if !crate::hostwatch::answering(g) {
            continue;
        }
        let what = format!("{}|{live}|{wait}", on as u8);
        if with_run(|r| r.told.get(id).is_some_and(|(w, at)| *w == what && at.elapsed() < Duration::from_secs(10))) {
            continue;
        }
        // (an older plugin without them is left alone)
        let Some(now_on) = crate::smartchat::read_cvar(g, "gm_botvoice") else { continue };
        // (the game paused live lines while it's busy: shown, never a reason to turn them off)
        let paused = if live.is_empty() { None } else { crate::smartchat::read_cvar(g, "gm_botvoice_live_state").as_deref().and_then(super::linux::paused_ms) };
        with_run(|r| match paused {
            Some(ms) => r.paused.insert(id.clone(), ms),
            None => r.paused.remove(id),
        });
        if now_on != if on { "1" } else { "0" } {
            let _ = g.rcon.send(&format!("gm_botvoice {}", on as u8));
        }
        if crate::smartchat::read_cvar(g, "gm_botvoice_live").is_some_and(|now| now != live) {
            if !live.is_empty() {
                let _ = g.rcon.send(&format!("gm_botvoice_live_wait {wait}"));
            }
            if !live.is_empty() {
                crate::hostwatch::mark("live lines' address told to the game");
            }
            let _ = g.rcon.send(&format!("gm_botvoice_live \"{live}\""));
        }
        with_run(|r| r.told.insert(id.clone(), (what, Instant::now())));
    }
}

/// Puts the pack into a game in the background (thousands of small files), unless it's in or going in,
/// then has the game re-read it (now if it answers, else once it does)
fn install(id: &str, g: &std::sync::Arc<crate::game::Game>) {
    if pack::installed_in(&g.dir) || with_run(|r| !r.installing.insert(id.to_string())) {
        return;
    }
    let (id, g) = (id.to_string(), g.clone());
    std::thread::spawn(move || {
        let at = Instant::now();
        match pack::install_into(&g.dir) {
            Ok(true) => {
                crate::hostwatch::mark(&format!("the voice pack went into the game ({} ms)", at.elapsed().as_millis()));
                if crate::hostwatch::answering(&g) {
                    let _ = g.rcon.send("gm_botvoice_reload");
                } else {
                    with_run(|r| r.reload.insert(id.clone()));
                }
            }
            Ok(false) => {}
            Err(e) => eprintln!("bot voices: the pack didn't go into {}: {e}", g.dir.display()),
        }
        with_run(|r| r.installing.remove(&id));
    });
}

fn has_botvoice(dir: &std::path::Path) -> bool {
    dir.join("addons/amxmodx/plugins/gm_botvoice.amxx").is_file()
}

/// A server just made on this computer: the pack goes in now (in the background), not up to a minute
/// later from install_ahead, so its first map has voices ("[botvoice] 0 voices" on a new server: B13
/// on the c12 Linux build). Sent in later, the server is told to load it (gm_botvoice_reload).
pub(crate) fn server_made(id: &str) {
    if !on() || !pack::usable() {
        return;
    }
    if let Some(g) = crate::servers::game_for(id, || None).filter(|g| g.remote.is_none() && has_botvoice(&g.dir)) {
        install(id, &g);
    }
}

/// The pack into the player's own game and the servers on this computer ahead of time, not when a game
/// is hosted: the first night after the pack came would otherwise start with no voices while it goes in
/// (on the user's PC, 2026-12-11: 75 s with no bot voices at all). Only into games Loner-Strike is set
/// up in (gm_botvoice is there).
fn install_ahead(st: &Shared) {
    let has_plugin = has_botvoice;
    if let Some(g) = st.local_game().filter(|g| g.remote.is_none() && has_plugin(&g.dir)) {
        install("local", &g);
    }
    for e in crate::servers::load().into_iter().filter(|e| e.ready && e.remote.is_none()) {
        if let Some(g) = crate::servers::game_for(&e.id, || None).filter(|g| g.remote.is_none() && has_plugin(&g.dir)) {
            install(&e.id, &g);
        }
    }
}

/// The last thing ls-tts said about a problem (its log), for the status line
fn last_log_line() -> Option<String> {
    let t = std::fs::read_to_string(pack::dir().join("ls-tts.log")).ok()?;
    t.lines().rev().find(|l| l.contains("can't") || l.contains("no voices")).map(|l| l.trim_start_matches("ls-tts: ").chars().take(160).collect())
}

/// Downloads the pack (in the background) when bot voices are on and it isn't here: once an hour at
/// most after one that failed
pub(crate) fn fetch_pack_in_background() {
    if !with_run(|r| r.downloads.insert("pack", 0).is_none()) {
        return;
    }
    std::thread::spawn(|| {
        let r = pack::fetch(
            &|n| with_run(|r| {
                r.downloads.insert("pack", n);
            }),
            &|| with_run(|r| r.pack_unpacking = true),
        );
        with_run(|x| {
            x.downloads.remove("pack");
            x.pack_unpacking = false;
            match r {
                Ok(()) => {
                    x.errors.remove("pack");
                }
                Err(e) => {
                    x.errors.insert("pack", e);
                }
            }
        });
    });
}

/// Downloads the model's two files (in the background), then live lines can start
pub(crate) fn fetch_model() {
    // (kept until it's here: started again while the app is open if it doesn't finish, downloads.rs)
    crate::downloads::want("live", &[]);
    if !with_run(|r| {
        let fresh = r.downloads.insert("model", 0).is_none();
        if fresh {
            r.errors.remove("model");
        }
        fresh
    }) {
        return;
    }
    std::thread::spawn(|| {
        let mut before = 0u64;
        let mut result = Ok(());
        for f in FILES {
            if f.here() {
                before += f.bytes;
                continue;
            }
            let base = before;
            // (its two files are one download everywhere: one name, the whole's size, paused and
            // cancelled as one: the downloads panel, the Bots page and Settings alike)
            let part = crate::downloads::Part { key: "live", label: MODEL_LABEL, before: base, whole: model_bytes(), cancel: Some(cancel_download) };
            if let Err(e) = crate::downloads::fetch_part(f.url, f.sha256, &f.path(), &part, &|n| with_run(|r| {
                r.downloads.insert("model", base + n);
            })) {
                result = Err(e);
                break;
            }
            before += f.bytes;
        }
        crate::downloads::whole_ended("live");
        if result.is_ok() {
            crate::downloads::done("live");
        }
        with_run(|r| {
            r.downloads.remove("model");
            r.failed = None;
            // (cancelled by Remove: nothing went wrong)
            if let Err(e) = result {
                if !crate::downloads::is_cancelled(&e) {
                    r.errors.insert("model", e);
                }
            }
        });
    });
}

/// The model's one name for people, in every message about it (the pages' is "Live lines voice
/// model": downloads.json page.live)
pub const MODEL_LABEL: &str = "the live lines voice model";

/// The model is downloading now
pub fn model_downloading() -> bool {
    with_run(|r| r.downloads.contains_key("model"))
}

/// Cancels the model's download (the downloads panel's Cancel, Live lines turned off while it
/// downloads): live lines off, and what it had deleted, as Remove does
pub fn cancel_download() -> Result<(), String> {
    remove_model()
}

/// Live lines off, ls-tts stopped (Windows can't delete a file in use), a download going cancelled
/// (it stops, deletes what it had and never puts the file back), then the files and parts deleted.
fn remove_model() -> Result<(), String> {
    crate::downloads::done("live");
    edit_settings(|s| {
        s.bot_voices_live = false;
        s.bot_voices_ms.clear();
    });
    if let Some(x) = with_run(|r| r.run.take()) {
        crate::sys::stop_child(x.child, Duration::from_secs(2));
    }
    // (cancelled again until fetch_model's thread is done: it may be between the two files. A
    // connection that sends nothing ends within STALL: the most this waits)
    let until = Instant::now() + crate::downloads::STALL + Duration::from_secs(20);
    loop {
        let mut going = with_run(|r| r.downloads.contains_key("model")).then(String::new);
        for f in FILES {
            if let Err(e) = crate::downloads::cancel(&f.path(), Duration::ZERO) {
                going = Some(e);
            }
        }
        match going {
            None => break,
            Some(e) if Instant::now() >= until => return Err(if e.is_empty() { crate::i18n::Msg::new("botvoice.modelStillStopping", "The voice model's download is still stopping. Try again in a minute.").en() } else { e }),
            Some(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
    with_run(|r| {
        r.errors.remove("model");
    });
    let mut failed = Vec::new();
    for f in FILES {
        for p in [f.path(), crate::downloads::part_path(&f.path())] {
            match std::fs::remove_file(&p) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => failed.push(format!("{}: {e}", p.display())),
                _ => {}
            }
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(crate::i18n::Msg::new("botvoice.couldntDeleteVoiceModel", "Couldn't delete the voice model ({{reason}}).").arg("reason", failed.join("; ")).en())
    }
}

/// Every 2 seconds, from app start
pub fn watch(st: Shared) {
    std::thread::spawn(move || {
        let mut pack_tried: Option<Instant> = None;
        let mut ahead_at: Option<Instant> = None;
        loop {
            // (every half second while ls-tts loads, so the games hear of it as soon as it's ready)
            let loading = with_run(|r| r.run.as_ref().is_some_and(|x| !x.ready));
            std::thread::sleep(Duration::from_millis(if loading { 500 } else { 2000 }));
            // (and once more after a session ends, so the card is tried again next time: card_session)
            let busy = with_run(|r| r.run.is_some() || !r.told.is_empty() || r.hosting) || on() && untested();
            let hosting = !crate::smartchat::hosted(&st).is_empty();
            // (a newer pack than the one here comes by itself, not at the next game: a game keeps the older one's
            // voices meanwhile, and gets the new one before it's hosted)
            if on() && (hosting || pack::older_here()) && !pack::here() && pack::offered() && pack_tried.map_or(true, |t| t.elapsed() > Duration::from_secs(3600)) {
                pack_tried = Some(Instant::now());
                fetch_pack_in_background();
            }
            // (once a minute at most when nothing's hosted: a look at a small file per game)
            if on() && pack::usable() && ahead_at.map_or(true, |t| hosting || t.elapsed() > Duration::from_secs(60)) {
                ahead_at = Some(Instant::now());
                install_ahead(&st);
            }
            // (the bots' soundboard into the games here and the Linux servers: micspam.rs)
            super::micspam::sync(&st, false);
            if hosting || busy {
                tick(&st);
            }
        }
    });
}

/// When the app quits
pub fn shutdown(st: &Shared) {
    let (run, told) = with_run(|r| (r.run.take(), std::mem::take(&mut r.told)));
    if let Some(x) = run {
        crate::sys::stop_child(x.child, Duration::from_secs(1));
    }
    if !told.is_empty() {
        for (_, g) in crate::smartchat::hosted(st).into_iter().filter(|(id, _)| told.contains_key(id)) {
            let _ = g.rcon.send("gm_botvoice_live \"\"");
        }
    }
}

// ---- the AI & voice tab -------------------------------------------------------------------

/// The Bot voices block: the pack, live lines and where they run
pub(crate) fn status() -> Value {
    let s = load_settings();
    let (downloads, errors, runs_on, failed, running, measuring, paused, unpacking, card_paused) = with_run(|r| (r.downloads.clone(), r.errors.clone(), r.runs_on.clone(), r.failed.clone(), r.run.as_ref().map(|x| x.ready), r.measuring, r.paused.values().copied().reduce(f32::max), r.pack_unpacking, r.card_paused));
    let pct = |what: &str, total: u64| downloads.get(what).map(|n| if total > 0 { (n * 100 / total).min(100) } else { 0 });
    let ms = measured().or_else(|| s.bot_voices_ms.get(place_guess()).copied());
    let state = if s.bot_voices_live && !model_here() && downloads.contains_key("model") {
        "downloading"
    } else if !s.bot_voices_live && model_here() && ms.is_some_and(|m| m > USABLE_MS) {
        // (the test said too slow: off, and why)
        "slow"
    } else if !s.bot_voices_live || !model_here() {
        "off"
    } else if !pack::usable() {
        "waiting-pack"
    } else if failed.is_some() && running.is_none() {
        "failed"
    } else if card_paused && running.is_none() {
        // (the card's build stopped mid-session and the processor isn't known to be quick enough:
        // paused until the game ends, never "too slow")
        "card-stopped"
    } else {
        match running {
            None if ms.is_none() => "testing",
            None => "waiting",
            Some(_) if measuring || ms.is_none() => "testing",
            Some(false) => "starting",
            Some(true) if ms.is_some_and(|m| m > USABLE_MS) => "slow",
            Some(true) if paused.is_some() => "paused",
            Some(true) => "ready",
        }
    };
    json!({
        "on": s.bot_voices.unwrap_or(true),
        "pack": {
            // (an older pack in use while a newer one comes counts as here: its voices are heard meanwhile)
            "here": pack::usable(),
            "updating": pack::older_here(),
            "offered": pack::offered(),
            "voices": if pack::usable() { pack::voices() as u64 } else { pack::PACK.voices as u64 },
            "bytes": pack::PACK.bytes,
            "percent": pct("pack", pack::PACK.bytes),
            // downloaded, and being unpacked now (percent stays at 100 meanwhile)
            "unpacking": unpacking && downloads.contains_key("pack"),
            "error": errors.get("pack"),
        },
        "live": {
            "on": s.bot_voices_live,
            "downloaded": model_here(),
            "local": local_dir().is_some(),
            "bytes": model_bytes(),
            "percent": pct("model", model_bytes()),
            // why its download waits (paused on the panel, low on space, reconnecting): the pages
            // say so rather than "Downloading…"
            "wait": if downloads.contains_key("model") { crate::downloads::whole_wait("live") } else { None },
            "error": errors.get("model"),
            "device": device(),
            // ("gpu: <card>, N MB free" or "cpu", while it runs)
            "runsOn": runs_on.filter(|_| running == Some(true)),
            "state": state,
            "reason": failed,
            "ms": ms,
            "usableMs": USABLE_MS,
            "pausedMs": paused,
            "page": MODEL_PAGE,
        },
        "built": crate::voice::program("ls-tts", "tts-agent").is_some() || crate::voice::program("ls-tts-vk", "tts-agent").is_some(),
        // the languages bots speak aloud (ISO codes): the model's, and the installed pack's own casts (pack 2f: lv pl tr
        // uk, their pack lines); bot chat in others is typed
        "spoken": super::spoken_here(&super::pack::natives(), &super::pack::list()),
    })
}

type Answer = (StatusCode, Json<Value>);
type Computer = Option<axum::Extension<crate::server::OnComputer>>;
type Phone = Option<axum::Extension<crate::server::OnPhone>>;

fn refused(headers: &HeaderMap, on: &Computer, phone: &Phone) -> Option<Answer> {
    (!from_panel(headers) || !crate::server::owner(on, phone)).then(|| (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))))
}

async fn api_status() -> Json<Value> {
    Json(tokio::task::spawn_blocking(status).await.unwrap_or_else(|_| json!({})))
}

#[derive(Deserialize)]
struct SetReq {
    /// bot voices at all (the pack's lines)
    on: Option<bool>,
    /// live lines (downloads the model when it isn't here)
    live: Option<bool>,
    /// "auto" or "cpu"
    device: Option<String>,
}

async fn api_set(headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<SetReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    if let Some(d) = req.device.as_deref() {
        if d != "auto" && d != "cpu" {
            return (StatusCode::BAD_REQUEST, Json(json!({"error": "device is auto or cpu"})));
        }
    }
    // live lines off while the model downloads: the download is cancelled (it isn't wanted any
    // more, and it was the one way to stop a 2.3 GB download), what it had deleted
    if req.live == Some(false) && !model_here() && model_downloading() {
        if let Err(e) = tokio::task::spawn_blocking(cancel_download).await.unwrap_or_else(|e| Err(e.to_string())) {
            let mut st = tokio::task::spawn_blocking(status).await.unwrap_or_else(|_| json!({}));
            st["error"] = json!(e);
            return (StatusCode::OK, Json(st));
        }
    }
    edit_settings(|s| {
        if let Some(v) = req.on {
            s.bot_voices = Some(v);
        }
        if let Some(v) = req.live {
            s.bot_voices_live = v;
        }
        if let Some(d) = &req.device {
            s.bot_voices_device = (d == "cpu").then(|| "cpu".to_string());
        }
    });
    if req.live == Some(true) && !model_here() {
        fetch_model();
    }
    // switching live lines on is a test first (again, if it was tested before): measured afresh
    if req.live == Some(true) {
        edit_settings(|s| s.bot_voices_ms.clear());
    }
    // (the owner changed something: a fresh try, the card included)
    if req.device.is_some() || req.live.is_some() {
        with_run(|r| {
            r.failed = None;
            r.card_down = false;
            r.card_paused = false;
        });
    }
    (StatusCode::OK, Json(tokio::task::spawn_blocking(status).await.unwrap_or_else(|_| json!({}))))
}

#[derive(Deserialize)]
struct WhatReq {
    /// "pack" or "model"
    what: String,
}

/// Downloads the pack (again, after one that failed) or the model
async fn api_download(headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<WhatReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    match req.what.as_str() {
        "pack" if pack::offered() => fetch_pack_in_background(),
        "model" => fetch_model(),
        _ => return (StatusCode::BAD_REQUEST, Json(json!({"error": "what is pack or model"}))),
    }
    (StatusCode::OK, Json(tokio::task::spawn_blocking(status).await.unwrap_or_else(|_| json!({}))))
}

/// Deletes the model (live lines go off); the pack stays
async fn api_remove(headers: HeaderMap, on: Computer, phone: Phone) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    let r = tokio::task::spawn_blocking(remove_model).await.unwrap_or_else(|e| Err(e.to_string()));
    let mut st = tokio::task::spawn_blocking(status).await.unwrap_or_else(|_| json!({}));
    if let Err(e) = r {
        st["error"] = json!(e);
    }
    (StatusCode::OK, Json(st))
}

/// The voices to pick from (Career's player maker, a friend's card): empty without the pack
async fn api_voices() -> Json<Value> {
    let list = tokio::task::spawn_blocking(pack::list).await.unwrap_or_default();
    Json(json!({
        "installed": !list.is_empty(),
        "voices": list.iter().map(|v| json!({"id": v.id, "sex": v.sex, "age": v.age, "language": v.language, "preview": v.preview.is_some()})).collect::<Vec<_>>(),
        // (gm_botvoice's age table, for a picker that checks a voice still fits a changed age: Make a player,
        // the league editor, Named bots and kinds)
        "ages": super::AGES,
        "bands": super::age_bands().iter().map(|(lo, hi)| [lo, hi]).collect::<Vec<_>>(),
    }))
}

#[derive(Deserialize)]
struct FitQ {
    /// the name as the game shows it (a bot friend's, a named bot's)
    #[serde(default)]
    name: String,
    /// "m" or "f"
    #[serde(default)]
    sex: String,
    /// their age: gm_people's word (kid, teen, adult, old), else years; neither: any age
    #[serde(default)]
    age: String,
}

/// The voices that fit someone in a normal game (Bot people's Named bots, a bot friend's card): of their sex,
/// and of the cast of the language they'd chat in with the Bots page's settings now (gm_botlang): {installed,
/// lang, langName, voices: [ids]}
async fn api_fit(axum::extract::State(st): axum::extract::State<Shared>, axum::extract::Query(q): axum::extract::Query<FitQ>) -> Json<Value> {
    let r = tokio::task::spawn_blocking(move || {
        let cast = super::pack::list();
        let natives = super::pack::natives();
        let g = st.game();
        let get = |k: &str| g.as_deref().and_then(|g| crate::app_api::effective(g, &crate::app_api::current_mode(g), k)).unwrap_or_default();
        let mix = get("gm_botlang_mix").trim().parse::<f32>().unwrap_or(0.0) as i32;
        let lang = super::chat_lang(q.name.trim(), get("gm_botlang").trim(), mix, get("gm_botlang_other").trim(), &crate::smartchat::reply::app_lang());
        let age = super::age_band(&format!("age={}", q.age.trim()), q.age.trim().parse::<u8>().ok());
        let voices: Vec<&str> = if q.sex == "m" || q.sex == "f" { super::fitting(&cast, &natives, &q.sex, lang, age, q.age.trim().parse::<u8>().ok()).into_iter().map(|v| v.id.as_str()).collect() } else { vec![] };
        json!({"installed": !cast.is_empty(), "lang": lang, "langName": crate::smartchat::lang::english_name(lang), "voices": voices})
    })
    .await
    .unwrap_or_else(|_| json!({"installed": false, "voices": []}));
    Json(r)
}

/// One voice's preview line (audio/ogg)
async fn api_preview(axum::extract::Path(id): axum::extract::Path<String>) -> axum::response::Response {
    use axum::response::IntoResponse;
    let not_found = || (StatusCode::NOT_FOUND, "not found").into_response();
    let Some(path) = tokio::task::spawn_blocking(move || pack::preview(&id)).await.ok().flatten() else { return not_found() };
    let Ok(data) = tokio::task::spawn_blocking(move || crate::caps::read_file(&path, "voice preview", 2 * 1024 * 1024)).await.unwrap_or_else(|e| Err(e.to_string())) else { return not_found() };
    axum::response::Response::builder()
        .header(axum::http::header::CONTENT_TYPE, "audio/ogg")
        .header(axum::http::header::CACHE_CONTROL, "max-age=3600")
        .header("X-Content-Type-Options", "nosniff")
        .body(axum::body::Body::from(data))
        .unwrap_or_else(|_| not_found())
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/botvoice/voices", get(api_voices))
        .route("/api/botvoice/fit", get(api_fit))
        .route("/api/botvoice/preview/:id", get(api_preview))
        .route("/api/botvoice", get(api_status))
        .route("/api/botvoice/set", post(api_set))
        .route("/api/botvoice/download", post(api_download))
        .route("/api/botvoice/remove", post(api_remove))
}

#[cfg(test)]
mod tests {
    use super::*;

    // (a stand-in for ls-tts: a program that waits until it's killed)
    fn sleeper() -> Child {
        let mut c = if cfg!(windows) {
            let mut c = std::process::Command::new("cmd");
            c.args(["/c", "ping -n 60 127.0.0.1 >NUL"]);
            c
        } else {
            let mut c = std::process::Command::new("sleep");
            c.arg("60");
            c
        };
        c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        c.spawn().expect("a stand-in process")
    }

    fn running(ready: bool, on_card: bool) -> Running {
        Running { child: sleeper(), port: 1, on_card, ready, started: Instant::now(), key: "k".into() }
    }

    fn kill(r: &mut Runner) {
        let x = r.run.as_mut().unwrap();
        x.child.kill().unwrap();
        x.child.wait().unwrap();
    }

    #[test]
    fn ls_tts_that_dies_mid_session_is_started_again() {
        let mut r = Runner::default();
        let mut stop = Vec::new();
        let now = Instant::now();
        // (still running: left alone)
        r.run = Some(running(true, true));
        reap_ended(&mut r, &mut stop, now);
        assert!(r.run.is_some() && stop.is_empty());
        // killed once it was ready (a GPU fault): no failure, so the next tick starts it again
        kill(&mut r);
        reap_ended(&mut r, &mut stop, now);
        assert!(r.run.is_none() && r.failed.is_none() && r.deaths.len() == 1 && !r.card_down);
        // the card build down twice: the processor one next (or a pause: card_session)
        r.run = Some(running(true, true));
        kill(&mut r);
        reap_ended(&mut r, &mut stop, now);
        assert!(r.run.is_none() && r.failed.is_none() && r.card_down);
        r.run = Some(running(true, false));
        kill(&mut r);
        reap_ended(&mut r, &mut stop, now);
        assert!(r.failed.is_none() && r.deaths.len() == 3);
        // a fourth in 10 minutes: given up on (until no game is hosted)
        r.run = Some(running(true, false));
        kill(&mut r);
        reap_ended(&mut r, &mut stop, now);
        assert!(r.run.is_none() && r.failed.is_some());
        // ten minutes on, it's started again
        let mut r2 = Runner { deaths: r.deaths.clone(), ..Default::default() };
        r2.run = Some(running(true, false));
        kill(&mut r2);
        reap_ended(&mut r2, &mut stop, now + Duration::from_secs(601));
        assert!(r2.failed.is_none() && r2.deaths.len() == 1);
        // one that never got ready: given up on at once
        let mut r3 = Runner::default();
        r3.run = Some(running(false, false));
        kill(&mut r3);
        reap_ended(&mut r3, &mut stop, now);
        assert!(r3.failed.is_some() && r3.deaths.is_empty());
        for c in stop {
            crate::sys::stop_child(c, Duration::from_millis(100));
        }
    }

    #[test]
    fn the_model_is_pinned() {
        for f in FILES {
            assert!(f.sha256.len() == 64 && f.sha256.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()), "{}", f.file);
            // (a revision, never a branch: the file can't change under its checksum)
            let rest = f.url.strip_prefix("https://huggingface.co/Serveurperso/Qwen3-TTS-GGUF/resolve/").expect("the pinned GGUF repo");
            let (rev, file) = rest.split_once('/').unwrap();
            assert!(rev.len() == 40 && rev.chars().all(|c| c.is_ascii_hexdigit()), "{}", f.url);
            assert_eq!(file, f.file);
            assert!(f.file.ends_with(".gguf") && f.bytes > 100_000_000);
        }
        assert!(TALKER.file.contains("customvoice"), "live lines need the CustomVoice talker");
        assert!(model_bytes() < 5 * 1024 * 1024 * 1024, "the download's own cap");
    }

    /// start() is called by tick() with RUN free and must never take it itself: it once locked RUN inside
    /// tick's own with_run, a deadlock the first time live lines started (review, 2026-12-10)
    #[test]
    fn starting_never_takes_the_runner_lock() {
        let held = RUN.lock().unwrap_or_else(|e| e.into_inner());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let r = start("test", false, true);
            if let Ok(x) = r {
                crate::sys::stop_child(x.child, Duration::from_secs(1));
            }
            let _ = tx.send(());
        });
        let done = rx.recv_timeout(Duration::from_secs(20)).is_ok();
        drop(held);
        assert!(done, "start() waited for RUN, which its caller may hold");
    }

    #[test]
    fn a_test_cut_short_is_no_result() {
        use std::cell::Cell;
        // all lines made: the middle time
        assert_eq!(test_lines(|_| (true, 1200), || true), Some(1200));
        // a line that failed while the same ls-tts runs: too slow, as before
        let n = Cell::new(0);
        assert_eq!(test_lines(|_| { n.set(n.get() + 1); (n.get() != 2, 2000) }, || true), Some(2000));
        let n = Cell::new(0);
        assert_eq!(test_lines(|_| { n.set(n.get() + 1); (n.get() == 1, 2000) }, || true), Some(60_000));
        // ls-tts stopped part way (hosting ended, the app quit, live lines switched off, the card build
        // gave way): nothing recorded, not the 60 s a failed line counts as
        let n = Cell::new(0);
        let asked = Cell::new(0);
        assert_eq!(test_lines(|_| { asked.set(asked.get() + 1); n.set(n.get() + 1); (n.get() == 1, 900) }, || n.get() < 2), None);
        assert_eq!(asked.get(), 2, "no more lines asked of one that's gone");
        // stopped right after the last line: not kept either (tested again next time)
        assert_eq!(test_lines(|_| (true, 900), || false), None);
    }

    /// S-007: only the first test since live lines were switched on can switch them off; the processor's
    /// test after the card's build stopped only records its time
    #[test]
    fn a_fallback_test_never_turns_live_lines_off() {
        let mut times = std::collections::BTreeMap::new();
        let mut live = true;
        // the first test: the card, quick enough
        record_time(&mut times, &mut live, "gpu", 900);
        assert!(live && times["gpu"] == 900);
        // the card's build stopped; the processor measured too slow: kept, live lines stay on
        record_time(&mut times, &mut live, "cpu", 7400);
        assert!(live && times["cpu"] == 7400);
        // switched on afresh (api_set empties the times): that first test decides
        let mut times = std::collections::BTreeMap::new();
        record_time(&mut times, &mut live, "cpu", 5200);
        assert!(!live, "the owner's own test: too slow switches it back off");
        let mut live = true;
        let mut times = std::collections::BTreeMap::new();
        record_time(&mut times, &mut live, "gpu", 0);
        assert!(live && times["gpu"] == 1, "never kept as 0 (not measured)");
    }

    /// S-007: the card's build down mid-session gives way to the processor only when its time is known to
    /// be usable, else pauses until the session ends; the next session (or none) tries the card again
    #[test]
    fn a_card_that_stops_mid_session_pauses_or_falls_back() {
        let mut r = Runner::default();
        card_session(&mut r, true, false, true);
        assert!(!r.card_paused);
        // the card stopped while a game is hosted, the processor never measured: paused
        r.card_down = true;
        card_session(&mut r, true, false, true);
        assert!(r.card_down && r.card_paused);
        // the processor known to be quick enough: its build (not paused)
        card_session(&mut r, true, true, true);
        assert!(r.card_down && !r.card_paused);
        // the owner picked the processor: nothing to pause
        card_session(&mut r, true, false, false);
        assert!(!r.card_paused);
        // the session ends: the card is tried again
        card_session(&mut r, true, false, true);
        assert!(r.card_paused);
        card_session(&mut r, false, false, true);
        assert!(!r.card_down && !r.card_paused);
        // stopped while nothing is hosted (the owner's first test): the processor's test goes on, no pause
        r.card_down = true;
        card_session(&mut r, false, false, true);
        assert!(r.card_down && !r.card_paused);
        // then a game is hosted: a new session, the card tried again
        card_session(&mut r, true, false, true);
        assert!(!r.card_down && !r.card_paused);
    }

    #[test]
    fn measurements_are_kept_by_place() {
        assert_eq!(place_key(Some("gpu: NVIDIA GeForce RTX 2080 Ti, 9000 MB free")), "gpu");
        assert_eq!(place_key(Some("cpu")), "cpu");
        assert_eq!(place_key(None), "cpu");
    }
}
