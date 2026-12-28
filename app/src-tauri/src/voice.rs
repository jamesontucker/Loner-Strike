//! Advanced Bot Interaction: players' voice to text for the bots (ls-voice, app/voice-agent).
//!
//! An optional add-on, per server. Installed once on this computer: the speech model (Whisper
//! Base, ~148 MB: base.en for English, the multilingual base for the app's other languages; or
//! Small, 190 MB, for any language) and, for English, the understanding model, downloaded into
//! the app's folder; the program itself ships with the app and does nothing until a server turns
//! voice on. The language and model are one choice for this computer (Prefs); a change downloads
//! what it needs. Removing it deletes the models and turns voice off everywhere.
//!
//! On a server with voice on, ls-voice starts after the server is up (servers::start calls
//! server_started) and stops before it (servers::stop calls stop). It tells the server to
//! hand it players' voice (Loner-Strike's engine: sv_ls_voice_feed, 127.0.0.1 only), turns
//! each player's talking into text on this computer, and gives that to the bots as team chat
//! through the server's console. Nothing is recorded or sent anywhere.
//!
//! Dedicated servers here: the engine's voice feed is in Loner-Strike's server engine, not in
//! the game itself. A game hosted from Play hears the host's microphone instead (playvoice.rs),
//! with the same models and program.
//!
//! On a Linux server (a VPS) the app puts its Linux ls-voice there (shipped in the app, like
//! ls-control) and the machine downloads the model itself; a systemd service runs it with the
//! server's (started and stopped with it), sandboxed to talking to the machine itself.

use crate::panel_api::from_panel;
use crate::remote::{self, shell_quote, RemoteInfo};
use sha2::{Digest, Sha256};
use crate::server::Shared;
use crate::servers::{self, Entry};
use crate::sys;
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get as route_get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// A speech model: where it comes from, its sha256 and size (whisper.cpp's own copies).
/// Base: English uses the English-only model; every other language the multilingual one,
/// downloaded when that language is picked. Small: one multilingual model for all.
#[derive(Debug, PartialEq)]
pub struct Speech {
    /// "base" or "small"
    pub size: &'static str,
    pub english: bool,
    pub file: &'static str,
    url: &'static str,
    sha: &'static str,
    pub bytes: u64,
}

const SPEECH: &[Speech] = &[
    Speech { size: "base", english: true, file: "ggml-base.en.bin", url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-base.en.bin", sha: "a03779c86df3323075f5e796cb2ce5029f00ec8869eee3fdfb897afe36c6d002", bytes: 147_964_211 },
    Speech { size: "base", english: false, file: "ggml-base.bin", url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-base.bin", sha: "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe", bytes: 147_951_465 },
    // (Small is the multilingual model quantized to 5 bits for every language: as accurate as the
    // full 488 MB one in our tests, English included, as fast, and 190 MB; notes/VOICE-LANGUAGES.md)
    Speech { size: "small", english: true, file: "ggml-small-q5_1.bin", url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-small-q5_1.bin", sha: "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb", bytes: 190_085_487 },
    Speech { size: "small", english: false, file: "ggml-small-q5_1.bin", url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-small-q5_1.bin", sha: "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb", bytes: 190_085_487 },
];

/// The model for a language (Whisper's code) and size.
pub fn speech_for(lang: &str, size: &str) -> &'static Speech {
    let english = lang == "en";
    let size = if size == "small" { "small" } else { "base" };
    SPEECH.iter().find(|m| m.english == english && m.size == size).unwrap_or(&SPEECH[0])
}

/// The languages voice understands (Whisper's codes): the ones measured good enough in
/// docs/notes/VOICE-LANGUAGES.md, the same as the bots' spoken voices and orders in any wording.
/// (2.0.1: Romanian, Bulgarian, Czech, Serbian, Croatian, Lithuanian and Kazakh too. Not Uzbek: Whisper gets 72% of its
/// characters wrong with Base and 46% with Small, so Uzbek players type their orders (owner, 2026-12-24); ls-voice
/// still knows it, lang.rs ALL)
/// Hungarian too (2026-12-25: FLEURS Base 14.6%, Small 10.0%, like Ukrainian). Thai isn't offered: the game can't draw it,
/// so the line the person said shows as boxes in the game's "Heard:" note, and the bot chat has no Thai phrases to
/// act on (docs/notes/VOICE-LANGUAGES.md)
pub const LANGS: &[&str] = &["en", "de", "es", "fr", "it", "ja", "ko", "lv", "pl", "pt", "ru", "tr", "uk", "zh", "ro", "bg", "cs", "sr", "hr", "lt", "kk", "hu"];

/// A code's base as Whisper has it: "pt-BR" -> "pt", and AMX Mod X's own codes ("ua", "cz", "kz") as ISO ones
fn base_code(code: &str) -> String {
    let c = code.trim().to_ascii_lowercase();
    let base = c.split(['-', '_']).next().unwrap_or("").to_string();
    match base.as_str() {
        "ua" => "uk".into(),
        "cz" => "cs".into(),
        "kz" => "kk".into(),
        _ => base,
    }
}

/// Whisper's code for one of the app's ("pt-BR" -> "pt", "zh-CN" -> "zh"); English for
/// anything else.
pub fn whisper_lang(code: &str) -> &'static str {
    let base = base_code(code);
    LANGS.iter().find(|l| **l == base).copied().unwrap_or("en")
}

/// One of the languages voice understands, by the app's code or Whisper's.
pub fn known_lang(code: &str) -> bool {
    LANGS.contains(&base_code(code).as_str())
}

/// Languages where Base often gets short lines wrong in our tests and Small is clearly better
/// (docs/notes/VOICE-LANGUAGES.md): Small is recommended there on a computer that runs it in
/// time. (Latvian is poor with both: Small barely helps it. Korean: Base about as good as Small.)
/// (2.0.1: the eight languages added then measured on FLEURS, 40 real speakers each: Base's character error rate in
/// Romanian, Bulgarian, Czech, Serbian, Croatian, Lithuanian and Kazakh is at or above Polish's and Ukrainian's;
/// Kazakh's most of all, 35% against Small's 18%. Uzbek, poor with both, isn't offered: LANGS)
/// Hungarian (Base 14.6%) and Thai (Base 40%, Small 24%) as well, measured the same way on 2026-12-25 (Thai for when it's offered)
const BASE_POOR: &[&str] = &["es", "fr", "it", "ja", "pl", "uk", "zh", "ro", "bg", "cs", "sr", "hr", "lt", "kk", "hu", "th"];

/// Languages voice hears less reliably with either model (docs/notes/VOICE-LANGUAGES.md): offered, with a note that
/// typed chat works better. Lithuanian: 30% of its characters wrong with Base, 25% with Small; Thai (for when it's
/// offered): 40% and 24%.
pub const WEAK: &[&str] = &["lt", "th"];

/// The voice settings for this computer (the app's settings.json): what people talk in and
/// the speech model's size. One choice for Play voice and every server's voice here; a Linux
/// server gets it when voice is set up there.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Prefs {
    /// a language code, or "" / "auto": the app's language
    pub lang: String,
    /// the app's language as it last showed (the page tells it), for "auto"
    pub app_lang: String,
    /// "base" (or ""), or "small"
    pub size: String,
}

impl Prefs {
    /// The language Whisper is told (its code).
    pub fn lang(&self) -> &'static str {
        if self.lang.is_empty() || self.lang == "auto" {
            whisper_lang(&self.app_lang)
        } else {
            whisper_lang(&self.lang)
        }
    }
    pub fn size(&self) -> &'static str {
        if self.size == "small" { "small" } else { "base" }
    }
    pub fn speech(&self) -> &'static Speech {
        speech_for(self.lang(), self.size())
    }
    /// What a Linux server's setup is remembered by: a different one is out of date.
    pub fn key(&self) -> String {
        format!("{}:{}", self.lang(), self.size())
    }
}

pub fn prefs() -> Prefs {
    crate::app_api::load_settings().voice
}

/// An upgrade from 1.x (its settings had no voice choice yet; app_api.rs): 1.x's voice commands were
/// English only, so someone who used them (its English model is here, or a server had voice on) keeps
/// English instead of following the app's language, which would download another model and have
/// Whisper hear English callouts as another language. A new install stays on Automatic.
pub(crate) fn from_1_x(p: &mut Prefs) {
    if p.lang.is_empty() && used_in_1_x(dir().join(SPEECH[0].file).is_file(), &servers::load()) {
        p.lang = "en".into();
    }
}

fn used_in_1_x(english_model_here: bool, servers: &[Entry]) -> bool {
    english_model_here || servers.iter().any(|e| e.voice.enabled)
}

/// Small or base for this computer and language. Whisper gets a quarter of the threads
/// (threads()); Small hears a 1-3 s line in ~0.7 s with 8, ~0.9 s with 6, ~1.2 s with 4 and
/// ~2.1 s with 2 (Base: 0.25 / 0.4 / 0.7 s). So Small on 24+ threads, or from 16 for a language
/// Base is poor at, where the better words are worth a little more wait.
pub fn recommended(cores: usize, lang: &str) -> &'static str {
    if cores >= 24 || (cores >= 16 && BASE_POOR.contains(&lang)) {
        "small"
    } else {
        "base"
    }
}

fn cores() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4)
}

/// The language and model choice, for the voice settings on the page.
pub fn choice_json() -> Value {
    let p = prefs();
    let lang = p.lang();
    let n = cores();
    let rec = recommended(n, lang);
    let sizes: Vec<Value> = ["base", "small"]
        .iter()
        .map(|sz| {
            let m = speech_for(lang, sz);
            json!({
                "size": sz,
                "bytes": m.bytes,
                "downloaded": whole(&dir().join(m.file), m.bytes),
                "recommended": *sz == rec,
                // (below 16 threads Whisper gets 2 or 3: Small takes ~2 s a line)
                "slow": *sz == "small" && n < 16,
            })
        })
        .collect();
    json!({
        "lang": if p.lang.is_empty() { "auto" } else { p.lang.as_str() },
        "app_lang": p.app_lang,
        "effective": lang,
        "size": p.size(),
        "sizes": sizes,
        "cores": n,
        // (what the language list offers: the page lists only these of the app's languages)
        "langs": LANGS,
        // (the language heard is one voice hears less reliably: the page says typed chat works better)
        "weak": WEAK.contains(&lang),
    })
}

fn whole(path: &std::path::Path, bytes: u64) -> bool {
    std::fs::metadata(path).map(|m| m.len() == bytes).unwrap_or(false)
}

const OUT_LOG: &str = "loner-strike-voice.log";
/// ls-voice listens this far above its server's port, on 127.0.0.1 (27016 -> 27616)
const FEED_OFFSET: u16 = 600;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Settings {
    /// The bots hear what people say on voice
    pub enabled: bool,
    /// a Linux server: the language and model its voice was set up with (Prefs::key)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub applied: String,
}

/// The add-on's folder on this computer.
fn dir() -> PathBuf {
    crate::localdata::dir("voice")
}

/// The speech model for the current choice.
pub(crate) fn model() -> PathBuf {
    dir().join(prefs().speech().file)
}

/// What a Linux server's voice is set up with now: the language, the model, the order model.
fn applied_key() -> String {
    format!("{}{}", prefs().key(), if crate::orders::offered() { "+orders" } else { "" })
}

/// What a Linux server's voice service is set up from besides that: its unit's rev and the programs sent
/// (SC-5, 2.0 review: a new ls-voice or unit never reached servers set up before; UNIT_REV was written
/// into the unit but never compared). Kept after applied_key in the server's `voice.applied`, "|" between.
fn setup_key() -> String {
    let sha = |rel: &str| crate::botvoice::linux::shipped_sha(rel).map_or_else(|| "none".to_string(), |s| s[..12].to_string());
    format!("{UNIT_REV}|voice {}{}", sha(RES), if crate::orders::offered() { format!("|intent {}", sha(INTENT_RES)) } else { String::new() })
}

/// What a server set up now records
fn applied_full() -> String {
    format!("{}|{}", applied_key(), setup_key())
}

/// The language and model part of what a server was set up with (all of it, from before setup_key)
fn chosen_part(applied: &str) -> &str {
    applied.split('|').next().unwrap_or("")
}

/// A server set up with the language and model picked now, but from another unit or programs: set up
/// again by itself (one with another language picked since waits for its owner: the tab says so)
fn needs_setup_again(applied: &str, chosen: &str, full: &str) -> bool {
    !applied.is_empty() && chosen_part(applied) == chosen && applied != full
}

/// Before a Linux server starts (servers.rs, in the background, as bot voices do): its voice set up again
/// when this app sends another ls-voice, ls-intent or unit than the one it was set up with
pub fn after_update(id: &str) {
    let Some(e) = servers::get(id).filter(|e| e.remote.is_some() && e.voice.enabled) else { return };
    if !needs_setup_again(&e.voice.applied, &applied_key(), &applied_full()) {
        return;
    }
    let busy = with_setup(|m| {
        if m.get(id).is_some_and(|s| !s.done) {
            return true;
        }
        m.insert(id.into(), Setup { on: true, step: "connect".into(), ..Default::default() });
        false
    });
    if busy {
        return;
    }
    let id = id.to_string();
    std::thread::spawn(move || {
        // (debug builds find the programs in the repo too: shipped())
        let res = remote_apply(&e, true, &crate::botvoice::pack::res().unwrap_or_default());
        with_setup(|m| {
            if let Some(s) = m.get_mut(&id) {
                s.done = true;
                s.error = res.as_ref().err().cloned();
            }
        });
        match res {
            Ok(()) => {
                let _ = servers::edit(|l| {
                    if let Some(x) = l.iter_mut().find(|x| x.id == id && x.voice.enabled) {
                        x.voice.applied = applied_full();
                    }
                });
            }
            Err(why) => crate::diagnostics::log_error("voice", &format!("{id}: set up again after the update: {why}")),
        }
    });
}

/// What the current choice needs that isn't here yet: (url, sha256, what it is, where, bytes).
fn missing(p: &Prefs) -> Vec<(&'static str, &'static str, &'static str, PathBuf, u64)> {
    let m = p.speech();
    let mut v = Vec::new();
    if !whole(&dir().join(m.file), m.bytes) {
        v.push((m.url, m.sha, "the speech model", dir().join(m.file), m.bytes));
    }
    v
}

/// This speech model is downloaded, whole (features.rs: a size picked in setup's chooser).
pub fn speech_here(m: &Speech) -> bool {
    whole(&dir().join(m.file), m.bytes)
}

/// Installed: the models the current choice needs are here, whole.
pub fn installed() -> bool {
    missing(&prefs()).is_empty()
}

/// The download the page shows: what's still needed, or (installed) what the choice uses.
pub fn model_bytes() -> u64 {
    let p = prefs();
    let left: u64 = missing(&p).iter().map(|m| m.4).sum();
    if left > 0 {
        left + crate::orders::extra_bytes()
    } else {
        p.speech().bytes
    }
}

/// A helper program for this computer: next to the app (bundled like playit's agent), or the
/// repo's build in dev ("voice": ls-voice, "intent": ls-intent).
pub(crate) fn program(base: &str, crate_dir: &str) -> Option<PathBuf> {
    let name = if cfg!(windows) { format!("{base}.exe") } else { base.to_string() };
    let mut places = sys::bundled_places(&name);
    if cfg!(debug_assertions) {
        places.push(crate::setup::repo_root().join("app").join(crate_dir).join("target/release").join(&name));
    }
    places.into_iter().find(|p| p.is_file())
}

/// ls-voice built with Vulkan stopped before it was ready this session: the processor's build from then on
static VK_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whisper on the graphics card is worth trying here: Windows or Linux with Vulkan's loader (the card's
/// driver puts it there) and room on the card beside the game, live lines and the order model
/// (smartchat::runtime::speech_fits_card), unless that build already failed this session.
/// LONER_STRIKE_VOICE_CPU=1 keeps it on the processor (measuring).
fn card_wanted() -> bool {
    !cfg!(target_os = "macos")
        && !VK_FAILED.load(std::sync::atomic::Ordering::SeqCst)
        && std::env::var_os("LONER_STRIKE_VOICE_CPU").is_none()
        && crate::botvoice::live::card_here()
        && crate::features::gpu().is_some_and(|g| {
            !g.apple && crate::smartchat::runtime::speech_fits_card(g.vram, crate::botvoice::live::live_wanted(), crate::orders::card_bytes())
        })
}

/// Speech to text is installed and would run on the card here (what AI Conversation leaves room for)
pub(crate) fn speech_on_card() -> bool {
    installed() && hearing_program().is_some_and(|(_, c)| c)
}

/// The hearing program and whether it's the card's build: ls-voice-vk (Whisper on the graphics card,
/// a short line in a fraction of the processor's time and none of its threads) where it's wanted and
/// shipped, else ls-voice
pub(crate) fn hearing_program() -> Option<(PathBuf, bool)> {
    card_wanted()
        .then(|| program("ls-voice-vk", "voice-agent"))
        .flatten()
        .map(|p| (p, true))
        .or_else(|| program("ls-voice", "voice-agent").map(|p| (p, false)))
}

/// The card's build failed on the card (Whisper couldn't start there, or it crashed before it was
/// ready): the processor's from the next start on, until voice is turned off and on again
pub(crate) fn card_build_failed() {
    if !VK_FAILED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        crate::hostwatch::mark("ls-voice's graphics card build failed on the card: the processor's from now on");
    }
}

/// Voice turned on by a person (a server's, or Play voice): the card is tried again
pub(crate) fn card_retry() {
    VK_FAILED.store(false, std::sync::atomic::Ordering::SeqCst);
}

/// ls-voice's own exit code when Whisper couldn't start on the graphics card (app/voice-agent, hear())
pub(crate) const CARD_INIT_FAILED: i32 = 3;

/// How the card's build ended blames the card: it said Whisper couldn't start there (its own code), or,
/// `early` (before it was ready), it crashed. Never its normal ends: the server gone (0), a microphone or
/// start-up problem (1, 2). A server that crashes during its first map load ends ls-voice with 0, so it
/// no longer keeps Whisper off the card for the session (S-024).
pub(crate) fn card_fault(status: std::process::ExitStatus, early: bool) -> bool {
    if status.code() == Some(CARD_INIT_FAILED) {
        return true;
    }
    early && crashed(status)
}

/// A crash, not an ending: a fault signal on a Mac or Linux (not a kill), an NTSTATUS error code on
/// Windows (an access violation, abort's fast fail)
fn crashed(status: std::process::ExitStatus) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        // SIGILL, SIGABRT, SIGBUS, SIGFPE, SIGSEGV
        status.signal().is_some_and(|s| matches!(s, 4 | 6 | 7 | 8 | 11))
    }
    #[cfg(windows)]
    {
        status.code().is_some_and(|c| c as u32 >= 0xC000_0000)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = status;
        false
    }
}

/// The port it listens on for its server's voice.
pub fn feed_port(e: &Entry) -> u16 {
    e.port.saturating_add(FEED_OFFSET)
}

fn password_file(e: &Entry) -> PathBuf {
    crate::gamesecrets::path(&e.dir.join(&e.game).join("addons/amxmodx/data/gamemodes"), crate::gamesecrets::PANEL_RCON)
}

/// Whisper's threads on this computer: a quarter of its cores, 2 to 8 (the game and its server
/// share it; 2 on a big CPU made a short line take many seconds).
pub(crate) fn threads() -> usize {
    let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    (n / 4).clamp(2, 8)
}

fn args(e: &Entry) -> Vec<String> {
    vec![
        "--feed".into(),
        feed_port(e).to_string(),
        "--rcon-port".into(),
        e.port.to_string(),
        "--rcon-password-file".into(),
        password_file(e).to_string_lossy().into_owned(),
        "--model".into(),
        model().to_string_lossy().into_owned(),
        "--threads".into(),
        threads().to_string(),
        "--language".into(),
        prefs().lang().to_string(),
    ]
}

// ---- on a Linux server ---------------------------------------------------------------------

/// The program in the app's resources (its sha256 file beside it), and on the machine
const RES: &str = "linux/ls-voice/ls-voice";
const BIN: &str = "loner-strike/bin/ls-voice";
const INTENT_RES: &str = "linux/ls-intent/ls-intent";
const INTENT_BIN: &str = "loner-strike/bin/ls-intent";
/// The models on the machine, shared by its servers
const REMOTE_DIR: &str = "loner-strike/voice";
/// Raised whenever the unit's text changes: a server set up with another is set up again (after_update).
/// 7 (2.0): the order model small-3 and the languages it passed in (gm_orders_langs in orders-model.cfg).
/// 8: small-4 and its 24 languages
const UNIT_REV: &str = "loner-strike voice unit 8";

pub fn unit(id: &str) -> String {
    format!("lonerstrike-{id}-voice")
}

/// The order model's service there (orders.rs), set up with voice when it's switched on
fn orders_unit(id: &str) -> String {
    format!("lonerstrike-{id}-orders")
}

/// The order model listens this far above its server's port, on 127.0.0.1 (27016 -> 27816)
const ORDERS_OFFSET: u16 = 800;

fn orders_cfg(e: &Entry) -> String {
    format!("{}/{}/addons/amxmodx/data/gamemodes/orders-model.cfg", remote::server_dir(&e.id), e.game)
}

/// The order model on (its file, its service, and where it is for the game) or off. Voice works
/// without it: what goes wrong here is said, and the rest goes on.
fn orders_sh(e: &Entry, on: bool) -> String {
    let (u, cfg, server) = (orders_unit(&e.id), orders_cfg(e), remote::unit(&e.id));
    let off = format!("sudo -n systemctl disable --now {u} >/dev/null 2>&1 || true; sudo -n rm -f /etc/systemd/system/{u}.service\n@IN\n[ -f \"$HOME/{cfg}\" ] && echo 'gm_orders_model \"\"' > \"$HOME/{cfg}\" || true\n@OUT\n");
    if !on {
        return off;
    }
    format!(
        r#"I="$HOME/{dir}/{file}"
if [ "$(sha256sum "$I" 2>/dev/null | cut -c1-64)" != "{sha}" ]; then
  echo "@@STEP intent"
  rm -f "$I.part"; curl -fsSL --retry 3 -o "$I.part" "{url}" & CP=$!
  while kill -0 "$CP" 2>/dev/null; do echo "@@PCT $(( $(stat -c %s "$I.part" 2>/dev/null || echo 0) * 100 / {bytes} ))"; sleep 1; done
  wait "$CP" || true
  if [ "$(sha256sum "$I.part" 2>/dev/null | cut -c1-64)" = "{sha}" ]; then mv -f "$I.part" "$I"; else rm -f "$I.part"; fi
fi
if [ -f "$I" ]; then
sudo tee /etc/systemd/system/{u}.service >/dev/null <<EOF
[Unit]
Description=Loner-Strike order model {id}
After={server}.service
PartOf={server}.service

[Service]
User=$(whoami)
ExecStart=$HOME/{bin} --model $I --port {port} --threads 2 --gate {gate}
Restart=always
RestartSec=5
Nice=10
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=read-only
PrivateTmp=yes
PrivateDevices=yes
RestrictAddressFamilies=AF_INET AF_UNIX
IPAddressDeny=any
IPAddressAllow=localhost
CapabilityBoundingSet=
AmbientCapabilities=
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectControlGroups=yes
RestrictNamespaces=yes
RestrictSUIDSGID=yes
LockPersonality=yes
SystemCallArchitectures=native
SystemCallFilter=@system-service
UMask=077
TasksMax=64
MemoryMax=1200M

[Install]
WantedBy={server}.service
EOF
sudo systemctl daemon-reload
sudo systemctl enable {u} >/dev/null 2>&1
@IN
printf 'gm_orders_langs "{langs}"\ngm_orders_model "127.0.0.1:{port}"\n' > "$HOME/{cfg}"
@OUT
if systemctl is-active --quiet {server}; then sudo systemctl restart {u}; fi
else
{off}fi
"#,
        dir = REMOTE_DIR,
        file = crate::orders::SMALL.file,
        sha = crate::orders::SMALL.sha,
        url = crate::orders::SMALL.url,
        bytes = crate::orders::SMALL.bytes,
        gate = crate::orders::SMALL.gate,
        langs = crate::orders::SMALL.langs,
        id = e.id,
        bin = INTENT_BIN,
        port = e.port.saturating_add(ORDERS_OFFSET),
    )
}

/// The order model alone on a Linux server, for AI Conversation there without voice commands (matching
/// this computer, where either brings it: orders.rs): its program sent, its file, its service and
/// orders-model.cfg (`on`), or all of it off. Voice's own setup does the same when voice is on, so this
/// leaves the order model alone while voice is on. Its failures are said, and AI Conversation goes on
/// without it (orders go to the phrase matching).
pub(crate) fn orders_apply(e: &Entry, on: bool) -> Result<(), String> {
    let r = e.remote.as_ref().ok_or_else(|| crate::i18n::Msg::new("servers.serverComputer", "That server is on this computer.").en())?;
    if e.voice.enabled || (on && !crate::orders::offered()) {
        return Ok(());
    }
    if on {
        let (sha, bytes) = shipped(&crate::botvoice::pack::res().unwrap_or_default(), INTENT_RES)?;
        send_program(r, INTENT_BIN, &sha, &bytes)?;
    }
    let mut last = String::new();
    let code = remote::exec_script(r, &e.id, &orders_alone_sh(e, on), |l| {
        if let Some(why) = l.strip_prefix("@@FAIL ") {
            last = why.to_string();
        } else if !l.starts_with("@@") && !l.trim().is_empty() {
            last = l.trim().to_string();
        }
    })?;
    if code != 0 {
        return Err(format!("the order model on {}: {last}", e.id));
    }
    Ok(())
}

/// orders_apply's script: the sudo check, orders_sh, and the order model's file gone once no unit names it
fn orders_alone_sh(e: &Entry, on: bool) -> String {
    format!(
        "set -u\nfail() {{ echo \"@@FAIL $*\"; exit 3; }}\n[ \"$(id -u)\" = 0 ] && ! command -v sudo >/dev/null && sudo() {{ [ \"$1\" = -n ] && shift; \"$@\"; }}\n\
         sudo -n true 2>/dev/null || fail \"The user $(whoami) can't use sudo without a password, which this needs. Give it passwordless sudo, or connect as root.\"\n\
         mkdir -p \"$HOME/{REMOTE_DIR}\"\n{orders}sudo -n systemctl daemon-reload || true\n{prune}echo \"@@STEP orders\"\n",
        orders = orders_sh(e, on),
        prune = prune_sh(),
    )
}

/// After an app update, a server with AI Conversation on and voice off gets the order model when it
/// hasn't got this one (one whose AI Conversation was turned on before AI Conversation brought it there
/// never had it, and a new ls-intent or model reaches it here). In the background; voice's after_update
/// covers voice.
pub fn chatty_orders_after_update(id: &str) {
    let Some(e) = servers::get(id).filter(|e| e.remote.is_some() && e.chatty.enabled && !e.voice.enabled) else { return };
    if !crate::orders::offered() {
        return;
    }
    let Ok((sha, _)) = shipped(&crate::botvoice::pack::res().unwrap_or_default(), INTENT_RES) else { return };
    let check = orders_current_sh(&e, &sha);
    std::thread::spawn(move || {
        let Some(r) = e.remote.as_ref() else { return };
        if remote::exec_quick(r, &check).is_ok_and(|(_, o)| o.trim() == "current") {
            return;
        }
        if let Err(why) = orders_apply(&e, true) {
            crate::diagnostics::log_error("orders", &format!("{}: set up with AI Conversation after the update: {why}", e.id));
        }
    });
}

/// Says "current" when a server's order model unit names this model and ls-intent is this one
fn orders_current_sh(e: &Entry, intent_sha: &str) -> String {
    let u = orders_unit(&e.id);
    format!(
        "grep -qsF '{file}' /etc/systemd/system/{u}.service && [ \"$(sha256sum \"$HOME/{INTENT_BIN}\" 2>/dev/null | cut -c1-64)\" = '{intent_sha}' ] && echo current || echo stale",
        file = crate::orders::SMALL.file
    )
}

/// A Linux program as the app ships it, checked against its sha256 (sha256, bytes).
pub(crate) fn shipped(res: &std::path::Path, rel: &str) -> Result<(String, Vec<u8>), String> {
    let mut places = vec![res.join(rel)];
    if cfg!(debug_assertions) {
        places.push(crate::setup::repo_root().join("app/src-tauri/resources").join(rel));
    }
    let missing = || crate::i18n::Msg::new("voice.programMissing", "This copy of Loner-Strike doesn't include the voice program for Linux servers. Reinstalling the app should fix it; in a build from source, run scripts/build-voice-agent.sh.").en();
    let bin = places.into_iter().find(|p| crate::sys::shipped_here(p)).ok_or_else(missing)?;
    let bytes = crate::sys::read_shipped(&bin).ok_or_else(missing)?;
    let want = std::fs::read_to_string(PathBuf::from(format!("{}.sha256", bin.display()))).map_err(|_| missing())?;
    let want = want.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
    let have: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    if want.len() != 64 || want != have || !bytes.starts_with(b"\x7fELF\x02") {
        return Err(crate::i18n::Msg::new("voice.appsCopyVoiceProgram", "The app's copy of the voice program doesn't match its checksum. Reinstalling the app should fix it.").en().into());
    }
    Ok((have, bytes))
}

/// A program, sent beside the old one, checked there, renamed over it (only when it changed).
pub(crate) fn send_program(r: &RemoteInfo, bin: &str, sha: &str, bytes: &[u8]) -> Result<(), String> {
    let q = shell_quote(bin);
    let (_, out) = remote::exec(r, &format!("cd \"$HOME\" && mkdir -p loner-strike/bin && if [ -f {q} ]; then sha256sum {q} | cut -c1-64; else echo none; fi"))?;
    if out.trim() == sha {
        return Ok(());
    }
    let new = format!("{bin}.new");
    remote::write_file(r, &new, bytes)?;
    let n = shell_quote(&new);
    let (code, out) = remote::exec(r, &format!("cd \"$HOME\" && [ \"$(sha256sum {n} | cut -c1-64)\" = {} ] && chmod 755 {n} && mv -f {n} {q}", shell_quote(sha)))?;
    if code != 0 {
        return Err(crate::i18n::Msg::new("voice.theVoiceProgramDidntArrive", "The voice program didn't arrive whole on the server ({{details}}). Try again.").arg("details", &out.trim()).en());
    }
    Ok(())
}

/// The models (downloaded there, checked), and the service: on with the server, or off. `p`:
/// the language and model it hears with.
fn remote_sh(e: &Entry, on: bool, p: &Prefs, orders: bool) -> String {
    let u = unit(&e.id);
    if !on {
        return format!(
            "set -u\nfail() {{ echo \"@@FAIL $*\"; exit 3; }}\n[ \"$(id -u)\" = 0 ] && ! command -v sudo >/dev/null && sudo() {{ [ \"$1\" = -n ] && shift; \"$@\"; }}\n\
             sudo -n true 2>/dev/null || fail \"The user $(whoami) can't use sudo without a password, which this needs. Give it passwordless sudo, or connect as root.\"\n\
             sudo -n systemctl disable --now {u} >/dev/null 2>&1; sudo -n rm -f /etc/systemd/system/{u}.service; sudo -n systemctl daemon-reload\n\
             [ -e /etc/systemd/system/{u}.service ] && fail \"Its service couldn't be removed.\"\n\
             # (the models go when no server on the machine uses them)\n\
             ls /etc/systemd/system/lonerstrike-*-voice.service >/dev/null 2>&1 || rm -f \"$HOME/{REMOTE_DIR}/\"ggml-*.bin\n{orders_off}sudo -n systemctl daemon-reload || true\n{prune}echo \"@@STEP off\"\n",
            // (the order model stays while AI Conversation is on there: it reads typed orders too; the
            // order model's file goes by prune once no unit names it)
            orders_off = if e.chatty.enabled { String::new() } else { orders_sh(e, false) },
            prune = prune_sh(),
        );
    }
    let server = remote::unit(&e.id);
    let pw = format!("{}/{}/addons/amxmodx/data/gamemodes/{}", remote::server_dir(&e.id), e.game, crate::gamesecrets::PANEL_RCON);
    let m = p.speech();
    format!(
        r#"set -eu
fail() {{ echo "@@FAIL $*"; exit 3; }}
[ "$(id -u)" = 0 ] && ! command -v sudo >/dev/null && sudo() {{ [ "$1" = -n ] && shift; "$@"; }}
sudo -n true 2>/dev/null || fail "The user $(whoami) can't use sudo without a password, which this needs. Give it passwordless sudo, or connect as root."
grep -qw avx2 /proc/cpuinfo && grep -qw fma /proc/cpuinfo || fail "This machine's processor is too old for voice commands: they need AVX2."
M="$HOME/{model}"
mkdir -p "$(dirname "$M")"
if [ "$(sha256sum "$M" 2>/dev/null | cut -c1-64)" != "{sha}" ]; then
  echo "@@STEP model"
  # (in the background, so the app can show how far it got: @@PCT every second)
  rm -f "$M.part"; curl -fsSL --retry 3 -o "$M.part" "{url}" & CP=$!
  while kill -0 "$CP" 2>/dev/null; do echo "@@PCT $(( $(stat -c %s "$M.part" 2>/dev/null || echo 0) * 100 / {mbytes} ))"; sleep 1; done
  wait "$CP" || fail "Couldn't download the speech model."
  [ "$(sha256sum "$M.part" | cut -c1-64)" = "{sha}" ] || {{ rm -f "$M.part"; fail "The speech model didn't download whole."; }}
  mv -f "$M.part" "$M"
fi
@IN
install -d -m 755 "$HOME/{vdir}"
@OUT
{lsjail}{probe}{link_check}sudo tee /etc/systemd/system/{u}.service >/dev/null <<EOF
[Unit]
# {rev}
Description=Loner-Strike voice for the bots {id}
After={server}.service
PartOf={server}.service

[Service]
User=$(whoami)
# (fenced (lsjail): it writes only its requests folder and reads only this server's folder, its own
# model and program and the system's: a link the game puts in place of the password file leads to
# no other server's)
ExecStart=/usr/local/bin/lsjail --rw $HOME/{vdir} --reads --ro $HOME/{srv} --ro $HOME/{REMOTE_DIR} --ro $HOME/loner-strike/bin $HOME/{bin} --feed {feed} --rcon-port {port} --rcon-password-file $HOME/{pw} --model $M --threads 2 --language {lang}
Restart=always
RestartSec=5
Nice=10
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=read-only
# MCP: its requests to the game go through files there (gm_extras reads them), not RCON
ReadWritePaths=$HOME/{vdir}
PrivateTmp=yes
PrivateDevices=yes
RestrictAddressFamilies=AF_INET AF_UNIX
IPAddressDeny=any
IPAddressAllow=localhost
CapabilityBoundingSet=
AmbientCapabilities=
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectKernelLogs=yes
ProtectControlGroups=yes
ProtectClock=yes
RestrictNamespaces=yes
RestrictSUIDSGID=yes
RestrictRealtime=yes
LockPersonality=yes
SystemCallArchitectures=native
SystemCallFilter=@system-service
$LSF
UMask=077
TasksMax=64
MemoryMax=1536M

[Install]
WantedBy={server}.service
EOF
sudo systemctl daemon-reload
sudo systemctl enable {u} >/dev/null 2>&1
# (with the server running, now; otherwise it starts with it)
if systemctl is-active --quiet {server}; then sudo systemctl restart {u}; fi
{orders_sh}{prune}echo "@@STEP ready"
"#,
        model = format!("{REMOTE_DIR}/{}", m.file),
        sha = m.sha,
        url = m.url,
        lang = p.lang(),
        rev = UNIT_REV,
        id = e.id,
        bin = BIN,
        feed = feed_port(e),
        port = e.port,
        pw = pw,
        vdir = format!("{}/{}/addons/amxmodx/data/gamemodes/lsvoice", remote::server_dir(&e.id), e.game),
        srv = remote::server_dir(&e.id),
        lsjail = remote::lsjail_install_sh(),
        probe = remote::FENCE_PROBE_SH,
        link_check = remote::link_check_sh(&e.id, ""),
        mbytes = m.bytes,
        orders_sh = orders_sh(e, orders),
        prune = prune_sh(),
    )
}

/// The speech and order models no server's unit on the machine names any more (another language's or
/// size's), and 1.1's understanding model, which nothing uses since 2.0
fn prune_sh() -> String {
    format!("rm -f \"$HOME/{REMOTE_DIR}/{}\"\n{}", crate::orders::OLD_FILE, crate::downloads::prune_unnamed_sh(&format!("$HOME/{REMOTE_DIR}"), &["ggml-*.bin", "*.gguf"]))
}

/// What takes its service off the machine when the server is removed or rebuilt (in
/// remote::remove's command; the shared model stays while another server uses it).
pub fn remove_sh(id: &str) -> String {
    let (u, o) = (unit(id), orders_unit(id));
    format!("sudo systemctl disable --now {u} {o} >/dev/null 2>&1; sudo rm -f /etc/systemd/system/{u}.service /etc/systemd/system/{o}.service; ")
}

/// A Linux server's voice setup while it runs, for its AI & voice tab: the step ("connect",
/// "program", "model", "intent", "ready", "off") and how far the two downloads are together
/// (0..100). When it failed, why (until the next try). Kept apart from the SSH status check,
/// which would wait for the setup's connection.
#[derive(Clone, Default)]
struct Setup {
    on: bool,
    step: String,
    percent: Option<u8>,
    done: bool,
    error: Option<String>,
}

static SETUP: Mutex<Option<std::collections::HashMap<String, Setup>>> = Mutex::new(None);

fn with_setup<T>(f: impl FnOnce(&mut std::collections::HashMap<String, Setup>) -> T) -> T {
    let mut g = SETUP.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(Default::default))
}

fn set_step(id: &str, step: &str) {
    with_setup(|m| {
        if let Some(s) = m.get_mut(id) {
            s.step = step.to_string();
            s.percent = None;
        }
    });
}

/// One file's percent as the percent of both downloads (the speech model comes first, then the
/// order model when it's switched on).
fn overall_percent(step: &str, pct: u64, p: &Prefs, orders: bool) -> u8 {
    let (m, i) = (p.speech().bytes as f64, if orders { crate::orders::SMALL.bytes as f64 } else { 0.0 });
    let f = pct.min(100) as f64 / 100.0;
    let v = if step == "intent" { (m + f * i) / (m + i) } else { f * m / (m + i) };
    (v * 100.0).round().min(100.0) as u8
}

/// Voice on or off for a server on a Linux machine.
fn remote_apply(e: &Entry, on: bool, res: &std::path::Path) -> Result<(), String> {
    let p = prefs();
    let orders = crate::orders::offered();
    let r = e.remote.as_ref().ok_or_else(|| crate::i18n::Msg::new("servers.serverComputer", "That server is on this computer.").en())?;
    let id = e.id.clone();
    if on {
        set_step(&id, "program");
        let (sha, bytes) = shipped(res, RES)?;
        send_program(r, BIN, &sha, &bytes)?;
        if orders {
            let (sha, bytes) = shipped(res, INTENT_RES)?;
            send_program(r, INTENT_BIN, &sha, &bytes)?;
        }
    }
    let (mut last, mut said) = (String::new(), String::new());
    let code = remote::exec_script(r, &e.id, &remote_sh(e, on, &p, orders), |l| {
        said.push_str(l);
        said.push('\n');
        if let Some(why) = l.strip_prefix("@@FAIL ") {
            last = why.to_string();
        } else if let Some(step) = l.strip_prefix("@@STEP ") {
            set_step(&id, step.trim());
        } else if let Some(pct) = l.strip_prefix("@@PCT ").and_then(|v| v.trim().parse::<u64>().ok()) {
            with_setup(|m| {
                if let Some(s) = m.get_mut(&id) {
                    s.percent = Some(overall_percent(&s.step, pct, &p, orders));
                }
            });
        } else if !l.starts_with("@@") && !l.trim().is_empty() {
            last = l.trim().to_string();
        }
    })?;
    if code != 0 {
        // (a folder of the owner's linked where its fence won't follow: its unit stays as it was, and
        // which link is said: 2.0 review R-014)
        if let Some(why) = remote::moved_refusal(&said, remote::moved_then_again()) {
            return Err(why);
        }
        return Err(if on {
            crate::i18n::Msg::new("voice.setUpFailed", "Couldn't set up voice on the server ({{reason}}). Try again; if it keeps failing, check the server's Security and health panel.").arg("reason", &last).en()
        } else {
            crate::i18n::Msg::new("voice.turnOffFailed", "Couldn't turn off voice on the server ({{reason}}). Try again; if it keeps failing, check the server's Security and health panel.").arg("reason", &last).en()
        });
    }
    Ok(())
}

/// On a Linux server: running, and the last lines it wrote.
fn remote_state(e: &Entry) -> (bool, Vec<String>) {
    let Some(r) = &e.remote else { return (false, vec![]) };
    let u = unit(&e.id);
    let cmd = format!("systemctl is-active {u} 2>/dev/null; sudo -n journalctl -u {u} -n 12 --no-pager -o cat 2>/dev/null");
    match remote::exec_quick(r, &cmd) {
        Ok((_, out)) => {
            let mut lines = out.lines();
            let running = lines.next().map(|l| l.trim() == "active").unwrap_or(false);
            (running, lines.map(|l| l.trim_start_matches("ls-voice: ").to_string()).filter(|l| !l.is_empty()).collect())
        }
        Err(_) => (false, vec![]),
    }
}

// ---- running beside a server on this computer ---------------------------------------------

struct Proc {
    child: Child,
    /// the card's build, and when it started (one that stops early falls back to the processor's)
    card: bool,
    started: Instant,
    /// its output's log (for the helpers' log when it ends by itself)
    log: Option<PathBuf>,
}

#[derive(Default)]
struct Runs {
    procs: HashMap<String, Proc>,
    errors: HashMap<String, String>,
    /// servers whose voice is waiting for them to answer: one waiter each, which carries on
    /// only while its number is still the one here (turned off and on again meanwhile, the
    /// newer waiter has it)
    pending: HashMap<String, u64>,
    /// the last waiter's number
    waiters: u64,
    /// when each server's ls-voice ended by itself (the last 10 minutes): it's started again, up to RESTARTS_MAX
    deaths: HashMap<String, Vec<Instant>>,
    /// servers whose ls-voice ended by itself and is to be started again (watch() does it)
    restart: std::collections::HashSet<String>,
}

/// How often a server's ls-voice that ends by itself (a card driver that lost the device, an out-of-memory
/// kill) is started again within 10 minutes before it's left for a person to turn off and on
const RESTARTS_MAX: usize = 3;

impl Runs {
    /// A new waiter for a server's voice, unless it's running or already waited for.
    fn claim(&mut self, id: &str) -> Option<u64> {
        if alive(self, id) || self.pending.contains_key(id) {
            return None;
        }
        self.waiters += 1;
        self.pending.insert(id.into(), self.waiters);
        Some(self.waiters)
    }

    /// Whether this waiter is still the one for the server.
    fn owns(&self, id: &str, waiter: u64) -> bool {
        self.pending.get(id) == Some(&waiter)
    }

    /// The waiter is done: whether it was still the one (only then is its place cleared).
    fn release(&mut self, id: &str, waiter: u64) -> bool {
        let mine = self.owns(id, waiter);
        if mine {
            self.pending.remove(id);
        }
        mine
    }
}

static RUNS: Mutex<Option<Runs>> = Mutex::new(None);

fn with_runs<T>(f: impl FnOnce(&mut Runs) -> T) -> T {
    let mut r = RUNS.lock().unwrap();
    f(r.get_or_insert_with(Runs::default))
}

fn alive(r: &mut Runs, id: &str) -> bool {
    match r.procs.get_mut(id) {
        Some(p) => match p.child.try_wait() {
            Ok(None) => true,
            Ok(Some(status)) => {
                ended(r, id, Instant::now(), Some(status));
                false
            }
            Err(_) => {
                ended(r, id, Instant::now(), None);
                false
            }
        },
        None => false,
    }
}

/// A server's ls-voice ended by itself (`status`, when it could be read): started again by watch() (the
/// card's build that said Whisper couldn't start on the card, or crashed within a minute: the processor's
/// next), up to RESTARTS_MAX in 10 minutes; after that it waits for a person to turn it off and on.
/// Meanwhile the server hears no voice and its bots take typed orders.
fn ended(r: &mut Runs, id: &str, now: Instant, status: Option<std::process::ExitStatus>) {
    if let Some(p) = r.procs.remove(id) {
        sys::untie(p.child.id());
        crate::diagnostics::log_helper("ls-voice", &format!("a server's voice ({id}) ended by itself ({})", crate::smartchat::runtime::exit_text(status.and_then(|s| s.code()))), &p.log.as_deref().map(|d| crate::orders::log_tail(d, 20)).unwrap_or_default());
        if p.card && status.is_some_and(|s| card_fault(s, now.duration_since(p.started) < Duration::from_secs(60))) {
            card_build_failed();
        }
    }
    let deaths = r.deaths.entry(id.into()).or_default();
    deaths.retain(|t| now.duration_since(*t) < Duration::from_secs(600));
    if deaths.len() < RESTARTS_MAX {
        deaths.push(now);
        r.restart.insert(id.into());
        r.errors.insert(id.into(), crate::i18n::Msg::new("voice.stoppedRestarting", "Voice stopped by itself and is starting again.").en());
    } else {
        r.restart.remove(id);
        r.errors.insert(id.into(), crate::i18n::Msg::new("voice.stoppedForGood", "Voice stopped by itself. Its log below may say why. Turn it off and on again to restart it.").en());
    }
}

/// Keeps the voice of the servers on this computer running: one that ended by itself is noticed (every
/// 5 s, whether or not anyone looks at its page) and started again.
pub fn watch() {
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_secs(5));
        let here: Vec<Entry> = servers::load().into_iter().filter(|e| e.remote.is_none() && e.voice.enabled).collect();
        let due: Vec<Entry> = with_runs(|r| {
            for e in &here {
                alive(r, &e.id);
            }
            // (turned off, or its server stopped: nothing to start again)
            r.restart.retain(|id| here.iter().any(|e| e.id == *id && servers::running(id)));
            here.iter().filter(|e| r.restart.contains(&e.id) && !r.pending.contains_key(&e.id)).cloned().collect()
        });
        for e in due {
            // (at a quiet moment in its game: not mid-fight, or once it has waited QUIET_WAIT_MAX)
            let died = with_runs(|r| r.deaths.get(&e.id).and_then(|d| d.last().copied()));
            let game = servers::game_for(&e.id, || None);
            if died.is_some_and(|at| !crate::hostwatch::may_restart(at, game.is_some(), || game.iter().all(|g| crate::hostwatch::quiet(&[(e.id.clone(), g.clone())])))) {
                continue;
            }
            with_runs(|r| r.restart.remove(&e.id));
            crate::hostwatch::mark("ls-voice ended by itself: started again");
            if let Err(err) = start(&e) {
                with_runs(|r| r.errors.insert(e.id.clone(), err));
            }
        }
    });
}

/// Called when a server on this computer has just been started: voice follows once it's up.
pub fn server_started(e: &Entry) {
    if e.voice.enabled && e.remote.is_none() {
        // (nobody's there to be told: the Voice tab shows it)
        if let Err(err) = start(e) {
            with_runs(|r| r.errors.insert(e.id.clone(), err));
        }
    }
}

/// Speech-to-text needs AVX2 and FMA (Intel from 2013, AMD from 2015): an older processor
/// would crash it, so it's said plainly instead.
pub fn cpu_too_old() -> Option<String> {
    #[cfg(target_arch = "x86_64")]
    if !(std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma")) {
        return Some(crate::i18n::Msg::new("voice.processorTooOldForVoice", "This computer's processor is too old for voice commands: they need AVX2, which Intel processors have from 2013 and AMD from 2015.").en());
    }
    None
}

/// Starts ls-voice for a server on this computer, once the server answers.
pub fn start(e: &Entry) -> Result<(), String> {
    if e.remote.is_some() {
        return Err(crate::i18n::Msg::new("voice.voiceOnALinuxServer", "Voice on a Linux server is set up from its page.").en().into());
    }
    if !installed() {
        return Err(crate::i18n::Msg::new("voice.installBotVoiceCommandsFirst", "Install bot voice commands first, from this tab.").en().into());
    }
    let (exe, card) = hearing_program().ok_or_else(|| crate::i18n::Msg::new("voice.voiceProgramMissingApp", "The voice program is missing from the app. An antivirus may have removed it: allow Loner-Strike's folder in it, then reinstall Loner-Strike.").en(),
    )?;
    if let Some(why) = cpu_too_old() {
        return Err(why.into());
    }
    let id = e.id.clone();
    // (already running, or already waiting for its server)
    let Some(waiter) = with_runs(|r| r.claim(&id)) else { return Ok(()) };
    std::thread::spawn(move || {
        // (its server first: it needs the console to tell the server where to send voice)
        let mut up = false;
        for _ in 0..90 {
            if servers::get(&id).and_then(|e| e.rcon()).map(|r| r.send("status").is_ok()).unwrap_or(false) {
                up = true;
                break;
            }
            if !servers::running(&id) || !with_runs(|r| r.owns(&id, waiter)) {
                with_runs(|r| r.release(&id, waiter));
                return;
            }
            std::thread::sleep(Duration::from_secs(2));
        }
        let entry = servers::get(&id);
        let log_path = entry.as_ref().map(|e| e.dir.join(OUT_LOG)).unwrap_or_default();
        let result = match (up, entry) {
            (false, _) => Err(crate::i18n::Msg::new("voice.serverDidntComeVoice", "The server didn't come up, so voice wasn't started.").en()),
            (true, None) => Err(crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en()),
            // (turned off, or off and on again, while it waited: not this one's to start)
            (true, Some(_)) if !with_runs(|r| r.owns(&id, waiter)) => return,
            (true, Some(e)) => spawn(&e, &exe),
        };
        // (stopped while it waited, or the server's gone again: the new one isn't wanted)
        let wanted = servers::running(&id);
        let extra = with_runs(|r| {
            let still = r.release(&id, waiter) && wanted;
            match result {
                // (not tied to the app, like its server: one kept running when the app quits keeps
                // its voice; a leftover ends itself once its server is gone, or at the next start)
                Ok(child) if still => {
                    r.errors.remove(&id);
                    r.procs.insert(id.clone(), Proc { child, card, started: Instant::now(), log: Some(log_path) });
                    None
                }
                Ok(child) => Some(child),
                Err(err) => {
                    if still {
                        r.errors.insert(id.clone(), err);
                    }
                    None
                }
            }
        });
        if let Some(child) = extra {
            sys::stop_child(child, Duration::from_secs(2));
        }
    });
    Ok(())
}

fn spawn(e: &Entry, exe: &PathBuf) -> Result<Child, String> {
    let port = feed_port(e);
    // (only one from an earlier session: never the one this app is running for it)
    if !with_runs(|r| alive(r, &e.id)) {
        end_leftover(e);
    }
    if std::net::UdpSocket::bind(("127.0.0.1", port)).is_err() {
        return Err(crate::i18n::Msg::new("voice.portComputerUseAnother", "Port {{port}} on this computer is in use by another program, so voice couldn't start.").arg("port", &port).en());
    }
    let log = std::fs::File::create(e.dir.join(OUT_LOG)).map_err(|err| err.to_string())?;
    let mut cmd = sys::command(exe);
    sys::helper_priority(&mut cmd);
    cmd.args(args(e))
        .current_dir(&e.dir)
        .stdin(Stdio::null())
        .stdout(log.try_clone().map_err(|err| err.to_string())?)
        .stderr(log)
        .spawn()
        .map_err(|err| crate::i18n::Msg::new("voice.voiceDidntStartTryTurning", "Voice didn't start ({{reason}}). Try turning it off and on again, or Remove and install it again.").arg("reason", &err).en())
        .inspect(|child| {
            let _ = std::fs::write(pid_file(e), child.id().to_string());
        })
}

fn pid_file(e: &Entry) -> PathBuf {
    e.dir.join("loner-strike-voice.pid")
}

/// Ends this server's ls-voice from an earlier session the app lost track of (it crashed, or
/// the server was kept running when it quit), so the new one can have the feed port: only
/// when that pid is still an ls-voice.
fn end_leftover(e: &Entry) {
    let file = pid_file(e);
    let Ok(text) = std::fs::read_to_string(&file) else { return };
    let _ = std::fs::remove_file(&file);
    #[cfg(unix)]
    if let Ok(pid) = text.trim().parse::<i32>() {
        let mut c = sys::command("ps");
        c.args(["-p", &pid.to_string(), "-o", "command="]);
        if let Some((_, out, _)) = sys::run_output(c, Duration::from_secs(3)) {
            if out.contains("ls-voice") {
                unsafe { libc::kill(pid, libc::SIGKILL) };
                std::thread::sleep(Duration::from_millis(300));
            }
        }
    }
    #[cfg(windows)]
    if let Ok(pid) = text.trim().parse::<u32>() {
        let mut c = sys::command("tasklist");
        c.args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"]);
        if let Some((_, out, _)) = sys::run_output(c, Duration::from_secs(3)) {
            if out.to_lowercase().contains("ls-voice") {
                let mut k = sys::command("taskkill");
                k.args(["/PID", &pid.to_string(), "/T", "/F"]);
                let _ = sys::run_output(k, Duration::from_secs(5));
                std::thread::sleep(Duration::from_millis(300));
            }
        }
    }
}

/// Stops ls-voice for a server (the server stops sending voice when it's gone: nothing listens).
pub fn stop(e: &Entry) {
    if e.remote.is_some() {
        return;
    }
    // (one from an earlier session the app lost track of, too)
    end_leftover(e);
    let child = with_runs(|r| {
        r.errors.remove(&e.id);
        r.pending.remove(&e.id);
        r.restart.remove(&e.id);
        r.deaths.remove(&e.id);
        r.procs.remove(&e.id).map(|p| p.child)
    });
    // the engine stops sending voice: through gm_extras' file channel, not RCON (its password would
    // land in the console log)
    let dir = e.dir.join(&e.game).join("addons/amxmodx/data/gamemodes/lsvoice");
    if dir.is_dir() {
        let _ = std::fs::write(dir.join("stop.tmp"), "feed 0\n").and_then(|_| std::fs::rename(dir.join("stop.tmp"), dir.join("stop.cmd")));
    }
    if let Some(child) = child {
        sys::stop_child(child, Duration::from_secs(2));
    }
}

/// The last lines it wrote (what it heard and what went to the bots), newest last.
fn log_tail(e: &Entry) -> Vec<String> {
    let text = std::fs::read_to_string(e.dir.join(OUT_LOG)).unwrap_or_default();
    let lines: Vec<String> = text.lines().map(|l| l.trim_start_matches("ls-voice: ").to_string()).collect();
    lines[lines.len().saturating_sub(12)..].to_vec()
}

fn status(e: &Entry) -> Value {
    let (mut running, mut error) = with_runs(|r| (alive(r, &e.id), r.errors.get(&e.id).cloned()));
    if e.remote.is_none() && error.is_none() {
        error = cpu_too_old();
    }
    // (a failed install, until the next try)
    if e.remote.is_none() && error.is_none() && !installed() {
        error = INSTALL_ERROR.lock().unwrap().clone();
    }
    let mut log = if e.remote.is_none() { log_tail(e) } else { vec![] };
    // a Linux server being set up: its step, without asking the machine (the setup holds its connection)
    let setup = with_setup(|m| match m.get(&e.id) {
        Some(s) if !s.done => json!({"on": s.on, "step": s.step, "percent": s.percent}),
        _ => Value::Null,
    });
    let setup_failed = with_setup(|m| m.get(&e.id).and_then(|s| s.error.clone()));
    if e.remote.is_some() && e.voice.enabled && setup.is_null() {
        (running, log) = remote_state(e);
    }
    json!({
        // (a Linux server's model goes on the machine itself: nothing to install here)
        "installed": e.remote.is_some() || installed(),
        "remote": e.remote.is_some(),
        "installing": INSTALLING.lock().unwrap().is_some(),
        "progress": *PROGRESS.lock().unwrap(),
        "model_bytes": if e.remote.is_some() { prefs().speech().bytes + if crate::orders::offered() { crate::orders::SMALL.bytes } else { 0 } } else { model_bytes() },
        "enabled": e.voice.enabled,
        // (a Linux server set up with another language or model than the one picked now)
        "outdated": e.remote.is_some() && e.voice.enabled && chosen_part(&e.voice.applied) != applied_key(),
        "choice": choice_json(),
        "supported": true,
        "running": running,
        "error": error,
        "log": log,
        "setup": setup,
        // (an object, so its "error" gets its translation key like any reply's)
        "setup_failed": setup_failed.map(|why| json!({"error": why})),
        // servers that turn on when the install on this computer is done
        "turn_on": TURN_ON.lock().unwrap_or_else(|e| e.into_inner()).clone(),
    })
}

// ---- installing and removing --------------------------------------------------------------

static INSTALLING: Mutex<Option<Instant>> = Mutex::new(None);
/// Why the last install stopped (shown until the next try)
static INSTALL_ERROR: Mutex<Option<String>> = Mutex::new(None);
/// How far the download is (0..1), for the page
static PROGRESS: Mutex<f64> = Mutex::new(0.0);
/// Servers on this computer whose switch was turned on before voice was installed: turned on
/// (and started, if running) once the install is done
static TURN_ON: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Starts the install in the background and returns at once (the page follows it in the
/// status), so a phone whose screen locks part way doesn't report a failure that isn't one.
/// `turn_on`: a server on this computer switched on when it's done (asked again while it's
/// installing, it's only added to those).
pub(crate) fn start_install(turn_on: Option<String>) -> Result<(), String> {
    if let Some(why) = cpu_too_old() {
        return Err(why.into());
    }
    let add = |t: Option<String>| {
        let mut l = TURN_ON.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(t) = t.filter(|t| !l.contains(t)) {
            l.push(t);
        }
    };
    {
        let mut busy = INSTALLING.lock().unwrap();
        if busy.is_some() {
            if turn_on.is_some() {
                add(turn_on);
                return Ok(());
            }
            return Err(crate::i18n::Msg::new("voice.itsBeingInstalledAlready", "It's being installed already.").en().into());
        }
        *busy = Some(Instant::now());
    }
    // (kept until it's here: started again while the app is open if it doesn't finish, downloads.rs)
    crate::downloads::want("speech", turn_on.as_slice());
    add(turn_on);
    *INSTALL_ERROR.lock().unwrap() = None;
    *PROGRESS.lock().unwrap() = 0.0;
    std::thread::spawn(|| {
        let r = std::panic::catch_unwind(install).unwrap_or_else(|_| Err(crate::i18n::Msg::new("voice.somethingWentWrongInstalling", "Something went wrong installing it. Try again.").en().into()));
        let ok = r.is_ok();
        *INSTALL_ERROR.lock().unwrap() = r.err();
        let mut waiting = std::mem::take(&mut *TURN_ON.lock().unwrap_or_else(|e| e.into_inner()));
        if ok {
            // (and what the wanted list says to switch on, from an earlier run)
            for w in crate::app_api::load_settings().downloads_wanted.iter().filter(|w| w.key == "speech") {
                waiting.extend(w.turn_on.iter().filter(|t| !waiting.contains(t)).cloned().collect::<Vec<_>>());
            }
            crate::downloads::done("speech");
            // Play voice picked in setup's chooser: on, as push to talk on the game's voice key
            if waiting.iter().any(|t| t == "play") {
                crate::playvoice::turn_on_after_download();
            }
        }
        // (a new language or model: the servers already hearing switch to it)
        if ok {
            restart_local(&waiting);
        }
        if ok && !waiting.is_empty() {
            let _ = servers::edit(|l| {
                for x in l.iter_mut().filter(|x| x.remote.is_none() && waiting.contains(&x.id)) {
                    x.voice.enabled = true;
                }
            });
            for e in servers::load().into_iter().filter(|e| e.remote.is_none() && waiting.contains(&e.id) && servers::running(&e.id)) {
                let _ = start(&e);
            }
        }
        *INSTALLING.lock().unwrap() = None;
    });
    Ok(())
}

/// The download itself (start_install has marked it as going).
fn install() -> Result<(), String> {
    let result = (|| {
        std::fs::create_dir_all(dir()).map_err(|err| crate::i18n::Msg::new("voice.couldntMakeFolderModels", "Couldn't make a folder for the models ({{reason}}). Check there's free disk space and try again.").arg("reason", &err).en())?;
        let need = missing(&prefs());
        let along = crate::orders::extra_bytes() as f64;
        let whole = need.iter().map(|m| m.4).sum::<u64>().max(1) as f64 + along;
        let mut from = 0.0;
        for (url, sha, what, to, bytes) in need {
            let share = bytes as f64 / whole;
            // (straight to where it's used: resumable and pausable, in the download icon's panel)
            crate::smartchat::runtime::download(url, sha, &to, what, &|n| *PROGRESS.lock().unwrap() = from + share * (n as f64 / bytes.max(1) as f64))?;
            from += share;
        }
        // (the order model comes along: voice works without it)
        crate::orders::fetch_along(&|n| *PROGRESS.lock().unwrap() = from + n as f64 / whole);
        Ok(())
    })();
    result
}

/// Installing now, how far (0..1), and why the last install stopped (Play voice's page).
pub(crate) fn install_state() -> (bool, f64, Option<String>) {
    (INSTALLING.lock().unwrap().is_some(), *PROGRESS.lock().unwrap(), INSTALL_ERROR.lock().unwrap().clone())
}

/// Removes the add-on: voice off on every server (stopped where it runs), the model deleted.
fn uninstall() -> Result<(), String> {
    crate::downloads::done("speech");
    // (Play voice too: it holds the model open on Windows)
    crate::playvoice::stop_all();
    // (every server on this computer: a leftover holds the model files open on Windows)
    for e in servers::load().into_iter().filter(|e| e.remote.is_none()) {
        stop(&e);
    }
    servers::edit(|l| {
        for x in l.iter_mut().filter(|x| x.remote.is_none()) {
            x.voice.enabled = false;
        }
    })?;
    let gone = std::fs::remove_dir_all(dir());
    crate::orders::drop_if_unused();
    match gone {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(crate::i18n::Msg::new("voice.couldntDeleteTheModelsStop", "Couldn't delete the models ({{reason}}). Stop any server using voice and try again.").arg("reason", &err).en()),
    }
}

/// Voice on the servers on this computer that are hearing now starts again with the current
/// language and model (`except`: ones about to be started anyway).
fn restart_local(except: &[String]) {
    for e in servers::load().into_iter().filter(|e| e.remote.is_none() && e.voice.enabled && servers::running(&e.id) && !except.contains(&e.id)) {
        stop(&e);
        if let Err(err) = start(&e) {
            with_runs(|r| r.errors.insert(e.id.clone(), err));
        }
    }
}

/// Something on this computer uses voice: Play voice, or a server here with it on.
fn in_use() -> bool {
    crate::playvoice::is_on() || servers::load().iter().any(|e| e.remote.is_none() && e.voice.enabled)
}

/// A change to the language or model: saved, and what it needs downloaded when voice is in
/// use or was installed (otherwise it waits for voice to be turned on), the servers hearing
/// now switched over (Play voice follows by itself: its command line changes).
///
/// Only the app's language changing (the page tells it as it shows) never downloads anything: on
/// Automatic the new language's model is used once it's here, and the page offers it meanwhile.
fn set_prefs(f: impl FnOnce(&mut Prefs)) -> Result<Value, String> {
    let before = prefs();
    let was = installed();
    let after = crate::app_api::edit_settings(|s| f(&mut s.voice)).voice;
    match after_change(&before, &after, was, installed(), in_use()) {
        Change::Install => {
            if INSTALLING.lock().unwrap().is_none() {
                start_install(None)?;
            }
        }
        Change::Restart => restart_local(&[]),
        Change::Nothing => {}
    }
    Ok(choice_json())
}

#[derive(Debug, PartialEq)]
enum Change {
    /// download what the new choice needs
    Install,
    /// the servers hearing now switch to it
    Restart,
    Nothing,
}

/// What a change of the voice choice does (`was`: installed before, `now`: installed after, `used`:
/// Play voice or a server here uses voice).
fn after_change(before: &Prefs, after: &Prefs, was: bool, now: bool, used: bool) -> Change {
    if after.key() == before.key() {
        return Change::Nothing;
    }
    let picked = after.lang != before.lang || after.size != before.size;
    if now {
        Change::Restart
    } else if picked && (was || used) {
        Change::Install
    } else {
        Change::Nothing
    }
}

#[derive(Deserialize, Default)]
struct PrefsReq {
    #[serde(default)]
    lang: Option<String>,
    #[serde(default)]
    size: Option<String>,
    /// the language the app shows (the page says it when it changes)
    #[serde(default)]
    app_lang: Option<String>,
}

async fn api_prefs_get() -> (StatusCode, Json<Value>) {
    blocking(|| Ok(choice_json())).await
}

/// The language and model (the owner: the computer or their phone; only the computer's own
/// page says the app's language).
async fn api_prefs(headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, Json(req): Json<PrefsReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) || (req.app_lang.is_some() && on.is_none()) {
        return forbidden();
    }
    blocking(move || {
        if let Some(l) = &req.lang {
            if l != "auto" && !known_lang(l) {
                return Err(crate::i18n::Msg::new("voice.unknownLanguage", "Voice commands don't know that language.").en());
            }
        }
        if let Some(sz) = &req.size {
            if sz != "base" && sz != "small" {
                return Err(crate::i18n::Msg::new("community.unknownAction", "Unknown action.").en());
            }
        }
        set_prefs(|p| {
            if let Some(l) = req.lang {
                p.lang = if l == "auto" { String::new() } else { l };
            }
            if let Some(sz) = req.size {
                p.size = sz;
            }
            if let Some(a) = req.app_lang {
                p.app_lang = a.chars().take(16).collect();
            }
        })
    })
    .await
}

// ---- the page ------------------------------------------------------------------------------

fn forbidden() -> (StatusCode, Json<Value>) {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

async fn blocking(f: impl FnOnce() -> Result<Value, String> + Send + 'static) -> (StatusCode, Json<Value>) {
    match tokio::task::spawn_blocking(f).await {
        Ok(Ok(v)) => (StatusCode::OK, Json(v)),
        Ok(Err(e)) => (StatusCode::OK, Json(json!({"error": e}))),
        Err(_) => (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en()}))),
    }
}

fn entry(id: &str) -> Result<Entry, String> {
    servers::get(id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())
}

async fn api_status(UrlPath(id): UrlPath<String>) -> (StatusCode, Json<Value>) {
    blocking(move || entry(&id).map(|e| status(&e))).await
}

#[derive(Deserialize)]
struct SaveReq {
    enabled: bool,
}

/// Voice on or off for a server (the owner: the computer or their phone).
async fn api_save(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, Json(req): Json<SaveReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) {
        return forbidden();
    }
    let st = st.clone();
    blocking(move || {
        let e = entry(&id)?;
        if e.remote.is_some() {
            // (the machine first: if it can't be reached nothing changes, and trying again works)
            let busy = with_setup(|m| {
                if m.get(&id).is_some_and(|s| !s.done) {
                    return true;
                }
                m.insert(id.clone(), Setup { on: req.enabled, step: "connect".into(), ..Default::default() });
                false
            });
            if busy {
                return Err(crate::i18n::Msg::new("voice.stillSettingUp", "Voice is still being set up on the server. Wait for that to finish.").en());
            }
            let res = crate::setup_api::resources_for(&st).and_then(|res| remote_apply(&e, req.enabled, &res));
            with_setup(|m| {
                if let Some(s) = m.get_mut(&id) {
                    s.done = true;
                    s.error = res.as_ref().err().cloned();
                }
            });
            res?;
            servers::edit(|l| {
                if let Some(x) = l.iter_mut().find(|x| x.id == id) {
                    x.voice.enabled = req.enabled;
                    x.voice.applied = if req.enabled { applied_full() } else { String::new() };
                }
            })?;
            return Ok(status(&entry(&id)?));
        }
        if req.enabled && !installed() {
            return Err(crate::i18n::Msg::new("voice.installBotVoiceCommandsFirst", "Install bot voice commands first, from this tab.").en().into());
        }
        servers::edit(|l| {
            if let Some(x) = l.iter_mut().find(|x| x.id == id) {
                x.voice.enabled = req.enabled;
            }
        })?;
        let e = entry(&id)?;
        if req.enabled {
            card_retry();
        }
        if req.enabled && servers::running(&id) {
            start(&e)?;
        } else if !req.enabled {
            stop(&e);
        }
        Ok(status(&e))
    })
    .await
}

/// Install (started in the background) or remove the add-on on this computer: installing
/// from the owner's phone too, removing only at the computer.
#[derive(Deserialize, Default)]
struct AddonReq {
    /// install: a server on this computer to switch on when it's done
    #[serde(default)]
    turn_on: Option<String>,
}

async fn api_addon(UrlPath(action): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, body: axum::body::Bytes) -> (StatusCode, Json<Value>) {
    // (an empty body, as older pages send, is no server to switch on)
    let req: AddonReq = serde_json::from_slice(&body).unwrap_or_default();
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) || (on.is_none() && action != "install") {
        return forbidden();
    }
    blocking(move || {
        match action.as_str() {
            "install" => {
                if let Some(t) = req.turn_on.as_deref() {
                    if !servers::load().iter().any(|e| e.id == t && e.remote.is_none()) {
                        return Err(crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en());
                    }
                }
                start_install(req.turn_on)?
            }
            "uninstall" => uninstall()?,
            _ => return Err(crate::i18n::Msg::new("community.unknownAction", "Unknown action.").en().into()),
        }
        Ok(json!({"ok": true, "installed": installed()}))
    })
    .await
}

/// Tests: as if an install were going (so a request to install stops before downloading).
#[cfg(test)]
pub(crate) fn pretend_installing(on: bool) {
    *INSTALLING.lock().unwrap() = on.then(Instant::now);
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/servers/:id/voice", route_get(api_status).post(api_save))
        .route("/api/voice/prefs", route_get(api_prefs_get).post(api_prefs))
        .route("/api/voice/:action", post(api_addon))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SC-5: a server's voice set up from another unit or ls-voice is set up again at its next start; one
    /// with another language picked since waits for its owner (the tab says it's outdated)
    #[test]
    fn a_new_program_or_unit_sets_voice_up_again() {
        let chosen = "en:base+orders";
        let full = format!("{chosen}|{UNIT_REV}|voice 0123456789ab|intent ba9876543210");
        // (set up before setup_key: the language part only)
        assert!(needs_setup_again(chosen, chosen, &full));
        // (another unit rev, another ls-voice)
        assert!(needs_setup_again(&format!("{chosen}|loner-strike voice unit 6|voice 0123456789ab|intent ba9876543210"), chosen, &full));
        assert!(needs_setup_again(&format!("{chosen}|{UNIT_REV}|voice ffffffffffff|intent ba9876543210"), chosen, &full));
        // (set up with all of it now)
        assert!(!needs_setup_again(&full, chosen, &full));
        // (another language picked since, or voice off: left to the owner)
        assert!(!needs_setup_again("de:base+orders|x", chosen, &full));
        assert!(!needs_setup_again("", chosen, &full));
        assert_eq!(chosen_part(&full), chosen);
        assert_eq!(chosen_part(chosen), chosen);
        assert!(setup_key().starts_with(UNIT_REV));
    }

    // (a stand-in for ls-voice that waits until it's killed)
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

    #[test]
    fn server_voice_that_dies_mid_session_is_started_again() {
        let mut r = Runs::default();
        // (running: left alone)
        r.procs.insert("s1".into(), Proc { child: sleeper(), card: false, started: Instant::now(), log: None });
        assert!(alive(&mut r, "s1") && r.restart.is_empty());
        // killed: noticed, to be started again (watch() does it), said so on its page
        for n in 1..=RESTARTS_MAX {
            if n > 1 {
                r.procs.insert("s1".into(), Proc { child: sleeper(), card: false, started: Instant::now(), log: None });
            }
            let p = r.procs.get_mut("s1").unwrap();
            p.child.kill().unwrap();
            p.child.wait().unwrap();
            assert!(!alive(&mut r, "s1"));
            assert!(r.restart.contains("s1") && r.deaths["s1"].len() == n, "death {n}");
            assert!(r.errors["s1"].contains("starting again"));
            r.restart.remove("s1");
        }
        // one more within 10 minutes: left for a person to turn off and on
        r.procs.insert("s1".into(), Proc { child: sleeper(), card: false, started: Instant::now(), log: None });
        let p = r.procs.get_mut("s1").unwrap();
        p.child.kill().unwrap();
        p.child.wait().unwrap();
        assert!(!alive(&mut r, "s1"));
        assert!(!r.restart.contains("s1") && r.errors["s1"].contains("Turn it off and on again"));
        // ten minutes on, a death is started again
        let later = Instant::now() + Duration::from_secs(601);
        ended(&mut r, "s1", later, None);
        assert!(r.restart.contains("s1") && r.deaths["s1"].len() == 1);
    }

    /// S-024: only ls-voice's own "Whisper couldn't start on the card" code, or a crash before it was
    /// ready, keeps Whisper off the card; a server gone (0) or a start-up problem (1, 2) never does
    #[test]
    fn only_a_card_failure_keeps_whisper_off_the_card() {
        let ended_with = |code: i32| {
            let mut c = if cfg!(windows) {
                let mut c = std::process::Command::new("cmd");
                c.args(["/c", &format!("exit {code}")]);
                c
            } else {
                let mut c = std::process::Command::new("sh");
                c.args(["-c", &format!("exit {code}")]);
                c
            };
            c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            c.status().expect("a stand-in process")
        };
        assert!(card_fault(ended_with(CARD_INIT_FAILED), false));
        assert!(card_fault(ended_with(CARD_INIT_FAILED), true));
        for normal in [0, 1, 2] {
            assert!(!card_fault(ended_with(normal), true), "exit {normal}");
        }
        // a kill (the app's own stop, an out-of-memory kill) isn't a crash
        let mut k = sleeper();
        k.kill().unwrap();
        let killed = k.wait().unwrap();
        assert!(!card_fault(killed, true));
        // a crash: early, blamed on the card; later on, not
        #[cfg(unix)]
        {
            let mut c = std::process::Command::new("sh");
            c.args(["-c", "kill -SEGV $$"]);
            let st = c.status().unwrap();
            assert!(card_fault(st, true) && !card_fault(st, false));
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::ExitStatusExt;
            let st = std::process::ExitStatus::from_raw(0xC000_0005);
            assert!(card_fault(st, true) && !card_fault(st, false));
        }
        // a card build that ended with 0 (its server gone) within a minute: not the card
        card_retry();
        let mut r = Runs::default();
        r.procs.insert("s2".into(), Proc { child: sleeper(), card: true, started: Instant::now(), log: None });
        let p = r.procs.get_mut("s2").unwrap();
        p.child.kill().unwrap();
        p.child.wait().unwrap();
        ended(&mut r, "s2", Instant::now(), Some(ended_with(0)));
        assert!(!VK_FAILED.load(std::sync::atomic::Ordering::SeqCst));
        r.procs.insert("s2".into(), Proc { child: sleeper(), card: true, started: Instant::now(), log: None });
        let p = r.procs.get_mut("s2").unwrap();
        p.child.kill().unwrap();
        p.child.wait().unwrap();
        ended(&mut r, "s2", Instant::now(), Some(ended_with(CARD_INIT_FAILED)));
        assert!(VK_FAILED.load(std::sync::atomic::Ordering::SeqCst));
        card_retry();
    }

    /// 2.0 security review: each speech model comes from one fixed commit of whisper.cpp's repo (its
    /// sha256 decides anyway; a moved "main" would only stop the download)
    #[test]
    fn speech_models_are_pinned_to_a_commit() {
        for m in SPEECH {
            let rest = m.url.strip_prefix("https://huggingface.co/ggerganov/whisper.cpp/resolve/").unwrap();
            let (rev, file) = rest.split_once('/').unwrap();
            assert!(rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit()), "{}", m.url);
            assert_eq!(file, m.file);
            assert!(m.sha.len() == 64);
        }
    }

    fn server(id: &str, port: u16) -> Entry {
        serde_json::from_value(json!({"id": id, "name": format!("Server {id}"), "game": "cstrike", "port": port, "dir": "/tmp/x", "kind": "crossover", "ready": true}))
            .unwrap()
    }

    #[test]
    fn old_servers_have_voice_off() {
        let e = server("a", 27016);
        assert_eq!(e.voice, Settings::default());
        assert!(!e.voice.enabled);
    }

    /// R-020: an upgrade from 1.1 keeps English voice commands for someone who used them (1.1 was
    /// English only); a new install, or someone who never used them, stays on Automatic
    #[test]
    fn voice_from_1_1_stays_english() {
        let mut on = server("a", 27016);
        on.voice.enabled = true;
        let off = server("b", 27017);
        assert!(used_in_1_x(true, &[]) && used_in_1_x(false, &[off.clone(), on]));
        assert!(!used_in_1_x(false, &[off]) && !used_in_1_x(false, &[]));
        // (what was picked in 2.0 is never changed)
        let mut picked = Prefs { lang: "de".into(), ..Default::default() };
        from_1_x(&mut picked);
        assert_eq!(picked.lang, "de");
        // (English, whatever the app shows)
        let kept = Prefs { lang: "en".into(), app_lang: "de".into(), ..Default::default() };
        assert_eq!(kept.lang(), "en");
    }

    /// R-020: the page telling the app's language never downloads a model by itself; voice switches
    /// to the new language's model only when it's here already. A language or size picked does
    /// download what it needs (when voice is installed or in use).
    #[test]
    fn the_app_language_alone_never_downloads() {
        let auto_en = Prefs { app_lang: "en".into(), ..Default::default() };
        let auto_de = Prefs { app_lang: "de".into(), ..Default::default() };
        assert_eq!(after_change(&auto_en, &auto_de, true, false, true), Change::Nothing);
        assert_eq!(after_change(&auto_en, &auto_de, true, true, true), Change::Restart);
        let de = Prefs { lang: "de".into(), app_lang: "en".into(), ..Default::default() };
        assert_eq!(after_change(&auto_en, &de, true, false, false), Change::Install);
        assert_eq!(after_change(&auto_en, &de, false, false, false), Change::Nothing, "not installed nor used: waits for voice to be turned on");
        let small = Prefs { size: "small".into(), app_lang: "en".into(), ..Default::default() };
        assert_eq!(after_change(&auto_en, &small, false, false, true), Change::Install);
        // (English kept from 1.1: the app's language changing changes nothing)
        let en = Prefs { lang: "en".into(), app_lang: "en".into(), ..Default::default() };
        let en_de = Prefs { lang: "en".into(), app_lang: "de".into(), ..Default::default() };
        assert_eq!(after_change(&en, &en_de, true, false, true), Change::Nothing);
    }

    #[test]
    fn linux_service() {
        let mut e = server("a", 27017);
        e.remote = serde_json::from_value(json!({"host": "203.0.113.5", "key": "/k"})).unwrap();
        let en = Prefs::default();
        let base_en = speech_for("en", "base");
        let on = remote_sh(&e, true, &en, true);
        assert!(on.contains("lonerstrike-a-voice.service") && on.contains("PartOf=lonerstrike-a.service"));
        // (2.0 review R-014) a folder the owner moved where its fence won't follow: checked after the
        // fence is on the machine, before its unit is written (that stays as it was)
        let (jail, check, tee) = (on.find("sudo tee /usr/local/bin/lsjail.new").unwrap(), on.find(&remote::link_check_sh("a", "")).unwrap(), on.find("sudo tee /etc/systemd/system/lonerstrike-a-voice.service").unwrap());
        assert!(jail < check && check < tee, "{on}");
        assert!(on.contains("--feed 27617 --rcon-port 27017") && on.contains("IPAddressAllow=localhost") && on.contains("IPAddressDeny=any"));
        assert!(on.contains(base_en.sha) && on.contains(crate::orders::SMALL.sha) && on.contains("# loner-strike voice unit 8") && on.contains("ExecStart=/usr/local/bin/lsjail --rw $HOME/loner-strike/servers/") && on.contains("\n$LSF\n") && on.contains(remote::FENCE_PROBE_SH) && on.contains("ReadWritePaths=$HOME/loner-strike/servers/") && on.contains("/lsvoice"));
        assert!(on.contains("--language en\n") && on.contains("lonerstrike-a-orders.service") && on.contains("/ls-intent --model $I --port 27817 "), "{on}");
        assert!(on.contains("gm_orders_model \"127.0.0.1:27817\"") && on.contains("data/gamemodes/orders-model.cfg"));
        // (and the languages the small one passed in: the rest stay with the phrase matching)
        assert!(on.contains(&format!("printf 'gm_orders_langs \"{}\"\\ngm_orders_model", crate::orders::SMALL.langs)), "{on}");
        assert!(on.contains("loner-strike/voice/ggml-base.en.bin"));
        // both downloads say how far they got, for the AI & voice tab
        assert!(on.contains(&format!("* 100 / {} ))", base_en.bytes)) && on.contains(&format!("* 100 / {} ))", crate::orders::SMALL.bytes)), "{on}");
        assert_eq!(overall_percent("model", 0, &en, true), 0);
        assert_eq!(overall_percent("intent", 100, &en, true), 100);
        assert!(overall_percent("intent", 0, &en, true) > 20 && overall_percent("intent", 0, &en, true) < 35);
        let off = remote_sh(&e, false, &en, true);
        assert!(off.contains("disable --now lonerstrike-a-voice") && off.contains("rm -f /etc/systemd/system/lonerstrike-a-voice.service"));
        assert!(off.contains("loner-strike/voice/\"ggml-*.bin"));
        // R-052: the models no unit names any more go (another language's), and 1.1's understanding model
        let prune = prune_sh();
        assert!(prune.starts_with("rm -f \"$HOME/loner-strike/voice/gemma3-270m-ls-intent-1-Q4_K_M.gguf\"\n") && prune.contains("\"$HOME/loner-strike/voice\"/ggml-*.bin \"$HOME/loner-strike/voice\"/*.gguf; do"), "{prune}");
        assert!(off.contains(&prune) && on.contains(&format!("{prune}echo \"@@STEP ready\"")), "{on}");
        assert!(on.find("lonerstrike-a-orders.service").unwrap() < on.find(&prune).unwrap());
        // voice off: the order model goes too, unless AI Conversation is on there (it reads typed orders)
        assert!(off.contains("disable --now lonerstrike-a-orders") && off.contains("gm_orders_model \"\""), "{off}");
        let mut chatty = e.clone();
        chatty.chatty.enabled = true;
        let off_kept = remote_sh(&chatty, false, &en, true);
        assert!(off_kept.contains("disable --now lonerstrike-a-voice") && !off_kept.contains("lonerstrike-a-orders") && !off_kept.contains("gm_orders_model"), "{off_kept}");
        // AI Conversation alone: the order model's own script (the sudo check, its unit, the cfg, prune)
        let alone = orders_alone_sh(&chatty, true);
        assert!(alone.contains("sudo -n true") && alone.contains("lonerstrike-a-orders.service >/dev/null <<EOF") && alone.contains(crate::orders::SMALL.sha), "{alone}");
        assert!(alone.contains("gm_orders_model \"127.0.0.1:27817\"") && alone.contains(&prune), "{alone}");
        let alone_off = orders_alone_sh(&chatty, false);
        assert!(alone_off.contains("disable --now lonerstrike-a-orders") && !alone_off.contains("<<EOF"), "{alone_off}");
        let cur = orders_current_sh(&chatty, "abc");
        assert!(cur.contains("/etc/systemd/system/lonerstrike-a-orders.service") && cur.contains(crate::orders::SMALL.file) && cur.contains("'abc'"), "{cur}");
        // another language: the multilingual model, told the language, no understanding model
        let de = Prefs { lang: "de".into(), ..Default::default() };
        let on = remote_sh(&e, true, &de, false);
        assert!(on.contains("loner-strike/voice/ggml-base.bin") && on.contains(speech_for("de", "base").sha));
        assert!(on.contains("--threads 2 --language de\n") && !on.contains(crate::orders::SMALL.sha) && !on.contains(INTENT_BIN) && !on.contains("lonerstrike-a-orders.service >/dev/null <<EOF"), "{on}");
        assert_eq!(overall_percent("model", 100, &de, false), 100);
        let small = Prefs { lang: "pt-BR".into(), size: "small".into(), ..Default::default() };
        assert!(remote_sh(&e, true, &small, false).contains("ggml-small-q5_1.bin") && remote_sh(&e, true, &small, false).contains("--language pt"));
    }

    #[test]
    fn language_and_model_choice() {
        // (auto: the app's language; codes the app uses)
        assert_eq!(Prefs { app_lang: "zh-CN".into(), ..Default::default() }.lang(), "zh");
        assert_eq!(Prefs { lang: "auto".into(), app_lang: "pt-BR".into(), ..Default::default() }.lang(), "pt");
        assert_eq!(Prefs { lang: "uk".into(), app_lang: "de".into(), ..Default::default() }.lang(), "uk");
        assert_eq!(Prefs::default().lang(), "en");
        assert_eq!(Prefs { app_lang: "fr".into(), ..Default::default() }.lang(), "fr");
        assert_eq!(Prefs { app_lang: "ja".into(), ..Default::default() }.lang(), "ja");
        // (an app language voice doesn't understand: English)
        assert_eq!(Prefs { app_lang: "nl".into(), ..Default::default() }.lang(), "en");
        // English: the English-only models; others: the multilingual ones
        assert_eq!(Prefs::default().speech().file, "ggml-base.en.bin");
        assert_eq!(Prefs { lang: "de".into(), ..Default::default() }.speech().file, "ggml-base.bin");
        assert_eq!(Prefs { lang: "de".into(), size: "small".into(), ..Default::default() }.speech().file, "ggml-small-q5_1.bin");
        assert_eq!(Prefs { size: "small".into(), ..Default::default() }.speech().file, "ggml-small-q5_1.bin");
        assert_eq!(Prefs { size: "huge".into(), ..Default::default() }.size(), "base");
        assert_ne!(Prefs { lang: "de".into(), ..Default::default() }.key(), Prefs::default().key());
        assert!(known_lang("pt-BR") && known_lang("zh-CN") && known_lang("en") && known_lang("fr") && known_lang("ja-JP") && !known_lang("mn") && !known_lang("auto"));
        assert!(known_lang("kk") && known_lang("kz") && known_lang("cz") && known_lang("ro") && known_lang("sr") && known_lang("ua") && !known_lang("uz"));
        assert_eq!(whisper_lang("uz"), "en");
        assert_eq!(whisper_lang("cz"), "cs");
        assert_eq!(whisper_lang("kz"), "kk");
        assert_eq!(whisper_lang("bg"), "bg");
        assert!(known_lang("hu") && !known_lang("th") && WEAK.contains(&"lt"));
        assert_eq!(whisper_lang("ko"), "ko");
        assert_eq!(whisper_lang("it-IT"), "it");
        assert_eq!(whisper_lang("ar"), "en");
        // small: strong computers, or a language base is poor at from 8 threads
        assert_eq!(recommended(32, "de"), "small");
        assert_eq!(recommended(24, "en"), "small");
        assert_eq!(recommended(16, "de"), "base");
        assert_eq!(recommended(16, "ko"), "base");
        assert_eq!(recommended(16, "ja"), "small");
        assert_eq!(recommended(4, "en"), "base");
        for l in BASE_POOR {
            assert_eq!(recommended(16, l), "small");
            assert_eq!(recommended(8, l), "base");
        }
    }

    /// Off and on again while the first waiter still waits: only the newer one carries on.
    #[test]
    fn off_and_on_again_keeps_one_waiter() {
        let mut r = Runs::default();
        let first = r.claim("a").unwrap();
        // (a second start meanwhile waits on the same one)
        assert_eq!(r.claim("a"), None);
        // stop() clears it, and the next start gets its own
        r.pending.remove("a");
        let second = r.claim("a").unwrap();
        assert_ne!(first, second);
        assert!(!r.owns("a", first) && r.owns("a", second));
        // the first one finishing leaves the second's place alone
        assert!(!r.release("a", first));
        assert!(r.owns("a", second));
        assert!(r.release("a", second));
        assert!(r.pending.is_empty());
        // (each server has its own)
        assert!(r.claim("b").is_some());
    }

    #[test]
    fn command_line() {
        let e = server("a", 27017);
        assert_eq!(feed_port(&e), 27617);
        let a = args(&e);
        assert_eq!(&a[..4], &["--feed", "27617", "--rcon-port", "27017"]);
        // (as / on Windows too, where the joins put a \ in)
        assert!(a[5].replace('\\', "/").ends_with("cstrike/addons/amxmodx/data/gamemodes/panel_rcon.ini"));
        assert!(a[7].replace('\\', "/").ends_with("voice/ggml-base.en.bin"));
        assert_eq!(&a[10..12], &["--language", "en"]);
    }
}
