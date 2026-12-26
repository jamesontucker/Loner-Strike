//! Play voice: voice commands to the bots (and AI Conversation's replies to them) in a game
//! hosted from Play.
//!
//! The game's own listen server has no voice feed (that's in Loner-Strike's server engine), so
//! here the app listens to the host's microphone itself: ls-voice --mic (app/voice-agent/src/
//! mic.rs), the same program, models and cleanup as server voice. Only the host's own voice is
//! understood; friends who want everyone heard use a dedicated server.
//!
//! - Off (the default), Always on (it hears when you talk: only speech goes to Whisper), or Push
//!   to talk (only while a key is held).
//! - It runs only while the game hosts a map from Play with this switched on, and stops a few
//!   seconds after (a map change is a short gap). Sound never leaves the computer; nothing is
//!   recorded. ls-voice ends when its stdin closes, so it can't outlive the app.
//! - Lines reach the game through gm_extras' file channel (data/gamemodes/lsvoice/, read five
//!   times a second), as "ask host <words>": the same path a server's voice takes, no RCON
//!   password in the console log, and it works the same on Windows and in CrossOver.
//! - Push to talk is a key in the game, not a hotkey on the computer: the key runs `+ls_talk`,
//!   an alias that does the game's own voice key (+voicerecord) and `ls_ptt 1`/`ls_ptt 0`, which
//!   gm_extras turns into lsvoice/ptt.txt for ls-voice. That works the same in CrossOver (a Mac
//!   hotkey would take the key from the game or need Input Monitoring), needs no permission, and
//!   by default is the player's own voice key. The alias and bind go in a block of
//!   userconfig.cfg (the game runs it after config.cfg every start; config.cfg remembers the bind
//!   but not the alias), and are sent to the game at once when it's hosting. Turned off or moved
//!   to another key, the block puts the key's old bind back until config.cfg no longer has ours.

use crate::panel_api::from_panel;
use crate::server::Shared;
use crate::tools::playercfg;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, VecDeque};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Not hosting for this long (a map change is a few seconds) and it stops.
const AWAY_GRACE: Duration = Duration::from_secs(20);
/// The settings' meter stops this long after the page last asked for it.
const METER_KEEPALIVE: Duration = Duration::from_secs(6);
/// Starts that fail in a row before it waits for a change (settings, or a new game).
const TRIES: u32 = 3;
/// How often Play voice that ended by itself after it was ready is started again within RESTART_WINDOW
/// before it's left off until the host turns it off and on (a server's voice: voice.rs RESTARTS_MAX)
const RESTARTS_MAX: usize = 3;
const RESTART_WINDOW: Duration = Duration::from_secs(600);
/// The card's build crashing this soon after it was ready is the card's fault too (voice.rs: a minute)
const CARD_EARLY: Duration = Duration::from_secs(60);

pub const START: &str = "// >>> Loner-Strike: Play voice push to talk (start)";
pub const END: &str = "// <<< Loner-Strike: Play voice push to talk (end)";
const ALIAS: &str = "+ls_talk";

/// The settings (in the app's settings.json).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Prefs {
    /// "off" (or empty), "always" or "ptt"
    pub mode: String,
    /// push to talk: the game's name for the key; empty: the game's own voice key
    pub key: String,
    /// the microphone's name; empty: the system's default
    pub mic: String,
    /// the first-time note was shown (when it was first turned on)
    pub asked: bool,
    /// keys this app put push to talk on, by game folder, and what each did before
    pub bound: BTreeMap<String, BTreeMap<String, String>>,
}

impl Prefs {
    pub fn mode(&self) -> &'static str {
        match self.mode.as_str() {
            "always" => "always",
            "ptt" => "ptt",
            _ => "off",
        }
    }
}

fn prefs() -> Prefs {
    crate::app_api::load_settings().play_voice
}

/// Play voice is switched on (it may not be running: no game hosting).
pub fn is_on() -> bool {
    prefs().mode() != "off"
}

fn edit(f: impl FnOnce(&mut Prefs)) -> Prefs {
    crate::app_api::edit_settings(|s| f(&mut s.play_voice)).play_voice
}

/// A microphone can be heard here: the Windows, Mac and Linux apps (the Linux app's ls-voice is built
/// with its `mic` feature: scripts/build-voice-agent.sh). A server's ls-voice has none.
pub fn supported() -> bool {
    cfg!(any(windows, target_os = "macos", target_os = "linux"))
}

// ---- the push-to-talk key in userconfig.cfg ----------------------------------------------

/// userconfig.cfg's text without our block, and whether it had one.
pub fn strip_block(text: &str) -> (String, bool) {
    strip_block_of(text, START, END)
}

/// The same for any of the app's blocks (`start` and `end` its marker lines; the overlay key has one too).
pub fn strip_block_of(text: &str, start_line: &str, end_line: &str) -> (String, bool) {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let start = lines.iter().position(|l| l.trim() == start_line);
    let Some(s) = start else { return (text.to_string(), false) };
    // (an end cut by hand: the block is taken to run to the file's end)
    let e = lines[s + 1..].iter().position(|l| l.trim() == end_line).map(|e| s + 1 + e).unwrap_or(lines.len() - 1);
    let mut out: String = lines[..s].concat();
    out.push_str(&lines[e + 1..].concat());
    (out, true)
}

/// The text with `block` at its end (none: the block taken out). Line endings follow the file's.
pub fn with_block(text: &str, block: &[String]) -> String {
    with_block_of(text, block, START, END)
}

/// The same for any of the app's blocks.
pub fn with_block_of(text: &str, block: &[String], start_line: &str, end_line: &str) -> String {
    let (mut out, _) = strip_block_of(text, start_line, end_line);
    if block.is_empty() {
        return out;
    }
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    if !out.is_empty() && !out.ends_with('\n') {
        out.push_str(nl);
    }
    out.push_str(start_line);
    out.push_str(nl);
    for l in block {
        out.push_str(l);
        out.push_str(nl);
    }
    out.push_str(end_line);
    out.push_str(nl);
    out
}

fn read(p: &Path) -> String {
    crate::sys::read_latin1(p).unwrap_or_default()
}

/// The binds the game ends up with, without our block: config.cfg, then the player's own
/// userconfig lines (the crosshair builder's block included: those are real binds).
fn binds(dir: &Path) -> BTreeMap<String, String> {
    binds_with(dir, &read(&dir.join("userconfig.cfg")))
}

/// The same with userconfig.cfg's text already read.
fn binds_with(dir: &Path, userconfig: &str) -> BTreeMap<String, String> {
    let mut s = playercfg::Sets::default();
    s.read(&read(&dir.join("config.cfg")));
    s.read(&strip_block(userconfig).0);
    s.binds
}

/// The key the game's voice is on (what +voicerecord is bound to, or was before ours), "k" by default.
pub fn voice_key(binds: &BTreeMap<String, String>, bound: &BTreeMap<String, String>) -> String {
    let voice = |c: &str| c.trim().eq_ignore_ascii_case("+voicerecord");
    bound
        .iter()
        .find(|(_, was)| voice(was))
        .map(|(k, _)| k.clone())
        .or_else(|| binds.iter().find(|(_, c)| voice(c)).map(|(k, _)| k.clone()))
        .unwrap_or_else(|| "k".into())
}

/// Every key that does the game's voice (or did before ours): with no key picked, each of them
/// talks to the bots too. A player can have two (C and V, say), and one that shows the game's
/// voice icon but that the bots never hear looks broken.
pub fn voice_keys(binds: &BTreeMap<String, String>, bound: &BTreeMap<String, String>) -> Vec<String> {
    let voice = |c: &str| c.trim().eq_ignore_ascii_case("+voicerecord");
    let mut keys: Vec<String> = bound.iter().chain(binds).filter(|(_, c)| voice(c)).map(|(k, _)| k.clone()).collect();
    keys.sort();
    keys.dedup();
    keys
}

/// The push-to-talk key: the one picked, or the game's voice key.
pub fn ptt_key(p: &Prefs, binds: &BTreeMap<String, String>, bound: &BTreeMap<String, String>) -> String {
    playercfg::key_name(&p.key).unwrap_or_else(|| voice_key(binds, bound))
}

fn quotable(c: &str) -> bool {
    !c.is_empty() && !c.contains('"') && crate::rcon::wire_safe(c)
}

/// What the block says, and the keys we've bound that are still remembered: our alias (doing the
/// game's voice too, or only that once it's off), our key on it, and the keys we moved off put
/// back. `cfg_binds`: config.cfg's own binds (it still has ours until the game saves it again).
pub fn plan_block(on_keys: &[&str], binds: &BTreeMap<String, String>, cfg_binds: &BTreeMap<String, String>, bound: &BTreeMap<String, String>) -> (Vec<String>, BTreeMap<String, String>) {
    let ours = |c: &str| c.trim().eq_ignore_ascii_case(ALIAS);
    let mut keep = bound.clone();
    // a key config.cfg no longer has on ours is back to normal: forgotten
    keep.retain(|k, _| on_keys.contains(&k.as_str()) || cfg_binds.get(k).is_some_and(|c| ours(c)));
    // ours that we don't remember (settings lost): put back as the voice key
    for (k, c) in cfg_binds {
        if ours(c) && !keep.contains_key(k) && !on_keys.contains(&k.as_str()) {
            keep.insert(k.clone(), "+voicerecord".into());
        }
    }
    for &k in on_keys {
        if !keep.contains_key(k) {
            let was = binds.get(k).filter(|c| !ours(c) && quotable(c)).cloned().unwrap_or_default();
            keep.insert(k.to_string(), was);
        }
    }
    if keep.is_empty() {
        return (Vec::new(), keep);
    }
    let mut lines = match on_keys.is_empty() {
        false => vec![format!("alias {ALIAS} \"+voicerecord; ls_ptt 1\""), "alias -ls_talk \"-voicerecord; ls_ptt 0\"".to_string()],
        true => vec![format!("alias {ALIAS} \"+voicerecord\""), "alias -ls_talk \"-voicerecord\"".to_string()],
    };
    for (k, was) in &keep {
        if on_keys.contains(&k.as_str()) {
            lines.push(format!("bind \"{k}\" \"{ALIAS}\""));
        } else if quotable(was) {
            lines.push(format!("bind \"{k}\" \"{was}\""));
        } else {
            lines.push(format!("unbind \"{k}\""));
        }
    }
    (lines, keep)
}

/// Brings `dir`'s userconfig.cfg in line with the settings (and remembers the keys it bound).
/// The block's lines, for sending to a running game.
pub fn sync_userconfig(dir: &Path) -> Result<Vec<String>, String> {
    // (read first, byte for byte: a file that can't be read is never rewritten as if it were empty,
    // and nothing else changes)
    let path = dir.join(playercfg::FILE);
    let old = crate::sys::read_latin1_for_change(&path).map_err(|e| crate::i18n::Msg::new("playvoice.couldntReadUserconfig", "Couldn't read userconfig.cfg ({{reason}}), so the push-to-talk key wasn't changed.").arg("reason", &e).en())?;
    let p = prefs();
    let id = dir.to_string_lossy().into_owned();
    let bound = p.bound.get(&id).cloned().unwrap_or_default();
    let all = binds_with(dir, &old);
    let mut cfg = playercfg::Sets::default();
    cfg.read(&read(&dir.join("config.cfg")));
    let mut keys: Vec<String> = Vec::new();
    if p.mode() == "ptt" {
        keys.push(ptt_key(&p, &all, &bound));
        if playercfg::key_name(&p.key).is_none() {
            keys.extend(voice_keys(&all, &bound).into_iter().filter(|k| *k != keys[0]).collect::<Vec<_>>());
        }
    }
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let (lines, keep) = plan_block(&keys, &all, &cfg.binds, &bound);
    let new = with_block(&old, &lines);
    if new != old && !(old.is_empty() && lines.is_empty()) {
        crate::safety::before("Play voice", &crate::i18n::Msg::new("tools.playercfg.history.changed", "Changed userconfig.cfg").en(), &path);
        crate::sys::make_writable(&path);
        crate::sys::write_latin1_atomic(&path, &new).map_err(|e| crate::i18n::Msg::new("playvoice.couldntSaveKey", "Couldn't save the push-to-talk key in userconfig.cfg ({{reason}}).").arg("reason", &e).en())?;
    }
    if keep != bound {
        edit(|p| {
            if keep.is_empty() {
                p.bound.remove(&id);
            } else {
                p.bound.insert(id.clone(), keep.clone());
            }
        });
    }
    Ok(lines)
}

/// The speech model came down after it was picked in setup's chooser (features.rs): Play voice on,
/// as push to talk on the game's own voice key, unless it's been set already. The chooser's card
/// said what it does with the microphone; the key's lines go in the next time Play starts the game
/// (`before_play`) or the game hosts (`tick`).
pub(crate) fn turn_on_after_download() {
    edit(|p| {
        if p.mode.is_empty() || p.mode == "off" {
            p.mode = "ptt".into();
            p.asked = true;
        }
    });
}

/// Before Play starts the game: the key's lines in place for this start.
pub fn before_play(dir: &Path) {
    if let Err(e) = sync_userconfig(dir) {
        eprintln!("play voice: {e}");
    }
}

/// The block's lines to the game hosting now (on a listen server its console is the player's).
fn push_lines(g: &crate::game::Game, lines: &[String]) {
    for l in lines {
        let _ = g.rcon.send(l);
    }
}

// ---- running ls-voice ----------------------------------------------------------------------

/// What ls-voice last said (mic.rs: its @ lines).
#[derive(Default, Clone)]
struct Live {
    mic: String,
    ready: bool,
    level: f32,
    talking: bool,
    ptt: bool,
    heard: VecDeque<String>,
    error: Option<String>,
    log: VecDeque<String>,
}

/// One line from ls-voice into what the page shows.
fn apply(l: &mut Live, line: &str) {
    if let Some(rest) = line.strip_prefix('@') {
        let (k, v) = rest.split_once(' ').unwrap_or((rest, ""));
        match k {
            "mic" => l.mic = v.to_string(),
            "ready" => l.ready = true,
            "level" => l.level = v.parse::<f32>().unwrap_or(0.0).clamp(0.0, 1.0),
            "talk" => l.talking = v == "1",
            "ptt" => l.ptt = v == "1",
            "heard" => {
                if l.heard.is_empty() {
                    crate::hostwatch::mark(&format!("ls-voice heard its first line: {v}"));
                }
                l.heard.push_back(v.to_string());
                while l.heard.len() > 6 {
                    l.heard.pop_front();
                }
            }
            "error" => l.error = Some(v.to_string()),
            _ => {}
        }
        return;
    }
    let line = line.trim_start_matches("ls-voice: ").trim();
    if !line.is_empty() {
        l.log.push_back(line.to_string());
        while l.log.len() > 20 {
            l.log.pop_front();
        }
    }
}

struct Proc {
    child: Child,
    /// closed to end it
    stdin: Option<ChildStdin>,
    /// what it was started with
    sig: String,
    live: Arc<Mutex<Live>>,
}

impl Proc {
    fn spawn(exe: &Path, args: &[String], sig: String) -> Result<Proc, String> {
        let mut cmd = crate::sys::command(exe);
        crate::sys::helper_priority(&mut cmd);
        let mut child = cmd
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| crate::i18n::Msg::new("playvoice.didntStart", "Voice didn't start ({{reason}}).").arg("reason", &e).en())?;
        crate::sys::tie_to_app(&child);
        let live = Arc::new(Mutex::new(Live::default()));
        fn reader(from: impl Read + Send + 'static, live: Arc<Mutex<Live>>) {
            std::thread::spawn(move || {
                for line in BufReader::new(from).lines().map_while(Result::ok) {
                    apply(&mut live.lock().unwrap_or_else(|e| e.into_inner()), &line);
                }
            });
        }
        if let Some(o) = child.stdout.take() {
            reader(o, live.clone());
        }
        if let Some(e) = child.stderr.take() {
            reader(e, live.clone());
        }
        let stdin = child.stdin.take();
        Ok(Proc { child, stdin, sig, live })
    }

    fn live(&self) -> Live {
        self.live.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn stop(mut self) {
        // (its stdin closing ends it; killed if it hasn't in a second)
        self.stdin.take();
        crate::sys::stop_child(self.child, Duration::from_secs(1));
    }
}

#[derive(Default)]
struct Runner {
    main: Option<Proc>,
    /// the settings' meter alone, until the page stops asking
    meter: Option<(Proc, Instant)>,
    /// when hosting stopped
    away: Option<Instant>,
    /// the last start that failed: what it was started with, why, when, how many in a row
    failed: Option<(String, String, Instant, u32)>,
    /// hosting at the last look (the key's lines go to the game when hosting starts)
    hosting: bool,
    /// what the last one said before it stopped
    last: Live,
    /// the game was told voice can't run (once each time hosting starts)
    told: bool,
    /// the running one's ready was put on the hosting timeline
    ready_marked: bool,
    /// when the running one was first seen ready
    ready_at: Option<Instant>,
    /// when one that was ready ended by itself, and what it was started with (the last RESTART_WINDOW)
    deaths: Vec<(String, Instant)>,
    /// it kept ending after it was ready (RESTARTS_MAX in RESTART_WINDOW): what it was started with and
    /// why, left off until the host turns Play voice off and on (or the settings change it)
    gave_up: Option<(String, String)>,
    /// a ready one ended by itself then: started again at a quiet moment in the game
    /// (hostwatch::may_restart)
    restart_from: Option<Instant>,
}

/// The running one ended by itself (`why`). One that was ready counts toward RESTARTS_MAX in
/// RESTART_WINDOW, then it's left off with a clear message (SC-3, 2.0 review: the count of failed starts
/// was cleared at ready, so a build that crashed on its first real line after getting ready was started
/// again every 5 s for good, reloading Whisper onto the card each time). One that never got ready is a
/// failed start: TRIES in a row, then it waits for a change.
fn ended(r: &mut Runner, sig: String, why: String, was_ready: bool, now: Instant) {
    if !was_ready {
        let tries = r.failed.as_ref().filter(|f| f.0 == sig).map_or(0, |f| f.3) + 1;
        r.failed = Some((sig, why, now, tries));
        return;
    }
    r.deaths.retain(|(s, t)| *s == sig && now.duration_since(*t) < RESTART_WINDOW);
    if r.deaths.len() < RESTARTS_MAX {
        r.deaths.push((sig.clone(), now));
        r.restart_from = Some(now);
        crate::hostwatch::mark("ls-voice ended by itself after it was ready: started again at a quiet moment in the game");
        r.failed = Some((sig, why, now, 1));
    } else {
        let msg = crate::i18n::Msg::new("playvoice.keptStopping", "Voice stopped by itself 3 times in 10 minutes, so it was left off ({{reason}}). Its log below may say why. Turn Play voice off and on again to restart it.").arg("reason", &why).en();
        crate::hostwatch::mark("ls-voice kept ending after it was ready: left off");
        r.failed = Some((sig.clone(), msg.clone(), now, TRIES));
        r.gave_up = Some((sig, msg));
    }
}

/// Whether a start with `sig` may go now: not given up on, fewer than TRIES failed starts in a row,
/// and 5 s a failed start since the last
fn may_start(r: &Runner, sig: &str, now: Instant) -> bool {
    if r.gave_up.as_ref().is_some_and(|g| g.0 == sig) {
        return false;
    }
    let (tries, at) = r.failed.as_ref().filter(|f| f.0 == sig).map_or((0, None), |f| (f.3, Some(f.2)));
    tries < TRIES && at.map_or(true, |a| now.duration_since(a) > Duration::from_secs(5 * tries as u64))
}

/// Play voice turned off or on by the host: what kept it off is forgotten
fn fresh_start(r: &mut Runner) {
    r.deaths.clear();
    r.gave_up = None;
    r.failed = None;
    r.restart_from = None;
}

static RUN: Mutex<Option<Runner>> = Mutex::new(None);

fn with_run<T>(f: impl FnOnce(&mut Runner) -> T) -> T {
    let mut g = RUN.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(Runner::default))
}

/// The game this computer hosts from Play, when it's hosting a map now: from its start (Whisper loads
/// while the map does; what's heard before the game answers waits in ls-voice), and through blips
/// (hostwatch.rs).
fn hosting_game(st: &Shared) -> Option<Arc<crate::game::Game>> {
    st.local_game().filter(|g| !g.dedicated && g.remote.is_none() && crate::hostwatch::hosting("local", g))
}

/// ls-voice's program and what to start it with, for this game and settings.
fn plan(g: &crate::game::Game, p: &Prefs) -> Option<(PathBuf, Vec<String>, String)> {
    let (exe, _) = crate::voice::hearing_program()?;
    let s = |x: &Path| x.to_string_lossy().into_owned();
    let mut args: Vec<String> = vec![
        "--mic".into(),
        "--data".into(),
        s(&g.data),
        "--model".into(),
        s(&crate::voice::model()),
        "--listen".into(),
        if p.mode() == "ptt" { "ptt" } else { "always" }.into(),
        "--threads".into(),
        crate::voice::threads().to_string(),
        "--language".into(),
        crate::voice::prefs().lang().to_string(),
    ];
    if !p.mic.is_empty() {
        args.extend(["--device".into(), p.mic.clone()]);
    }
    // (a build from source: a recording in place of the microphone, for testing without one)
    #[cfg(debug_assertions)]
    if let Ok(w) = std::env::var("LS_PLAYVOICE_WAV") {
        args.extend(["--wav".into(), w]);
    }
    // (the program too: the card's build failing over to the processor's is a new start)
    let sig = format!("{}\u{1}{}", exe.display(), args.join("\u{1}"));
    Some((exe, args, sig))
}

/// Starts, keeps or stops ls-voice to match the settings and the game. Every second while it's
/// on (nothing at all while it's off and nothing runs).
pub fn tick(st: &Shared) {
    let p = prefs();
    let mode = p.mode();
    if mode == "off" && with_run(|r| r.main.is_none() && r.meter.is_none() && !r.hosting) {
        return;
    }
    if let Some(m) = with_run(|r| r.meter.take_if(|(_, at)| at.elapsed() > METER_KEEPALIVE)) {
        m.0.stop();
    }
    let game = hosting_game(st);
    // hosting started (or again): the key's lines to the game now, a fresh start for a voice that failed
    let started = with_run(|r| {
        let s = game.is_some() && !r.hosting;
        r.hosting = game.is_some();
        if s {
            r.failed = None;
            r.told = false;
        }
        s
    });
    if let (true, Some(g)) = (started, &game) {
        if let Ok(lines) = sync_userconfig(&g.dir) {
            // (to a game that answers; one still starting runs userconfig.cfg itself)
            if crate::hostwatch::answering(g) {
                push_lines(g, &lines);
            }
        }
    }
    let on = mode != "off" && supported() && crate::voice::installed();
    let want = if on { game.as_ref().and_then(|g| plan(g, &p)) } else { None };
    let mut stop: Vec<Proc> = Vec::new();
    // (one that ended by itself mid-match: started again at a quiet moment, asked outside the lock)
    let died = with_run(|r| r.restart_from.filter(|_| r.main.is_none()));
    let hold = died.is_some_and(|at| !crate::hostwatch::may_restart(at, game.is_some(), || game.iter().all(|g| crate::hostwatch::quiet(&[("local".to_string(), g.clone())]))));
    with_run(|r| {
        // ended by itself
        if let Some(pr) = r.main.as_mut() {
            if let Ok(Some(code)) = pr.child.try_wait() {
                let live = pr.live();
                // (the card's build that said Whisper couldn't start on the card, or crashed before it was
                // ready with the microphone open and no microphone error: the processor's from the next
                // try. A game that went away, or a microphone problem, isn't the card's fault)
                // (or crashed within a minute of getting ready: on its first real lines, after the warm-up)
                let now = Instant::now();
                let early = live.error.is_none() && (!live.ready && !live.mic.is_empty() || r.ready_at.is_some_and(|t| now.duration_since(t) < CARD_EARLY));
                if pr.sig.contains("ls-voice-vk") && crate::voice::card_fault(code, early) {
                    crate::voice::card_build_failed();
                }
                let why = live.error.clone().unwrap_or_else(|| crate::i18n::Msg::new("playvoice.stopped", "Voice stopped ({{reason}}).").arg("reason", &code).en());
                crate::diagnostics::log_helper("ls-voice", &format!("Play voice ended by itself ({}, {}): {why}", crate::smartchat::runtime::exit_text(code.code()), if live.ready { "after it was ready" } else { "before it was ready" }), &live.log.iter().cloned().collect::<Vec<_>>());
                let sig = pr.sig.clone();
                ended(r, sig, why, live.ready, now);
                r.last = live;
                if let Some(pr) = r.main.take() {
                    stop.push(pr);
                }
            } else if pr.live().ready {
                if r.failed.is_some() || !r.ready_marked {
                    crate::hostwatch::mark("ls-voice ready (Whisper loaded and warmed)");
                    r.ready_marked = true;
                }
                r.ready_at.get_or_insert_with(Instant::now);
                // (a start that worked: the failed starts in a row are over; ended() keeps the deaths)
                r.failed = None;
            }
        }
        if game.is_some() {
            r.away = None;
        } else if r.away.is_none() {
            r.away = Some(Instant::now());
        }
        // (a map change: off the map for a moment, still wanted)
        let briefly_away = on && game.is_none() && r.away.is_some_and(|a| a.elapsed() < AWAY_GRACE);
        let keep = match (&want, &r.main) {
            (Some((_, _, sig)), Some(pr)) => pr.sig == *sig,
            (None, Some(_)) => briefly_away,
            _ => true,
        };
        if !keep {
            if let Some(pr) = r.main.take() {
                r.last = pr.live();
                stop.push(pr);
            }
        }
        if let (Some((exe, args, sig)), true) = (&want, r.main.is_none()) {
            let tries = r.failed.as_ref().filter(|f| f.0 == *sig).map_or(0, |f| f.3);
            if may_start(r, sig, Instant::now()) && !hold {
                r.restart_from = None;
                // (the meter gives the microphone up first)
                if let Some((m, _)) = r.meter.take() {
                    stop.push(m);
                }
                match Proc::spawn(exe, args, sig.clone()) {
                    Ok(pr) => {
                        crate::hostwatch::mark("ls-voice started (Play voice)");
                        r.ready_marked = false;
                        r.ready_at = None;
                        r.main = Some(pr)
                    }
                    Err(e) => r.failed = Some((sig.clone(), e, Instant::now(), tries + 1)),
                }
            }
        }
    });
    for pr in stop {
        pr.stop();
    }
    // on, but it can't run: the game tells the host (gm_extras, through the same files)
    if let Some(g) = game.as_ref().filter(|_| mode != "off" && supported()) {
        let why = with_run(|r| {
            let why = if want.is_none() {
                Some("missing")
            } else if r.main.is_none() && (r.gave_up.is_some() || r.failed.as_ref().is_some_and(|f| f.3 >= TRIES)) {
                Some("stopped")
            } else {
                None
            };
            why.filter(|_| !std::mem::replace(&mut r.told, true))
        });
        if let Some(why) = why {
            let dir = g.data.join("lsvoice");
            let _ = std::fs::create_dir_all(&dir);
            let tmp = dir.join("app.tmp");
            let _ = std::fs::write(&tmp, format!("state {why}\n")).and_then(|_| std::fs::rename(&tmp, dir.join("app.cmd")));
        }
    }
}

/// Every second from app start (cheap while it's off).
pub fn watch(st: Shared) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(1));
        tick(&st);
    });
}

/// Stops everything (the app quitting, or the models being removed).
pub fn stop_all() {
    let (main, meter) = with_run(|r| (r.main.take(), r.meter.take()));
    if let Some(p) = main {
        p.stop();
    }
    if let Some((m, _)) = meter {
        m.stop();
    }
}

// ---- the page ------------------------------------------------------------------------------

/// The microphones (ls-voice --list-mics), the default first. Looked up at most every 15 s.
fn mics() -> Vec<Value> {
    mics_known().unwrap_or_default()
}

/// The microphones, or None when ls-voice couldn't be asked (it isn't here, or didn't answer)
fn mics_known() -> Option<Vec<Value>> {
    static CACHE: Mutex<Option<(Instant, Option<Vec<Value>>)>> = Mutex::new(None);
    if let Some((at, l)) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        if at.elapsed() < Duration::from_secs(15) {
            return l.clone();
        }
    }
    let mut list = None;
    if let Some(exe) = crate::voice::program("ls-voice", "voice-agent").filter(|_| supported()) {
        let mut c = crate::sys::command(exe);
        c.arg("--list-mics");
        if let Some((_, out, _)) = crate::sys::run_output(c, Duration::from_secs(5)) {
            list = Some(parse_mics(&out));
        }
    }
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), list.clone()));
    list
}

/// No microphone here: ls-voice said so when it started, or (while it isn't running and Play voice is
/// on) the computer lists none. A computer with no sound input at all (a virtual machine, a PC whose
/// headset is unplugged) shows that in plain words instead of "not working".
fn no_mic(error: Option<&str>, running: bool, on: bool, list: impl FnOnce() -> Option<Vec<Value>>) -> bool {
    error.is_some_and(|e| e.contains("no microphone")) || !running && on && list().is_some_and(|l| l.is_empty())
}

/// `--list-mics` output ("*" before the default) as {name, default}, the default first.
pub fn parse_mics(out: &str) -> Vec<Value> {
    let mut v: Vec<(bool, String)> = out.lines().filter_map(|l| Some((l.starts_with('*'), l.get(1..)?.trim_end().to_string()))).filter(|(_, n)| !n.is_empty()).collect();
    v.sort_by_key(|(d, _)| !d);
    // (two devices with one name: one entry, it's picked by name anyway)
    let mut seen = std::collections::HashSet::new();
    v.retain(|(_, n)| seen.insert(n.clone()));
    v.into_iter().map(|(d, n)| json!({"name": n, "default": d})).collect()
}

fn status(st: &Shared) -> Value {
    let p = prefs();
    let local = st.local_game().filter(|g| !g.dedicated && g.remote.is_none());
    let hosting = local.as_ref().is_some_and(|g| g.state()["online"] == true);
    let (installing, progress, install_error) = crate::voice::install_state();
    let (running, live, meter, failed) = with_run(|r| {
        let main = r.main.as_ref().map(Proc::live);
        // (left off after it kept ending: said until the host turns it off and on, through new games too)
        let failed = r.gave_up.as_ref().map(|g| g.1.clone()).or_else(|| r.failed.as_ref().map(|f| f.1.clone()));
        (main.is_some(), main.unwrap_or_else(|| r.last.clone()), r.meter.as_ref().map(|(m, _)| m.live()), failed)
    });
    let (voice, key) = match &local {
        Some(g) => {
            let b = binds(&g.dir);
            let bound = p.bound.get(&*g.dir.to_string_lossy()).cloned().unwrap_or_default();
            (voice_key(&b, &bound), ptt_key(&p, &b, &bound))
        }
        None => ("k".to_string(), playercfg::key_name(&p.key).unwrap_or_else(|| "k".into())),
    };
    let program = crate::voice::program("ls-voice", "voice-agent").is_some();
    let level = if running { live.level } else { meter.as_ref().map_or(0.0, |m| m.level) };
    // the microphone stayed perfectly quiet (a Mac that wasn't allowed it): from either
    let silent = [Some(&live), meter.as_ref()].into_iter().flatten().any(|l| l.error.as_deref() == Some("silent"));
    let error = if !supported() || !program || silent {
        None
    } else if running {
        live.error.clone()
    } else {
        failed.or_else(|| meter.as_ref().and_then(|m| m.error.clone()))
    };
    let on = p.mode() != "off" && supported() && program && crate::voice::installed();
    let no_mic = no_mic(error.as_deref(), running, on, mics_known);
    json!({
        "mode": p.mode(),
        "no_mic": no_mic,
        "key": key,
        "picked_key": p.key,
        "voice_key": voice,
        "mic": p.mic,
        "asked": p.asked,
        "supported": supported(),
        "program": program,
        "mac": cfg!(target_os = "macos"),
        "installed": crate::voice::installed(),
        "installing": installing,
        "progress": progress,
        "install_error": install_error,
        "model_bytes": crate::voice::model_bytes(),
        "choice": crate::voice::choice_json(),
        "game": local.is_some(),
        "hosting": hosting,
        "running": running,
        "ready": running && live.ready,
        "talking": running && live.talking,
        "ptt": running && live.ptt,
        "level": level,
        "metering": meter.is_some(),
        "mic_name": if running { live.mic.clone() } else { meter.as_ref().map(|m| m.mic.clone()).unwrap_or_default() },
        "heard": live.heard,
        "log": live.log,
        "silent": silent,
        // (an object, so its text gets its translation like any reply's)
        "error": error.map(|e| json!({"error": e})),
    })
}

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

async fn api_status(State(st): State<Shared>) -> (StatusCode, Json<Value>) {
    blocking(move || Ok(status(&st))).await
}

async fn api_mics() -> (StatusCode, Json<Value>) {
    blocking(|| Ok(json!({"mics": mics()}))).await
}

#[derive(Deserialize)]
struct SaveReq {
    mode: Option<String>,
    key: Option<String>,
    mic: Option<String>,
    asked: Option<bool>,
}

async fn api_save(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<SaveReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        if let Some(k) = req.key.as_deref().filter(|k| !k.is_empty()) {
            let Some(k) = playercfg::key_name(k) else { return Err(crate::i18n::Msg::new("playvoice.keyCantBeBound", "The game can't use that key for push to talk. Pick another.").en()) };
            if playercfg::RESERVED.iter().any(|(r, _)| *r == k) || k == "mouse1" {
                return Err(crate::i18n::Msg::new("playvoice.keyTaken", "That key is taken (shooting, or Loner-Strike's own menus). Pick another.").en());
            }
        }
        // (turned on: the graphics card is tried again for Whisper)
        if req.mode.as_deref().is_some_and(|m| m == "always" || m == "ptt") && prefs().mode() == "off" {
            crate::voice::card_retry();
        }
        // (turned off or on: voice that kept ending gets its starts back)
        let to = match req.mode.as_deref() {
            Some("always" | "ptt") => "on",
            Some(_) => "off",
            None => "",
        };
        if !to.is_empty() && (to == "off") != (prefs().mode() == "off") {
            with_run(fresh_start);
        }
        edit(|p| {
            if let Some(m) = req.mode.as_deref() {
                p.mode = match m {
                    "always" | "ptt" => m.to_string(),
                    _ => "off".to_string(),
                };
            }
            if let Some(k) = &req.key {
                p.key = playercfg::key_name(k).unwrap_or_default();
            }
            if let Some(m) = &req.mic {
                p.mic = m.chars().filter(|c| !c.is_control()).take(200).collect();
            }
            if let Some(a) = req.asked {
                p.asked = a;
            }
        });
        // the key in the game's files now, and in the game if it's hosting
        if let Some(g) = st.local_game().filter(|g| !g.dedicated && g.remote.is_none()) {
            let lines = sync_userconfig(&g.dir)?;
            if g.state()["online"] == true {
                push_lines(&g, &lines);
            }
        }
        tick(&st);
        Ok(status(&st))
    })
    .await
}

#[derive(Deserialize)]
struct MeterReq {
    #[serde(default)]
    stop: bool,
}

/// The settings' meter: started (or kept going) while the page asks, when voice isn't running.
async fn api_meter(headers: HeaderMap, Json(req): Json<MeterReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let mic = prefs().mic;
        let mut old = None;
        let res = with_run(|r| {
            if req.stop {
                old = r.meter.take();
                return Ok(());
            }
            if r.main.is_some() {
                return Ok(());
            }
            let sig = format!("meter\u{1}{mic}");
            if let Some((m, at)) = r.meter.as_mut() {
                if m.sig == sig && matches!(m.child.try_wait(), Ok(None)) {
                    *at = Instant::now();
                    return Ok(());
                }
            }
            old = r.meter.take();
            if !supported() {
                return Ok(());
            }
            let exe = crate::voice::program("ls-voice", "voice-agent").ok_or_else(|| crate::i18n::Msg::new("playvoice.noProgram", "This copy of Loner-Strike doesn't include the voice program. Reinstalling the app should fix it.").en())?;
            let mut args = vec!["--mic-test".to_string()];
            if !mic.is_empty() {
                args.extend(["--device".into(), mic.clone()]);
            }
            r.meter = Some((Proc::spawn(&exe, &args, sig)?, Instant::now()));
            Ok(())
        });
        if let Some((m, _)) = old {
            m.stop();
        }
        res.map(|_| json!({"ok": true}))
    })
    .await
}

/// App window only: the microphone is this computer's.
pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/playvoice", get(api_status).post(api_save))
        .route("/api/playvoice/mics", get(api_mics))
        .route("/api/playvoice/meter", post(api_meter))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    /// A computer with no microphone (a Windows test VM with no sound device) says so, not "not
    /// working": from ls-voice's own error, or from an empty list before it runs; a list that couldn't be
    /// read, or Play voice off, says nothing
    #[test]
    fn no_microphone_is_said_plainly() {
        assert!(no_mic(Some("no microphone found"), false, true, || None));
        assert!(no_mic(None, false, true, || Some(vec![])));
        assert!(!no_mic(None, false, true, || None), "couldn't ask: not known");
        assert!(!no_mic(None, false, false, || Some(vec![])), "off: not asked");
        assert!(!no_mic(None, true, true, || Some(vec![])), "running: it has one open");
        assert!(!no_mic(None, false, true, || Some(vec![json!({"name": "Mic", "default": true})])));
    }

    /// SC-3: a build that gets ready and then crashes (the card's driver on its first real line) is
    /// started again 3 times in 10 minutes, like a server's voice, then left off with a clear message:
    /// not again 5 s later for good. A new game doesn't undo that; turning it off and on does.
    #[test]
    fn voice_that_keeps_ending_after_ready_is_left_off() {
        let mut r = Runner::default();
        let sig = "ls-voice-vk\u{1}--mic".to_string();
        let t0 = Instant::now();
        let mut now = t0;
        for n in 1..=RESTARTS_MAX {
            assert!(may_start(&r, &sig, now), "start {n}");
            // (it got ready: tick clears the failed starts)
            r.failed = None;
            now += Duration::from_secs(20);
            ended(&mut r, sig.clone(), "Voice stopped (exit code: 0xc0000005).".into(), true, now);
            assert!(r.gave_up.is_none(), "death {n} is started again");
            assert!(!may_start(&r, &sig, now) && may_start(&r, &sig, now + Duration::from_secs(6)), "5 s later");
            now += Duration::from_secs(6);
        }
        r.failed = None;
        now += Duration::from_secs(20);
        ended(&mut r, sig.clone(), "Voice stopped (exit code: 0xc0000005).".into(), true, now);
        let why = r.gave_up.as_ref().map(|g| g.1.clone()).expect("left off");
        assert!(why.contains("3 times in 10 minutes") && why.contains("Turn Play voice off and on"), "{why}");
        assert!(!may_start(&r, &sig, now + Duration::from_secs(3600)));
        // (a new game clears the failed starts: still left off)
        r.failed = None;
        assert!(!may_start(&r, &sig, now + Duration::from_secs(60)));
        // the processor's build (the card was blamed) is another start
        assert!(may_start(&r, "ls-voice\u{1}--mic", now));
        // turned off and on: started again
        fresh_start(&mut r);
        assert!(may_start(&r, &sig, now));
        // deaths 10 minutes apart never add up
        let mut r = Runner::default();
        for n in 0..10u64 {
            ended(&mut r, sig.clone(), "x".into(), true, t0 + Duration::from_secs(601 * n));
            assert!(r.gave_up.is_none());
        }
        // never ready: TRIES failed starts in a row, then it waits for a change
        let mut r = Runner::default();
        for _ in 0..TRIES {
            ended(&mut r, sig.clone(), "x".into(), false, t0);
        }
        assert!(!may_start(&r, &sig, t0 + Duration::from_secs(3600)) && r.gave_up.is_none());
    }

    #[test]
    fn modes() {
        let p = |m: &str| Prefs { mode: m.into(), ..Default::default() };
        assert_eq!(p("").mode(), "off");
        assert_eq!(p("always").mode(), "always");
        assert_eq!(p("ptt").mode(), "ptt");
        assert_eq!(p("loud").mode(), "off");
        // (new settings: off until turned on)
        assert_eq!(Prefs::default().mode(), "off");
    }

    #[test]
    fn the_voice_key_is_found() {
        let binds = map(&[("k", "+voicerecord"), ("w", "+forward")]);
        assert_eq!(voice_key(&binds, &BTreeMap::new()), "k");
        // after ours took it, still known by what it was
        let after = map(&[("k", "+ls_talk")]);
        assert_eq!(voice_key(&after, &map(&[("k", "+voicerecord")])), "k");
        assert_eq!(voice_key(&BTreeMap::new(), &BTreeMap::new()), "k");
        assert_eq!(voice_key(&map(&[("mouse4", "+VoiceRecord")]), &BTreeMap::new()), "mouse4");
        let p = Prefs { key: "MOUSE5".into(), ..Default::default() };
        assert_eq!(ptt_key(&p, &binds, &BTreeMap::new()), "mouse5");
        let p = Prefs { key: "not a key".into(), ..Default::default() };
        assert_eq!(ptt_key(&p, &binds, &BTreeMap::new()), "k");
    }

    #[test]
    fn the_block_binds_and_puts_back() {
        let binds = map(&[("k", "+voicerecord"), ("v", "+voicerecord")]);
        // on, on the voice key
        let (lines, keep) = plan_block(&["k"], &binds, &binds, &BTreeMap::new());
        assert_eq!(lines, vec!["alias +ls_talk \"+voicerecord; ls_ptt 1\"", "alias -ls_talk \"-voicerecord; ls_ptt 0\"", "bind \"k\" \"+ls_talk\""]);
        assert_eq!(keep, map(&[("k", "+voicerecord")]));
        // the game saved it in config.cfg; moved to mouse4 (which was nothing): k goes back
        let cfg = map(&[("k", "+ls_talk"), ("v", "+voicerecord")]);
        let (lines, keep) = plan_block(&["mouse4"], &cfg, &cfg, &keep);
        assert_eq!(&lines[2..], &["bind \"k\" \"+voicerecord\"", "bind \"mouse4\" \"+ls_talk\""]);
        assert_eq!(keep, map(&[("k", "+voicerecord"), ("mouse4", "")]));
        // turned off: the alias is only the voice now, both keys back as they were
        let cfg = map(&[("k", "+voicerecord"), ("mouse4", "+ls_talk")]);
        let (lines, keep) = plan_block(&[], &cfg, &cfg, &keep);
        assert_eq!(lines, vec!["alias +ls_talk \"+voicerecord\"", "alias -ls_talk \"-voicerecord\"", "unbind \"mouse4\""]);
        assert_eq!(keep, map(&[("mouse4", "")]));
        // the game saved that: nothing of ours left, no block
        let cfg = map(&[("k", "+voicerecord")]);
        let (lines, keep) = plan_block(&[], &cfg, &cfg, &keep);
        assert!(lines.is_empty() && keep.is_empty());
        // two voice keys: both talk to the bots, both go back when it's off
        let (lines, keep) = plan_block(&["k", "v"], &binds, &binds, &BTreeMap::new());
        assert_eq!(&lines[2..], &["bind \"k\" \"+ls_talk\"", "bind \"v\" \"+ls_talk\""]);
        assert_eq!(voice_keys(&binds, &BTreeMap::new()), vec!["k", "v"]);
        assert_eq!(voice_keys(&map(&[("k", "+ls_talk"), ("v", "+ls_talk")]), &keep), vec!["k", "v"]);
        // never on: nothing at all
        assert_eq!(plan_block(&[], &binds, &binds, &BTreeMap::new()), (vec![], BTreeMap::new()));
    }

    #[test]
    fn ours_without_settings_goes_back_to_the_voice() {
        // settings.json lost, config.cfg still has ours: put back as the voice key
        let cfg = map(&[("k", "+ls_talk")]);
        let (lines, _) = plan_block(&[], &cfg, &cfg, &BTreeMap::new());
        assert_eq!(lines.last().unwrap(), "bind \"k\" \"+voicerecord\"");
        // a bind that can't be written back in quotes is unbound instead
        let binds = map(&[("j", "say \"hi\"")]);
        let (lines, keep) = plan_block(&["j"], &binds, &binds, &BTreeMap::new());
        assert_eq!(keep, map(&[("j", "")]));
        let (lines2, _) = plan_block(&[], &map(&[("j", "+ls_talk")]), &map(&[("j", "+ls_talk")]), &keep);
        assert_eq!(lines2.last().unwrap(), "unbind \"j\"");
        assert_eq!(lines.last().unwrap(), "bind \"j\" \"+ls_talk\"");
    }

    #[test]
    fn the_block_in_userconfig_keeps_the_players_lines() {
        let theirs = "// mine\r\nbind \"q\" \"lastinv\"\r\n";
        let block = vec!["alias +ls_talk \"+voicerecord; ls_ptt 1\"".to_string(), "bind \"k\" \"+ls_talk\"".to_string()];
        let one = with_block(theirs, &block);
        assert!(one.starts_with(theirs) && one.contains(&format!("{START}\r\n")) && one.ends_with(&format!("{END}\r\n")));
        // written again: the same, once
        assert_eq!(with_block(&one, &block), one);
        assert_eq!(one.matches(START).count(), 1);
        // lines the player added after ours stay
        let more = format!("{one}bind \"e\" \"+use\"\r\n");
        let again = with_block(&more, &block);
        assert!(again.contains("bind \"e\" \"+use\"") && again.ends_with(&format!("{END}\r\n")));
        // taken out: theirs, as it was
        assert_eq!(with_block(&one, &[]), theirs);
        assert_eq!(strip_block(theirs), (theirs.to_string(), false));
        // a file without a last line break, and an empty one
        assert_eq!(with_block("x", &block[..1]), format!("x\n{START}\n{}\n{END}\n", block[0]));
        assert_eq!(with_block("", &[]), "");
        // an end cut by hand: everything from our start goes
        assert_eq!(strip_block(&format!("a\n{START}\nbind k +ls_talk\n")).0, "a\n");
    }

    #[test]
    fn ls_voice_lines_become_the_page() {
        let mut l = Live::default();
        for line in ["@mic Headset (USB)", "ls-voice: listening to Headset (USB) (48000 Hz), push to talk", "@ready", "@level 0.42", "@ptt 1", "@talk 1", "@talk 0", "@ptt 0", "@heard rush b", "ls-voice: #host (1.2s of talk, heard in 300 ms): rush b", "@level 7"] {
            apply(&mut l, line);
        }
        assert_eq!(l.mic, "Headset (USB)");
        assert!(l.ready && !l.talking && !l.ptt);
        assert_eq!(l.level, 1.0);
        assert_eq!(l.heard, vec!["rush b".to_string()]);
        assert_eq!(l.log.len(), 2);
        assert!(l.log[0].starts_with("listening to"));
        apply(&mut l, "@error no microphone found");
        assert_eq!(l.error.as_deref(), Some("no microphone found"));
        for n in 0..10 {
            apply(&mut l, &format!("@heard line {n}"));
        }
        assert_eq!(l.heard.len(), 6);
        assert_eq!(l.heard.back().unwrap(), "line 9");
    }

    #[test]
    fn microphones_listed() {
        let l = parse_mics(" Line In\n*Headset Mic (USB)\n Headset Mic (USB)\n\n Built-in\n");
        assert_eq!(l[0], json!({"name": "Headset Mic (USB)", "default": true}));
        assert_eq!(l.len(), 3);
        assert!(parse_mics("").is_empty());
    }

    #[test]
    fn userconfig_on_disk() {
        let d = std::env::temp_dir().join(format!("ls-playvoice-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("config.cfg"), "bind \"k\" \"+voicerecord\"\r\nexec userconfig.cfg\r\n").unwrap();
        std::fs::write(d.join("userconfig.cfg"), "bind \"q\" \"lastinv\"\r\n").unwrap();
        let all = binds(&d);
        assert_eq!(all.get("k").map(String::as_str), Some("+voicerecord"));
        let (lines, _) = plan_block(&["k"], &all, &all, &BTreeMap::new());
        let path = d.join("userconfig.cfg");
        std::fs::write(&path, with_block(&read(&path), &lines)).unwrap();
        // our block doesn't count as the player's binds
        assert_eq!(binds(&d).get("k").map(String::as_str), Some("+voicerecord"));
        let text = read(&path);
        assert!(text.starts_with("bind \"q\" \"lastinv\"\r\n") && text.contains("bind \"k\" \"+ls_talk\"\r\n"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// A userconfig.cfg that can't be read (here a folder in its place) is never rewritten as if it
    /// were empty: the change stops with a message and nothing is written. One that isn't there is
    /// empty, and a Latin-1 one keeps its bytes.
    #[test]
    fn an_unreadable_userconfig_is_left_alone() {
        let d = std::env::temp_dir().join(format!("ls-r2b2-playvoice-unreadable-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("userconfig.cfg")).unwrap();
        let e = sync_userconfig(&d).unwrap_err();
        assert!(e.contains("userconfig.cfg") && e.contains("push-to-talk key wasn't changed"), "{e}");
        assert!(d.join("userconfig.cfg").is_dir());
        assert_eq!(crate::sys::read_latin1_for_change(&d.join("none.cfg")).unwrap(), "");
        let latin: &[u8] = b"name \"J\xf6rg\"\r\n";
        std::fs::write(d.join("latin.cfg"), latin).unwrap();
        let text = crate::sys::read_latin1_for_change(&d.join("latin.cfg")).unwrap();
        crate::sys::write_latin1_atomic(&d.join("latin.cfg"), &with_block(&text, &["bind \"k\" \"+ls_talk\"".into()])).unwrap();
        assert!(std::fs::read(d.join("latin.cfg")).unwrap().starts_with(latin));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
