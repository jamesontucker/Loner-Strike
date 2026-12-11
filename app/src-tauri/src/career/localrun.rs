//! Career nights in the person's own game, for real (ignored tests: they need a server copy and
//! Python). A night starts the way the Career page's Play starts it, through api_play: the night's
//! files (write_night, the plans), the crash watch, then app_api::launch with the night's profile
//! and +localinfo ls_career, which writes the mode's plugin list and the one-shot start file. The
//! start itself goes to a server copy standing in for the game (steam.rs TEST_LAUNCH: its hlds with
//! the same options), and a stand-in person (scripts/career-night-tests/standin.py, a real client
//! as far as the server knows) joins it the way the person did on 2026-12-11: on T a second after
//! connecting, before the night's bots are in, then /ready. Before the nights, a Quick play start
//! (classic, 15 bots, a LAN party bot style) leaves its saved settings behind, as it did then.
//! The result comes back through bring_in as the Career page brings it in, and the teams are
//! checked (teamcheck.py: gm_scrim's lineup line, the game's own kill log, the result's lineup).
//!
//!   LS_LOCAL_GAME  the server copy (hlds.exe or hlds_linux, cstrike/ with Loner-Strike's plugins)
//!   LS_STANDIN     the folder with standin.py and teamcheck.py
//!   LS_PYTHON      python (default python3, python on Windows)
//!   LS_LOCAL_OUT   where each night's logs and files are kept
//!   LS_LOCAL_MAP   the map (de_dust2);  LS_LOCAL_ROUNDS  each night's rounds (12)
//!   `cargo test local_nights_real -- --ignored --nocapture`
use super::*;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

const PERSON: &str = "Tester";

struct Run {
    server: Option<Child>,
    person: Option<Child>,
    port: u16,
}

static RUN: Mutex<Option<Run>> = Mutex::new(None);
static PSCRIPT: Mutex<String> = Mutex::new(String::new());

fn env(k: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| panic!("{k} is needed"))
}

fn python() -> String {
    std::env::var("LS_PYTHON").unwrap_or_else(|_| if cfg!(windows) { "python".into() } else { "python3".into() })
}

fn out_dir(label: &str) -> PathBuf {
    let d = PathBuf::from(env("LS_LOCAL_OUT")).join(label);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The test's "Steam": the server copy with the game's options, on a free port, logging; the
/// stand-in person joins it once it answers. The game counts as running while the server is up.
fn install_launcher(out: PathBuf) {
    *crate::steam::TEST_LAUNCH.lock().unwrap() = Some(Box::new(move |hl: &Path, appid: &str, args: &[String]| {
        stop_all();
        let game = if appid == "80" { "czero" } else { "cstrike" };
        let port = crate::tools::health::free_port()?;
        let exe = if cfg!(windows) { hl.join("hlds.exe") } else { hl.join("hlds_linux") };
        let mut cmd = Command::new(&exe);
        cmd.current_dir(hl);
        if !cfg!(windows) {
            cmd.env("LD_LIBRARY_PATH", ".");
        }
        cmd.args(["-console", "-game", game, "-port", &port.to_string(), "+ip", "127.0.0.1", "-nomaster", "-insecure", "+sv_lan", "1", "+log", "on"]);
        cmd.args(args);
        println!("game start: {} {}", exe.display(), args.join(" "));
        let server = cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| format!("the server copy: {e}"))?;
        crate::steam::TEST_GAME_UP.store(true, Ordering::SeqCst);
        // the person: the listen server's own player connects as the map comes up
        std::thread::sleep(Duration::from_secs(3));
        let script = PSCRIPT.lock().unwrap().clone();
        let standin = PathBuf::from(env("LS_STANDIN"));
        let person = Command::new(python())
            .arg(standin.join("standin.py"))
            .args([&port.to_string(), PERSON, "--script", &script, "--secs", "3000", "--cmds"])
            .arg(out.join("standin.cmds"))
            .stdin(Stdio::null())
            .stdout(std::fs::File::create(out.join("standin.log")).map_err(|e| e.to_string())?)
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("standin.py: {e}"))?;
        *RUN.lock().unwrap() = Some(Run { server: Some(server), person: Some(person), port });
        Ok(())
    }));
}

fn stop_all() {
    if let Some(mut r) = RUN.lock().unwrap().take() {
        for c in [r.person.take(), r.server.take()].into_iter().flatten() {
            let mut c = c;
            let _ = c.kill();
            let _ = c.wait();
        }
        println!("stopped the game on port {}", r.port);
    }
    crate::steam::TEST_GAME_UP.store(false, Ordering::SeqCst);
}

fn server_alive() -> bool {
    RUN.lock().unwrap().as_mut().and_then(|r| r.server.as_mut()).is_some_and(|s| s.try_wait().ok().flatten().is_none())
}

fn state(g: &crate::game::Game) -> Arc<crate::server::AppState> {
    let st = Arc::new(crate::server::AppState {
        current: std::sync::RwLock::new(None),
        hosts: std::sync::RwLock::new(vec!["127.0.0.1:1".into()]),
        lan_hosts: std::sync::RwLock::new(vec![]),
        token: std::sync::RwLock::new("testtoken0123456789".into()),
        app: std::sync::OnceLock::new(),
        phone: Mutex::new(crate::app_api::Phone::default()),
    });
    *st.current.write().unwrap() = Some(Arc::new(crate::game::Game::new(&g.hl, &g.name)));
    st
}

use std::sync::Arc;

/// The game's logs and the night's files, kept for the team check (AMX logs as amx_*, the game's
/// own as hl_*), then emptied so the next night's are its own
fn keep_logs(gdir: &Path, out: &Path) {
    for (from, pre) in [(gdir.join("addons/amxmodx/logs"), "amx_"), (gdir.join("logs"), "hl_")] {
        for e in std::fs::read_dir(&from).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.ends_with(".log") {
                let _ = std::fs::copy(e.path(), out.join(format!("{pre}{n}")));
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    let data = gdir.join("addons/amxmodx/data/gamemodes");
    for f in [night::MATCH_FILE, night::RESULT_FILE, night::LIVE_FILE, "global.cfg", "career_feel_result.json"] {
        let _ = std::fs::copy(data.join(f), out.join(f));
    }
}

/// A Quick play start as the Play page makes it (classic, a bot count, a bot style), the person
/// joining T, a minute of it, closed: what it saves stays for the next start
async fn quick_play_first(st: &crate::server::Shared, map: &str) {
    let out = out_dir("quickplay");
    install_launcher(out.clone());
    *PSCRIPT.lock().unwrap() = "1:jointeam 1;1.3:joinclass 5".into();
    let settings = [("gm_botstyle".to_string(), "9".to_string())].into_iter().collect();
    let req = crate::app_api::LaunchReq { map: Some(map.into()), mode: Some("classic".into()), bots: Some(15), settings, ..Default::default() };
    let r = crate::app_api::launch(st, true, req, crate::app_api::StartExtra::default()).await;
    assert!(r.get("ok").is_some(), "Quick play start: {r}");
    tokio::time::sleep(Duration::from_secs(60)).await;
    stop_all();
    let g = st.game().unwrap();
    keep_logs(&g.dir, &out);
    let saved = std::fs::read_to_string(g.data.join("global.cfg")).unwrap_or_default();
    println!("after Quick play, global.cfg: {}", saved.replace('\n', " | "));
    assert!(saved.contains("bot_quota") && saved.contains("gm_botstyle"), "Quick play saved its bot count and style: {saved}");
}

/// One night played in "your game": started by api_play, the person in, the result brought in
async fn play_night(st: &crate::server::Shared, cid: &str, night_id: &str, label: &str) -> Value {
    let out = out_dir(label);
    install_launcher(out.clone());
    // on T a second in, before the night's players are added (6 s), /ready once they're in
    *PSCRIPT.lock().unwrap() = "1:jointeam 1;1.3:joinclass 5;40:say /ready;50:say /ready".into();
    let mut headers = HeaderMap::new();
    headers.insert("x-panel", "1".parse().unwrap());
    let req = PlayReq { night: night_id.into(), how: None, resume: false, lang: None };
    let (_, Json(v)) = api_play(State(st.clone()), UrlPath(cid.to_string()), headers, Some(axum::Extension(crate::server::OnComputer)), Json(req)).await;
    assert!(v.get("error").is_none(), "Play: {v}");
    let g = st.game().unwrap();
    let start = Instant::now();
    let result = g.data.join(night::RESULT_FILE);
    while start.elapsed() < Duration::from_secs(45 * 60) && server_alive() && !result.exists() {
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
    let finished = result.exists();
    println!("{label}: {} after {:?}", if finished { "result" } else { "NO RESULT" }, start.elapsed());
    tokio::time::sleep(Duration::from_secs(8)).await;
    stop_all();
    keep_logs(&g.dir, &out);
    // the Career page's bring-in, after the game closed
    let (cid2, st2) = (cid.to_string(), st.clone());
    let c = blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = load_open(&cid2).unwrap();
        let live = bring_in(&st2, &mut c);
        save::save_to(&save::dir(&c.id), &c).unwrap();
        println!("bring_in: {live:?}");
        c
    })
    .await;
    let n = c.night(night_id).unwrap();
    println!("{label}: night {} state {} score {:?}", n.id, n.state, n.result.as_ref().map(|o| o.score));
    // the team check, from the server's own logs and the result
    let check = Command::new(python())
        .arg(PathBuf::from(env("LS_STANDIN")).join("teamcheck.py"))
        .arg(out.join(night::MATCH_FILE))
        .arg(PERSON)
        .arg(&out)
        .output()
        .expect("teamcheck.py");
    let text = String::from_utf8_lossy(&check.stdout).to_string();
    std::fs::write(out.join("teamcheck.txt"), &text).unwrap();
    println!("{text}");
    assert!(finished, "{label}: the night has a result");
    assert_eq!(n.state, "done", "{label}: the result came back into the career");
    assert!(check.status.success(), "{label}: teamcheck failed");
    json!({"night": n.id, "kind": n.kind, "score": n.result.as_ref().map(|o| o.score)})
}

/// The next night to play: quick-model nights (and rest nights passed) until one of `kind` is next
fn up_to(c: &mut Career, kind: &str, map: &str) -> String {
    for _ in 0..40 {
        for i in 0..c.events.len() {
            if c.events[i].answer.is_none() {
                let _ = story::answer(c, i, 0);
            }
        }
        let n = c.next_night().expect("a night left").clone();
        if n.kind == kind {
            // (a test's length: MR12 like the user's scrim, real time on a server copy; LS_LOCAL_ROUNDS)
            let rounds = std::env::var("LS_LOCAL_ROUNDS").ok().and_then(|r| r.parse().ok()).unwrap_or(12);
            let nn = c.night_mut(&n.id).unwrap();
            nn.map = map.into();
            nn.maxrounds = rounds;
            return n.id;
        }
        if n.kind == rest::KIND {
            c.night_mut(&n.id).unwrap().state = "done".into();
            continue;
        }
        let n = ready_to_start(c, &n.id, "quick", false).unwrap_or_else(|e| panic!("night {} blocked: {e}", n.id)).clone();
        let o = quick_night(c, &n);
        finish_night(c, &n, o);
    }
    panic!("no {kind} night came up")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn local_nights_real() {
    let map = std::env::var("LS_LOCAL_MAP").unwrap_or_else(|_| "de_dust2".into());
    let hl = PathBuf::from(env("LS_LOCAL_GAME"));
    let g = crate::game::Game::new(&hl, "cstrike");
    assert!(!g.dedicated);
    let st = state(&g);
    // (no night's files or results from an earlier run in the copy)
    for f in [night::MATCH_FILE, night::RESULT_FILE, night::LIVE_FILE] {
        let _ = std::fs::remove_file(g.data.join(f));
    }
    quick_play_first(&st, &map).await;
    let cid = format!("c-local-{}", crate::control::random_hex(3));
    let mut c = new_career(&cid, "cstrike", 1);
    let scrim = up_to(&mut c, "scrim", &map);
    save::save_to(&save::dir(&c.id), &c).unwrap();
    let a = play_night(&st, &cid, &scrim, "scrim").await;
    let mut c = load_open(&cid).unwrap();
    let matchn = up_to(&mut c, "match", &map);
    save::save_to(&save::dir(&c.id), &c).unwrap();
    let b = play_night(&st, &cid, &matchn, "match").await;
    *crate::steam::TEST_LAUNCH.lock().unwrap() = None;
    println!("LOCAL NIGHTS PASS {a} {b}");
}
