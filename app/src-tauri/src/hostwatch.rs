//! When a game on this computer counts as hosting, for the helpers that run with it: AI Conversation's
//! llama-server (smartchat), the order model's ls-intent (orders), bot voices' ls-tts (botvoice::live)
//! and Play voice's ls-voice (playvoice). They only run while a game is played or hosted here, and stop
//! cleanly after; this is what "while" means:
//!
//! - **From the start of hosting, not from the map being up.** `starting(id)` is called when Play (or a
//!   Career night) launches the game, or a server on this computer starts: the helpers start right away,
//!   in parallel with the game loading the map, so their models are loaded and warmed by the time the
//!   player spawns. If the game hasn't answered in STARTING, that counts as not hosting.
//! - **A blip isn't an end.** A game counts as hosting until it hasn't answered for GRACE while its
//!   program is still open (a map change, a slow frame, a busy computer making one status poll time
//!   out). Before this, one poll that timed out stopped llama-server, and the next started it again: on
//!   the user's PC (2026-12-11) AI Conversation restarted about once a minute, each time loading the model
//!   again into cold slots. The program closed (the player quit, the server stopped): it ends at once.

use crate::game::Game;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// A game that stopped answering still counts as hosting this long while its program is open
pub const GRACE: Duration = Duration::from_secs(20);
/// From starting a game to its map answering, at most (a first start, shaders, a big map)
pub const STARTING: Duration = Duration::from_secs(150);

#[derive(Default)]
struct Watch {
    /// when each game last answered as hosting a map
    seen: HashMap<String, Instant>,
    /// games being started, and when
    starting: HashMap<String, Instant>,
}

static WATCH: Mutex<Option<Watch>> = Mutex::new(None);

/// The last start's timeline: what got ready when, from the start (the log, and the timeline test)
static EVENTS: Mutex<Vec<(Instant, String)>> = Mutex::new(Vec::new());

/// Something on the way to hosting happened (a helper started, got ready, the game was told): said in
/// the log with the time since the start, for looking into a slow one
pub fn mark(what: &str) {
    let mut ev = EVENTS.lock().unwrap_or_else(|e| e.into_inner());
    let since = ev.first().map(|(at, _)| at.elapsed().as_millis()).unwrap_or(0);
    eprintln!("hosting: +{since} ms {what}");
    if ev.len() < 200 {
        ev.push((Instant::now(), what.to_string()));
    }
}

/// The timeline so far: (ms since the start, what)
pub fn timeline() -> Vec<(u128, String)> {
    let ev = EVENTS.lock().unwrap_or_else(|e| e.into_inner());
    let Some((t0, _)) = ev.first() else { return Vec::new() };
    ev.iter().map(|(at, w)| (at.duration_since(*t0).as_millis(), w.clone())).collect()
}

fn with<T>(f: impl FnOnce(&mut Watch) -> T) -> T {
    f(WATCH.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Watch::default))
}

/// A game is being started here ("local": the player's own game, Play or a Career night; else a
/// server's id): its helpers may start now.
pub fn starting(id: &str) {
    EVENTS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    mark(&format!("hosting started ({id})"));
    // (a measuring switch for the timeline test: the old way, helpers only once the map answers)
    if cfg!(debug_assertions) && std::env::var_os("LS_HOSTWATCH_OLD").is_some() {
        return;
    }
    with(|w| {
        w.starting.insert(id.to_string(), Instant::now());
    });
}

/// It's being started and hasn't answered yet (within STARTING)
pub fn is_starting(id: &str) -> bool {
    with(|w| {
        w.starting.retain(|_, at| at.elapsed() < STARTING);
        w.starting.contains_key(id)
    })
}

/// What decides it, apart from the game itself (tests drive it with made-up answers)
pub fn decide(id: &str, online: bool, open: impl FnOnce() -> bool) -> bool {
    let now = Instant::now();
    let recent = with(|w| {
        w.starting.retain(|_, at| at.elapsed() < STARTING);
        if online {
            if w.seen.insert(id.to_string(), now).is_none() {
                mark(&format!("the map answers ({id})"));
            }
            w.starting.remove(id);
            return None;
        }
        if w.starting.contains_key(id) {
            return None;
        }
        Some(w.seen.get(id).is_some_and(|at| at.elapsed() < GRACE))
    });
    match recent {
        None => true,
        Some(false) => {
            with(|w| w.seen.remove(id));
            false
        }
        // (asked outside the lock: it may look at the system's programs)
        Some(true) => {
            let still = open();
            if !still {
                with(|w| w.seen.remove(id));
            }
            still
        }
    }
}

/// Whether this game counts as hosting now (see the top): answering, being started, or answered
/// within GRACE with its program still open. `id`: "local" or a server's id.
pub fn hosting(id: &str, g: &Game) -> bool {
    let st = g.state();
    let online = st["online"] == true;
    if cfg!(debug_assertions) && std::env::var_os("LS_HOSTWATCH_OLD").is_some() {
        // (the old way, for measuring: hosting only while it answers)
        return decide(id, online, || false) && online;
    }
    decide(id, online, || if id == "local" { st["game_open"] == true || test_open() } else { crate::servers::running(id) })
}

/// (the timeline test: its hidden server stands in for the game's program, which game_open looks for)
#[cfg(test)]
pub static TEST_OPEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn test_open() -> bool {
    #[cfg(test)]
    return TEST_OPEN.load(std::sync::atomic::Ordering::SeqCst);
    #[allow(unreachable_code)]
    false
}

/// The game answers now (rcon will be heard): the helpers tell it their addresses only then
pub fn answering(g: &Game) -> bool {
    g.state()["online"] == true
}

// ---- a quiet moment for a helper's restart ----------------------------------------------

/// A helper that ended by itself mid-match waits for a quiet moment in the game this long at most,
/// then starts again anyway (a deathmatch with the player always alive has none)
pub const QUIET_WAIT_MAX: Duration = Duration::from_secs(90);

/// The last answer to "is it quiet": (when asked, which games, the answer), kept a second (four
/// helpers' loops ask)
static QUIET: Mutex<Option<(Instant, Vec<String>, bool)>> = Mutex::new(None);

/// What the plugin said to gm_quiet: Some(quiet) from "GM quiet 0/1", None from a plugin without it
pub fn quiet_reply(reply: &str) -> Option<bool> {
    reply.lines().find_map(|l| l.trim().strip_prefix("GM quiet ")).map(|v| v.trim() == "1")
}

/// Whether every game hosted here is at a quiet moment (gamemodes.sma gm_quiet: freeze time, a round
/// over, every person in it dead or watching): a helper's model loading or warming up then doesn't
/// fight the game for the computer mid-fight. A game that doesn't answer, or a plugin without
/// gm_quiet, counts as quiet (nothing to wait for).
pub fn quiet(games: &[(String, std::sync::Arc<Game>)]) -> bool {
    let ids: Vec<String> = games.iter().map(|(id, _)| id.clone()).collect();
    if let Some((at, was, q)) = QUIET.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        if at.elapsed() < Duration::from_secs(1) && *was == ids {
            return *q;
        }
    }
    let q = games.iter().all(|(_, g)| g.rcon.send("gm_quiet").ok().and_then(|r| quiet_reply(&r)).unwrap_or(true));
    *QUIET.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), ids, q));
    q
}

/// A helper that ended by itself at `died` may start again now: nothing hosted, a quiet moment, or it
/// has waited QUIET_WAIT_MAX. `quiet` is asked only when it matters.
pub fn may_restart(died: Instant, hosted: bool, quiet: impl FnOnce() -> bool) -> bool {
    !hosted || died.elapsed() >= QUIET_WAIT_MAX || quiet()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restart_waits_for_a_quiet_moment_up_to_a_cap() {
        assert_eq!(quiet_reply("GM quiet 1\n"), Some(true));
        assert_eq!(quiet_reply("L 12/26/2026 - 12:00:00: something\nGM quiet 0"), Some(false));
        assert_eq!(quiet_reply("Unknown command: gm_quiet"), None);
        let now = Instant::now();
        assert!(!may_restart(now, true, || false), "mid-fight: wait");
        assert!(may_restart(now, true, || true), "freeze time: now");
        assert!(may_restart(now, false, || panic!("nothing hosted: not asked")));
        let Some(long_ago) = Instant::now().checked_sub(QUIET_WAIT_MAX) else { return };
        assert!(may_restart(long_ago, true, || false), "waited long enough: now");
    }

    #[test]
    fn a_blip_isnt_an_end_but_a_closed_game_is() {
        let id = "hostwatch-test-blip";
        assert!(!decide(id, false, || true), "never seen: not hosting");
        assert!(decide(id, true, || true));
        // one poll that timed out, the game still open: still hosting
        assert!(decide(id, false, || true));
        assert!(decide(id, false, || true));
        // the program closed: over at once
        assert!(!decide(id, false, || false));
        assert!(!decide(id, false, || true), "once over, it needs to answer again");
    }

    #[test]
    fn starting_counts_until_it_answers() {
        let id = "hostwatch-test-start";
        assert!(!decide(id, false, || true));
        starting(id);
        assert!(is_starting(id));
        // the map still loading: the helpers may already run
        assert!(decide(id, false, || false));
        assert!(decide(id, true, || true));
        assert!(!is_starting(id), "answered: no longer starting");
        // (checked: an Instant can't go back past the computer's start, which is where Windows counts from)
        let Some(long_ago) = Instant::now().checked_sub(GRACE + Duration::from_secs(1)) else { return };
        with(|w| {
            w.seen.insert(id.into(), long_ago);
        });
        assert!(!decide(id, false, || true), "quiet for longer than GRACE: over");
    }
}

/// The hosting timeline on a real computer (dev only, never in the app): a hidden dedicated server on
/// this computer stands in for the player's own game (on its own port), with the app's own helper
/// loops, from "Host game" to each helper started, ready and told, the map answering, and every bot's
/// AI Conversation prompt warmed (the plugin's log). LS_HOSTWATCH_OLD=1 measures the old way (helpers
/// only once the map answers, every blip an end).
///   LS_TEST_GAME=<a Half-Life copy with Loner-Strike set up and hlds.exe> LS_APP_DIR=<folder with
///   settings.json> [LS_TL_PORT=27475] [LS_TL_SECS=120] [LS_TL_SPEECH=<a 16-bit WAV of a spoken line>
///   LS_TL_SPEECH_AT=2: Play voice's microphone is that line, said this many seconds after ls-voice starts]
///   cargo test sidecar_timeline -- --ignored --nocapture
#[cfg(test)]
mod timeline_dev {
    use crate::server::{AppState, Shared};
    use std::sync::{Arc, Mutex, OnceLock, RwLock};
    use std::time::{Duration, Instant};

    /// A 16-bit WAV with `at` seconds of quiet before it and 30 s after (mono, its own rate)
    fn padded_wav(src: &std::path::Path, out: &std::path::Path, at: f32) -> std::io::Result<()> {
        let b = std::fs::read(src)?;
        let bad = || std::io::Error::new(std::io::ErrorKind::InvalidData, "not a 16-bit PCM WAV");
        let (mut i, mut rate, mut ch, mut data) = (12usize, 0u32, 1u16, None);
        while i + 8 <= b.len() {
            let id = &b[i..i + 4];
            let n = u32::from_le_bytes(b[i + 4..i + 8].try_into().unwrap()) as usize;
            if id == b"fmt " {
                ch = u16::from_le_bytes([b[i + 10], b[i + 11]]);
                rate = u32::from_le_bytes(b[i + 12..i + 16].try_into().unwrap());
                if u16::from_le_bytes([b[i + 22], b[i + 23]]) != 16 {
                    return Err(bad());
                }
            } else if id == b"data" {
                data = Some(&b[i + 8..(i + 8 + n).min(b.len())]);
            }
            i += 8 + n + (n & 1);
        }
        let data = data.ok_or_else(bad)?;
        let mono: Vec<i16> = data.chunks_exact(2 * ch as usize).map(|f| i16::from_le_bytes([f[0], f[1]])).collect();
        let mut pcm = vec![0i16; (at * rate as f32) as usize];
        pcm.extend(mono);
        pcm.extend(std::iter::repeat(0).take(30 * rate as usize));
        let mut w = Vec::new();
        let len = (pcm.len() * 2) as u32;
        w.extend(b"RIFF");
        w.extend((36 + len).to_le_bytes());
        w.extend(b"WAVEfmt ");
        w.extend(16u32.to_le_bytes());
        w.extend(1u16.to_le_bytes());
        w.extend(1u16.to_le_bytes());
        w.extend(rate.to_le_bytes());
        w.extend((rate * 2).to_le_bytes());
        w.extend(2u16.to_le_bytes());
        w.extend(16u16.to_le_bytes());
        w.extend(b"data");
        w.extend(len.to_le_bytes());
        for s in pcm {
            w.extend(s.to_le_bytes());
        }
        std::fs::write(out, w)
    }

    #[test]
    #[ignore]
    fn sidecar_timeline() {
        let (Ok(hl), Some(_)) = (std::env::var("LS_TEST_GAME"), std::env::var_os("LS_APP_DIR")) else {
            eprintln!("Set LS_TEST_GAME (a Half-Life copy with hlds) and LS_APP_DIR.");
            return;
        };
        let port: u16 = std::env::var("LS_TL_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(27475);
        let secs: u64 = std::env::var("LS_TL_SECS").ok().and_then(|p| p.parse().ok()).unwrap_or(120);
        let hl = std::path::PathBuf::from(hl);
        let app_dir = crate::sys::app_dir();
        // (a listen server's Game, as the player's own, answering on the test port)
        let g = crate::game::Game::on_port(&hl, "cstrike", port, false);
        // (the password file the plugin reads at map start)
        let _ = g.state();
        let logs = g.dir.join("addons/amxmodx/logs");
        let _ = std::fs::create_dir_all(&logs);
        for e in std::fs::read_dir(&logs).into_iter().flatten().flatten() {
            let _ = std::fs::remove_file(e.path());
        }
        let st: Shared = Arc::new(AppState {
            current: RwLock::new(None),
            hosts: RwLock::new(vec!["127.0.0.1:8039".into()]),
            lan_hosts: RwLock::new(vec![]),
            token: RwLock::new(String::new()),
            app: OnceLock::new(),
            phone: Mutex::new(crate::app_api::Phone::default()),
        });
        st.set_game(Some(Arc::new(g)));
        // (Play voice's microphone: a recording, the line said a little after ls-voice starts)
        if let Ok(speech) = std::env::var("LS_TL_SPEECH") {
            let at: f32 = std::env::var("LS_TL_SPEECH_AT").ok().and_then(|v| v.parse().ok()).unwrap_or(2.0);
            let out = app_dir.join("tl-speech.wav");
            padded_wav(std::path::Path::new(&speech), &out, at).expect("speech wav");
            std::env::set_var("LS_PLAYVOICE_WAV", &out);
        }
        crate::smartchat::watch(st.clone());
        crate::orders::watch(st.clone());
        crate::botvoice::live::watch(st.clone());
        crate::playvoice::watch(st.clone());
        std::thread::sleep(Duration::from_secs(3));
        // (while hlds runs it's "the game's program": a map change or a slow poll is a blip, as in the game)
        super::TEST_OPEN.store(true, std::sync::atomic::Ordering::SeqCst);
        // "Host game": as app_api::launch, the start first, then the game
        let wall0 = std::time::SystemTime::now();
        super::starting("local");
        let exe = hl.join(if cfg!(windows) { "hlds.exe" } else { "hlds_linux" });
        let mut child = crate::sys::command(&exe)
            .args(["-console", "-game", "cstrike", "-insecure", "+ip", "127.0.0.1", "-port", &port.to_string(), "+sv_lan", "1", "+maxplayers", "16", "+map", "de_dust2"])
            .current_dir(&hl)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("hlds");
        super::mark("the game started (hlds)");
        let until = Instant::now() + Duration::from_secs(secs);
        let mut warmed: Option<String> = None;
        let status_txt = hl.join("cstrike/addons/amxmodx/data/gamemodes/lsvoice/status.txt");
        let _ = std::fs::remove_file(&status_txt);
        let mut status_seen = false;
        while Instant::now() < until {
            std::thread::sleep(Duration::from_millis(200));
            if !status_seen && status_txt.is_file() {
                status_seen = true;
                super::mark("the game answers Play voice (gm_extras' first status.txt)");
            }
            if warmed.is_none() {
                for e in std::fs::read_dir(&logs).into_iter().flatten().flatten() {
                    let t = std::fs::read_to_string(e.path()).unwrap_or_default();
                    if let Some(l) = t.lines().find(|l| l.contains("every bot's prompt start is warmed")) {
                        warmed = Some(l.to_string());
                        super::mark(&format!("the plugin: {}", l.split("gm_ai_model: ").nth(1).unwrap_or(l)));
                    }
                }
            }
        }
        let tl = super::timeline();
        super::TEST_OPEN.store(false, std::sync::atomic::Ordering::SeqCst);
        let _ = child.kill();
        let _ = child.wait();
        crate::smartchat::shutdown(&st);
        crate::orders::shutdown(&st);
        crate::botvoice::live::shutdown(&st);
        crate::playvoice::stop_all();
        let _ = wall0;
        let _ = std::fs::remove_file(app_dir.join("tl-speech.wav"));
        println!("TIMELINE ({})", if std::env::var_os("LS_HOSTWATCH_OLD").is_some() { "old way" } else { "new way" });
        for (ms, what) in tl {
            println!("  {:>6.1} s  {what}", ms as f64 / 1000.0);
        }
    }
}
