//! AI Conversation's files and llama-server: downloading a model or the server (checked by
//! sha256), unpacking the server, and running it on 127.0.0.1 with a random free port.

use super::catalog::{self, Model};
use std::collections::VecDeque;
use std::io::{BufRead, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// <app folder>/smarter-chat, in Local AppData on Windows (LONER_STRIKE_AI_DIR picks another, for testing).
pub fn dir() -> PathBuf {
    if let Some(p) = std::env::var_os("LONER_STRIKE_AI_DIR") {
        return PathBuf::from(p);
    }
    crate::localdata::dir("smarter-chat")
}

/// Where the model is: its download in <dir>/models, or a test build's local file (local_env).
pub fn model_path(m: &Model) -> PathBuf {
    m.local_file().unwrap_or_else(|| download_path(m))
}

/// Where its download goes (never a test build's local file).
pub fn download_path(m: &Model) -> PathBuf {
    dir().join("models").join(format!("{}.gguf", m.id))
}

/// Downloaded and complete (the checksum is checked when it's downloaded; a file of the
/// right size is trusted after that, so the check doesn't hash gigabytes every time). A test
/// build's local file is used as it is.
pub fn has_model(m: &Model) -> bool {
    if m.local_file().is_some() {
        return true;
    }
    std::fs::metadata(download_path(m)).map(|md| md.len() == m.size).unwrap_or(false)
}

/// The finished downloads in `models` (`<id>.gguf`) of models a newer model of their tier has replaced
/// (catalog::superseded by `here`), deleted: 2.0.0's Full v6 once 2.0.1's v8 is in. `keep`: never these (a
/// test build's local file, a download that's going); a download's `.part` is never touched. `stop`: called
/// first for each, so a llama-server running it lets go of the file (Windows can't delete an open one).
/// What was deleted.
pub fn drop_superseded_in(models: &Path, here: &dyn Fn(&Model) -> bool, keep: &dyn Fn(&Model) -> bool, stop: &dyn Fn(&'static Model)) -> Vec<&'static str> {
    let mut gone = Vec::new();
    for m in catalog::MODELS.iter().filter(|m| !keep(*m) && catalog::superseded(*m, here)) {
        let p = models.join(format!("{}.gguf", m.id));
        if !p.is_file() {
            continue;
        }
        stop(m);
        // (a server that was just stopped can hold the file a moment longer)
        for i in 0..5 {
            match std::fs::remove_file(&p) {
                Ok(()) => {
                    gone.push(m.id);
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
                Err(_) if i < 4 => std::thread::sleep(Duration::from_millis(400)),
                Err(_) => {}
            }
        }
    }
    gone
}

/// Where a build goes: the processor's in llama.cpp-<tag> (as before), the card's in llama.cpp-<tag>-vk
fn runtime_dir(card: bool) -> PathBuf {
    dir().join(format!("llama.cpp-{}{}", catalog::LLAMA_CPP_TAG, if card { "-vk" } else { "" }))
}

fn exe_in(root: &Path) -> Option<PathBuf> {
    let name = if cfg!(windows) { "llama-server.exe" } else { "llama-server" };
    // the archive puts it at the top or in one folder (llama-b12858/)
    let direct = root.join(name);
    if direct.is_file() {
        return Some(direct);
    }
    std::fs::read_dir(root).ok()?.flatten().map(|e| e.path().join(name)).find(|p| p.is_file())
}

/// llama-server, once it's been downloaded: the card's build where it's wanted and here, else the
/// processor's (which keeps working while the card's comes); and whether it's the card's.
pub fn server_exe_card() -> Option<(PathBuf, bool)> {
    let card = catalog::runtime().is_some_and(|r| r.card);
    card.then(|| exe_in(&runtime_dir(true))).flatten().map(|e| (e, true)).or_else(|| exe_in(&runtime_dir(false)).map(|e| (e, false)))
}

pub fn server_exe() -> Option<PathBuf> {
    server_exe_card().map(|(e, _)| e)
}

/// The processor's llama-server, when it's on disk (a computer that had it before the card's build came):
/// what a model that failed on the card runs on, with no graphics library loaded at all
pub fn server_exe_cpu() -> Option<PathBuf> {
    exe_in(&runtime_dir(false))
}

/// The build this computer wants isn't here yet (a computer that had the processor's before the card's
/// came to be wanted: it's fetched in the background, and used from the next start)
pub fn wanted_build_missing() -> bool {
    catalog::runtime().is_some_and(|r| exe_in(&runtime_dir(r.card)).is_none())
}

/// llama.cpp and its download, once no model is left to run (the models folder stays: another
/// model's partial download in it carries on from there next time).
pub fn remove_runtime() {
    remove_runtime_in(&dir());
}

fn remove_runtime_in(d: &Path) {
    if let Ok(rd) = std::fs::read_dir(d) {
        for e in rd.flatten() {
            let p = e.path();
            if e.file_name() == "models" {
                continue;
            }
            let _ = if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
        }
    }
}

// ---- the system libraries llama-server is shipped with ---------------------------------------

/// Microsoft's Visual C++ runtime that llama.cpp's Windows builds need (they link it, not in), put next to
/// llama-server. Without these the system's copy is used, and a PC whose copy is older than the build's
/// compiler (Steam's redistributable left 14.28 from 2020 on many) crashes in it at once, before a line of
/// output: 0xC0000005 in msvcp140.dll's mutex code (the build's compiler, MSVC 17.10 and later, needs 14.40
/// or later). The app-local copies are found first (a program's own folder comes before System32).
/// x64 Microsoft.VC143.CRT 14.44.35211 from Visual Studio 2022's redistributable folder (Redist\MSVC\
/// 14.44.35112): Microsoft lets an app ship these files with itself (resources/windows/vcrt/README.md).
#[cfg(windows)]
pub(crate) const VCRT: &[(&str, &[u8])] = &[
    ("msvcp140.dll", include_bytes!("../../resources/windows/vcrt/msvcp140.dll")),
    ("vcruntime140.dll", include_bytes!("../../resources/windows/vcrt/vcruntime140.dll")),
    ("vcruntime140_1.dll", include_bytes!("../../resources/windows/vcrt/vcruntime140_1.dll")),
];

/// GCC's OpenMP runtime (libgomp.so.1) that llama.cpp's Linux builds link and don't carry: a desktop
/// without GCC's runtime package (Ubuntu's libgomp1 isn't always there) can't start llama-server at all
/// ("error while loading shared libraries: libgomp.so.1"). Every library in the archive looks in its own
/// folder first (RUNPATH $ORIGIN), so this copy beside them is the one used. Ubuntu 22.04's libgomp1
/// 12.3.0 (resources/linux/libgomp/README.md): it needs only the C library (glibc 2.34), older than any
/// system the app itself runs on. Built into the app, like the Visual C++ runtime on Windows, so the
/// AppImage's packager can't rewrite it and the .deb and .rpm have it too.
#[cfg(target_os = "linux")]
pub(crate) const LIBGOMP: &[(&str, &[u8])] = &[("libgomp.so.1", include_bytes!("../../resources/linux/libgomp/libgomp.so.1"))];

/// What goes next to llama-server here: the Visual C++ runtime on Windows, OpenMP on Linux, nothing on a Mac.
#[cfg(windows)]
pub(crate) const BESIDE: &[(&str, &[u8])] = VCRT;
#[cfg(target_os = "linux")]
pub(crate) const BESIDE: &[(&str, &[u8])] = LIBGOMP;
#[cfg(not(any(windows, target_os = "linux")))]
pub(crate) const BESIDE: &[(&str, &[u8])] = &[];

/// The libraries (BESIDE) next to the llama-server in `exe_dir`: each file written unless it's already
/// exactly the app's copy (an older one, or one a user put there, is replaced). Err: a file couldn't be
/// written (one in use by a running llama-server stays as it is).
pub fn ensure_libs(exe_dir: &Path) -> Result<(), String> {
    ensure_files(exe_dir, BESIDE)
}

fn ensure_files(dir: &Path, files: &[(&str, &[u8])]) -> Result<(), String> {
    let mut err = None;
    for (name, bytes) in files {
        let p = dir.join(name);
        if std::fs::metadata(&p).is_ok_and(|m| m.len() == bytes.len() as u64) && std::fs::read(&p).ok().as_deref() == Some(*bytes) {
            continue;
        }
        let tmp = dir.join(format!("{name}.part"));
        if let Err(e) = std::fs::write(&tmp, bytes).and_then(|_| std::fs::rename(&tmp, &p)) {
            let _ = std::fs::remove_file(&tmp);
            err.get_or_insert(format!("{name}: {e}"));
        }
    }
    err.map_or(Ok(()), Err)
}

/// Older llama.cpp builds and leftover partial downloads (this release's two builds stay: one may be
/// running while the other comes).
pub fn tidy_old() {
    let keep = [runtime_dir(false), runtime_dir(true)];
    if let Ok(rd) = std::fs::read_dir(dir()) {
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if p.is_dir() && name.starts_with("llama.cpp-") && !keep.contains(&p) {
                let _ = std::fs::remove_dir_all(&p);
            }
        }
    }
}

/// Downloads url to dest, checking sha256 as it goes. `progress(bytes so far)`. Resumable,
/// pausable and held while the disk is short (downloads.rs): every model download goes through here.
pub fn download(url: &str, sha: &str, dest: &Path, what: &str, progress: &dyn Fn(u64)) -> Result<(), String> {
    crate::downloads::fetch(url, sha, dest, what, progress)
}

/// Downloads and unpacks llama-server for this computer (the card's build where it's wanted), if it
/// isn't there yet.
pub fn ensure_server(progress: &dyn Fn(u64)) -> Result<PathBuf, String> {
    let rt = catalog::runtime().ok_or_else(|| crate::i18n::Msg::new("smartchat.smarterChatDoesntRun", "AI Conversation doesn't run on this kind of computer yet.").en())?;
    if let Some(p) = exe_in(&runtime_dir(rt.card)) {
        return Ok(p);
    }
    let tmp = dir().join(if rt.card { "download-vk" } else { "download" });
    let archive = tmp.join(rt.url.rsplit('/').next().unwrap_or("llama.zip"));
    download(rt.url, rt.sha256, &archive, "llama.cpp", progress)?;
    let dest = runtime_dir(rt.card);
    // (unpacked beside it, then renamed into place whole: an app closed part way leaves no half
    // llama-server that server_exe() would take for a whole one)
    let part = dir().join(format!("llama.cpp-{}{}.unpacking", catalog::LLAMA_CPP_TAG, if rt.card { "-vk" } else { "" }));
    let _ = std::fs::remove_dir_all(&part);
    let unpacked = if rt.url.ends_with(".zip") {
        crate::setup::fetch::unpack(&archive, &part).map(|_| ())
    } else {
        untar_gz(&archive, &part)
    };
    let _ = std::fs::remove_dir_all(&tmp);
    let unpacked = unpacked.and_then(|_| {
        // (the Visual C++ runtime, or Linux's OpenMP, goes in before it's renamed into place: a whole
        // folder always has it)
        if let Some(d) = exe_in(&part).as_deref().and_then(Path::parent) {
            ensure_libs(d)?;
        }
        let _ = std::fs::remove_dir_all(&dest);
        std::fs::rename(&part, &dest).map_err(|e| e.to_string())
    });
    if let Err(e) = unpacked {
        let _ = std::fs::remove_dir_all(&part);
        return Err(crate::i18n::Msg::new("smartchat.runtime.couldntUnpackLlamaCpp", "Couldn't unpack llama.cpp ({{reason}}).").arg("reason", &e).en());
    }
    tidy_old();
    exe_in(&runtime_dir(rt.card)).ok_or_else(|| crate::i18n::Msg::new("smartchat.runtime.llamaCppDownloadMissing", "The llama.cpp download is missing llama-server.").en().into())
}

/// Unpacks a .tar.gz into dest: files keep their permissions, and the links between
/// libraries (libllama.dylib -> libllama.0.7.0.dylib) are kept, but only links to a
/// file in the same folder. Nothing may land outside dest.
fn untar_gz(archive: &Path, dest: &Path) -> Result<(), String> {
    let f = std::fs::File::open(archive).map_err(|e| e.to_string())?;
    let mut t = tar::Archive::new(flate2::read::GzDecoder::new(std::io::BufReader::new(f)));
    let mut links: Vec<(PathBuf, String)> = Vec::new();
    let mut total = 0u64;
    std::fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    for entry in t.entries().map_err(|e| e.to_string())? {
        let mut e = entry.map_err(|e| e.to_string())?;
        let name = e.path().map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/");
        let name = name.trim_start_matches("./").to_string();
        if name.is_empty() {
            continue;
        }
        let target = crate::setup::record::inside(dest, &name).ok_or_else(|| format!("it contains an unsafe path: {name}"))?;
        let kind = e.header().entry_type();
        if kind.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        } else if kind.is_file() {
            if let Some(d) = target.parent() {
                std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            let mode = e.header().mode().unwrap_or(0o644);
            let mut out = std::fs::File::create(&target).map_err(|e| e.to_string())?;
            total += std::io::copy(&mut e, &mut out).map_err(|e| e.to_string())?;
            if total > 1024 * 1024 * 1024 {
                return Err("it unpacks to far more than expected".into());
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&target, std::fs::Permissions::from_mode(mode & 0o755));
            }
            #[cfg(not(unix))]
            let _ = mode;
        } else if kind.is_symlink() {
            let to = e.link_name().map_err(|e| e.to_string())?.map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
            // a plain file name beside it, nothing else
            if !to.is_empty() && !to.contains('/') && !to.contains('\\') && to != "." && to != ".." {
                links.push((target, to));
            }
        }
    }
    for (at, to) in links {
        #[cfg(unix)]
        {
            let _ = std::fs::remove_file(&at);
            std::os::unix::fs::symlink(&to, &at).map_err(|e| e.to_string())?;
        }
        #[cfg(not(unix))]
        if let Some(d) = at.parent() {
            let _ = std::fs::copy(d.join(&to), &at);
        }
    }
    Ok(())
}

// ---- llama-server ------------------------------------------------------------------

pub struct Server {
    child: Child,
    pub port: u16,
    pub model: &'static Model,
    /// its slots (-np): one per bot for the trained model, so each keeps its bot's cached prompt start
    pub slots: usize,
    /// its last lines of output, for saying why it stopped
    log: Arc<Mutex<VecDeque<String>>>,
    /// the model is on the graphics card (the card's build, and room for it there)
    pub on_card: bool,
}

fn free_port() -> Option<u16> {
    std::net::TcpListener::bind(("127.0.0.1", 0)).ok()?.local_addr().ok().map(|a| a.port())
}

fn cores() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4)
}

/// This computer's total memory in bytes (0 when it can't be read).
pub fn total_ram() -> u64 {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut st: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        st.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if unsafe { GlobalMemoryStatusEx(&mut st) } != 0 {
            return st.ullTotalPhys;
        }
        0
    }
    #[cfg(target_os = "macos")]
    {
        let mut v: u64 = 0;
        let mut len = std::mem::size_of::<u64>();
        let name = b"hw.memsize\0";
        let r = unsafe { libc::sysctlbyname(name.as_ptr() as *const libc::c_char, &mut v as *mut u64 as *mut libc::c_void, &mut len, std::ptr::null_mut(), 0) };
        if r == 0 {
            v
        } else {
            0
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::fs::read_to_string("/proc/meminfo")
            .ok()
            .and_then(|s| s.lines().find(|l| l.starts_with("MemTotal:")).and_then(|l| l.split_whitespace().nth(1)).and_then(|kb| kb.parse::<u64>().ok()))
            .map(|kb| kb * 1024)
            .unwrap_or(0)
    }
}

/// This computer, for the Light/Full recommendation.
pub fn machine() -> catalog::Machine {
    catalog::Machine { cores: cores(), ram: total_ram() }
}

/// Threads for (generating, reading the prompt), leaving the rest for the game.
/// - Light (and run 8): generates on 2 and reads its prompt (a short burst per reply) on 4 when
///   the computer has 8 or more logical cores, else 2
/// - Full: twice Light's work per token, so 4 and 8 on 16+ logical cores (as fast as Light on 2
///   and 2, train-run10.md); 4 and 6 on 12+, 3 and 4 on 8+, 2 and 2 below that (slow there,
///   which the app says when it's picked)
/// - the outside models: half the cores (2-6) for both
pub fn threads(m: &Model, cores: usize) -> (usize, usize) {
    match (m.mode, m.tier) {
        (catalog::PromptMode::Trained, catalog::Tier::Full) => match cores {
            16.. => (4, 8),
            12.. => (4, 6),
            8.. => (3, 4),
            _ => (2, 2),
        },
        (catalog::PromptMode::Trained, catalog::Tier::Light) => (2, if cores >= 8 { 4 } else { 2 }),
        _ => {
            let t = (cores / 2).clamp(2, 6);
            (t, t)
        }
    }
}

/// The trained model's slots for a game with this many bots: one each, 4 to 12 (about 60 MB each).
pub fn trained_slots(bots: usize) -> usize {
    bots.clamp(4, 12)
}

/// llama-server's sizing arguments.
/// - trained model: one slot per bot with 512 tokens each, no RAM prompt cache, and 2 context
///   checkpoints per slot: the bot's warmed prompt start and the last ask (Qwen3.5 can only resume
///   from a checkpoint; with 2 shared slots the RAM cache evicted the starts, soak run 8)
/// - the others: two slots of 1024 tokens each; the shared start of every prompt stays cached
pub fn server_args(mode: catalog::PromptMode, slots: usize, t: usize, tb: usize) -> Vec<String> {
    let a: Vec<String> = if mode == catalog::PromptMode::Trained {
        vec!["-c".into(), (slots * 512).to_string(), "-np".into(), slots.to_string(), "--cache-ram".into(), "0".into(), "-ctxcp".into(), "2".into()]
    } else {
        vec!["-c".into(), "2048".into(), "-np".into(), "2".into(), "--cache-ram".into(), "256".into()]
    };
    a.into_iter().chain(["-t".into(), t.to_string(), "-tb".into(), tb.to_string()]).collect()
}

/// What the card holds besides AI Conversation while a game is played here (measured on the RTX 2080
/// Ti, ~/loner-strike-bench/AI-LATENCY-2.0.md): the game and the desktop (estimated: the desktop took
/// 0.9 GB there), live voice lines (ls-tts, 2 takes: 3.33 GB), the order model (its file and 130-160 MB
/// of buffers), speech to text (Whisper Small: 0.45 GB).
const CARD_GAME: u64 = 1536 * MB;
pub(crate) const CARD_LIVE: u64 = 3456 * MB;
pub(crate) const CARD_SPEECH: u64 = 512 * MB;
const CARD_ORDERS_EXTRA: u64 = 192 * MB;
const MB: u64 = 1024 * 1024;

/// What the card holds before AI Conversation: the game, live lines (first: they can't run on the
/// processor), the order model, speech to text
fn card_others(live: bool, orders_bytes: u64, speech: bool) -> u64 {
    CARD_GAME + if live { CARD_LIVE } else { 0 } + if orders_bytes > 0 { orders_bytes + CARD_ORDERS_EXTRA } else { 0 } + if speech { CARD_SPEECH } else { 0 }
}

/// Speech to text goes on the card when it fits beside the game, live lines and the order model
pub(crate) fn speech_fits_card(card: u64, live: bool, orders_bytes: u64) -> bool {
    card >= card_others(live, orders_bytes, true)
}

/// What a model takes on the card: its file, and its slots' memory and buffers (12 slots of 512: Light
/// took its file + 330 MB, Full + 340 MB)
pub(crate) fn card_need(model_bytes: u64) -> u64 {
    model_bytes + 384 * MB
}

/// The model goes on the card only when everything else on it still fits beside it: live lines (which
/// can't run on the processor), the order model and speech to text come first, and a card too small for
/// all of them keeps AI Conversation on the processor, as before.
pub(crate) fn fits_card(model_bytes: u64, card: u64, live: bool, orders_bytes: u64, speech: bool) -> bool {
    card >= card_others(live, orders_bytes, speech) + card_need(model_bytes)
}

/// Where it goes here: (on the card, llama-server's arguments for it). `vk_build`: the exe is the
/// Vulkan build. `card_ok`: the card may be used for this model (false once it failed there this
/// session). LONER_STRIKE_AI_NGL (measuring) sets the layers on the card by hand.
pub(crate) fn placement(m: &Model, vk_build: bool, card_ok: bool) -> (bool, Vec<String>) {
    let fits = || {
        let vram = crate::features::gpu().map(|g| g.vram).unwrap_or(0);
        fits_card(m.size, vram, crate::botvoice::live::live_wanted(), crate::orders::card_bytes(), crate::voice::speech_on_card())
    };
    place_args(vk_build, card_ok, fits, std::env::var("LONER_STRIKE_AI_NGL").ok())
}

/// placement's choice. The Vulkan build left to itself puts every layer on the card (llama.cpp's
/// default), so on the processor it's told so in full: no layers and no device at all, or a model that
/// failed on the card would load onto it again (S-008).
fn place_args(vk_build: bool, card_ok: bool, fits: impl FnOnce() -> bool, env_ngl: Option<String>) -> (bool, Vec<String>) {
    if let Some(n) = env_ngl {
        return (vk_build && n.trim() != "0", vec!["-ngl".into(), n]);
    }
    if !vk_build {
        return (false, vec![]);
    }
    if card_ok && fits() {
        (true, vec!["-ngl".into(), "all".into()])
    } else {
        // (the card's build on the processor alone: no layers, and nothing put on the card for it)
        (false, vec!["-ngl".into(), "0".into(), "--device".into(), "none".into()])
    }
}

impl Server {
    /// `slots` is used by the trained model only (see trained_slots); the others run two. `vk_build`:
    /// `exe` is llama.cpp's Vulkan build; `card_ok`: the card may be used (placement says whether the
    /// model goes on it; a Vulkan build kept off it runs with no device at all).
    pub fn start(exe: &Path, m: &'static Model, slots: usize, vk_build: bool, card_ok: bool) -> Result<Server, String> {
        let port = free_port().ok_or_else(|| crate::i18n::Msg::new("smartchat.runtime.couldntFindFreePort", "Couldn't find a free port on this computer.").en())?;
        let (t, tb) = threads(m, cores());
        let slots = if m.mode == catalog::PromptMode::Trained { slots.clamp(1, 12) } else { 2 };
        // (under the guard on a Mac and Linux, the job object on Windows: it ends with the app, a crash
        // included, sys::spawn_tied)
        let mut cmd = crate::sys::guarded_command(exe);
        crate::sys::helper_priority(&mut cmd);
        cmd.args(["-m"])
            .arg(model_path(m))
            .args(["--host", "127.0.0.1", "--port", &port.to_string()]);
        cmd.args(server_args(m.mode, slots, t, tb));
        cmd.args(["--no-webui", "--reasoning", "off", "--offline", "--no-slots"])
            .current_dir(exe.parent().unwrap_or(Path::new(".")))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let (on_card, place) = placement(m, vk_build, card_ok);
        cmd.args(place);
        // (a llama.cpp downloaded before the app put the Visual C++ runtime, or OpenMP, next to it gets it now)
        if let Some(d) = exe.parent() {
            if let Err(e) = ensure_libs(d) {
                crate::hostwatch::mark(&format!("llama-server's own libraries couldn't be put next to it ({e})"));
            }
        }
        let mut child = crate::sys::spawn_tied(cmd).map_err(|e| crate::i18n::Msg::new("smartchat.runtime.couldntStartLlamaServer", "Couldn't start llama-server ({{reason}}).").arg("reason", &e).en())?;
        let log = Arc::new(Mutex::new(VecDeque::new()));
        for pipe in [child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>), child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>)].into_iter().flatten() {
            let log = log.clone();
            std::thread::spawn(move || {
                for line in std::io::BufReader::new(pipe).lines().map_while(Result::ok) {
                    let mut l = log.lock().unwrap_or_else(|e| e.into_inner());
                    if l.len() >= 40 {
                        l.pop_front();
                    }
                    l.push_back(line);
                }
            });
        }
        Ok(Server { child, port, model: m, slots, log, on_card })
    }

    /// Still running? Err(why) once it has stopped (and how it ended goes in the helpers' log).
    pub fn alive(&mut self) -> Result<(), String> {
        let code = match self.child.try_wait() {
            Ok(None) => return Ok(()),
            Ok(Some(st)) => st.code(),
            Err(_) => None,
        };
        let why = self.why(code);
        crate::diagnostics::log_helper("llama-server", &format!("{} ({}) {why}", self.model.name, exit_text(code)), &self.tail());
        Err(why)
    }

    /// Its last lines of output (at most 40).
    pub fn tail(&self) -> Vec<String> {
        self.log.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect()
    }

    /// A short reason in plain words, from how it ended (`code`) and its output.
    pub fn why(&self, code: Option<i32>) -> String {
        why_stopped(&self.tail(), code)
    }

    /// Loaded and answering.
    pub fn healthy(&self) -> bool {
        crate::sys::http()
            .get(format!("http://127.0.0.1:{}/health", self.port))
            .timeout(Duration::from_millis(800))
            .send()
            .map(|r| r.status().is_success())
            .unwrap_or(false)
    }

    pub fn stop(self) {
        crate::sys::stop_child(self.child, Duration::from_secs(2));
    }
}

/// An exit code as Windows writes it (0xC0000005), or as it is elsewhere ("no exit code": a signal). On a
/// Mac and Linux llama-server runs under the guard (sys::GUARD), which exits with the shell's status: a
/// program ended by a signal is 128 + its number there, named for a bug report ("exit code 137, SIGKILL").
pub fn exit_text(code: Option<i32>) -> String {
    match code {
        Some(c) if cfg!(windows) && c < 0 => format!("exit code 0x{:08X}", c as u32),
        Some(c) => match signal_of(c) {
            Some(sig) => format!("exit code {c}, {sig}"),
            None => format!("exit code {c}"),
        },
        None => "no exit code".into(),
    }
}

/// The signal an exit code under the guard means (128 + its number), for the ones a crash or the system gives
fn signal_of(code: i32) -> Option<&'static str> {
    if !cfg!(unix) {
        return None;
    }
    Some(match code {
        132 => "SIGILL",
        134 => "SIGABRT",
        135 => "SIGBUS",
        136 => "SIGFPE",
        137 => "SIGKILL",
        139 => "SIGSEGV",
        _ => return None,
    })
}

/// The library the system's loader couldn't find for it, from its output (Linux: "llama-server: error
/// while loading shared libraries: libssl.so.3: cannot open shared object file: No such file or directory")
fn missing_library(log: &[String]) -> Option<String> {
    log.iter().find_map(|l| {
        let rest = l.split_once("error while loading shared libraries: ")?.1;
        let lib = rest.split(':').next()?.trim();
        (!lib.is_empty() && lib.len() < 80).then(|| lib.to_string())
    })
}

/// A library or symbol version the system's is older than ("version `GLIBCXX_3.4.30' not found")
fn too_old_version(log: &[String]) -> Option<String> {
    log.iter().find_map(|l| {
        let rest = l.split_once("version `")?.1;
        let (v, after) = rest.split_once('\'')?;
        (after.trim_start().starts_with("not found") && !v.is_empty() && v.len() < 40).then(|| v.to_string())
    })
}

/// The package a library usually comes in, for the ones llama.cpp's Linux builds take from the system
fn package_of(lib: &str) -> Option<&'static str> {
    Some(match lib {
        "libgomp.so.1" => "libgomp1, libgomp or gcc-libs",
        "libssl.so.3" | "libcrypto.so.3" => "libssl3 or openssl",
        "libvulkan.so.1" => "libvulkan1 or vulkan-icd-loader",
        "libstdc++.so.6" | "libgcc_s.so.1" => "libstdc++6, libstdc++ or gcc-libs",
        _ => return None,
    })
}

/// Why llama-server stopped, in plain words: what its exit code means when it said nothing first (a
/// crash as it started), else its last error line, else that it stopped unexpectedly. The exit code is
/// always said, for a bug report.
pub fn why_stopped(log: &[String], code: Option<i32>) -> String {
    let ex = exit_text(code);
    let said = log.iter().any(|l| !l.trim().is_empty());
    let lower: Vec<String> = log.iter().map(|l| l.to_lowercase()).collect();
    let no_memory = lower.iter().any(|l| l.contains("failed to allocate") || l.contains("out of memory") || l.contains("bad_alloc") || l.contains("not enough memory"));
    // (Linux: the loader couldn't start it, exit code 127, before it wrote a line of its own)
    if let Some(lib) = missing_library(log) {
        return match package_of(&lib) {
            Some(pkg) => crate::i18n::Msg::new("smartchat.runtime.missingLibraryPackage", "llama-server couldn't start: this computer doesn't have the system library {{lib}} (its package is usually called {{package}}). Install it with your system's package manager, then turn AI Conversation on again.").arg("lib", &lib).arg("package", pkg).en(),
            None => crate::i18n::Msg::new("smartchat.runtime.missingLibrary", "llama-server couldn't start: this computer doesn't have the system library {{lib}}. Install it with your system's package manager, then turn AI Conversation on again.").arg("lib", &lib).en(),
        };
    }
    if let Some(v) = too_old_version(log) {
        return crate::i18n::Msg::new("smartchat.runtime.systemTooOld", "llama-server couldn't start: this computer's system libraries are older than it needs ({{version}}). Update the system, then turn AI Conversation on again.").arg("version", &v).en();
    }
    if cfg!(unix) {
        match code {
            // (SIGILL: a build for a newer processor than this one)
            Some(132) => return crate::i18n::Msg::new("smartchat.runtime.cpuCantRun", "llama-server stopped: this computer's processor can't run it ({{code}}). Copy the diagnostics from Settings for a bug report.").arg("code", &ex).en(),
            // (SIGKILL that the app didn't send: Linux's out-of-memory killer, almost always)
            Some(137) => return crate::i18n::Msg::new("smartchat.runtime.killedOutOfMemory", "llama-server was stopped by the system ({{code}}), most likely because the computer ran out of memory. Close other programs, or pick the Light model.").arg("code", &ex).en(),
            _ => {}
        }
    }
    match code.map(|c| c as u32) {
        // (STATUS_ILLEGAL_INSTRUCTION: a build for a newer processor than this one)
        Some(0xC000_001D) => return crate::i18n::Msg::new("smartchat.runtime.cpuCantRun", "llama-server stopped: this computer's processor can't run it ({{code}}). Copy the diagnostics from Settings for a bug report.").arg("code", &ex).en(),
        // (STATUS_DLL_NOT_FOUND, STATUS_INVALID_IMAGE_FORMAT, STATUS_ENTRYPOINT_NOT_FOUND: a file of it is missing or the wrong one)
        Some(0xC000_0135) | Some(0xC000_007B) | Some(0xC000_0139) => return crate::i18n::Msg::new("smartchat.runtime.filesMissing", "llama-server couldn't start: one of its files is missing or damaged ({{code}}). An antivirus may have removed it: remove the AI Conversation model and download it again.").arg("code", &ex).en(),
        // (STATUS_NO_MEMORY, STATUS_COMMITMENT_LIMIT)
        Some(0xC000_0017) | Some(0xC000_012D) => return crate::i18n::Msg::new("smartchat.runtime.outOfMemory", "llama-server ran out of memory ({{code}}). Close other programs, or pick the Light model.").arg("code", &ex).en(),
        _ => {}
    }
    if no_memory {
        return crate::i18n::Msg::new("smartchat.runtime.outOfMemory", "llama-server ran out of memory ({{code}}). Close other programs, or pick the Light model.").arg("code", &ex).en();
    }
    if !said && code.is_some_and(|c| c != 0) {
        return crate::i18n::Msg::new("smartchat.runtime.crashedAtStart", "llama-server crashed as it started ({{code}}), before it wrote anything. Copy the diagnostics from Settings for a bug report.").arg("code", &ex).en();
    }
    let err = log.iter().rev().find(|l| {
        let l = l.to_lowercase();
        l.contains("error") || l.contains("failed") || l.contains("unknown model") || l.contains("not enough")
    });
    match err {
        Some(l) => {
            let l = l.trim();
            let l = l.split_once(": ").map(|(_, r)| r).filter(|r| r.len() > 8).unwrap_or(l);
            format!("llama-server stopped: {} ({ex})", l.chars().take(140).collect::<String>())
        }
        None => crate::i18n::Msg::new("smartchat.runtime.stoppedUnexpectedly", "llama-server stopped unexpectedly ({{code}}).").arg("code", &ex).en(),
    }
}

/// One tiny completion, nothing kept: a freshly loaded model reads its weights in and makes its buffers
/// here instead of on the first real ask (slot 0's cache is replaced by the plugin's own warm-up after).
pub fn warm(port: u16) {
    let _ = crate::sys::http()
        .post(format!("http://127.0.0.1:{port}/completion"))
        .header("Content-Type", "application/json")
        .body(serde_json::json!({"prompt": "<|im_start|>user\nhi<|im_end|>\n", "n_predict": 1, "cache_prompt": false}).to_string())
        .timeout(Duration::from_secs(20))
        .send();
}

#[cfg(test)]
mod tests {
    use super::*;
    use catalog::PromptMode;

    /// The Visual C++ runtime (Linux: OpenMP) goes next to llama-server: written when missing or not exactly
    /// the app's copy (a Windows test VM's System32 had 14.28 and llama-server crashed in it at once), left
    /// alone when it is
    #[test]
    fn crt_files_are_put_next_to_it() {
        let d = crate::sys::make_temp_dir(&std::env::temp_dir(), "ls-vcrt").unwrap();
        let files: &[(&str, &[u8])] = &[("msvcp140.dll", b"new runtime"), ("vcruntime140.dll", b"v")];
        std::fs::write(d.join("msvcp140.dll"), b"old 14.28 runtime").unwrap();
        ensure_files(&d, files).unwrap();
        assert_eq!(std::fs::read(d.join("msvcp140.dll")).unwrap(), b"new runtime");
        assert_eq!(std::fs::read(d.join("vcruntime140.dll")).unwrap(), b"v");
        let t = std::fs::metadata(d.join("vcruntime140.dll")).unwrap().modified().unwrap();
        ensure_files(&d, files).unwrap();
        assert_eq!(std::fs::metadata(d.join("vcruntime140.dll")).unwrap().modified().unwrap(), t, "the same file isn't written again");
        assert!(!d.join("msvcp140.dll.part").exists());
        let _ = std::fs::remove_dir_all(&d);
        // (the Windows app carries the three, whole)
        #[cfg(windows)]
        {
            assert_eq!(VCRT.len(), 3);
            assert!(VCRT.iter().all(|(_, b)| b.len() > 40_000 && b.starts_with(b"MZ")));
        }
        // (the Linux app carries Ubuntu 22.04's libgomp.so.1, exactly: resources/linux/libgomp/README.md)
        #[cfg(target_os = "linux")]
        {
            use sha2::Digest;
            assert_eq!(BESIDE.len(), 1);
            let (name, bytes) = BESIDE[0];
            assert_eq!(name, "libgomp.so.1");
            assert!(bytes.len() == 298_776 && bytes.starts_with(b"\x7fELF"));
            let sha: String = sha2::Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(sha, "544381767564b4b770c51855c0b1cb39ad46e3ff41f8c2e92978c42e3a7b4fa6");
        }
        #[cfg(target_os = "macos")]
        assert!(BESIDE.is_empty());
    }

    /// Why it stopped, in plain words, with the exit code always there
    #[test]
    fn why_it_stopped_says_it_plainly() {
        let none: Vec<String> = vec![];
        // the 14.28 runtime crash: nothing written, 0xC0000005
        let w = why_stopped(&none, Some(0xC000_0005u32 as i32));
        assert!(w.contains("crashed as it started") && w.contains("0xC0000005") == cfg!(windows), "{w}");
        assert!(why_stopped(&none, Some(0xC000_001Du32 as i32)).contains("processor can't run it"));
        assert!(why_stopped(&none, Some(0xC000_0135u32 as i32)).contains("missing or damaged"));
        assert!(why_stopped(&["ggml_backend_cpu_buffer_type_alloc_buffer: failed to allocate buffer of size 6442450944".into()], Some(1)).contains("ran out of memory"));
        let w = why_stopped(&["main: loading model".into(), "error: unknown model architecture: 'qwen9'".into()], Some(1));
        assert!(w.starts_with("llama-server stopped: unknown model architecture") && w.contains("exit code 1"), "{w}");
        let w = why_stopped(&["main: loading model".into()], None);
        assert!(w.contains("stopped unexpectedly") && w.contains("no exit code"), "{w}");
    }

    /// Linux (and a Mac): a library the system doesn't have, the out-of-memory killer and an illegal
    /// instruction, each in plain words (the guard exits with 128 + the signal's number)
    #[test]
    fn why_it_stopped_on_linux() {
        let lib = |l: &str| vec![format!("/home/p/.local/share/Loner-Strike/smarter-chat/llama.cpp-b12858/llama-b12858/llama-server: error while loading shared libraries: {l}: cannot open shared object file: No such file or directory")];
        let w = why_stopped(&lib("libssl.so.3"), Some(127));
        assert!(w.contains("doesn't have the system library libssl.so.3") && w.contains("libssl3 or openssl") && w.contains("package manager"), "{w}");
        let w = why_stopped(&lib("libgomp.so.1"), Some(127));
        assert!(w.contains("libgomp.so.1") && w.contains("libgomp1"), "{w}");
        let w = why_stopped(&lib("libfoo.so.9"), Some(127));
        assert!(w.contains("system library libfoo.so.9.") && !w.contains("usually called"), "{w}");
        let w = why_stopped(&["llama-b12858/libllama-server-impl.so: /lib/x86_64-linux-gnu/libstdc++.so.6: version `GLIBCXX_3.4.30' not found (required by x)".into()], Some(1));
        assert!(w.contains("older than it needs (GLIBCXX_3.4.30)"), "{w}");
        assert_eq!(missing_library(&["main: loading model".into()]), None);
        if cfg!(unix) {
            let w = why_stopped(&["main: loading model".into()], Some(137));
            assert!(w.contains("ran out of memory") && w.contains("exit code 137, SIGKILL"), "{w}");
            let w = why_stopped(&[], Some(132));
            assert!(w.contains("processor can't run it") && w.contains("SIGILL"), "{w}");
            assert_eq!(exit_text(Some(139)), "exit code 139, SIGSEGV");
            assert_eq!(exit_text(Some(1)), "exit code 1");
        }
    }

    /// R-049: removing the last model takes llama.cpp and its download with it, never the models
    /// folder: another model's partial download there (Full while Light is removed) carries on
    #[test]
    fn removing_the_runtime_keeps_the_models_folder() {
        let d = std::env::temp_dir().join(format!("ls-runtime-rm-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for f in ["models/loner-chatty-full-v6.gguf.part", "llama.cpp-b1/llama-server", "llama.cpp-b1.unpacking/x", "download/llama.zip.part"] {
            std::fs::create_dir_all(d.join(f).parent().unwrap()).unwrap();
            std::fs::write(d.join(f), b"x").unwrap();
        }
        remove_runtime_in(&d);
        assert!(d.join("models/loner-chatty-full-v6.gguf.part").is_file());
        assert!(!d.join("llama.cpp-b1").exists() && !d.join("llama.cpp-b1.unpacking").exists() && !d.join("download").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Once v8 is downloaded, v6's file goes (its server stopped first); before, nothing goes. Light, a download's
    /// .part, and what `keep` names (a test build's local file, a download going) stay.
    #[test]
    fn an_older_model_goes_once_the_newer_one_is_here() {
        let d = std::env::temp_dir().join(format!("ls-ai-superseded-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let f = |id: &str| d.join(format!("{id}.gguf"));
        let here = |m: &Model| f(m.id).is_file();
        let stopped = std::cell::RefCell::new(Vec::new());
        let stop = |m: &'static Model| stopped.borrow_mut().push(m.id);
        for id in ["loner-chatty-light-v5", "loner-chatty-full-v6"] {
            std::fs::write(f(id), b"x").unwrap();
        }
        std::fs::write(d.join("loner-chatty-full-v7.gguf.part"), b"x").unwrap();
        // only v6 of Full: it stays (it's what runs)
        assert!(drop_superseded_in(&d, &here, &|_| false, &stop).is_empty());
        assert!(f("loner-chatty-full-v6").is_file() && stopped.borrow().is_empty());
        // v8 lands: v6 goes, stopped first; Light, v8 and the .part stay
        std::fs::write(f("loner-chatty-full-v8"), b"x").unwrap();
        // (kept: a test build's local file, or a download going, is never deleted)
        assert!(drop_superseded_in(&d, &here, &|m| m.id == "loner-chatty-full-v6", &stop).is_empty());
        assert!(f("loner-chatty-full-v6").is_file());
        assert_eq!(drop_superseded_in(&d, &here, &|_| false, &stop), vec!["loner-chatty-full-v6"]);
        assert_eq!(*stopped.borrow(), vec!["loner-chatty-full-v6"]);
        assert!(!f("loner-chatty-full-v6").exists());
        assert!(f("loner-chatty-full-v8").is_file() && f("loner-chatty-light-v5").is_file() && d.join("loner-chatty-full-v7.gguf.part").is_file());
        // and again: nothing left to do
        assert!(drop_superseded_in(&d, &here, &|_| false, &stop).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn trained_model_threads() {
        let light = catalog::model("loner-chatty-light-v5").unwrap();
        // generation stays on 2; the prompt burst gets 4 only with 8 or more logical cores
        assert_eq!(threads(light, 4), (2, 2));
        assert_eq!(threads(light, 6), (2, 2));
        assert_eq!(threads(light, 8), (2, 4));
        assert_eq!(threads(light, 32), (2, 4));
        assert_eq!(threads(light, 16), (2, 4));
        // Full: 4 and 8 on 16+, less on smaller machines
        let full = catalog::model("loner-chatty-full-v6").unwrap();
        assert_eq!(threads(full, 32), (4, 8));
        assert_eq!(threads(full, 16), (4, 8));
        assert_eq!(threads(full, 12), (4, 6));
        assert_eq!(threads(full, 8), (3, 4));
        assert_eq!(threads(full, 4), (2, 2));
    }

    #[test]
    fn reads_memory() {
        // every platform the app runs on can say how much memory it has
        assert!(total_ram() > 1024 * 1024 * 1024, "{}", total_ram());
        assert!(machine().cores >= 1);
    }

    #[test]
    fn the_model_goes_on_the_card_only_beside_everything_else() {
        let gb = 1024 * MB;
        let light = catalog::model("loner-chatty-light-v5").unwrap().size;
        let full = catalog::model("loner-chatty-full-v6").unwrap().size;
        let (small, big) = (crate::orders::SMALL.bytes, crate::orders::BIG.bytes);
        // the measured PC: 11 GB, live lines, the big order model and speech on the card, Full too
        assert!(fits_card(full, 11 * gb, true, big, true));
        // a 6 GB card with live lines: they keep it, AI Conversation stays on the processor
        assert!(!fits_card(light, 6 * gb, true, small, true));
        // without live lines it has room
        assert!(fits_card(full, 6 * gb, false, small, true));
        // a 4 GB card: Light, not Full; a 2 GB one neither
        assert!(fits_card(light, 4 * gb, false, small, false) && !fits_card(full, 4 * gb, false, small, true));
        assert!(!fits_card(light, 2 * gb, false, small, false));
        // 8 GB with everything on: Full beside the small order model, Light beside the big one; not Full and the big one
        assert!(fits_card(full, 8 * gb, true, small, true) && fits_card(light, 8 * gb, true, big, true));
        assert!(!fits_card(full, 8 * gb, true, big, true));
        // speech: beside live lines on a 6 GB card, not on a 4 GB one
        assert!(speech_fits_card(6 * gb, true, small) && !speech_fits_card(4 * gb, true, small));
    }

    /// S-008: the Vulkan build kept off the card (it failed there, or the model doesn't fit) is told no
    /// layers and no device, never left to its default of the whole model on the card
    #[test]
    fn the_card_build_off_the_card_gets_no_device() {
        let none = |a: &[String]| a.windows(2).any(|w| w[0] == "--device" && w[1] == "none") && a.windows(2).any(|w| w[0] == "-ngl" && w[1] == "0");
        // the card failed this session: off it, whether or not the model fits
        let (on, a) = place_args(true, false, || true, None);
        assert!(!on && none(&a), "{a:?}");
        // the card is fine but the model doesn't fit beside the rest
        let (on, a) = place_args(true, true, || false, None);
        assert!(!on && none(&a), "{a:?}");
        // fine and it fits: all on the card
        let (on, a) = place_args(true, true, || true, None);
        assert!(on && a == ["-ngl", "all"]);
        // the processor's build needs nothing
        assert_eq!(place_args(false, false, || true, None), (false, vec![]));
        assert_eq!(place_args(false, true, || true, None), (false, vec![]));
        // LONER_STRIKE_AI_NGL still overrides
        assert_eq!(place_args(true, false, || true, Some("20".into())), (true, vec!["-ngl".to_string(), "20".to_string()]));
        assert_eq!(place_args(true, true, || true, Some("0".into())).0, false);
    }

    #[test]
    fn trained_model_slots() {
        assert_eq!(trained_slots(0), 4);
        assert_eq!(trained_slots(10), 10);
        assert_eq!(trained_slots(31), 12);
        let a = server_args(PromptMode::Trained, 10, 2, 4).join(" ");
        assert_eq!(a, "-c 5120 -np 10 --cache-ram 0 -ctxcp 2 -t 2 -tb 4");
        let b = server_args(PromptMode::Chat, 10, 3, 3).join(" ");
        assert_eq!(b, "-c 2048 -np 2 --cache-ram 256 -t 3 -tb 3");
    }
}
