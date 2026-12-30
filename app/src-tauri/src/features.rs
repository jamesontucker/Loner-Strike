//! Setup's chooser and Settings › Downloads & features (2.0 onboarding): the optional AI features
//! in one place, each with its sizes, what this computer is (cores, memory, graphics card) and how
//! well each runs here, the free space, and one request that downloads what was picked.
//!
//! - **AI Conversation** (Light/Full) and **Talk to the bots** (speech: Base/Small) bring the order
//!   model with them (orders.rs: the size for this computer, counted once).
//! - **Bot voices**: the pack, and **live lines** (the voice model). Live lines are recommended from
//!   the graphics card the way the other models are from cores and memory (`live_fit`): a line in
//!   about 0.5 s was measured on an RTX 2080 Ti and on an M3 Max; it has to come in 3 s to be used.
//!   Once it has run here, the measured time decides instead.
//! - What was picked turns on when its download finishes, unless "Turn features on when they
//!   finish" was unticked (settings.features_stay_off). Talk to the bots turns on as push to talk on
//!   the game's own voice key (the chooser's card says what it does with the microphone).
//!
//! The models themselves still run only while a game or a server here needs them (each feature's
//! own watch loop); nothing here starts one.

use crate::app_api::{edit_settings, load_settings};
use crate::downloads::{self, Starting, Wanted};
use crate::panel_api::from_panel;
use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// A live line has to be made in this long to be used (botvoice/live.rs USABLE_MS).
const LIVE_USABLE_MS: u32 = 3000;
const GB: u64 = 1024 * 1024 * 1024;

// ---- this computer's graphics card ----------------------------------------------------

/// The graphics card the voice model would run on.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Gpu {
    pub name: String,
    /// the memory the models can use on it, in bytes: a card's own; an Apple chip's, the computer's (it's
    /// shared); an AMD APU's on Linux (the Steam Deck's), its small carve-out plus a share of the system
    /// memory it maps (GTT: amd_usable)
    pub vram: u64,
    pub apple: bool,
}

/// This computer's graphics card, read once (None: none found, or it couldn't be read).
pub fn gpu() -> Option<Gpu> {
    static G: std::sync::OnceLock<Option<Gpu>> = std::sync::OnceLock::new();
    G.get_or_init(read_gpu).clone()
}

#[cfg(windows)]
fn read_gpu() -> Option<Gpu> {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;
    // the display adapters' class: each has its name and (since Windows 8) its memory as a 64-bit
    // number (the older 32-bit one stops at 4 GB)
    let class = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}").ok()?;
    let mut best: Option<Gpu> = None;
    for k in class.enum_keys().flatten().filter(|k| k.len() == 4 && k.chars().all(|c| c.is_ascii_digit())) {
        let Ok(a) = class.open_subkey(&k) else { continue };
        let Ok(name) = a.get_value::<String, _>("DriverDesc") else { continue };
        if name.contains("Microsoft Basic") || name.contains("Remote Display") || name.contains("Virtual") {
            continue;
        }
        let num = |v: &str| a.get_raw_value(v).ok().map(|r| r.bytes).and_then(|b| match b.len() {
            8 => Some(u64::from_le_bytes(b[..8].try_into().ok()?)),
            4 => Some(u32::from_le_bytes(b[..4].try_into().ok()?) as u64),
            _ => None,
        });
        let vram = num("HardwareInformation.qwMemorySize").or_else(|| num("HardwareInformation.MemorySize")).unwrap_or(0);
        if best.as_ref().map_or(true, |b| vram > b.vram) {
            best = Some(Gpu { name: name.trim().to_string(), vram, apple: false });
        }
    }
    best
}

#[cfg(target_os = "macos")]
fn read_gpu() -> Option<Gpu> {
    // Apple's chips: the graphics are on the chip and share the computer's memory. An Intel Mac's
    // card isn't one the voice model uses (its Metal build is for Apple's chips)
    if !cfg!(target_arch = "aarch64") {
        return None;
    }
    let mut buf = [0u8; 128];
    let mut len = buf.len();
    let name = b"machdep.cpu.brand_string\0";
    // SAFETY: a nul-terminated name and a buffer whose length goes with it
    let r = unsafe { libc::sysctlbyname(name.as_ptr() as *const libc::c_char, buf.as_mut_ptr() as *mut libc::c_void, &mut len, std::ptr::null_mut(), 0) };
    let chip = if r == 0 { String::from_utf8_lossy(&buf[..len.saturating_sub(1)]).trim().to_string() } else { "Apple".to_string() };
    Some(Gpu { name: chip, vram: crate::smartchat::runtime::total_ram(), apple: true })
}

#[cfg(all(unix, not(target_os = "macos")))]
fn read_gpu() -> Option<Gpu> {
    // NVIDIA: its own tool; AMD: the driver's memory count (no name there: the card's PCI name)
    let out = crate::sys::host_command("nvidia-smi").args(["--query-gpu=name,memory.total", "--format=csv,noheader,nounits"]).output();
    if let Some(o) = out.ok().filter(|o| o.status.success()) {
        let t = String::from_utf8_lossy(&o.stdout);
        if let Some((name, mib)) = t.lines().next().and_then(|l| l.rsplit_once(',')) {
            return Some(Gpu { name: name.trim().to_string(), vram: mib.trim().parse::<u64>().unwrap_or(0) * 1024 * 1024, apple: false });
        }
    }
    let num = |p: std::path::PathBuf| std::fs::read_to_string(p).ok().and_then(|t| t.trim().parse::<u64>().ok());
    let cpu = std::fs::read_to_string("/proc/cpuinfo").ok().and_then(|t| t.lines().find(|l| l.starts_with("model name")).and_then(|l| l.split_once(':')).map(|(_, v)| v.trim().to_string())).unwrap_or_default();
    let board = std::fs::read_to_string("/sys/class/dmi/id/board_vendor").unwrap_or_default();
    let apu = apu_hint(&cpu, &board);
    let ram = crate::smartchat::runtime::total_ram();
    // (the biggest card with memory of its own, 2 GB or more, before an APU's shared count: a desktop APU
    // beside a real card uses the card)
    let (mut own, mut shared): (Option<Gpu>, Option<Gpu>) = (None, None);
    for e in std::fs::read_dir("/sys/class/drm").into_iter().flatten().flatten() {
        let d = e.path().join("device");
        let Some(vram) = num(d.join("mem_info_vram_total")) else { continue };
        let usable = amd_usable(vram, num(d.join("mem_info_gtt_total")).unwrap_or(0), ram, apu);
        let slot = if usable > vram { &mut shared } else { &mut own };
        if slot.as_ref().map_or(true, |b| usable > b.vram) {
            let name = std::fs::read_to_string(d.join("product_name")).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty());
            let name = name.unwrap_or_else(|| if usable > vram { format!("{cpu} (graphics)") } else { "AMD graphics".into() });
            *slot = Some(Gpu { name, vram: usable, apple: false });
        }
    }
    match (own, shared) {
        (Some(o), _) if o.vram >= 2 * GB => Some(o),
        (o, Some(s)) if o.as_ref().map_or(true, |o| s.vram > o.vram) => Some(s),
        (o, _) => o,
    }
}

/// This computer's processor has AMD graphics on the chip (an APU): "AMD Ryzen 7 5700G with Radeon
/// Graphics", "AMD Ryzen 7 7840U w/ Radeon 780M Graphics", the Steam Deck's "AMD Custom APU 0405"
/// (board vendor Valve). A desktop Ryzen without "Radeon" in its name pairs with a card of its own.
#[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
fn apu_hint(cpu_model: &str, board_vendor: &str) -> bool {
    let c = cpu_model.to_ascii_lowercase();
    board_vendor.trim().eq_ignore_ascii_case("valve") || (c.starts_with("amd") && (c.contains("radeon") || c.contains(" apu")))
}

/// What an AMD graphics device on Linux can hold for the models (`vram`: the driver's mem_info_vram_total,
/// `gtt`: mem_info_gtt_total, `ram`: the computer's memory). A card with memory of its own: that. An APU
/// (`apu`, and the driver's "VRAM" only the firmware's small carve-out, under 4 GB) has no memory of its
/// own: its graphics take the system's (GTT), which Vulkan (RADV) allocates from, so the Steam Deck's
/// 1 GB is far from what it can use. It's counted as the carve-out plus half of GTT, never more than what's
/// left of the memory with 8 GB kept for the game and the system, and at most 8 GB. Steam Deck (1 GB,
/// GTT 8 GB, 16 GB): 5 GB. This only decides that the graphics builds are tried and what goes on the
/// graphics: the speed checks (live lines' measured time, a model that fails there going back to the
/// processor) still decide what's used.
#[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
pub(crate) fn amd_usable(vram: u64, gtt: u64, ram: u64, apu: bool) -> u64 {
    if !apu || vram >= 4 * GB || gtt <= vram {
        return vram;
    }
    let share = (gtt / 2).min(ram.saturating_sub(8 * GB));
    (vram + share).min(8 * GB).max(vram)
}

/// How well live lines run here: "rec" (recommended), "ok" (works) or "slow", and why. A time
/// measured here decides; before that the graphics card does:
/// - an Apple chip with 16 GB or more (an M3 Max makes a line in about 0.5 s);
/// - a graphics card the model can use (Vulkan) with 6 GB of its own memory or more (an RTX 2080 Ti
///   makes a line in about 0.5 s); 4 GB works, with less room beside the game;
/// - anything else (no card it can use, a chip's built-in graphics, little memory) is slow: the
///   processor takes several seconds a line.
pub fn live_fit(g: Option<&Gpu>, ram: u64, card_usable: bool, measured: Option<u32>) -> (&'static str, &'static str) {
    if let Some(ms) = measured {
        return if ms <= LIVE_USABLE_MS { ("rec", "measured") } else { ("slow", "measured") };
    }
    match g {
        Some(g) if g.apple => {
            if ram >= 15 * GB {
                ("rec", "apple")
            } else {
                ("slow", "memory")
            }
        }
        Some(g) if card_usable && g.vram >= 6 * GB - 256 * 1024 * 1024 => ("rec", "card"),
        Some(g) if card_usable && g.vram >= 4 * GB - 256 * 1024 * 1024 => ("ok", "card"),
        Some(_) if card_usable => ("slow", "small-card"),
        _ => ("slow", "no-card"),
    }
}

// ---- the page's data -------------------------------------------------------------------

/// Where the models go (all of them under the app's own local data folder).
fn models_dir() -> PathBuf {
    crate::smartchat::runtime::dir()
}

fn space(dir: &Path) -> Value {
    json!({"free": downloads::free_at(dir), "place": downloads::place_of(dir)})
}

/// The chooser's and the settings page's data: this computer, the free space (`hl`: the game's
/// Half-Life folder, for setup's own files), each feature's state and sizes, and the downloads.
pub fn page(hl: Option<&str>) -> Value {
    let s = load_settings();
    let m = crate::smartchat::machine();
    let g = gpu();
    let card = crate::botvoice::live::card_here();
    let place = if g.is_some() && card { "gpu" } else { "cpu" };
    let (fit, why) = live_fit(g.as_ref(), m.ram, card, s.bot_voices_ms.get(place).copied());
    let (installing, progress, install_error) = crate::voice::install_state();
    let mut live = crate::botvoice::live::status();
    live["live"]["fit"] = json!(fit);
    live["live"]["fit_why"] = json!(why);
    json!({
        "machine": {"cores": m.cores, "ram": m.ram, "gpu": g},
        "auto_on": !s.features_stay_off,
        "space": {
            "models": space(&models_dir()),
            "game": hl.filter(|h| !h.is_empty()).map(|h| space(Path::new(h))),
        },
        "ai": crate::smartchat::page_json(),
        "orders": crate::orders::status(),
        "speech": {
            "supported": crate::playvoice::supported() && crate::voice::cpu_too_old().is_none(),
            "installed": crate::voice::installed(),
            "installing": installing,
            "progress": progress,
            "error": install_error,
            "on": crate::playvoice::is_on(),
            "choice": crate::voice::choice_json(),
        },
        "voices": live,
        "wanted": s.downloads_wanted,
        "downloads": downloads::status(),
        // (what each AI feature needs and what this computer gets: aispecs.rs)
        "specs": crate::aispecs::json_for(&crate::aispecs::facts()),
    })
}

#[derive(Deserialize)]
struct PageQuery {
    #[serde(default)]
    hl: Option<String>,
}

async fn api_page(Query(q): Query<PageQuery>) -> Json<Value> {
    Json(tokio::task::spawn_blocking(move || page(q.hl.as_deref())).await.unwrap_or_else(|_| json!({})))
}

// ---- getting what was picked ------------------------------------------------------------

/// What setup's chooser (or the settings page) picked. Left out: not asked about.
#[derive(Deserialize, Default, Debug)]
pub struct GetReq {
    /// AI Conversation: "light" or "full"
    #[serde(default)]
    pub ai: Option<String>,
    /// Talk to the bots, the speech model: "base" or "small"
    #[serde(default)]
    pub speech: Option<String>,
    /// bot voices (the pack)
    #[serde(default)]
    pub voices: Option<bool>,
    /// live lines (the voice model)
    #[serde(default)]
    pub live: Option<bool>,
}

/// What a pick would download that isn't here yet: (what, bytes), the order model once.
pub fn plan(req: &GetReq) -> Result<Vec<(&'static str, u64)>, String> {
    use crate::smartchat::{catalog, runtime};
    let mut v: Vec<(&'static str, u64)> = Vec::new();
    if let Some(t) = req.ai.as_deref() {
        let tier = catalog::Tier::from_key(t).ok_or_else(|| "ai is light or full".to_string())?;
        if catalog::runtime().is_none() {
            return Err(crate::i18n::Msg::new("smartchat.smarterChatDoesntRun", "AI Conversation doesn't run on this kind of computer yet.").en());
        }
        let m = catalog::for_tier(tier, false).ok_or_else(|| crate::i18n::Msg::new("smartchat.modelIsntList", "That model isn't in the list.").en())?;
        if !runtime::has_model(m) {
            v.push(("AI Conversation", m.size));
        }
        if runtime::wanted_build_missing() {
            v.push(("llama.cpp", catalog::runtime().map(|r| r.size).unwrap_or(0)));
        }
    }
    if let Some(sz) = req.speech.as_deref() {
        if sz != "base" && sz != "small" {
            return Err("speech is base or small".into());
        }
        if let Some(why) = crate::voice::cpu_too_old() {
            return Err(why.into());
        }
        let p = crate::voice::Prefs { size: sz.to_string(), ..crate::voice::prefs() };
        let m = p.speech();
        if !crate::voice::speech_here(m) {
            v.push(("the speech model", m.bytes));
        }
    }
    if (req.ai.is_some() || req.speech.is_some()) && crate::orders::extra_bytes() > 0 {
        v.push(("the order model", crate::orders::extra_bytes()));
    }
    if req.voices == Some(true) && crate::botvoice::pack::offered() && !crate::botvoice::pack::here() {
        v.push(("the bot voice pack", crate::botvoice::pack::PACK.bytes));
    }
    if req.live == Some(true) && !crate::botvoice::live::model_here() {
        v.push((crate::botvoice::live::MODEL_LABEL, crate::botvoice::live::model_bytes()));
    }
    Ok(v)
}

/// Downloads what was picked, in the background, after the space check; each turns on when it's
/// here unless the person said not to.
pub fn get_picked(req: &GetReq) -> Result<(), String> {
    let need: u64 = plan(req)?.iter().map(|(_, b)| b).sum();
    if need > 0 {
        if let Some(w) = downloads::short_of_space(&models_dir(), need, downloads::SPARE) {
            return Err(downloads::space_text(&w));
        }
    }
    let on = !load_settings().features_stay_off;
    let play = || on.then(|| "play".to_string());
    if let Some(t) = req.ai.as_deref() {
        use crate::smartchat::{catalog, runtime};
        let tier = catalog::Tier::from_key(t).ok_or_else(|| "ai is light or full".to_string())?;
        let m = catalog::for_tier(tier, false).ok_or("no model")?;
        edit_settings(|s| s.smart_chat_model = Some(tier.key().to_string()));
        if runtime::has_model(m) && runtime::server_exe().is_some() {
            if on {
                edit_settings(|s| s.smart_chat = true);
            }
        } else {
            crate::smartchat::start_download(m, play(), Some("play".into()))?;
        }
    }
    if let Some(sz) = req.speech.as_deref() {
        edit_settings(|s| s.voice.size = sz.to_string());
        if crate::voice::installed() {
            if on {
                crate::playvoice::turn_on_after_download();
            }
        } else if let Err(e) = crate::voice::start_install(play()) {
            // (going already: what to switch on is added to it)
            if !crate::voice::install_state().0 {
                return Err(e);
            }
        }
    }
    if let Some(v) = req.voices {
        edit_settings(|s| s.bot_voices = Some(v));
        if v && crate::botvoice::pack::offered() && !crate::botvoice::pack::here() {
            crate::botvoice::live::fetch_pack_in_background();
        }
    }
    if req.live == Some(true) {
        if on {
            edit_settings(|s| {
                s.bot_voices = Some(true);
                s.bot_voices_live = true;
            });
        }
        if !crate::botvoice::live::model_here() {
            crate::botvoice::live::fetch_model();
        }
    }
    Ok(())
}

type Answer = (StatusCode, Json<Value>);
type Computer = Option<axum::Extension<crate::server::OnComputer>>;
type Phone = Option<axum::Extension<crate::server::OnPhone>>;

fn refused(headers: &HeaderMap, on: &Computer, phone: &Phone) -> Option<Answer> {
    (!from_panel(headers) || !crate::server::owner(on, phone)).then(|| (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))))
}

async fn api_get(headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<GetReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    let r = tokio::task::spawn_blocking(move || get_picked(&req).map(|_| page(None))).await.unwrap_or_else(|e| Err(e.to_string()));
    match r {
        Ok(v) => (StatusCode::OK, Json(v)),
        Err(e) => (StatusCode::OK, Json(json!({"error": e}))),
    }
}

#[derive(Deserialize)]
struct PrefsReq {
    /// features turn on when their download finishes
    auto_on: bool,
}

async fn api_prefs(headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<PrefsReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    edit_settings(|s| s.features_stay_off = !req.auto_on);
    (StatusCode::OK, Json(json!({"ok": true, "auto_on": req.auto_on})))
}

// ---- the download icon's panel ---------------------------------------------------------

async fn api_downloads() -> Json<Value> {
    Json(downloads::status())
}

#[derive(Deserialize)]
struct IdReq {
    /// one download (its id from /api/downloads); left out: all of them
    #[serde(default)]
    id: Option<String>,
}

async fn api_pause(headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<IdReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    downloads::pause(req.id.as_deref());
    (StatusCode::OK, Json(downloads::status()))
}

/// The panel's Cancel: a feature's whole download (its key, as /api/downloads gives it with "cancel")
async fn api_cancel(headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<IdReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    let Some(id) = req.id else { return (StatusCode::BAD_REQUEST, Json(json!({"error": "id is the download to cancel"}))) };
    let r = tokio::task::spawn_blocking(move || downloads::cancel_whole(&id)).await.unwrap_or_else(|e| Err(e.to_string()));
    let mut v = downloads::status();
    if let Err(e) = r {
        v["error"] = json!(e);
    }
    (StatusCode::OK, Json(v))
}

async fn api_resume(headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<IdReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    downloads::resume(req.id.as_deref());
    (StatusCode::OK, Json(downloads::status()))
}

pub fn routes() -> Router<crate::server::Shared> {
    Router::new()
        .route("/api/features", get(api_page))
        .route("/api/features/get", post(api_get))
        .route("/api/features/prefs", post(api_prefs))
        .route("/api/downloads", get(api_downloads))
        .route("/api/downloads/pause", post(api_pause))
        .route("/api/downloads/resume", post(api_resume))
        .route("/api/downloads/cancel", post(api_cancel))
}

// ---- started again while the app is open (downloads.rs watch) ---------------------------

/// Starts a wanted download again (each feature's own start; asking one that's going is harmless).
pub fn restart(w: &Wanted) -> Starting {
    use crate::smartchat::{catalog, runtime};
    match w.key.split_once(':') {
        Some(("ai", id)) => match catalog::model(id).filter(|m| m.offered()) {
            None => Starting::Never,
            // (an older model's download, 2.0.0's Full v6 say: it's its tier's newest that's wanted now, and what it
            // was to switch on goes with it)
            Some(m) if catalog::for_tier(m.tier, false).is_some_and(|n| n.id != m.id) => {
                if let Some(n) = catalog::for_tier(m.tier, false) {
                    downloads::want(&format!("ai:{}", n.id), &w.turn_on);
                }
                Starting::Never
            }
            Some(m) if runtime::has_model(m) && runtime::server_exe().is_some() => Starting::Here,
            Some(m) => {
                let _ = crate::smartchat::start_download(m, None, None);
                Starting::Started
            }
        },
        _ => match w.key.as_str() {
            "speech" if crate::voice::installed() => Starting::Here,
            "speech" if crate::voice::cpu_too_old().is_some() => Starting::Never,
            "speech" => {
                let _ = crate::voice::start_install(None);
                Starting::Started
            }
            "orders" if crate::orders::here() => Starting::Here,
            "orders" => {
                if crate::orders::resume_download() {
                    Starting::Started
                } else {
                    Starting::Never
                }
            }
            "live" if crate::botvoice::live::model_here() => Starting::Here,
            "live" => {
                crate::botvoice::live::fetch_model();
                Starting::Started
            }
            _ => Starting::Never,
        },
    }
}

/// Setup's own space check (setup_api.rs install): `need` bytes for the game's files, and a spare
/// gigabyte, where the game is.
pub fn setup_space(hl: &Path, need: u64) -> Result<(), String> {
    match downloads::short_of_space(hl, need, downloads::SPARE) {
        Some(w) => Err(crate::i18n::Msg::new("features.setupNeedsSpace", "Setup needs about {{need}} free on {{place}} for the game's files, and there's {{free}}. Free some space, then try again.")
            .arg("need", downloads::gb(match &w { downloads::Wait::Space { need, .. } => *need, _ => need }))
            .arg("free", downloads::gb(match &w { downloads::Wait::Space { free, .. } => *free, _ => 0 }))
            .arg("place", match &w { downloads::Wait::Space { place, .. } => place.clone(), _ => String::new() })
            .en()),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(name: &str, gb: u64) -> Gpu {
        Gpu { name: name.into(), vram: gb * GB, apple: false }
    }

    /// An AMD APU (the Steam Deck) counts a share of the system memory its graphics map (GTT), not just the
    /// firmware's 1 GB carve-out; a card with memory of its own counts that, as before
    #[test]
    fn an_apu_counts_the_memory_it_shares() {
        // Steam Deck: "AMD Custom APU 0405" on a Valve board, 1 GB carve-out, GTT about 8 GB, 16 GB (as reported)
        assert!(apu_hint("AMD Custom APU 0405", "Valve\n") && apu_hint("AMD Custom APU 0932", ""));
        let deck_ram = 16 * GB - 900 * 1024 * 1024;
        let deck = amd_usable(GB, 8 * GB - 64 * 1024 * 1024, deck_ram, true);
        assert!(deck > 4 * GB && deck <= 5 * GB, "{deck}");
        // so the Vulkan builds are wanted there (2 GB), live lines are "ok" before they're measured, and
        // Light goes on its graphics while live lines are off; with live lines on, it stays on the processor
        assert!(deck >= 2 * GB);
        assert_eq!(live_fit(Some(&card("AMD Custom APU 0405 (graphics)", 0).with(deck)), deck_ram, true, None).0, "ok");
        let light = crate::smartchat::catalog::model("loner-chatty-light-v5").unwrap().size;
        assert!(crate::smartchat::runtime::fits_card(light, deck, false, 0, false));
        assert!(!crate::smartchat::runtime::fits_card(light, deck, true, 0, false));
        // a measured time still decides: a slow Deck falls back
        assert_eq!(live_fit(Some(&card("deck", 0).with(deck)), deck_ram, true, Some(5200)), ("slow", "measured"));
        // laptop and desktop APUs
        assert!(apu_hint("AMD Ryzen 7 5700G with Radeon Graphics", "ASUSTeK COMPUTER INC."));
        assert!(apu_hint("AMD Ryzen 7 7840U w/ Radeon 780M Graphics", "LENOVO"));
        assert_eq!(amd_usable(512 * 1024 * 1024, 16 * GB, 32 * GB, true), 512 * 1024 * 1024 + 8 * GB - 512 * 1024 * 1024, "capped at 8 GB");
        // an 8 GB machine keeps its memory for the game: no share
        assert_eq!(amd_usable(GB, 4 * GB, 8 * GB, true), GB);
        // a card with its own memory (GTT is reported for it too): its own memory, APU or not
        assert!(!apu_hint("AMD Ryzen 7 7700X 8-Core Processor", "Micro-Star International Co., Ltd."));
        assert!(!apu_hint("Intel(R) Core(TM) i7-9700K CPU @ 3.60GHz", "ASRock"));
        assert_eq!(amd_usable(8 * GB, 16 * GB, 32 * GB, false), 8 * GB);
        assert_eq!(amd_usable(8 * GB, 16 * GB, 32 * GB, true), 8 * GB, "a big card beside an APU keeps its own count");
        assert_eq!(amd_usable(2 * GB, 16 * GB, 32 * GB, false), 2 * GB, "a small card of its own isn't given system memory");
    }

    impl Gpu {
        fn with(mut self, vram: u64) -> Gpu {
            self.vram = vram;
            self
        }
    }

    #[test]
    fn live_lines_are_recommended_from_the_graphics_card() {
        // (the measured ones: an RTX 2080 Ti and an M3 Max make a line in about 0.5 s)
        assert_eq!(live_fit(Some(&card("NVIDIA GeForce RTX 2080 Ti", 11)), 32 * GB, true, None).0, "rec");
        assert_eq!(live_fit(Some(&Gpu { name: "Apple M3 Max".into(), vram: 64 * GB, apple: true }), 64 * GB, true, None).0, "rec");
        // (an 8 GB card as Windows reports it, a little under)
        assert_eq!(live_fit(Some(&Gpu { name: "Radeon RX 6600".into(), vram: 8 * GB - 100 * 1024 * 1024, apple: false }), 16 * GB, true, None).0, "rec");
        assert_eq!(live_fit(Some(&card("NVIDIA GeForce GTX 1650", 4)), 16 * GB, true, None).0, "ok");
        assert_eq!(live_fit(Some(&card("Intel(R) UHD Graphics 620", 1)), 8 * GB, true, None), ("slow", "small-card"));
        assert_eq!(live_fit(Some(&Gpu { name: "Apple M1".into(), vram: 8 * GB, apple: true }), 8 * GB, true, None), ("slow", "memory"));
        assert_eq!(live_fit(None, 32 * GB, false, None), ("slow", "no-card"));
        // (a card the model can't use: no Vulkan)
        assert_eq!(live_fit(Some(&card("NVIDIA GeForce RTX 3080", 10)), 32 * GB, false, None).0, "slow");
        // once it has run here, the time it took decides
        assert_eq!(live_fit(None, 8 * GB, false, Some(2400)), ("rec", "measured"));
        assert_eq!(live_fit(Some(&card("NVIDIA GeForce RTX 4090", 24)), 64 * GB, true, Some(5200)), ("slow", "measured"));
    }

    #[test]
    fn a_pick_counts_what_isnt_here_and_the_order_model_once() {
        let r = GetReq { ai: Some("medium".into()), ..Default::default() };
        assert!(plan(&r).unwrap_err().contains("light or full"));
        let r = GetReq { speech: Some("huge".into()), ..Default::default() };
        assert!(plan(&r).is_err());
        let r = GetReq { voices: Some(false), live: Some(false), ..Default::default() };
        assert!(plan(&r).unwrap().is_empty(), "nothing picked, nothing to download");
        if crate::smartchat::catalog::runtime().is_some() && crate::voice::cpu_too_old().is_none() {
            let r = GetReq { ai: Some("light".into()), speech: Some("base".into()), ..Default::default() };
            let p = plan(&r).unwrap();
            assert!(p.iter().filter(|(w, _)| *w == "the order model").count() <= 1, "{p:?}");
        }
    }

    #[test]
    fn setup_says_how_much_space_it_needs() {
        let dir = std::env::temp_dir();
        assert!(setup_space(&dir, 1).is_ok());
        let e = setup_space(&dir, u64::MAX / 4).unwrap_err();
        assert!(e.starts_with("Setup needs about ") && e.contains("Free some space"), "{e}");
    }

    #[test]
    fn this_computers_card_reads_without_trouble() {
        // (whatever it is: a name when there's one, and never a panic)
        if let Some(g) = gpu() {
            assert!(!g.name.is_empty());
        }
    }
}
