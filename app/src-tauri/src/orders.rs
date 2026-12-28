//! The order model: a small model on this computer that reads what people say or type to the bots
//! when the game's own phrase matching doesn't (gm_botchat asks it). Nothing to set up and no
//! switch of its own: it comes with bot voice commands or AI Conversation (whichever is downloaded
//! first brings it, in its size), and runs for the games that have either on. Missing or broken,
//! nothing is said: orders just go to the phrase matching.
//!
//! ls-intent (app/intent-agent, shipped with the app) runs it, only while such a game is hosting a
//! map; gm_orders_model tells the game where ("127.0.0.1:<port>"). A server on a Linux machine gets
//! its own with its voice commands or AI Conversation (voice.rs orders_sh, orders_apply).
//!
//! There are two sizes: the small one is quick on any computer, the big one understands more and is
//! about three times slower. The one for this computer is picked by itself (the big one only where
//! a line would wait under WAIT_MS for it, measured apart on the graphics card and the processor:
//! where it runs now counts), and can be changed in the folded model section.
//!
//! Testing: LONER_STRIKE_ORDERS_MODEL names a local .gguf, so one can be tried before it's uploaded.

use crate::app_api::{edit_settings, load_settings};
use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// One of Loner-Strike's fine-tunes of Qwen3 (Apache 2.0), on its mirror.
pub struct Size {
    pub key: &'static str,
    pub file: &'static str,
    pub url: &'static str,
    /// all zeros: not trained or uploaded yet, so not offered
    pub sha: &'static str,
    pub bytes: u64,
    /// how sure it has to be of an order, and that a line is none
    pub gate: &'static str,
    pub veto: &'static str,
    /// how long the game waits for its answer before a line goes on as it was said (seconds)
    pub wait: &'static str,
    /// the bot chat languages it passed its tests in (the plugin's codes, gm_orders_langs): a line in
    /// any other goes to the phrase matching alone
    pub langs: &'static str,
}

/// Qwen3 0.6B: quick on any computer. The one Linux servers get. small-3 (2.0): small-2 (run 6) taught the bot chat
/// languages too, each tested in the game on its own unseen lines (docs/notes/VOICE-LANGUAGES.md). small-4: small-3's
/// recipe with Romanian, Bulgarian, Czech, Serbian, Croatian, Lithuanian, Kazakh, Uzbek and Hungarian added (typed and
/// spoken lines), the older languages read more (Korean and Japanese topped up)
pub const SMALL: Size = Size {
    key: "small",
    file: "loner-orders-small-4-Q4_K_M.gguf",
    // (NOT UPLOADED yet: the mirror gets this file only with the owner's OK; until then the download fails its check)
    url: "https://dl.lonerstrike.com/models/loner-orders-small-4-Q4_K_M.gguf",
    sha: "22223e997bded2a8c5306dd81f54aa859e6ef56f7d242effc951355032990a38",
    bytes: 396_704_608,
    gate: "0.8",
    veto: "0.95",
    wait: "1.5",
    langs: "en de es lv pl pt-BR pt-PT ru tr uk zh-CN zh-TW fr it ja ko ro bg cs sr hr lt kk uz hu",
};
/// Qwen3 1.7B: understands more, about three times slower.
pub const BIG: Size = Size {
    key: "big",
    file: "loner-orders-big-1-Q4_K_M.gguf",
    url: "https://dl.lonerstrike.com/models/loner-orders-big-1-Q4_K_M.gguf",
    sha: "bac9ed49034fd483d15982f30399011c113d40ec19b7200f62c1aa688ea03ec8",
    bytes: 1_107_408_736,
    gate: "0.88",
    veto: "0.95",
    wait: "1.5",
    langs: "en",
};
static SIZES: [&Size; 2] = [&SMALL, &BIG];
/// The longest a line should usually wait for an answer (a moment's delay is normal), and how much slower the big one is (51 and 15 words
/// a second on the same processor)
const WAIT_MS: u32 = 1000;
const BIG_TIMES: u32 = 34;

impl Size {
    /// It's on the mirror (its checksum is known).
    pub fn offered(&self) -> bool {
        !self.sha.starts_with("00000000")
    }
    fn path(&self) -> PathBuf {
        crate::localdata::dir("order-model").join(self.file)
    }
    fn here(&self) -> bool {
        std::fs::metadata(self.path()).is_ok_and(|m| m.len() == self.bytes)
    }
}

/// The one before it (1.0 to 1.1): deleted
pub(crate) const OLD_FILE: &str = "gemma3-270m-ls-intent-1-Q4_K_M.gguf";
/// The small one's earlier files (test builds before 2.0): deleted once a newer one is pinned
const SUPERSEDED: [&str; 2] = ["loner-orders-small-1-Q4_K_M.gguf", "loner-orders-small-2-Q4_K_M.gguf"];

/// Deletes the earlier small files (and what a download of one had so far), never the pinned ones
fn delete_superseded() {
    let dir = crate::localdata::dir("order-model");
    for f in SUPERSEDED.iter().filter(|f| SIZES.iter().all(|s| s.file != **f)) {
        let p = dir.join(f);
        let _ = std::fs::remove_file(crate::downloads::part_path(&p));
        let _ = std::fs::remove_file(p);
    }
}

struct Running {
    child: Child,
    port: u16,
    file: PathBuf,
    ready: bool,
    started: Instant,
    /// the graphics card build, asked to put the model on the card
    on_card: bool,
    /// it said "ready on" (after its warm-up, SC-4): only then is it ready, whatever its port does
    said_ready: Arc<AtomicBool>,
}

#[derive(Default)]
struct Runner {
    run: Option<Running>,
    /// it didn't work (tried again with the next game)
    failed: bool,
    /// games told where it is, and when that was last checked
    told: HashMap<String, (String, Instant)>,
    /// a download of its own going: which, and the bytes so far
    download: Option<(&'static str, u64)>,
    /// where it runs, from its "ready" line: "gpu: <card>" or "cpu"
    runs_on: Option<String>,
    /// the graphics card build didn't start, or found no card: the processor one until the app restarts
    no_card: bool,
    /// when ls-intent, once ready, ended by itself (the last 10 minutes): it's started again, up to RESTARTS_MAX
    deaths: Vec<Instant>,
    /// it ended by itself then: started again at a quiet moment in the game (hostwatch::may_restart)
    restart_from: Option<Instant>,
    /// this tick, that restart waits (a game hosted here is mid-fight)
    hold: bool,
}

/// How often a ready ls-intent that ends by itself (a card driver that lost the device) is started again
/// within 10 minutes before it's given up on until no game wants it (as ls-tts, botvoice/live.rs)
const RESTARTS_MAX: usize = 3;

/// The running ls-intent ended by itself: a ready one is started again (the games get no order model's
/// address meanwhile and read orders the usual way), a card build that went down twice as the processor
/// build; one that never got ready, or kept ending, is given up on
fn reap_ended(r: &mut Runner, now: Instant) {
    let Some(x) = r.run.as_mut() else { return };
    let code = match x.child.try_wait() {
        Ok(None) => return,
        Ok(Some(st)) => st.code(),
        Err(_) => None,
    };
    let (was_ready, on_card) = (x.ready, x.on_card);
    crate::diagnostics::log_helper("ls-intent", &format!("ended by itself ({}, {}, {})", crate::smartchat::runtime::exit_text(code), if was_ready { "after it was ready" } else { "before it was ready" }, if on_card { "graphics card build" } else { "processor build" }), &log_tail(&err_log(), 20));
    r.run = None;
    r.runs_on = None;
    r.deaths.retain(|t| now.duration_since(*t) < Duration::from_secs(600));
    if was_ready && r.deaths.len() < RESTARTS_MAX {
        r.deaths.push(now);
        if on_card && r.deaths.len() >= 2 {
            r.no_card = true;
        }
        r.restart_from = Some(now);
        crate::hostwatch::mark("ls-intent ended by itself: started again at a quiet moment in the game");
    } else {
        r.failed = true;
    }
}

static RUN: Mutex<Option<Runner>> = Mutex::new(None);

fn with_run<T>(f: impl FnOnce(&mut Runner) -> T) -> T {
    f(RUN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Runner::default))
}

fn local_file() -> Option<PathBuf> {
    std::env::var_os("LONER_STRIKE_ORDERS_MODEL").map(PathBuf::from).filter(|p| p.is_file())
}

/// What a line would wait for the big one here: from how long the small one took (measured the
/// first time it ran), None before that.
fn big_ms(small_ms: Option<u32>) -> Option<u32> {
    small_ms.map(|ms| ms * BIG_TIMES / 10)
}

/// "gpu" or "cpu" from the ready line's place ("gpu: <card>", "cpu")
fn place_key(runs_on: &str) -> &'static str {
    if runs_on.starts_with("gpu") { "gpu" } else { "cpu" }
}

/// Where it runs now, or would on its next start ("gpu", "cpu"). Takes RUN: never call it under it.
fn place_now() -> &'static str {
    let (on, no_card) = with_run(|r| (r.run.as_ref().filter(|x| x.ready).and(r.runs_on.clone()), r.no_card));
    match on {
        Some(w) => place_key(&w),
        None if !no_card && card_here() => "gpu",
        None => "cpu",
    }
}

/// The small one's time for a place: measured there. The one measurement of builds before the
/// places were kept apart (`old`) may have been on the card, so it never stands for the processor:
/// a computer measured quick on its card and later on the processor (the card build stopped
/// working) isn't kept on the big one there (~1.3 s a line, 2.1 s at times, the game waits 1.5 s).
fn small_ms_on(place: &str, on: &std::collections::BTreeMap<String, u32>, old: Option<u32>) -> Option<u32> {
    on.get(place).copied().or(if place == "gpu" { old } else { None })
}

fn small_ms_now() -> Option<u32> {
    let place = place_now();
    let s = load_settings();
    small_ms_on(place, &s.orders_ms_on, s.orders_ms)
}

/// Whether the big one is for this computer: quick enough as measured; before that, only where
/// it's known to run on a good graphics chip (Apple's), with memory to spare.
fn big_fits(small_ms: Option<u32>, apple: bool, ram: u64) -> bool {
    match big_ms(small_ms) {
        Some(ms) => ms <= WAIT_MS,
        None => apple && ram >= 15 * 1024 * 1024 * 1024,
    }
}

/// What the hardware notes (aispecs.rs) need: the small one's time here (None: not run yet), where
/// it runs ("gpu" / "cpu"), the big one's size when it's offered, and whether it fits here.
pub(crate) fn spec_facts() -> (Option<u32>, &'static str, Option<u64>, bool) {
    let ms = small_ms_now();
    let m = crate::smartchat::machine();
    (ms, place_now(), BIG.offered().then_some(BIG.bytes), big_fits(ms, cfg!(all(target_os = "macos", target_arch = "aarch64")), m.ram))
}

fn recommended() -> &'static Size {
    let m = crate::smartchat::machine();
    let fits = big_fits(small_ms_now(), cfg!(all(target_os = "macos", target_arch = "aarch64")), m.ram);
    if BIG.offered() && fits && !small_for_langs(&spoken()) { &BIG } else { &SMALL }
}

/// The languages this computer's person likely speaks to the bots: the app's, and the voice commands' when set
fn spoken() -> Vec<&'static str> {
    let v = load_settings().voice;
    let mut out: Vec<&'static str> = crate::smartchat::lang::code(&crate::smartchat::reply::app_lang()).into_iter().collect();
    if !v.lang.is_empty() && v.lang != "auto" {
        out.extend(crate::smartchat::lang::code(&v.lang));
    }
    out
}

/// Whether `l` is one of a size's languages (gm_orders_langs' codes or the app's: "pt-BR" or "bp")
fn has_lang(s: &Size, l: &str) -> bool {
    l == "en" || s.langs.split_whitespace().any(|x| crate::smartchat::lang::code(x).is_some_and(|c| c == l))
}

/// The big one reads fewer languages than the small one: someone speaking one only the small one passed in
/// is better served by it (the big one would leave their lines to the phrase matching)
fn small_for_langs(spoken: &[&str]) -> bool {
    spoken.iter().any(|l| has_lang(&SMALL, l) && !has_lang(&BIG, l))
}

/// What the games are told it reads (gm_orders_langs): the size running's languages. A local test file
/// (LONER_STRIKE_ORDERS_MODEL) reads LONER_STRIKE_ORDERS_LANGS when that's set, else its own name's.
fn langs_told() -> String {
    if let Some(f) = local_file() {
        if let Some(l) = std::env::var("LONER_STRIKE_ORDERS_LANGS").ok().filter(|l| !l.trim().is_empty()) {
            return l.split_whitespace().collect::<Vec<_>>().join(" ");
        }
        return local_langs(&f).to_string();
    }
    in_use().map_or("en", |s| s.langs).to_string()
}

/// A local test file's languages: a pinned file's own (by its name), else English only (small-2 and earlier)
fn local_langs(f: &std::path::Path) -> &'static str {
    let name = f.file_name().and_then(|n| n.to_str()).unwrap_or("");
    SIZES.iter().find(|s| s.file == name).map_or("en", |s| s.langs)
}

/// The size picked, or the one for this computer. A size that's here already is kept to when the big
/// one would do (a faster measurement later doesn't download another by itself); the big one too slow
/// where it runs now gives way to the small one (fetched in the background, the big one runs meanwhile).
fn picked() -> &'static Size {
    let want = load_settings().orders_size;
    let of = |k: &str| SIZES.iter().copied().find(|s| s.key == k && s.offered());
    for_langs(want.as_deref().and_then(of).unwrap_or_else(|| keep_or(recommended())), &spoken())
}

/// The big one reads English only: someone who speaks a language only the small one passed in gets the small one,
/// picked or not (the big one would leave their lines to the phrase matching)
fn for_langs(p: &'static Size, spoken: &[&str]) -> &'static Size {
    if p.key != SMALL.key && SMALL.offered() && small_for_langs(spoken) { &SMALL } else { p }
}

fn keep_or(r: &'static Size) -> &'static Size {
    if r.here() || r.key == SMALL.key { r } else { SIZES.iter().copied().find(|s| s.here()).unwrap_or(r) }
}

/// The one to run: the size picked, or the other while that isn't here.
fn in_use() -> Option<&'static Size> {
    let p = picked();
    if p.here() { Some(p) } else { SIZES.iter().copied().find(|s| s.here()) }
}

/// The order model's file size when one is here to run (what it puts on a graphics card), else 0
pub(crate) fn card_bytes() -> u64 {
    in_use().map(|s| s.bytes).unwrap_or(0)
}

fn model() -> Option<PathBuf> {
    local_file().or_else(|| in_use().map(|s| s.path()))
}

/// The small one is on the mirror (what Linux servers get).
pub fn offered() -> bool {
    SMALL.offered()
}

pub fn here() -> bool {
    model().is_some()
}

/// What it adds to a download of voice commands or AI Conversation: its size, nothing once it's here
/// (or once it was removed or turned down: then only its own Download gets it).
pub fn extra_bytes() -> u64 {
    let p = picked();
    if p.offered() && !here() && !declined() { p.bytes } else { 0 }
}

/// Removed, or "No" to getting it: it never comes by itself (orders_declined).
fn declined() -> bool {
    load_settings().orders_declined
}

/// Whether a download it starts by itself may go now (not removed or turned down, the question answered).
fn may_fetch_by_itself() -> bool {
    let s = load_settings();
    fetch_allowed(s.orders_declined, s.orders_asked, !s.orders_asked && (crate::voice::installed() || crate::smartchat::any_model()))
}

/// `declined`: removed or "No"; `asked`: the question was answered; `had_before`: voice commands or
/// AI Conversation is here (someone who had them before it came, who gets the question).
fn fetch_allowed(declined: bool, asked: bool, had_before: bool) -> bool {
    !declined && (asked || !had_before)
}

fn fetch(s: &Size, progress: &dyn Fn(u64)) {
    // (kept until it's here: started again while the app is open if it doesn't finish, downloads.rs)
    crate::downloads::want("orders", &[]);
    match crate::smartchat::runtime::download(s.url, s.sha, &s.path(), "the order model", progress) {
        Ok(()) => crate::downloads::done("orders"),
        Err(e) if crate::downloads::is_cancelled(&e) => {}
        Err(e) => eprintln!("order model: {e}"),
    }
}

/// Started again from the wanted list (downloads.rs): the size for this computer, in the background.
/// False (dropped from the list) when it was removed or turned down since.
pub(crate) fn resume_download() -> bool {
    let p = picked();
    if !p.offered() || here() || declined() {
        return false;
    }
    download(p);
    true
}

/// Downloads it with voice commands or AI Conversation. Those work without it: a failure is only logged.
pub fn fetch_along(progress: &dyn Fn(u64)) {
    if extra_bytes() > 0 {
        fetch(picked(), progress);
    }
}

/// Neither voice commands nor AI Conversation is downloaded any more: it goes too.
pub fn drop_if_unused() {
    if !crate::voice::installed() && !crate::smartchat::any_model() {
        if let Err(e) = remove() {
            eprintln!("order model: {e}");
        }
    }
}

/// Deletes both sizes and what a download of either has so far (a download going is cancelled
/// first, so it can't put its file back).
fn remove() -> Result<(), String> {
    crate::downloads::done("orders");
    // (stopped first: Windows can't delete a file in use)
    if let Some(x) = with_run(|r| r.run.take()) {
        crate::sys::stop_child(x.child, Duration::from_secs(2));
    }
    delete_files()
}

fn delete_files() -> Result<(), String> {
    // (a connection that sends nothing ends within STALL: the most a cancel waits)
    let within = crate::downloads::STALL + Duration::from_secs(20);
    let mut failed = Vec::new();
    for s in SIZES {
        if let Err(e) = crate::downloads::cancel(&s.path(), within) {
            failed.push(e);
        }
        match std::fs::remove_file(s.path()) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => failed.push(format!("{}: {e}", s.path().display())),
            _ => {}
        }
    }
    if failed.is_empty() { Ok(()) } else { Err(failed.join("; ")) }
}

/// Games hosting here that have voice commands or AI Conversation on.
fn games(st: &Shared) -> Vec<(String, std::sync::Arc<crate::game::Game>)> {
    let servers = crate::servers::load();
    let play = load_settings().smart_chat || crate::playvoice::is_on();
    crate::smartchat::hosted(st)
        .into_iter()
        .filter(|(id, _)| if id == "local" { play } else { servers.iter().any(|e| e.id == *id && (e.chatty.enabled || e.voice.enabled)) })
        .collect()
}

/// ls-intent's own output (written again at each start; its last lines go in the helpers' log when it
/// ends by itself)
fn err_log() -> PathBuf {
    crate::sys::app_dir().join("ls-intent.log")
}

/// The last `n` lines of a log file.
pub(crate) fn log_tail(path: &std::path::Path, n: usize) -> Vec<String> {
    let text = std::fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(n)..].iter().map(|l| l.to_string()).collect()
}

/// Something on this computer has voice commands or AI Conversation on.
fn wanted() -> bool {
    load_settings().smart_chat || crate::playvoice::is_on() || crate::servers::load().iter().any(|e| e.remote.is_none() && (e.chatty.enabled || e.voice.enabled))
}

/// Starts ls-intent on the model. Never takes RUN (the caller holds no lock and stores what comes
/// back; `no_card` read under it): the first start used to read no_card and clear runs_on here
/// while tick() held RUN, and the watch thread waited on itself for good (std's Mutex isn't
/// re-entrant): no orders model, a stuck AI & voice tab and a stuck quit.
fn start(model: &std::path::Path, no_card: bool) -> Option<Running> {
    // (the graphics card where there is one: the Vulkan build next to the processor one on Windows,
    // where Vulkan's loader is installed (it comes with the card's driver); on a Mac the one build
    // has Metal. Either way the processor build takes over when it doesn't work out.)
    #[cfg(test)]
    let stub = tests::STUB_EXE.lock().unwrap_or_else(|e| e.into_inner()).clone();
    #[cfg(not(test))]
    let stub: Option<PathBuf> = None;
    // (its processor build is made for AVX2 and FMA, like ls-voice's: an older processor would crash it
    // at once, so the game's phrase matcher reads orders there)
    if stub.is_none() && crate::voice::cpu_too_old().is_some() {
        return None;
    }
    let card = stub.is_none() && !no_card && card_here();
    let vk = (card && !cfg!(target_os = "macos")).then(|| crate::voice::program("ls-intent-vk", "intent-agent")).flatten();
    let on_card = card && (vk.is_some() || cfg!(target_os = "macos"));
    let exe = match stub.or(vk) {
        Some(e) => e,
        None => crate::voice::program("ls-intent", "intent-agent")?,
    };
    let port = std::net::TcpListener::bind(("127.0.0.1", 0)).ok()?.local_addr().ok()?.port();
    let mut cmd = crate::sys::command(&exe);
    crate::sys::helper_priority(&mut cmd);
    cmd.arg("--model").arg(model).args(["--port", &port.to_string(), "--threads", "2", "--gate", in_use().map_or(SMALL.gate, |s| s.gate)]);
    if on_card {
        cmd.args(["--gpu", "99"]);
    }
    // (it ends when its stdin closes: the app keeps it open, so a crashed app leaves no model behind)
    cmd.arg("--parent-stdin");
    // (what it writes on the way goes to a log of its own, for the helpers' log when it ends by itself)
    let err = std::fs::File::create(err_log()).map(Stdio::from).unwrap_or_else(|_| Stdio::null());
    cmd.stdout(Stdio::piped()).stderr(err);
    let mut child = crate::sys::spawn_tied(cmd).ok()?;
    // its "ready" line says it's warm and where the model went
    let said_ready = Arc::new(AtomicBool::new(false));
    if let Some(out) = child.stdout.take() {
        let said = said_ready.clone();
        std::thread::spawn(move || {
            use std::io::BufRead;
            for l in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                if let Some(at) = l.find("ready on ") {
                    let place = l[at..].split_once(" (").map(|(_, w)| w.trim_end_matches(')').to_string()).unwrap_or_else(|| "cpu".into());
                    with_run(|r| r.runs_on = Some(place));
                    said.store(true, Ordering::SeqCst);
                }
            }
        });
    }
    Some(Running { child, port, file: model.to_path_buf(), ready: false, started: Instant::now(), on_card, said_ready })
}

/// A graphics card the model can use: Vulkan's loader (installed with a card's driver: vulkan-1.dll
/// on Windows, libvulkan.so.1 on Linux), Metal on a Mac. With the loader but no card (a server, a VM)
/// the card build says so in its "ready" line and the processor build takes over.
fn card_here() -> bool {
    if cfg!(target_os = "macos") {
        return true;
    }
    if cfg!(windows) {
        let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        return root.join("System32").join("vulkan-1.dll").is_file();
    }
    ["/usr/lib/x86_64-linux-gnu", "/lib/x86_64-linux-gnu", "/usr/lib64", "/usr/lib", "/lib64"].iter().any(|d| std::path::Path::new(d).join("libvulkan.so.1").exists())
}

/// How long a line waits for it here, once for each place it runs (with the game running): a few
/// different lines, the middle one's time. Kept as the small one's, whichever ran, by place ("gpu",
/// "cpu", from its ready line; not yet said: measured another time). Takes RUN once (not under it).
fn measure(port: u16, small: bool) {
    use std::io::{Read, Write};
    // (ready means its ready line was read, which says the place: a moment for it all the same)
    let mut place = None;
    for _ in 0..50 {
        place = with_run(|r| r.run.as_ref().filter(|x| x.port == port).and(r.runs_on.clone()));
        if place.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let Some(place) = place.map(|w| place_key(&w)) else { return };
    if load_settings().orders_ms_on.contains_key(place) {
        return;
    }
    let lines = ["somebody come over here and help me out", "derek could you throw a flash over long for me", "that was such a lucky shot man", "everyone get some grenades and then let's head to b", "gill where did you run off to"];
    let mut took: Vec<u32> = Vec::new();
    for l in lines {
        let at = Instant::now();
        let ok = std::net::TcpStream::connect(("127.0.0.1", port)).and_then(|mut c| {
            c.set_read_timeout(Some(Duration::from_secs(10)))?;
            c.write_all(format!("t\tDerek|Gill|Kale\tlong|short|pit\t{l}\n").as_bytes())?;
            let mut s = String::new();
            c.read_to_string(&mut s)
        });
        if ok.is_ok() {
            took.push(at.elapsed().as_millis() as u32);
        }
    }
    took.sort_unstable();
    if took.len() == lines.len() {
        let ms = took[took.len() / 2];
        let ms = if small { ms } else { ms * 10 / BIG_TIMES };
        edit_settings(|s| {
            s.orders_ms_on.insert(place.to_string(), ms.max(1));
        });
    }
}

/// Starts, checks or stops it to match what's wanted (`file`: the model to run, None: nothing wants
/// it; `no_games`: none at all), in three steps so RUN is never held while something slow or
/// something that takes RUN runs: what to do is decided under the lock, the stops, the port check
/// and the start happen after it's let go, and what came of them is stored under it again. The
/// address games are told (empty until it listens).
fn keep_running(file: Option<PathBuf>, no_games: bool, start: impl FnOnce(&std::path::Path, bool) -> Option<Running>) -> String {
    let mut stops: Vec<Child> = Vec::new();
    // 1. decide: what stops, and the port to look at
    let (go_on, probe) = with_run(|r| {
        let Some(file) = &file else {
            if let Some(x) = r.run.take() {
                stops.push(x.child);
            }
            if no_games {
                r.failed = false;
            }
            return (false, None);
        };
        // (the other size was picked)
        if r.run.as_ref().is_some_and(|x| x.file != *file) {
            if let Some(x) = r.run.take() {
                stops.push(x.child);
            }
        }
        // (the card build that stopped, said it's on the processor after all, or didn't get ready in
        // 60 s: the processor build at once, and for the rest of this run of the app)
        let card_out = r.run.as_mut().is_some_and(|x| {
            x.on_card && (!matches!(x.child.try_wait(), Ok(None)) && !x.ready || r.runs_on.as_deref().is_some_and(|w| !w.starts_with("gpu")) || !x.ready && x.started.elapsed() > Duration::from_secs(60))
        });
        if card_out {
            if let Some(x) = r.run.take() {
                stops.push(x.child);
            }
            r.no_card = true;
            r.runs_on = None;
        }
        let mut probe = None;
        reap_ended(r, Instant::now());
        if let Some(x) = r.run.as_mut() {
            if !x.ready {
                probe = Some((x.port, x.started, x.said_ready.load(Ordering::SeqCst)));
            }
        }
        (true, probe)
    });
    for c in stops.drain(..) {
        crate::sys::stop_child(c, Duration::from_secs(1));
    }
    let Some(file) = file.filter(|_| go_on) else { return String::new() };
    // 2. (it listens once the model's loaded and warmed, and says "ready on": both, SC-4; a port that
    // answers alone was taken as ready during the warm-up of builds that listened first)
    let listens = probe.map(|(port, _, said)| said && std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(200)).is_ok());
    // 3. what the look found (the same run still), and whether to start one
    let start_with = with_run(|r| {
        if let (Some((port, started, _)), Some(ok)) = (probe, listens) {
            if let Some(x) = r.run.as_mut().filter(|x| x.port == port && x.started == started) {
                x.ready = ok;
                if ok {
                    crate::hostwatch::mark("ls-intent ready (the order model)");
                    let small = x.file == SMALL.path();
                    std::thread::spawn(move || measure(port, small));
                } else if started.elapsed() > Duration::from_secs(90) {
                    if let Some(x) = r.run.take() {
                        stops.push(x.child);
                    }
                    r.failed = true;
                }
            }
        }
        let want = r.run.is_none() && !r.failed && !r.hold;
        if want {
            // (its reader sets it from the new one's "ready" line)
            r.runs_on = None;
            r.restart_from = None;
        }
        want.then_some(r.no_card)
    });
    for c in stops.drain(..) {
        crate::sys::stop_child(c, Duration::from_secs(1));
    }
    // 4. a start, outside the lock; kept unless another got in first (then this one goes)
    if let Some(no_card) = start_with {
        let new = start(&file, no_card);
        let extra = with_run(|r| {
            if r.run.is_some() {
                return new;
            }
            r.failed = new.is_none();
            if new.is_some() {
                crate::hostwatch::mark("ls-intent started");
            }
            r.run = new;
            None
        });
        if let Some(x) = extra {
            crate::sys::stop_child(x.child, Duration::from_secs(1));
        }
    }
    with_run(|r| r.run.as_ref().filter(|x| x.ready).map(|x| format!("127.0.0.1:{}", x.port)).unwrap_or_default())
}

/// Starts, checks or stops it to match what's wanted now, and tells the games.
fn tick(st: &Shared) {
    let hosted = crate::smartchat::hosted(st);
    let games = games(st);
    let file = model().filter(|_| !games.is_empty());
    // (one that ended by itself mid-match: started again at a quiet moment, asked outside the lock)
    let died = with_run(|r| r.restart_from.filter(|_| r.run.is_none()));
    let hold = died.is_some_and(|at| !crate::hostwatch::may_restart(at, !hosted.is_empty(), || crate::hostwatch::quiet(&hosted)));
    with_run(|r| r.hold = hold);
    let addr = keep_running(file, games.is_empty(), start);
    // the games: asked every 10 s (a map change may reset it), told when it differs
    with_run(|r| r.told.retain(|k, _| hosted.iter().any(|(id, _)| id == k)));
    for (id, g) in &hosted {
        // (a game still loading its map is told once it answers: hostwatch.rs)
        if !crate::hostwatch::answering(g) {
            continue;
        }
        // (one with both switched off is told there's nothing to ask)
        let addr = if games.iter().any(|(x, _)| x == id) { addr.clone() } else { String::new() };
        let known = with_run(|r| r.told.get(id).cloned());
        match &known {
            None if addr.is_empty() => continue,
            Some((a, at)) if *a == addr && at.elapsed() < Duration::from_secs(10) => continue,
            _ => {}
        }
        // (an older plugin without it is left alone)
        if crate::smartchat::read_cvar(g, "gm_orders_model").is_some_and(|now| now != addr) {
            if let Some(s) = in_use().filter(|_| !addr.is_empty()) {
                let _ = g.rcon.send(&format!("gm_orders_veto {}", s.veto));
                let _ = g.rcon.send(&format!("gm_orders_wait {}", s.wait));
                let _ = g.rcon.send(&format!("gm_orders_langs \"{}\"", langs_told()));
            }
            if !addr.is_empty() {
                crate::hostwatch::mark("the order model's address told to the game");
            }
            let _ = g.rcon.send(&format!("gm_orders_model \"{addr}\""));
        }
        with_run(|r| {
            if addr.is_empty() {
                r.told.remove(id);
            } else {
                r.told.insert(id.clone(), (addr.clone(), Instant::now()));
            }
        });
    }
}

/// Every 2 seconds, from app start; nothing to do while it isn't here or nothing wants it.
pub fn watch(st: Shared) {
    std::thread::spawn(move || {
        let _ = std::fs::remove_file(crate::localdata::dir("voice").join(OLD_FILE));
        delete_superseded();
        // (AI Conversation or voice commands on without it, as for someone who had them before the order
        // model came: fetched once in the background, tried again an hour later if that failed)
        let mut fetch_tried: Option<std::time::Instant> = None;
        loop {
            // (every half second while the model loads, so the games hear of it as soon as it's ready)
            let loading = with_run(|r| r.run.as_ref().is_some_and(|x| !x.ready));
            std::thread::sleep(Duration::from_millis(if loading { 500 } else { 2000 }));
            // (never after it was removed or turned down, nor before the "Get it now?" question is answered)
            if fetch_tried.map_or(true, |t| t.elapsed() > Duration::from_secs(3600)) && wanted() && may_fetch_by_itself() {
                if !here() && offered() {
                    fetch_tried = Some(std::time::Instant::now());
                    std::thread::spawn(|| fetch_along(&|_| {}));
                } else if here() {
                    // (the big one here and too slow where it runs now: the small one, in the background)
                    let p = picked();
                    if p.offered() && !p.here() && with_run(|r| r.download.is_none()) {
                        fetch_tried = Some(std::time::Instant::now());
                        download(p);
                    }
                }
            }
            if (here() && wanted()) || with_run(|r| r.run.is_some() || !r.told.is_empty()) {
                tick(&st);
            }
        }
    });
}

/// When the app quits.
pub fn shutdown(st: &Shared) {
    let (run, told) = with_run(|r| (r.run.take(), std::mem::take(&mut r.told)));
    if let Some(x) = run {
        crate::sys::stop_child(x.child, Duration::from_secs(1));
    }
    if !told.is_empty() {
        for (_, g) in crate::smartchat::hosted(st).into_iter().filter(|(id, _)| told.contains_key(id)) {
            let _ = g.rcon.send("gm_orders_model \"\"");
        }
    }
}

// ---- the AI & voice tab -------------------------------------------------------------------

/// One line in the folded model section, and the one question for someone who had voice commands
/// or AI Conversation before it came with them.
pub(crate) fn status() -> Value {
    let (p, here) = (picked(), here());
    let shown = in_use().unwrap_or(p);
    let going = with_run(|r| r.download);
    let ms = small_ms_now();
    let rec = recommended().key;
    let sizes: Vec<Value> = SIZES
        .iter()
        .filter(|s| s.offered())
        .map(|s| json!({"size": s.key, "bytes": s.bytes, "downloaded": s.here(), "recommended": s.key == rec, "slow": s.key == "big" && big_ms(ms).is_some_and(|m| m > WAIT_MS)}))
        .collect();
    json!({
        "shown": here || (p.offered() && wanted()),
        "downloaded": here,
        "local": local_file().is_some(),
        // (all that's here, or what would be downloaded)
        "size": shown_bytes(p),
        "current": going.map_or(if here { shown.key } else { p.key }, |(k, _)| k),
        // (a choice only with both)
        "sizes": if sizes.len() > 1 { sizes } else { Vec::new() },
        "percent": going.map(|(k, n)| SIZES.iter().find(|s| s.key == k).map_or(0, |s| (n * 100 / s.bytes).min(100))),
        // (in the voice section when that's installed, else AI Conversation's)
        "place": if crate::voice::installed() { "voice" } else { "ai" },
        // (where it runs while it does: "gpu: <card>", or "cpu")
        "runsOn": with_run(|r| r.run.as_ref().filter(|x| x.ready).and(r.runs_on.clone())),
        "ask": p.offered() && !here && going.is_none() && wanted() && (crate::voice::installed() || crate::smartchat::any_model()) && !load_settings().orders_asked,
    })
}

/// The size the page shows: the test file's (LONER_STRIKE_ORDERS_MODEL), what's downloaded, or what
/// a download would be. Never 0: a file that can't be read shows the picked size's.
fn shown_bytes(p: &Size) -> u64 {
    let local = local_file().and_then(|f| std::fs::metadata(f).ok()).map(|m| m.len()).filter(|n| *n > 0);
    let here: u64 = SIZES.iter().filter(|s| s.here()).map(|s| s.bytes).sum();
    local.unwrap_or(if here > 0 { here } else { p.bytes })
}

/// Downloads one on its own, in the background.
fn download(s: &'static Size) {
    let going = with_run(|r| {
        let going = r.download.is_some();
        r.download.get_or_insert((s.key, 0));
        going
    });
    if going {
        return;
    }
    std::thread::spawn(move || {
        fetch(s, &|n| with_run(|r| r.download = Some((s.key, n))));
        with_run(|r| {
            r.download = None;
            r.failed = false;
        });
    });
}

#[derive(Deserialize)]
struct SizeReq {
    size: String,
}

/// The other size: downloaded when it isn't here, and used from then on.
async fn api_size(headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<SizeReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    if let Some(s) = SIZES.iter().copied().find(|s| s.key == req.size && s.offered()) {
        edit_settings(|x| {
            x.orders_size = Some(s.key.to_string());
            x.orders_declined = false;
        });
        if !s.here() {
            download(s);
        }
    }
    (StatusCode::OK, Json(status()))
}

#[derive(Deserialize)]
struct GetReq {
    /// yes: download it; no: not asked again
    yes: bool,
}

type Answer = (StatusCode, Json<Value>);
type Computer = Option<axum::Extension<crate::server::OnComputer>>;
type Phone = Option<axum::Extension<crate::server::OnPhone>>;

fn refused(headers: &HeaderMap, on: &Computer, phone: &Phone) -> Option<Answer> {
    (!from_panel(headers) || !crate::server::owner(on, phone)).then(|| (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))))
}

async fn api_status() -> Json<Value> {
    Json(status())
}

async fn api_get(headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<GetReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    edit_settings(|s| {
        s.orders_asked = true;
        s.orders_declined = !req.yes;
    });
    if req.yes && extra_bytes() > 0 {
        download(picked());
    }
    (StatusCode::OK, Json(status()))
}

async fn api_remove(headers: HeaderMap, on: Computer, phone: Phone) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    edit_settings(|s| {
        s.orders_asked = true;
        s.orders_declined = true;
    });
    let r = tokio::task::spawn_blocking(remove).await.unwrap_or_else(|e| Err(e.to_string()));
    let mut st = tokio::task::spawn_blocking(status).await.unwrap_or_else(|_| json!({}));
    if let Err(e) = r {
        st["error"] = json!(e);
    }
    (StatusCode::OK, Json(st))
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/orders", get(api_status)).route("/api/orders/get", post(api_get)).route("/api/orders/size", post(api_size)).route("/api/orders/remove", post(api_remove))
}

#[cfg(test)]
mod tests {
    use super::*;

    // (a stand-in for ls-intent that waits until it's killed)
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
        c.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        c.spawn().expect("a stand-in process")
    }

    fn killed(ready: bool, on_card: bool) -> Running {
        let mut child = sleeper();
        child.kill().unwrap();
        child.wait().unwrap();
        Running { child, port: 1, file: PathBuf::from("m.gguf"), ready, started: Instant::now(), on_card, said_ready: Default::default() }
    }

    #[test]
    fn ls_intent_that_dies_mid_session_is_started_again() {
        let now = Instant::now();
        let mut r = Runner::default();
        // (still running: left alone)
        let mut alive = sleeper();
        r.run = Some(Running { child: sleeper(), port: 1, file: PathBuf::from("m.gguf"), ready: true, started: now, on_card: true, said_ready: Default::default() });
        reap_ended(&mut r, now);
        assert!(r.run.is_some());
        let _ = r.run.take().map(|mut x| x.child.kill());
        let _ = alive.kill();
        // ready and ended by itself (a GPU fault): started again, the card build twice down -> the processor
        r.run = Some(killed(true, true));
        reap_ended(&mut r, now);
        assert!(r.run.is_none() && !r.failed && !r.no_card && r.deaths.len() == 1);
        r.run = Some(killed(true, true));
        reap_ended(&mut r, now);
        assert!(!r.failed && r.no_card);
        r.run = Some(killed(true, false));
        reap_ended(&mut r, now);
        assert!(!r.failed && r.deaths.len() == 3);
        // the fourth in 10 minutes: given up on
        r.run = Some(killed(true, false));
        reap_ended(&mut r, now);
        assert!(r.failed);
        // never ready: given up on at once
        let mut r2 = Runner::default();
        r2.run = Some(killed(false, false));
        reap_ended(&mut r2, now);
        assert!(r2.failed && r2.deaths.is_empty());
    }

    /// A stand-in for ls-intent (start() runs it instead of looking for the real one)
    pub(super) static STUB_EXE: Mutex<Option<PathBuf>> = Mutex::new(None);

    /// The order model's first start deadlocked the watch thread (2026-12-10): tick() held RUN and
    /// start() took it again. Now a start runs with RUN free: through the real start() and a stub
    /// ls-intent, with a start that takes RUN itself first (it would wait for good if called under
    /// the lock), on a thread the test gives 20 s. Then: it runs, it's ready once its port
    /// listens, the games get its address, and it stops when nothing wants it.
    #[test]
    fn a_start_never_waits_on_its_own_lock() {
        let d = std::env::temp_dir().join(format!("ls-orders-lock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let model = d.join("stub-model.gguf");
        std::fs::write(&model, b"GGUF stub").unwrap();
        // (stays up 8 s, listens on nothing: the test listens on its port in its place)
        let stub = if cfg!(windows) {
            let p = d.join("ls-intent-stub.cmd");
            std::fs::write(&p, "@ping -n 9 127.0.0.1 >nul\r\n").unwrap();
            p
        } else {
            let p = d.join("ls-intent-stub");
            std::fs::write(&p, "#!/bin/sh\nsleep 8\n").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
            p
        };
        *STUB_EXE.lock().unwrap() = Some(stub);
        with_run(|r| *r = Runner::default());
        let tick_once = |file: Option<PathBuf>, no_games: bool| {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let addr = keep_running(file, no_games, |m, no_card| {
                    // (as the old start() did: under the lock this never returns)
                    let _ = with_run(|r| r.no_card);
                    start(m, no_card)
                });
                let _ = tx.send(addr);
            });
            rx.recv_timeout(Duration::from_secs(20)).expect("a tick finishes: RUN isn't taken twice")
        };
        assert_eq!(tick_once(Some(model.clone()), false), "", "started, not listening yet");
        let port = with_run(|r| {
            assert!(!r.failed && r.runs_on.is_none());
            let x = r.run.as_mut().expect("it runs");
            assert!(matches!(x.child.try_wait(), Ok(None)), "the stub is up");
            assert!(!x.on_card, "the stub is never the card build");
            x.port
        });
        // the AI & voice tab's look at it isn't kept waiting
        assert!(!with_run(|r| r.failed));
        assert_eq!(tick_once(Some(model.clone()), false), "", "still nothing on its port");
        // its port listens, but it hasn't said "ready on" (still warming up): not ready yet (SC-4)
        let l = std::net::TcpListener::bind(("127.0.0.1", port)).unwrap();
        assert_eq!(tick_once(Some(model.clone()), false), "", "a port that answers isn't ready before the ready line");
        assert!(with_run(|r| r.run.as_ref().is_some_and(|x| !x.ready)));
        // it said so: ready, and the games are told where
        with_run(|r| r.run.as_ref().unwrap().said_ready.store(true, Ordering::SeqCst));
        assert_eq!(tick_once(Some(model.clone()), false), format!("127.0.0.1:{port}"));
        assert!(with_run(|r| r.run.as_ref().is_some_and(|x| x.ready)));
        drop(l);
        // nothing wants it: stopped (outside the lock), and a fresh try next time
        assert_eq!(tick_once(None, true), "");
        assert!(with_run(|r| r.run.is_none() && !r.failed));
        *STUB_EXE.lock().unwrap() = None;
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_big_one_only_where_its_quick() {
        let gb = 1024 * 1024 * 1024u64;
        // not measured yet: only Apple's chips, with memory to spare
        assert!(!big_fits(None, false, 64 * gb));
        assert!(big_fits(None, true, 16 * gb) && !big_fits(None, true, 8 * gb));
        // measured: 0.29 s for the small one is just under a second for the big one
        assert!(big_fits(Some(294), false, 8 * gb) && !big_fits(Some(300), false, 64 * gb));
        assert!(!big_fits(Some(400), true, 64 * gb), "slow as measured, whatever it is");
    }

    /// Measured quick on the card, later on the processor (the card build stopped working): the
    /// processor's own time counts there, and before it's measured the big one isn't picked there.
    #[test]
    fn speed_is_kept_apart_for_card_and_processor() {
        use std::collections::BTreeMap;
        let gb = 1024 * 1024 * 1024u64;
        assert_eq!(place_key("gpu: NVIDIA GeForce RTX 2080 Ti, 9594 MB free"), "gpu");
        assert_eq!(place_key("cpu"), "cpu");
        // (the PC of 2026-12-11: the small one 35 ms on the card; 474 ms a line on 2 processor threads)
        let mut on = BTreeMap::new();
        on.insert("gpu".to_string(), 35);
        assert!(big_fits(small_ms_on("gpu", &on, None), false, 32 * gb), "the big one on the card");
        assert_eq!(small_ms_on("cpu", &on, None), None);
        assert!(!big_fits(small_ms_on("cpu", &on, None), false, 32 * gb), "not on the processor before it's measured there");
        on.insert("cpu".to_string(), 474);
        assert!(!big_fits(small_ms_on("cpu", &on, None), false, 32 * gb), "nor once it is: ~1.6 s a line");
        assert!(big_fits(small_ms_on("gpu", &on, None), false, 32 * gb), "the card's stays its own");
        // the one measurement of older builds (place unknown, maybe the card's) never stands for the processor
        let none = BTreeMap::new();
        assert_eq!(small_ms_on("cpu", &none, Some(40)), None);
        assert_eq!(small_ms_on("gpu", &none, Some(40)), Some(40));
        assert_eq!(small_ms_on("gpu", &on, Some(400)), Some(35), "a place's own measurement first");
    }

    /// R-017: removing it or answering "No" keeps it away for good (no download by itself, at start or
    /// later), and nothing is fetched before someone from 1.1 answers "Get it now?"
    #[test]
    fn removed_or_turned_down_never_comes_back_by_itself() {
        // (answered yes, or a new install: fetched by itself while it's wanted)
        assert!(fetch_allowed(false, true, true) && fetch_allowed(false, false, false));
        // (removed, or "No")
        assert!(!fetch_allowed(true, true, true) && !fetch_allowed(true, true, false));
        // (1.1's voice commands or AI Conversation here, the question not answered yet)
        assert!(!fetch_allowed(false, false, true));
    }

    /// R-017: Remove deletes what a download of either size has so far, not just the whole files
    #[test]
    fn remove_deletes_both_sizes_and_their_parts() {
        let dir = crate::localdata::dir("order-model");
        std::fs::create_dir_all(&dir).unwrap();
        for s in SIZES {
            std::fs::write(crate::downloads::part_path(&s.path()), b"partial").unwrap();
        }
        std::fs::write(SMALL.path(), b"not the whole model").unwrap();
        delete_files().unwrap();
        for s in SIZES {
            assert!(!s.path().exists() && !crate::downloads::part_path(&s.path()).exists(), "{}", s.file);
        }
    }

    /// An earlier small file goes once a newer one is pinned; a pinned file stays
    #[test]
    fn earlier_small_files_are_deleted() {
        let dir = crate::localdata::dir("order-model");
        std::fs::create_dir_all(&dir).unwrap();
        for f in SUPERSEDED {
            std::fs::write(dir.join(f), b"old").unwrap();
        }
        delete_superseded();
        for f in SUPERSEDED {
            // (a pinned one is never among them: the filter keeps it)
            assert_eq!(dir.join(f).exists(), SIZES.iter().any(|s| s.file == f), "{f}");
            let _ = std::fs::remove_file(dir.join(f));
        }
    }

    #[test]
    fn the_size_shown_is_never_zero() {
        // (nothing downloaded in a test build: what a download would be)
        assert_eq!(shown_bytes(&SMALL), SMALL.bytes);
        assert_eq!(shown_bytes(&BIG), BIG.bytes);
    }

    #[test]
    fn sizes_are_pinned_or_not_offered() {
        for s in SIZES {
            assert!(s.sha.len() == 64 && s.sha.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()), "{}", s.key);
            assert!(s.url.starts_with("https://dl.lonerstrike.com/models/") && s.url.ends_with(s.file), "{}", s.key);
            assert!(s.gate.parse::<f32>().is_ok_and(|g| (0.5..1.0).contains(&g)) && s.veto.parse::<f32>().is_ok_and(|g| (0.9..=1.0).contains(&g)), "{}", s.key);
            // (its languages: English first, each once, each written as the plugin's folder code, so gm_orders_langs
            // matches it whole: "pt-BR", "zh-CN", not "pt" or "bp")
            let l: Vec<&str> = s.langs.split_whitespace().collect();
            assert_eq!(l.first(), Some(&"en"), "{}", s.key);
            for (i, x) in l.iter().enumerate() {
                assert_eq!(crate::smartchat::lang::code(x), Some(*x), "{} {x}", s.key);
                assert!(!l[..i].contains(x), "{} {x} twice", s.key);
            }
        }
    }

    /// The languages each size passed in: the games are told them, and someone who speaks one only the small one
    /// passed in gets the small one recommended (the big one would leave their lines to the phrase matching)
    #[test]
    fn languages_go_with_the_size() {
        assert!(has_lang(&SMALL, "en") && has_lang(&BIG, "en"));
        assert!(!small_for_langs(&[]) && !small_for_langs(&["en"]));
        assert!(!has_lang(&SMALL, "xx") && !small_for_langs(&["xx"]));
        let only_small: Vec<&str> = SMALL.langs.split_whitespace().filter(|l| !has_lang(&BIG, l)).collect();
        for l in &only_small {
            assert!(small_for_langs(&[*l]) && small_for_langs(&["en", *l]), "{l}");
        }
        for l in BIG.langs.split_whitespace() {
            assert!(!small_for_langs(&[l]), "{l}");
        }
        // (the app's own codes read the same: "bp" is pt-BR)
        if has_lang(&SMALL, "pt-BR") {
            assert!(SMALL.langs.split_whitespace().any(|x| crate::smartchat::lang::code(x) == crate::smartchat::lang::code("bp")));
        }
        // (no test file named: the running size's own list)
        assert_eq!(langs_told(), in_use().map_or("en", |s| s.langs));
        // (a test file: a pinned one's own list, an older one English only)
        assert_eq!(local_langs(std::path::Path::new("x/loner-orders-small-2-Q4_K_M.gguf")), "en");
        assert_eq!(local_langs(&SMALL.path()), SMALL.langs);
        // (the big one picked: kept for English, the small one for a language only it passed in)
        assert_eq!(for_langs(&BIG, &["en"]).key, BIG.key);
        assert_eq!(for_langs(&SMALL, &["en"]).key, SMALL.key);
        for l in &only_small {
            assert_eq!(for_langs(&BIG, &["en", *l]).key, SMALL.key, "{l}");
        }
    }
}
