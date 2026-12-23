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
//!
//! A co-op night (local_coop_real) goes the app's own way too: coop::nights::start (the Co-op
//! panel's Start the night) makes the hidden server from a server copy registered in this test's
//! own app folder (LS_COOP_SERVER, as the tester is; the copy goes under LS_SERVERS_DIR) and joins
//! the host's game through servers::launch_join, which reaches the test launcher: the host's
//! stand-in joins from 127.0.0.1 and a friend's stand-in, by the friend's game name, from
//! 127.0.0.2 (gm_scrim takes only 127.0.0.1 for the host's own game). The server stays on
//! 127.0.0.1, a LAN server, never listed (health.rs COOP_LOCAL_TEST).
//!
//! The three ways to play a night (role.rs), each a whole night with the stand-in taking part in the calls as a
//! person's chat and voice do (Driver, check_calls): you call (local_nights_real: "lets do <plan>" in several rounds,
//! answered and run), you play anchor and a bot calls (local_botcaller_real: his calls, your suggestions and one
//! overrule), the Coach from the bench with a bot caller (local_bench_night_real, or local_bench_real with
//! LS_BENCH_FULL=1: suggestions from Spectator, half-time notes, the result).
//!
//! Each night's logs are read for LIVE ON 3 (gm_careerfeel's lines, +localinfo ls_feel_log 1),
//! bot voice lines (gm_botvoice_log 1, set in the copy's amxx.cfg) and the plan trail ([trail]).
use super::*;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

const PERSON: &str = "Tester";
/// What the stand-in logs of what the game shows the person ("heard: ..."): gm_tactics' answers to a plan call
/// (TAC_RUNNING / TAC_NEXT "Running <plan>.", TAC_NO_PLAN, TAC_CALLER_DOWN) and the caller's answers put in the
/// person's own chat ("(<caller>) ok <plan>": a Coach on Spectator doesn't see his clan's team chat)
/// and gm_extras' `Heard: "<words>"` for a line the voice helper heard
const HEAR: &str = "Running |No plan like|is dead. Your suggestion|) ok |) nah not this round|) we dont have that one|) fine. your call|Heard:|isn't live yet|Plans you can call";

struct Run {
    server: Option<Child>,
    person: Option<Child>,
    /// a co-op friend's stand-in
    friend: Option<Child>,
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
        cmd.args(["-console", "-game", game, "-port", &port.to_string(), "+ip", "127.0.0.1", "-nomaster", "-insecure", "+sv_lan", "1", "+log", "on", "+localinfo", "ls_feel_log", "1"]);
        // (the person's own game is a listen server, its host the person: this copy is a dedicated server, so it's told
        // which player stands in for the host - gm_extras' "ask host ...", the overlay's and the phone's calls)
        cmd.args(["+localinfo", "ls_voice_host", PERSON]);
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
            .args([&port.to_string(), PERSON, "--script", &script, "--secs", "3000", "--hear", HEAR, "--cmds"])
            .arg(out.join("standin.cmds"))
            .stdin(Stdio::null())
            .stdout(std::fs::File::create(out.join("standin.log")).map_err(|e| e.to_string())?)
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("standin.py: {e}"))?;
        *RUN.lock().unwrap() = Some(Run { server: Some(server), person: Some(person), friend: None, port });
        Ok(())
    }));
}

fn stop_all() {
    // (the server's log file is written in blocks: it's closed first, so the last lines - a round's plan picks, the caller's
    // answers - are in it when keep_logs takes it; a killed server loses what it still held. The co-op server's own copy
    // answers on its port the same way; no answer: nothing lost but those lines)
    let port = RUN.lock().unwrap().as_ref().filter(|r| r.server.is_some()).map(|r| r.port);
    if let (Some(port), Ok(hl)) = (port, std::env::var("LS_LOCAL_GAME")) {
        let g = crate::game::Game::on_port(&PathBuf::from(hl), "cstrike", port, false);
        if g.rcon.send("log off").is_ok() {
            std::thread::sleep(Duration::from_secs(2));
        }
    }
    if let Some(mut r) = RUN.lock().unwrap().take() {
        for c in [r.friend.take(), r.person.take(), r.server.take()].into_iter().flatten() {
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
    // (LS_LOCAL_QP_STYLE: gm_botstyle, 9 LAN party by default; 5 Locked In / 7 Gods play the pro era book, 2 / 9 the Main one)
    let style = std::env::var("LS_LOCAL_QP_STYLE").unwrap_or_else(|_| "9".into());
    // the era books beside the maps, as setup's core-configs step writes them in every game (setup/core.rs)
    {
        let g = st.game().unwrap();
        for m in crate::tools::tactics::era::proven_maps(&g.name) {
            let m = &m;
            for (suffix, level) in crate::tools::tactics::era::LEVELS {
                let Some(text) = crate::tools::tactics::era::proven_text(m, *level) else { continue };
                let p = g.dir.join(crate::tools::tactics::era::file_name_for(m, suffix));
                if std::fs::read(&p).ok().as_deref() != Some(text.as_bytes()) {
                    std::fs::write(&p, text).unwrap();
                }
            }
        }
        let own = g.dir.join(format!("maps/{map}.lsp"));
        println!("Quick play style {style}: era files written; own Tactics file {} ({})", own.display(), if own.is_file() { "there: it wins" } else { "none" });
    }
    let settings = [("gm_botstyle".to_string(), style.clone())].into_iter().collect();
    let req = crate::app_api::LaunchReq { map: Some(map.into()), mode: Some("classic".into()), bots: Some(15), settings, ..Default::default() };
    let r = crate::app_api::launch(st, true, req, crate::app_api::StartExtra::default()).await;
    assert!(r.get("ok").is_some(), "Quick play start: {r}");
    // (three rounds or so: a side's plan is optional some rounds - "LS_PLAN none" - so one round could pick none by chance)
    tokio::time::sleep(Duration::from_secs(150)).await;
    stop_all();
    let g = st.game().unwrap();
    keep_logs(&g.dir, &out);
    let saved = std::fs::read_to_string(g.data.join("global.cfg")).unwrap_or_default();
    println!("after Quick play, global.cfg: {}", saved.replace('\n', " | "));
    assert!(saved.contains("bot_quota") && saved.contains("gm_botstyle"), "Quick play saved its bot count and style: {saved}");
    // the style's era book in play: picks of its plans (gm_humanbots sets bot_ls_plans_fallback, the brain reads maps/<map>.<it>.lsp)
    let suffix = match style.as_str() {
        "5" | "7" => "era",
        "2" | "9" => "era-main",
        _ => "",
    };
    let picks = plan_picks(&out);
    let names = era_names(map);
    let book = picks.iter().filter(|(_, p)| names.contains(p)).count();
    println!("QPBOOK style={style} file={suffix} picks={} bookPicks={book} first={:?}", picks.len(), picks.iter().take(3).collect::<Vec<_>>());
    if !suffix.is_empty() && crate::tools::tactics::era::proven_sides(map).is_some() {
        assert!(g.dir.join(crate::tools::tactics::era::file_name_for(map, suffix)).is_file(), "the {suffix} book beside {map}");
        assert!(book > 0, "Quick play style {style}: no plan of {map}'s era book was picked ({} picks)", picks.len());
    }
}

/// One night played in "your game": started by api_play, the person in, the result brought in; the person
/// calls ("lets do <plan>", role.rs: you call)
async fn play_night(st: &crate::server::Shared, cid: &str, night_id: &str, label: &str) -> Value {
    play_night_as(st, cid, night_id, label, Calls::You).await
}

/// One of the night's bots kicked from the server copy 25 s into the first live round (PL-11): what
/// came back in its place, read after the night (`drop_check`)
struct Drop {
    live_at: Option<Instant>,
    kicked: Option<String>,
}

/// The night's bots (career_match.ini's bots0 and bots1, by game name)
fn night_bots(ini: &str) -> Vec<String> {
    ini.lines()
        .filter_map(|l| l.strip_prefix("bots0=").or_else(|| l.strip_prefix("bots1=")))
        .flat_map(|v| v.trim().trim_matches('"').split(',').map(|n| n.trim().to_string()).collect::<Vec<_>>())
        .filter(|n| !n.is_empty())
        .collect()
}

/// The bots that came into the game, in order (the game's own log: `"Name<3><BOT><>" entered the game`)
fn bots_entered(log: &str) -> Vec<String> {
    log.lines()
        .filter(|l| l.contains("<BOT>") && l.ends_with("entered the game"))
        .filter_map(|l| l.split_once(": \"").map(|(_, r)| r))
        .filter_map(|r| r.find("<BOT>").and_then(|b| r[..b].rfind('<')).map(|i| r[..i].to_string()))
        .collect()
}

/// The AMX and game logs kept in `out` (amx_*.log, hl_*.log), each as one text
fn kept_logs(out: &Path) -> (String, String) {
    let (mut amx, mut hl) = (String::new(), String::new());
    for e in std::fs::read_dir(out).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        let text = String::from_utf8_lossy(&std::fs::read(e.path()).unwrap_or_default()).to_string();
        if n.starts_with("amx_") && n.ends_with(".log") {
            amx.push_str(&text);
        } else if n.starts_with("hl_") && n.ends_with(".log") {
            hl.push_str(&text);
        }
    }
    (amx, hl)
}

/// One night played in "your game" (a Coach's watched from Spectator: api_play how "watch"), with the stand-in
/// taking part in the calls the way `calls` says, each checked after the night (check_calls)
async fn play_night_as(st: &crate::server::Shared, cid: &str, night_id: &str, label: &str, calls: Calls) -> Value {
    play_night_run(st, cid, night_id, label, calls, false).await
}

/// play_night_as, and with `drop_one` one of the night's bots kicked 25 s into the first live round (PL-11, drop_check)
async fn play_night_run(st: &crate::server::Shared, cid: &str, night_id: &str, label: &str, calls: Calls, drop_one: bool) -> Value {
    let mut drop = Drop { live_at: None, kicked: None };
    let out = out_dir(label);
    install_launcher(out.clone());
    let coach = calls == Calls::Coach;
    // on T a second in, before the night's players are added (6 s), /ready once they're in; the Coach on Spectator
    // (the Coach also presses the team menu's auto-assign once, as winfix r65b's mistyped key did: it must not
    // put a watcher on a team)
    *PSCRIPT.lock().unwrap() = if coach { "1:jointeam 6;20:jointeam 5;21:joinclass 5".into() } else { "1:jointeam 1;1.3:joinclass 5;40:say /ready;50:say /ready".into() };
    let mut headers = HeaderMap::new();
    headers.insert("x-panel", "1".parse().unwrap());
    let req = PlayReq { night: night_id.into(), how: coach.then(|| "watch".to_string()), resume: false, lang: None };
    let (_, Json(v)) = api_play(State(st.clone()), UrlPath(cid.to_string()), headers, Some(axum::Extension(crate::server::OnComputer)), Json(req)).await;
    assert!(v.get("error").is_none(), "Play: {v}");
    let g = st.game().unwrap();
    let map = load_open(cid).ok().and_then(|c| c.night(night_id).map(|n| n.map.clone())).unwrap_or_else(|| "de_dust2".into());
    // (the night's server, on a free port: its console for the cvars and the voice's gm_botchat_ask)
    let rg = night_console(&g).await;
    let mut driver = Driver::new(calls, &out, &g.data, st.clone(), cid);
    let start = Instant::now();
    let result = g.data.join(night::RESULT_FILE);
    let mut halves = 0;
    // (the night's plan files as the game has them while it's on: they go when the result comes in, mod.rs)
    let mut night_files: [String; 2] = Default::default();
    while start.elapsed() < Duration::from_secs(45 * 60) && server_alive() && !result.exists() {
        tokio::time::sleep(Duration::from_secs(5)).await;
        for (i, file) in [super::playbook::FILE_A, super::playbook::FILE_B].iter().enumerate() {
            if night_files[i].is_empty() {
                night_files[i] = std::fs::read_to_string(g.dir.join(format!("maps/{map}.{file}.lsp"))).unwrap_or_default();
            }
        }
        if let Some(rg) = &rg {
            let live = std::fs::read_to_string(g.data.join(night::LIVE_FILE)).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()).unwrap_or(Value::Null);
            driver.tick(rg, &map, &live).await;
        }
        if drop_one && drop.kicked.is_none() {
            drop_tick(&g, &mut drop);
        }
        // (the Career page and the overlay ask for the career every few seconds while the night is on:
        // that's when the coach's half-time notes come in, halftime.rs)
        let (cid2, st2) = (cid.to_string(), st.clone());
        halves = blocking(move || {
            let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let mut c = load_open(&cid2).unwrap();
            if c.nights.iter().any(|n| n.state == "playing" && n.extra.contains_key(super::halftime::KEY)) {
                return 1;
            }
            bring_in(&st2, &mut c);
            let got = c.nights.iter().any(|n| n.state == "playing" && n.extra.contains_key(super::halftime::KEY));
            if got {
                save::save_to(&save::dir(&c.id), &c).unwrap();
            }
            got as i32
        })
        .await
        .max(halves);
    }
    let finished = result.exists();
    println!("{label}: {} after {:?}", if finished { "result" } else { "NO RESULT" }, start.elapsed());
    tokio::time::sleep(Duration::from_secs(8)).await;
    if let Some(rg) = &rg {
        println!("{label}: gm_career_calls (suggested taken overruled) {:?}", cvar(rg, "gm_career_calls"));
    }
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
    // the coach: his half-time notes (taken while the night was on) and his notes after it; the
    // Locker room's questions after it
    let half = super::halftime::notes_of(n);
    println!("{label}: half-time ({halves}) {:?}", n.extra.get(super::halftime::KEY).map(|h| (h["round"].clone(), h["score"].clone())));
    for x in &half {
        println!("  half {} {} {:?} rounds {:?}", x.kind, x.key, x.args, x.rounds);
    }
    for x in n.result.as_ref().map(|o| o.coach.clone()).unwrap_or_default() {
        println!("  coach {} {} {:?} at {:?}", x.kind, x.key, x.args, x.at);
    }
    println!("{label}: Locker room {:?}", c.events.iter().filter(|e| e.night == n.id).map(|e| (e.id.clone(), e.who.clone(), e.chan.clone())).collect::<Vec<_>>());
    let rounds = n.result.as_ref().map_or(0, |o| o.log.len());
    assert!(rounds <= n.maxrounds as usize / 2 || !half.is_empty() || n.extra.contains_key(super::halftime::KEY), "{label}: the coach's half-time notes came in during the night");
    // the team check, from the server's own logs and the result
    // (a Coach watches: nobody of the night's is a person)
    let check = Command::new(python())
        .arg(PathBuf::from(env("LS_STANDIN")).join("teamcheck.py"))
        .arg(out.join(night::MATCH_FILE))
        .arg(if coach { "-" } else { PERSON })
        .arg(&out)
        .output()
        .expect("teamcheck.py");
    let text = String::from_utf8_lossy(&check.stdout).to_string();
    std::fs::write(out.join("teamcheck.txt"), &text).unwrap();
    println!("{text}");
    let lines = night_lines(&out, label);
    if drop_one {
        drop_check(&out, label, &drop);
    }
    assert!(finished, "{label}: the night has a result");
    assert_eq!(n.state, "done", "{label}: the result came back into the career");
    assert!(check.status.success(), "{label}: teamcheck failed");
    let evidence = check_calls(calls, &out, n, &driver.said, label);
    // the call box's list (api_trail, the overlay's and the Match night page's): tonight's plays for each side, the
    // very plans of the night's files in the game - a new clan's too (winfix r65: empty, its players had run none)
    let list = super::trail_tonight(Some(&*g), &c, n);
    for (text, side) in [(&night_files[0], "t"), (&night_files[1], "ct")] {
        assert!(!text.is_empty(), "{label}: the night's {side} plan file was in the game while it was on");
        let mut want: Vec<String> = vec![];
        for p in crate::tools::tactics::format::parse(text).map(|(t, _)| t.plans).unwrap_or_default() {
            if p.side == side && !want.contains(&p.name) {
                want.push(p.name);
            }
        }
        let got: Vec<String> = list[side].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
        println!("{label}: call list {side} {} plans: {:?}", got.len(), got.iter().take(4).collect::<Vec<_>>());
        assert!(!got.is_empty() && got == want, "{label}: the call list for {side} isn't the night's plans: {got:?} vs {want:?}");
    }
    json!({"night": n.id, "kind": n.kind, "score": n.result.as_ref().map(|o| o.score), "lines": lines, "calls": evidence})
}

/// The night's server console (the launcher's free port), once it's up; None after 90 s without one
async fn night_console(g: &crate::game::Game) -> Option<crate::game::Game> {
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(90) {
        if let Some(p) = RUN.lock().unwrap().as_ref().map(|r| r.port) {
            return Some(crate::game::Game::on_port(&g.hl, &g.name, p, false));
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    println!("no night server port after 90 s: the stand-in says nothing about plans tonight");
    None
}

/// A cvar's value from the night's console ("" when it doesn't answer)
fn cvar(g: &crate::game::Game, name: &str) -> String {
    let r = g.rcon.send(name).unwrap_or_default();
    r.split('"').nth(3).unwrap_or("").to_string()
}

/// How the stand-in takes part in a night's calls (role.rs: who calls), the way a person's chat and voice reach
/// the game: typed in chat (say / say_team, gm_botchat hands it to gm_tactics) or said (the app's voice to text
/// writes "ask <userid> <words>" for gm_extras, which asks gm_botchat as if typed in team chat) or from the overlay's
/// call box (POST /api/career/:id/call)
#[derive(Clone, Copy, PartialEq, Debug)]
enum Calls {
    /// (a) the Coach from the bench with a bot caller: suggestions and overrules from Spectator, typed, spoken (the
    /// voice helper's words) and from the overlay's call box
    Coach,
    /// (b) you play (anchor) and a bot calls: suggestions, and one overrule ("lets do <plan>")
    BotCaller,
    /// (c) you play and call: "lets do <plan>" (once with the bots' chat off: "Bots answer your chat" Off)
    You,
}

/// One thing the stand-in said about a plan
#[derive(Debug, Clone)]
struct Said {
    /// career_live.json's round when it was said (the rounds over by then)
    round: i64,
    /// the clan's side then, as the brain names teams ("T", "CT")
    side: String,
    /// "suggest", "overrule" (over a bot caller's head) or "call" (you call)
    kind: &'static str,
    plan: String,
    /// "typed"; "voice" (the voice helper's speech-to-text result into the game, as ls-voice sends it: "heard" and
    /// "ask <userid> <words>" requests in data/gamemodes/lsvoice, gm_extras -> gm_botchat_ask); "overlay" (the
    /// overlay's and the phone's call box: POST /api/career/:id/call, "Suggest it to <caller>" / "Overrule: run it" /
    /// "Call it"); either with ", bot chat off" ("Bots answer your chat" Off)
    how: &'static str,
    /// gm_career_calls (suggested taken overruled) right after it was said
    calls: String,
    /// the words said for the plan ("own words": as a person says it, "b rush" for "Eco rush B"; else its name)
    words: String,
    /// the side's plan in the brain (ls_plan_t/ct) and in the night's live feed (career_live.json: the overlay's
    /// Plan line), just before it was said and 3 s after; and your part in the feed after (the overlay's You line)
    brain: [String; 2],
    shown: [String; 2],
    part: String,
}

struct Driver {
    calls: Calls,
    cmds: PathBuf,
    /// the game's data/gamemodes (the voice helper's lsvoice folder is in it)
    data: PathBuf,
    st: crate::server::Shared,
    cid: String,
    last_round: i64,
    said: Vec<Said>,
    uid: String,
    /// a suggestion made before the night was live (the warmup): done
    pre: bool,
}

impl Driver {
    fn new(calls: Calls, out: &Path, data: &Path, st: crate::server::Shared, cid: &str) -> Self {
        Driver { calls, cmds: out.join("standin.cmds"), data: data.to_path_buf(), st, cid: cid.to_string(), last_round: -1, said: vec![], uid: String::new(), pre: false }
    }

    /// What's said this time (kind, how), by how much was said already; None: nothing more tonight. The ways a
    /// person says it most come first: a short night (7-0, five rounds to speak in) still has each
    fn next(&self) -> Option<(&'static str, &'static str)> {
        let k = self.said.len();
        let plan = match self.calls {
            Calls::Coach => [("suggest", "typed"), ("suggest", "voice"), ("suggest", "overlay"), ("overrule", "voice"), ("suggest", "typed"), ("suggest", "voice"), ("suggest", "overlay"), ("overrule", "overlay")].get(k).copied(),
            Calls::BotCaller => [("suggest", "typed"), ("suggest", "voice"), ("overrule", "typed, own words"), ("suggest", "overlay"), ("suggest", "typed"), ("suggest", "voice")].get(k).copied(),
            Calls::You => [("call", "typed"), ("call", "typed, own words"), ("call", "voice"), ("call", "typed, bot chat off"), ("call", "overlay"), ("call", "voice, bot chat off"), ("call", "typed")].get(k).copied(),
        };
        plan
    }

    /// A round under way: the stand-in says this round's line (not in either half's pistol round: the clan buys
    /// and plays its pistol plan, and the plans called are its gun-round ones)
    async fn tick(&mut self, g: &crate::game::Game, map: &str, live: &Value) {
        if live["phase"] != "live" {
            // (winfix r65's Watch night: the overlay's Suggest before the match was live got no answer and did
            // nothing; it's kept for the first live round now, and the person told so at once)
            // (the feed is written as the night begins, before the warmup's phase is set: "none", then
            // "live" from LIVE ON 3 on, so anything before "live" here is before the match was live)
            if !self.pre && self.calls != Calls::You && live["phase"].as_str().is_some_and(|p| p != "over") {
                self.pre = true;
                println!("before live: phase {}", live["phase"]);
                // (the clan's side in the first live round, a pistol round: its pistol plan, what the caller can
                // take there; the plan files' sides before the brain is pointed at one)
                let plan = first_round_plan(g, map).unwrap_or_else(|| "rush b".into());
                let mut headers = HeaderMap::new();
                headers.insert("x-panel", "1".parse().unwrap());
                let (code, Json(v)) = api_call(State(self.st.clone()), UrlPath(self.cid.clone()), headers, Json(CallReq { how: "suggest".into(), plan: plan.clone() })).await;
                println!("before live: overlay suggest {plan:?}: {code} {v}");
                self.said.push(Said { round: -1, side: String::new(), kind: "suggest", plan: plan.clone(), how: "overlay, before live", calls: cvar(g, "gm_career_calls"), words: plan, brain: [String::new(), String::new()], shown: [String::new(), String::new()], part: String::new() });
            }
            return;
        }
        let round = live["round"].as_i64().unwrap_or(0);
        if round == self.last_round {
            return;
        }
        // (who's in which slot, once live: a teammate's chat line reaches the person with the sender's slot, the
        // name filled in by the game from the scoreboard; the stand-in shows a slot it has no userinfo for as #n)
        let slots = self.cmds.with_file_name("status.txt");
        if !slots.exists() {
            let _ = std::fs::write(&slots, g.rcon.send("status").unwrap_or_default());
        }
        self.last_round = round;
        let half = live["maxrounds"].as_i64().unwrap_or(12) / 2;
        if round == 0 || round == half {
            return;
        }
        let Some((kind, how)) = self.next() else { return };
        // (career_live.json's round moves at the end of the one before, when the caller may be dead until the next
        // starts - a dead caller hears a suggestion only then: it's said once the next round is under way)
        tokio::time::sleep(Duration::from_secs(9)).await;
        let (side, names) = side_plans(g, map);
        if names.is_empty() {
            println!("round {round}: no plan names for the clan's side in {:?}", cvar(g, "bot_ls_plans_file"));
            return;
        }
        // (a different plan each time, so each call is its own in the picks)
        let plan = names[self.said.len() % names.len()].clone();
        // (in a person's own words: the plan's words but its first of three or more, the other way round - "b rush"
        // for "Eco rush B", "a long" for "Force long A"; gm_tactics finds the plan they mean)
        let said_plan = if how.ends_with("own words") { own_words(&plan) } else { plan.clone() };
        let words = if kind == "suggest" { format!("suggest {said_plan}") } else { format!("lets do {said_plan}") };
        let ours = if side == "CT" { "ls_plan_ct" } else { "ls_plan_t" };
        let feed = |d: &Path| -> (String, String) {
            let v = std::fs::read_to_string(d.join(night::LIVE_FILE)).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or(Value::Null);
            (v["plan"].as_str().unwrap_or("").to_string(), v["you"].as_str().unwrap_or("").to_string())
        };
        let brain0 = cvar(g, ours);
        let (shown0, _) = feed(&self.data);
        let chat = if self.calls == Calls::Coach { "say" } else { "say_team" };
        // (a person with "Bots answer your chat" Off)
        let off = how.ends_with("bot chat off");
        let was = cvar(g, "gm_botchat_humans");
        if off {
            let _ = g.rcon.send("gm_botchat_humans 0");
        }
        if how.starts_with("voice") {
            // what ls-voice sends once it has the words: shown to the person ("Heard: ..."; the app turns
            // gm_voice_heard on with voice), then asked of the bots as said in team chat
            if self.uid.is_empty() {
                self.uid = userid(g, PERSON);
            }
            let _ = g.rcon.send("gm_voice_heard 1");
            for line in [format!("heard {} {words}", self.uid), format!("ask {} {words}", self.uid)] {
                println!("voice helper: {line} -> {:?}", self.voice_request(&line));
            }
        } else if how == "overlay" {
            // the overlay's call box, as its button posts (suggest: "Suggest it to <caller>"; a call over his head
            // or your own: "Overrule: run it" / "Call it")
            let mut headers = HeaderMap::new();
            headers.insert("x-panel", "1".parse().unwrap());
            let req = CallReq { how: if kind == "suggest" { "suggest".into() } else { "call".into() }, plan: plan.clone() };
            let (code, Json(v)) = api_call(State(self.st.clone()), UrlPath(self.cid.clone()), headers, Json(req)).await;
            println!("overlay call box: {code} {v}");
        } else {
            self.type_line(&format!("{chat} \"{words}\""));
        }
        tokio::time::sleep(Duration::from_secs(3)).await;
        if off {
            let _ = g.rcon.send(&format!("gm_botchat_humans {}", if was.is_empty() { "1" } else { &was }));
        }
        let calls = cvar(g, "gm_career_calls");
        let brain1 = cvar(g, ours);
        let (shown1, part) = feed(&self.data);
        println!("round {round} ({side}): {kind} {plan:?} as {said_plan:?} ({how}) -> calls {calls:?} ls_plan_ev {:?}; plan in the brain {brain0:?} -> {brain1:?}, in the feed {shown0:?} -> {shown1:?}, you {part:?}", cvar(g, "ls_plan_ev"));
        self.said.push(Said { round, side, kind, plan, how, calls, words: said_plan, brain: [brain0, brain1], shown: [shown0, shown1], part });
    }

    /// One request into the game the way the voice helper writes it (app/voice-agent game.rs: a new .tmp file, renamed
    /// to .cmd), read by gm_extras within a frame
    fn voice_request(&self, line: &str) -> std::io::Result<()> {
        let dir = self.data.join("lsvoice");
        std::fs::create_dir_all(&dir)?;
        // (each request its own file, as ls-voice numbers them: the "heard" and "ask" of one line are written in the
        // same millisecond, and one name for both put the second over the first)
        static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let name = format!("{}-{}-{n}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0), std::process::id());
        let tmp = dir.join(format!("{name}.tmp"));
        std::fs::write(&tmp, format!("{line}\n"))?;
        std::fs::rename(&tmp, dir.join(format!("{name}.cmd")))
    }

    /// A line typed in the game's chat (the stand-in sends it as the game sends what's typed)
    fn type_line(&self, line: &str) {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&self.cmds).unwrap();
        let _ = writeln!(f, "{line}");
        println!("stand-in: {line}");
    }
}

/// A plan's name as a person says it: its plain words but the first of three or more, the other way round
/// ("Eco rush B" -> "b rush", "Force long A" -> "a long", "SK B all five" -> "five all b")
fn own_words(plan: &str) -> String {
    let w: Vec<String> = plan.split(|ch: char| !ch.is_ascii_alphanumeric()).filter(|x| !x.is_empty()).map(|x| x.to_lowercase()).collect();
    let keep = if w.len() >= 3 { &w[1..] } else { &w[..] };
    keep.iter().rev().cloned().collect::<Vec<_>>().join(" ")
}

/// A player's userid from the console's status (`#  2 "Tester" 3 STEAM_ID_LAN ...`: the number after the name)
fn userid(g: &crate::game::Game, name: &str) -> String {
    let s = g.rcon.send("status").unwrap_or_default();
    s.lines()
        .find_map(|l| l.split(&format!("\"{name}\"")).nth(1).and_then(|r| r.split_whitespace().next()).map(String::from))
        .unwrap_or_default()
}

/// The clan's side now and its plans tonight: the plan file gm_scrim points the brain at (career_a: the clan on T,
/// career_b: on CT; the cvar names it without the map and .lsp), its book's plan names for the side - plain names
/// (what a person says), gun-round ones first
fn side_plans(g: &crate::game::Game, map: &str) -> (String, Vec<String>) {
    let file = cvar(g, "bot_ls_plans_file");
    let ct = file.contains(super::playbook::FILE_B);
    let f = if file.is_empty() { format!("{map}.{}.lsp", super::playbook::FILE_A) } else if file.ends_with(".lsp") { file.clone() } else { format!("{map}.{file}.lsp") };
    let text = std::fs::read_to_string(g.dir.join("maps").join(f.trim_start_matches("maps/"))).unwrap_or_default();
    let side = if ct { "ct" } else { "t" };
    let plain = |n: &str| !n.is_empty() && n.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == ' ');
    let (mut guns, mut pistols) = (Vec::<String>::new(), Vec::<String>::new());
    for l in text.lines() {
        let Some(rest) = l.strip_prefix(&format!("book {side} ")) else { continue };
        let Some(name) = rest.split("name=").nth(1).map(|n| n.trim().to_string()).filter(|n| plain(n)) else { continue };
        let to = if rest.starts_with("pistol ") { &mut pistols } else { &mut guns };
        if !to.contains(&name) {
            to.push(name);
        }
    }
    guns.extend(pistols.into_iter().filter(|p| !guns.contains(p)).collect::<Vec<_>>());
    (if ct { "CT" } else { "T" }.to_string(), guns)
}

/// The plan a person would suggest before the match is live: a pistol plan of the side the clan starts on
/// (the night file's side0), from that side's plan file
fn first_round_plan(g: &crate::game::Game, map: &str) -> Option<String> {
    let ini = std::fs::read_to_string(g.data.join(night::MATCH_FILE)).unwrap_or_default();
    let ct = ini.lines().any(|l| l.trim() == "side0=CT");
    let (file, side) = if ct { (super::playbook::FILE_B, "ct") } else { (super::playbook::FILE_A, "t") };
    let text = std::fs::read_to_string(g.dir.join(format!("maps/{map}.{file}.lsp"))).unwrap_or_default();
    let plain = |n: &str| !n.is_empty() && n.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == ' ');
    text.lines().filter_map(|l| l.strip_prefix(&format!("book {side} pistol "))).filter_map(|r| r.split("name=").nth(1).map(|n| n.trim().to_string())).find(|n| plain(n))
}

/// How a player's chat lines show to the person: "(name) " and, for a slot the stand-in had no userinfo for,
/// "(#n) " with the slot the night's status gave the name (status.txt the driver kept)
fn chat_as(out: &Path, name: &str) -> Vec<String> {
    let status = std::fs::read_to_string(out.join("status.txt")).unwrap_or_default();
    let mut v = vec![format!("({name}) ")];
    for l in status.lines() {
        let Some(r) = l.trim_start().strip_prefix('#') else { continue };
        let mut it = r.trim_start().splitn(2, ' ');
        let (Some(n), Some(rest)) = (it.next().and_then(|n| n.parse::<u32>().ok()), it.next()) else { continue };
        if rest.trim_start().starts_with(&format!("\"{name}\"")) {
            v.push(format!("(#{n}) "));
        }
    }
    v
}

#[test]
fn a_chat_line_by_slot_is_the_named_player() {
    let out = std::env::temp_dir().join(format!("ls-chat-as-{}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();
    let status = "hostname:  aSc vs hii - scrim\n#      name userid uniqueid frag time ping loss adr\n# 1 \"Tester\"   2 STEAM_0:0:1   0 05:01   12    0 127.0.0.1:27005\n# 4 \"[aSc]Mara\"   5 BOT   3 05:00    0    0\n#10 \"hii.sisu\" 11 BOT 1 05:00 0 0\n10 users\n";
    std::fs::write(out.join("status.txt"), status).unwrap();
    assert_eq!(chat_as(&out, "[aSc]Mara"), ["([aSc]Mara) ", "(#4) "]);
    assert_eq!(chat_as(&out, "hii.sisu"), ["(hii.sisu) ", "(#10) "]);
    assert_eq!(chat_as(&out, "Mara"), ["(Mara) "]);
    let _ = std::fs::remove_dir_all(&out);
}

/// The brain's plan picks with why (`LS_PLAN pick team=T plan="..." why=called`), as (team, plan, why)
fn plan_picks_why(hl: &str) -> Vec<(String, String, String)> {
    let mut v = vec![];
    for l in hl.lines() {
        let Some(r) = l.split("LS_PLAN pick team=").nth(1) else { continue };
        let team = r.split_whitespace().next().unwrap_or("").to_string();
        let plan = r.split("plan=\"").nth(1).and_then(|x| x.split('"').next()).unwrap_or("").to_string();
        let why = r.split(" why=").nth(1).and_then(|x| x.split_whitespace().next()).unwrap_or("").to_string();
        v.push((team, plan, why));
    }
    v
}

/// The kept logs of a kind (hl_ / amx_), together
fn logs(out: &Path, pre: &str) -> String {
    let mut names: Vec<PathBuf> = std::fs::read_dir(out).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(pre) && n.to_string_lossy().ends_with(".log"))).collect();
    names.sort();
    names.iter().map(|p| String::from_utf8_lossy(&std::fs::read(p).unwrap_or_default()).to_string()).collect()
}

/// The night's calls, checked after it from the server's own logs, the result and what the person was shown:
/// - Coach: his suggestions reached the bot caller (his answers in team chat, and in the coach's own chat), counted
///   in the result (gm_career_calls), and he never played;
/// - a bot caller while you play: his calls (your spot each round, by his name), the plan picks and your trail; your
///   suggestions answered and counted, your overrule taken ("fine. your call", the plan run, counted);
/// - you call: each "lets do <plan>" answered ("Running <plan>.") and run by the bots (picked as called for your
///   side, on your trail) - typed, by voice, and with the bots' chat off
fn check_calls(calls: Calls, out: &Path, n: &Night, said: &[Said], label: &str) -> Value {
    let hl = logs(out, "hl_");
    let heard: Vec<String> = std::fs::read_to_string(out.join("standin.log")).unwrap_or_default().lines().filter_map(|l| l.split("heard: ").nth(1)).map(String::from).collect();
    let ini = std::fs::read_to_string(out.join(night::MATCH_FILE)).unwrap_or_default();
    let key = |k: &str| ini.lines().find_map(|l| l.strip_prefix(&format!("{k}="))).map(|v| v.trim().to_string());
    let caller = key("caller").unwrap_or_default();
    let o = n.result.as_ref().expect("the night's result");
    let [suggested, taken, overruled] = o.calls;
    let picks = plan_picks_why(&hl);
    let called: Vec<&(String, String, String)> = picks.iter().filter(|p| p.2 == "called").collect();
    let rounds = o.log.len() as i64;
    // the caller's team chat (a bot's say_team, by his game name)
    let his: Vec<&str> = hl.lines().filter(|l| !caller.is_empty() && l.contains(&format!("\"{caller}<")) && l.contains("<BOT>") && l.contains("say_team \"")).collect();
    let answers = his.iter().filter(|l| ["say_team \"ok ", "nah not this round", "we dont have that one"].iter().any(|w| l.contains(w))).count();
    let fine = his.iter().filter(|l| l.contains("fine. your call")).count();
    let spots = his.iter().filter(|l| l.contains(&format!("say_team \"{PERSON} you take")) || l.contains(&format!("say_team \"{PERSON} you hold"))).count();
    let trail: Vec<&str> = hl.lines().filter(|l| l.contains("LS_PLAN trail team=") && l.contains(&format!("player=\"{PERSON}\""))).collect();
    let on_trail = |plan: &str| trail.iter().any(|l| l.contains(&format!("plan=\"{plan}\"")));
    let picked = |s: &Said| called.iter().any(|p| p.0 == s.side && p.1 == s.plan);
    let running = |plan: &str| heard.iter().any(|h| h.contains(&format!("Running {plan}")));
    // (a call in the night's last round may be for the round after it, which never comes)
    let last = |s: &Said| s.round + 1 >= rounds;
    println!("{label} calls: caller {caller:?} rounds {rounds} gm_career_calls {:?} picks {} called {} trail(person) {} spot calls {spots} answers {answers} fine {fine}", o.calls, picks.len(), called.len(), trail.len());
    for s in said {
        println!("  said r{} {} {} {:?} ({}): calls then {:?}, picked as called {} running {} on the trail {}", s.round, s.side, s.kind, s.plan, s.how, s.calls, picked(s), running(&s.plan), on_trail(&s.plan));
    }
    for l in his.iter().take(12) {
        println!("  caller: {}", l.split(": ").skip(1).collect::<Vec<_>>().join(": "));
    }
    for h in heard.iter().take(12) {
        println!("  heard: {h}");
    }
    // (a call in a person's own words runs the plan gm_tactics found for them: the one "Running <plan>." names, whose
    // name has every word said)
    let plainw = |x: &str| x.split(|ch: char| !ch.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect::<Vec<_>>();
    let resolved: Vec<Said> = said
        .iter()
        .map(|s| {
            let mut s = s.clone();
            if s.how.ends_with("own words") {
                let want = plainw(&s.words);
                s.plan = heard
                    .iter()
                    .filter_map(|h| h.split("Running ").nth(1))
                    .map(|r| r.trim_end_matches('.').trim_end_matches(" next round").to_string())
                    .find(|name| { let n = plainw(name); want.iter().all(|w| n.iter().any(|x| x == w || (w.len() >= 3 && x.starts_with(w.as_str())))) })
                    .unwrap_or_default();
                println!("  own words {:?} ran {:?}", s.words, s.plan);
            }
            s
        })
        .collect();
    let said = &resolved[..];
    for s in said.iter().filter(|s| s.how.ends_with("own words") && !last(s)) {
        assert!(!s.plan.is_empty(), "{label}: \"{}\" in a person's words ran no plan (heard {heard:?})", s.words);
    }
    // the overlay's Plan line (the night's feed) follows the plan in the brain within the round: the caller's pick
    // before anything's said, and a call's plan 3 s after it (winfix r65: "none called yet" all round)
    let bare = |p: &str| p.trim_start_matches('!').to_string();
    for s in said.iter() {
        if !s.brain[0].is_empty() {
            assert_eq!(bare(&s.shown[0]), bare(&s.brain[0]), "{label}: r{} the feed's plan before {} wasn't the brain's", s.round, s.how);
        }
        if !s.brain[1].is_empty() {
            assert_eq!(bare(&s.shown[1]), bare(&s.brain[1]), "{label}: r{} the feed's plan after {} wasn't the brain's", s.round, s.how);
        }
    }
    assert!(said.iter().any(|s| !s.shown[0].is_empty()), "{label}: the feed never showed a plan before a call");
    if calls != Calls::Coach {
        assert!(said.iter().any(|s| !s.part.is_empty()), "{label}: the feed never had the person's part");
    }
    // "Round N of M" said once a round: never in live-on-three's restarts nor again on a restart (winfix r65b: six
    // times for round 1)
    {
        let amx = logs(out, "amx_");
        // (tonight's: the game's log of the day has the nights before it too; each goes live with its lineup)
        let amx = amx.rfind("lineup at the start").map(|i| &amx[i..]).unwrap_or(&amx);
        let said_rounds: Vec<&str> = amx.lines().filter_map(|l| l.split("[Match] round said: ").nth(1)).map(str::trim).collect();
        assert!(!said_rounds.is_empty(), "{label}: no round was said");
        let mut seen = std::collections::HashSet::new();
        assert!(said_rounds.iter().all(|r| seen.insert(*r)), "{label}: a round said more than once: {said_rounds:?}");
    }
    // a suggestion before the night was live: the person told at once, and it made in the first live round
    // (the Coach's and the bot caller's nights make one: winfix r65's Watch night)
    assert!(calls == Calls::You || said.iter().any(|s| s.round < 0), "{label}: no suggestion was made before the night was live");
    if said.iter().any(|s| s.round < 0) {
        let amx = logs(out, "amx_");
        assert!(heard.iter().any(|h| h.contains("isn't live yet")), "{label}: the suggestion before live got no answer: {heard:?}");
        assert!(amx.contains("calls: the one kept from before the match was live, now"), "{label}: the suggestion kept from before live was never made");
        // (made then, it goes to the caller like any suggestion: he takes it with gm_career_trust's odds, and that's
        // the career's own trust, set as the night goes live - the in-round suggestions below are checked at 100. His
        // first answer in the night is the one to it: "nah not this round" is his to give, shown to the person)
        let first_answer = logs(out, "hl_").lines().filter(|l| l.contains(&format!("\"{caller}<"))).filter_map(|l| l.split(" say_team \"").nth(1)).find(|t| t.starts_with("nah not this round") || t.starts_with("ok ")).map(str::to_string);
        let declined = first_answer.as_deref().is_some_and(|t| t.starts_with("nah"));
        // (and it takes: the caller runs it in the first live round, the person shown his answer)
        for s in said.iter().filter(|s| s.round < 0) {
            // (said back by the play's own name, never lowercased words: winfix r65b "css pistol 2 2 1")
            assert!(heard.iter().any(|h| h.contains("isn't live yet") && h.contains(&format!("({})", s.plan))), "{label}: the answer before live didn't name {:?} as it is: {heard:?}", s.plan);
            if declined {
                let by = chat_as(out, &caller);
                assert!(heard.iter().any(|h| by.iter().any(|b| h.contains(&format!("{b}nah not this round")))), "{label}: the caller's no to the suggestion from before live wasn't shown ({by:?}): {heard:?}");
                println!("  the suggestion from before live ({:?}): the caller said no (the career's trust), shown to the person", s.plan);
                continue;
            }
            // (run in the first live round: picked as called, or the caller's own pick for it already and his "ok" -
            // the clan's first picks, the round's book pick and the call; a restart keeps it)
            let ct = std::fs::read_to_string(out.join(night::MATCH_FILE)).unwrap_or_default().lines().any(|l| l.trim() == "side0=CT");
            let first: Vec<(String, String, String)> = plan_picks_why(&logs(out, "hl_")).into_iter().filter(|p| p.0 == if ct { "CT" } else { "T" }).take(3).collect();
            assert!(first.iter().any(|p| p.1 == s.plan && (p.2 == "called" || p.2.starts_with("book") || p.2 == "kept")), "{label}: the suggestion from before live ({:?}) wasn't run in the first live round: {first:?}", s.plan);
            let by = chat_as(out, &caller);
            assert!(heard.iter().any(|h| by.iter().any(|b| h.contains(&format!("{b}ok {}", s.plan)))), "{label}: the caller's answer to the suggestion from before live wasn't shown ({by:?}): {heard:?}");
        }
    }
    let suggestions = said.iter().filter(|s| s.kind == "suggest").count();
    // (a bot's line the game wouldn't take at once - too soon after his last - is put off, never lost: ls_botsay.inc)
    let amx = logs(out, "amx_");
    let put_off = amx.lines().filter(|l| l.contains("[botsay]") && l.contains("put off")).count();
    let lost: Vec<&str> = amx.lines().filter(|l| l.contains("[botsay]") && l.contains("not said")).collect();
    println!("{label}: bot lines put off {put_off}, lost {}", lost.len());
    assert!(lost.is_empty(), "{label}: bot lines never said: {lost:?}");
    // (each suggestion and overrule counted - the ones said in the night's last round may wait for a round that never
    // comes - whichever way it was said; and a spoken one shown to the person as heard)
    let now_said = |kind: &str| said.iter().filter(|s| s.kind == kind && !last(s)).count() as u32;
    let spoken = |kind: &str| said.iter().filter(|s| s.kind == kind && s.how.starts_with("voice") && !last(s)).count();
    let overlay = |kind: &str| said.iter().filter(|s| s.kind == kind && s.how == "overlay" && !last(s)).count();
    for s in said.iter().filter(|s| s.how.starts_with("voice")) {
        assert!(heard.iter().any(|h| h.contains("Heard:") && h.contains(&s.plan)), "{label}: the voice line about {:?} wasn't shown as heard: {heard:?}", s.plan);
    }
    match calls {
        Calls::Coach => {
            assert!(!caller.is_empty(), "{label}: the night file has no bot caller: {ini}");
            let joined: Vec<&str> = hl.lines().filter(|l| l.contains(&format!("\"{PERSON}<")) && (l.contains("joined team \"TERRORIST\"") || l.contains("joined team \"CT\""))).collect();
            assert!(joined.is_empty(), "{label}: the Coach joined a team: {joined:?}");
            let mid = std::fs::read_to_string(out.join(night::MATCH_FILE)).unwrap_or_default().lines().find_map(|l| l.strip_prefix("id=").map(str::trim).map(String::from)).unwrap_or_default();
            assert!(!mid.is_empty() && logs(out, "amx_").contains(&format!("Career night {mid}: a team pick while watching kept back")), "{label}: the Coach's auto-assign wasn't kept back ({mid})");
            assert!(o.teams.iter().flatten().all(|l| l.bot != 0), "{label}: the Coach played: a person's line in the result");
            assert!(suggestions >= 3, "{label}: only {suggestions} suggestions made in the night");
            // (from Spectator: typed, spoken - the voice helper's words - and the overlay's "Suggest it to <caller>")
            assert!(spoken("suggest") >= 1 && spoken("overrule") >= 1 && overlay("suggest") >= 1, "{label}: the night was too short for a spoken suggestion, a spoken overrule and the overlay's (said {said:?})");
            assert!(suggested >= now_said("suggest"), "{label}: {} suggestions said, {suggested} reached the caller (gm_career_calls {:?})", now_said("suggest"), o.calls);
            assert!(overruled >= now_said("overrule"), "{label}: {} overrules said, {overruled} reached the caller (gm_career_calls {:?})", now_said("overrule"), o.calls);
            assert!(answers as u32 >= suggested, "{label}: the caller answered {answers} in team chat, {suggested} counted");
            assert!(fine as u32 >= overruled, "{label}: the caller said \"fine. your call\" {fine} times, {overruled} overrules counted");
            for s in said.iter().filter(|s| s.kind == "overrule" && !last(s)) {
                assert!(running(&s.plan) && picked(s), "{label}: the Coach's overrule {:?} ({}) wasn't run (Running {}, picked {})", s.plan, s.how, running(&s.plan), picked(s));
            }
            assert!(heard.iter().any(|h| h.contains(&format!("({caller}) "))), "{label}: the caller's answers never showed in the Coach's chat: {heard:?}");
            assert!(taken == 0 || !called.is_empty(), "{label}: {taken} suggestions taken, no plan picked as called");
        }
        Calls::BotCaller => {
            assert!(!caller.is_empty(), "{label}: the night file has no bot caller: {ini}");
            assert_eq!(key("youpos").as_deref(), Some("anchor"), "{label}: you play anchor");
            assert!(spots >= 1, "{label}: the caller ({caller}) never called the person's spot");
            assert!(picks.iter().any(|p| p.2 != "called"), "{label}: no plan of the caller's picked");
            assert!(!trail.is_empty(), "{label}: no trail for the person (the caller's plans aren't shown to them)");
            assert!(suggestions >= 2, "{label}: only {suggestions} suggestions made in the night");
            assert!(suggested >= now_said("suggest").max(1), "{label}: {} suggestions said, {suggested} reached the caller (gm_career_calls {:?})", now_said("suggest"), o.calls);
            assert!(answers as u32 >= suggested, "{label}: the caller answered {answers} in team chat, {suggested} counted");
            // (his team chat on the person's screen, as a teammate's line: "(name) ok ...")
            let by = chat_as(out, &caller);
            assert!(heard.iter().any(|h| by.iter().any(|b| h.contains(b.as_str()))), "{label}: the caller's answers never showed in the person's chat ({by:?}): {heard:?}");
            let over: Vec<&Said> = said.iter().filter(|s| s.kind == "overrule").collect();
            assert_eq!(over.len(), 1, "{label}: one overrule said");
            assert!(overruled >= 1 && fine >= 1, "{label}: the overrule wasn't taken (counted {overruled}, \"fine. your call\" {fine})");
            assert!(picked(over[0]) && running(&over[0].plan), "{label}: the overruling call {:?} wasn't run (picked {}, Running {})", over[0].plan, picked(over[0]), running(&over[0].plan));
            assert!(taken == 0 || called.len() >= 2, "{label}: {taken} suggestions taken, {} plans picked as called", called.len());
        }
        Calls::You => {
            assert!(caller.is_empty(), "{label}: a bot caller on a night you call: {caller}");
            assert!(said.len() >= 3, "{label}: only {} calls made in the night", said.len());
            assert!(said.iter().any(|s| s.how.ends_with("bot chat off") && !last(s)), "{label}: no call made with the bots' chat off");
            for s in said.iter().filter(|s| !last(s)) {
                assert!(running(&s.plan), "{label}: no answer for \"lets do {}\" ({}): gm_tactics didn't take it", s.plan, s.how);
                assert!(picked(s), "{label}: the bots didn't run the called {:?} on {} ({})", s.plan, s.side, s.how);
            }
            assert!(said.iter().any(|s| on_trail(&s.plan)), "{label}: no called plan on the person's trail");
        }
    }
    json!({"caller": caller, "calls": o.calls, "said": said.len(), "called": called.len(), "answers": answers, "fine": fine, "spots": spots, "trail": trail.len(), "heard": heard.len()})
}

/// Once the match is live (gm_scrim's "lineup at the start" line), 25 s on: one of the other clan's
/// bots kicked through the server's console, as a team-kill kick or an admin would
fn drop_tick(g: &crate::game::Game, drop: &mut Drop) {
    let Some(at) = drop.live_at else {
        // (tonight's line: "[Match] Career night <id> lineup at the start", not an earlier run's)
        let ini = std::fs::read_to_string(g.data.join(night::MATCH_FILE)).unwrap_or_default();
        let Some(id) = ini.lines().find_map(|l| l.strip_prefix("id=")).map(|v| v.trim().trim_matches('"').to_string()) else { return };
        let mark = format!("Career night {id} lineup at the start");
        let logs = g.dir.join("addons/amxmodx/logs");
        let live = std::fs::read_dir(&logs).into_iter().flatten().flatten().any(|e| String::from_utf8_lossy(&std::fs::read(e.path()).unwrap_or_default()).contains(&mark));
        if live {
            drop.live_at = Some(Instant::now());
        }
        return;
    };
    if at.elapsed() < Duration::from_secs(25) {
        return;
    }
    let ini = std::fs::read_to_string(g.data.join(night::MATCH_FILE)).unwrap_or_default();
    let away = ini.lines().find_map(|l| l.strip_prefix("bots1=")).unwrap_or("").trim().trim_matches('"').split(',').next().unwrap_or("").trim().to_string();
    assert!(!away.is_empty(), "the other clan's bots in career_match.ini: {ini}");
    let port = RUN.lock().unwrap().as_ref().map(|r| r.port).expect("the night's server");
    let gs = crate::game::Game::on_port(&g.hl, "cstrike", port, false);
    let r = gs.rcon.send(&format!("kick \"{away}\""));
    println!("PL-11: kicked {away} 25 s into the first live round: {r:?}");
    assert!(r.is_ok(), "the kick through rcon: {r:?}");
    drop.kicked = Some(away);
}

/// After the night with a bot kicked (PL-11): nobody but the night's players came in (no random
/// profile filling the gap, in that round or the next freeze), nobody had to be put out as a
/// stranger, and the kicked one came back by name
fn drop_check(out: &Path, label: &str, drop: &Drop) {
    let kicked = drop.kicked.clone().unwrap_or_else(|| panic!("{label}: the match went live and a bot was kicked"));
    let night = night_bots(&std::fs::read_to_string(out.join(night::MATCH_FILE)).unwrap_or_default());
    assert!(night.contains(&kicked), "{kicked} is one of {night:?}");
    let (amx, hl) = kept_logs(out);
    let entered = bots_entered(&hl);
    let strangers: Vec<&String> = entered.iter().filter(|n| !night.contains(n)).collect();
    let outs: Vec<&str> = amx.lines().filter(|l| l.contains("isn't one of tonight's players")).collect();
    let back = entered.iter().filter(|n| **n == kicked).count();
    println!("PL-11 {label}: kicked {kicked}; bots in {}, {kicked} {back} time(s); strangers {strangers:?}; put out {outs:?}", entered.len());
    assert!(strangers.is_empty(), "{label}: a bot that isn't one of tonight's players came in: {strangers:?}");
    assert!(outs.is_empty(), "{label}: gm_scrim had to put a stranger out: {outs:?}");
    assert!(back >= 2, "{label}: {kicked} came back by name ({back} entries)");
}

/// What the night's AMX logs say beyond the teams: gm_careerfeel's LIVE ON 3 (its three restarts,
/// logged with ls_feel_log), bot voice lines (gm_botvoice_log) and the plan trail. With the game
/// feel on tonight (career_feel_result.json written), LIVE ON 3 must have run all three steps.
/// The plan names in a map's era book (tools/tactics/era/<map>.lsp, every level: the lower ones keep the names)
fn era_names(map: &str) -> std::collections::HashSet<String> {
    let text = crate::tools::tactics::era::level_text(map, crate::tools::tactics::era::PRO).unwrap_or_default();
    text.lines().filter(|l| l.starts_with("plan ")).filter_map(|l| l.split(" name=").nth(1)).map(|n| n.trim().to_string()).collect()
}

/// The brain's plan picks in the kept game logs (hl_*.log: `LS_PLAN pick team=T plan="..."`), as (team, plan)
fn plan_picks(out: &Path) -> Vec<(String, String)> {
    let mut v = vec![];
    for e in std::fs::read_dir(out).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if !(n.starts_with("hl_") && n.ends_with(".log")) {
            continue;
        }
        for l in String::from_utf8_lossy(&std::fs::read(e.path()).unwrap_or_default()).lines() {
            let Some(r) = l.split("LS_PLAN pick team=").nth(1) else { continue };
            let team = r.split_whitespace().next().unwrap_or("").to_string();
            if let Some(name) = r.split("plan=\"").nth(1).and_then(|x| x.split('"').next()) {
                v.push((team, name.to_string()));
            }
        }
    }
    v
}

fn night_lines(out: &Path, label: &str) -> Value {
    let mut amx = String::new();
    for e in std::fs::read_dir(out).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if n.starts_with("amx_") && n.ends_with(".log") {
            amx.push_str(&String::from_utf8_lossy(&std::fs::read(e.path()).unwrap_or_default()));
        }
    }
    let lo3: Vec<u32> = amx.lines().filter_map(|l| l.split("[feelhud] lo3 step ").nth(1)).filter_map(|r| r.split_whitespace().next()?.parse().ok()).collect();
    let voices = amx.lines().filter(|l| l.contains(" says '")).count();
    let trail = amx.lines().filter(|l| l.contains("[trail]")).count();
    let feel = out.join("career_feel_result.json").is_file();
    let errors: Vec<&str> = amx.lines().filter(|l| l.contains("Run time error") || l.contains("[AMXX] Displaying debug trace")).take(5).collect();
    // (the brain's picks, and how many are plans of the map's era book: Career's clans play it on a PROVEN map)
    let map = std::env::var("LS_LOCAL_MAP").unwrap_or_else(|_| "de_dust2".into());
    let picks = plan_picks(out);
    let names = era_names(&map);
    let book = picks.iter().filter(|(_, p)| names.contains(p)).count();
    let v = json!({"feel": feel, "lo3": lo3, "voices": voices, "trail": trail, "errors": errors, "picks": picks.len(), "bookPicks": book});
    println!("{label} lines: {v}");
    for l in amx.lines().filter(|l| l.contains(" says '") || l.contains("[trail]")).take(6) {
        println!("  {l}");
    }
    std::fs::write(out.join("lines.json"), v.to_string()).unwrap();
    if feel {
        for k in 1..=3 {
            assert!(lo3.contains(&k), "{label}: LIVE ON 3's restart {k} not seen ({lo3:?})");
        }
    }
    assert!(errors.is_empty(), "{label}: AMX run time errors: {errors:?}");
    for (t, p) in picks.iter().take(4) {
        println!("  pick {t} \"{p}\"{}", if names.contains(p) { " (era book)" } else { "" });
    }
    if super::playbook::PROVEN.iter().any(|(m, _, _)| *m == map.as_str()) {
        assert!(book > 0, "{label}: no plan of {map}'s era book was picked ({} picks: {:?})", picks.len(), picks.iter().take(4).collect::<Vec<_>>());
    }
    v
}

/// The test copy's gm_botvoice says each line in the log (amxx.cfg, read at every map start)
fn voice_log_on(gdir: &Path) {
    let cfg = gdir.join("addons/amxmodx/configs/amxx.cfg");
    let text = std::fs::read_to_string(&cfg).unwrap_or_default();
    if !text.lines().any(|l| l.trim() == "gm_botvoice_log 1") {
        std::fs::write(&cfg, format!("{text}\ngm_botvoice_log 1\n")).unwrap();
    }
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
    // (LS_LOCAL_GID=czero: a Condition Zero career, in the copy's czero/, on CZ's own dust2 by default)
    let gid = std::env::var("LS_LOCAL_GID").unwrap_or_else(|_| "cstrike".into());
    let map = std::env::var("LS_LOCAL_MAP").unwrap_or_else(|_| if gid == "czero" { "de_dust2_cz" } else { "de_dust2" }.into());
    let hl = PathBuf::from(env("LS_LOCAL_GAME"));
    let g = crate::game::Game::new(&hl, &gid);
    assert!(!g.dedicated);
    let st = state(&g);
    // (LS_LOCAL_VOICE=1: bot voices' loop too, as in the app: the pack put into the copy, live lines when
    // they're on in LS_APP_DIR's settings)
    if std::env::var_os("LS_LOCAL_VOICE").is_some() {
        crate::botvoice::live::watch(st.clone());
    }
    // (no night's files or results from an earlier run in the copy)
    for f in [night::MATCH_FILE, night::RESULT_FILE, night::LIVE_FILE] {
        let _ = std::fs::remove_file(g.data.join(f));
    }
    voice_log_on(&g.dir);
    quick_play_first(&st, &map).await;
    let cid = format!("c-local-{}", crate::control::random_hex(3));
    let mut c = new_career(&cid, &gid, 1);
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

/// PL-11: one of the other clan's bots kicked 25 s into a solo night's first live round. The game's
/// quota manager fills a gap from its random profiles whenever bot_quota is above the bots in, and a
/// named bot_add raises the quota: neither may bring a stranger into a Career night. Checked from the
/// server's own log (every bot that entered is one of the night's) and gm_scrim's (it never had to
/// put a stranger out), and the kicked one is back by name. LS_LOCAL_ROUNDS: 6 is enough (the
/// stranger, when there was one, came in the round after the kick and went out the round after).
///   `cargo test local_night_bot_drop_real -- --ignored --nocapture`
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn local_night_bot_drop_real() {
    let map = std::env::var("LS_LOCAL_MAP").unwrap_or_else(|_| "de_dust2".into());
    let hl = PathBuf::from(env("LS_LOCAL_GAME"));
    let g = crate::game::Game::new(&hl, "cstrike");
    let st = state(&g);
    for f in [night::MATCH_FILE, night::RESULT_FILE, night::LIVE_FILE] {
        let _ = std::fs::remove_file(g.data.join(f));
    }
    let cid = format!("c-drop-{}", crate::control::random_hex(3));
    let mut c = new_career(&cid, "cstrike", 1);
    let scrim = up_to(&mut c, "scrim", &map);
    save::save_to(&save::dir(&c.id), &c).unwrap();
    let a = play_night_run(&st, &cid, &scrim, "drop", Calls::You, true).await;
    *crate::steam::TEST_LAUNCH.lock().unwrap() = None;
    println!("BOT DROP PASS {a}");
}

#[test]
fn bot_drop_logs_read() {
    let ini = "id=\"x\"\r\nbots0=\"[aSc]Vex,[aSc]Sable\"\r\nbots1=Riot,Kev Jr\r\n";
    assert_eq!(night_bots(ini), ["[aSc]Vex", "[aSc]Sable", "Riot", "Kev Jr"]);
    let log = "L 12/20/2026 - 22:00:01: \"[aSc]Vex<3><BOT><>\" entered the game\nL 12/20/2026 - 22:00:02: \"Tester<4><STEAM_ID_LAN><>\" entered the game\nL 12/20/2026 - 22:01:00: \"Kev Jr<9><BOT><TERRORIST>\" entered the game\nL 12/20/2026 - 22:01:01: \"Riot<5><BOT><CT>\" say \"entered the game\"";
    assert_eq!(bots_entered(log), ["[aSc]Vex", "Kev Jr"]);
}

/// The co-op night's "game": servers::launch_join's start (+password, +connect 127.0.0.1:<port>)
/// joins the night's hidden server as the host (from 127.0.0.1, on T a second in, then /ready) and
/// the friend (by his game name, from 127.0.0.2, CT, /ready)
fn install_coop_launcher(out: PathBuf, friend: String) {
    *crate::steam::TEST_LAUNCH.lock().unwrap() = Some(Box::new(move |_hl: &Path, _appid: &str, args: &[String]| {
        stop_all();
        let after = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
        let addr = after("+connect").ok_or("no +connect")?;
        let pw = after("+password").unwrap_or_default();
        let port: u16 = addr.rsplit(':').next().and_then(|p| p.parse().ok()).ok_or("no port")?;
        println!("host's game joins {addr}");
        let standin = PathBuf::from(env("LS_STANDIN"));
        let start = |name: &str, bind: &str, script: &str, log: &str| {
            let mut cmd = Command::new(python());
            cmd.arg(standin.join("standin.py")).args([&port.to_string(), name, "--script", script, "--secs", "3600", "--password", &pw]);
            if !bind.is_empty() {
                cmd.args(["--bind", bind]);
            }
            cmd.stdin(Stdio::null()).stdout(std::fs::File::create(out.join(log)).map_err(|e| e.to_string())?).stderr(Stdio::null()).spawn().map_err(|e| format!("standin.py: {e}"))
        };
        let person = start(PERSON, "", "1:jointeam 1;1.3:joinclass 5;40:say /ready;50:say /ready", "standin.log")?;
        std::thread::sleep(Duration::from_secs(2));
        let friend = start(&friend, "127.0.0.2", "1:jointeam 2;1.3:joinclass 5;42:say /ready;52:say /ready", "friend.log")?;
        crate::steam::TEST_GAME_UP.store(true, Ordering::SeqCst);
        *RUN.lock().unwrap() = Some(Run { server: None, person: Some(person), friend: Some(friend), port });
        Ok(())
    }));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn local_coop_real() {
    coop_night_real(false).await;
}

/// COOP-1 the real way: the host's role is Coach, so he watches the co-op night from the side
/// (coop::nights::start marks it `watch`). Kev, the friend in the five, must play for the clan
/// (on its side, his line a person's in the result) while the host's own game stays in Spectator, and
/// the night's feed must say "live" as soon as it goes live (TO-1: the overlay's Timeout in round 1)
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn local_coop_coach_real() {
    coop_night_real(true).await;
}

async fn coop_night_real(coach: bool) {
    let map = std::env::var("LS_LOCAL_MAP").unwrap_or_else(|_| "de_dust2".into());
    let hl = PathBuf::from(env("LS_LOCAL_GAME"));
    let src = PathBuf::from(env("LS_COOP_SERVER"));
    let servers = PathBuf::from(env("LS_SERVERS_DIR"));
    let g = crate::game::Game::new(&hl, "cstrike");
    let st = state(&g);
    // the game copy as one of this app's game folders (Settings' "add a game folder": a game outside
    // Steam), so servers::client knows it as the computer's game, as Steam's would be
    let dir = hl.display().to_string();
    crate::app_api::edit_settings(|s| {
        if !s.game_folders.contains(&dir) {
            s.game_folders.push(dir.clone());
        }
    });
    assert!(crate::servers::client(&st).is_some(), "the game copy is this computer's game");
    // the hidden server's source: a server copy registered in this test's own app folder
    let kind = if cfg!(windows) { "windows" } else { "linux" };
    std::fs::write(crate::sys::app_dir().join("servers.json"), json!([{"id": "coopsrc", "name": "co-op source", "game": "cstrike", "port": 27999, "dir": src, "kind": kind, "ready": true}]).to_string()).unwrap();
    assert!(crate::tools::health::sources("cstrike").iter().any(|e| e.id == "coopsrc"), "the server copy is listed");
    voice_log_on(&src.join("cstrike"));
    crate::tools::health::COOP_LOCAL_TEST.store(true, Ordering::SeqCst);
    // a co-op career: the host, and Kev, a friend in the five, ready tonight
    let cid = format!("c-coop-local-{}", crate::control::random_hex(3));
    let mut c = new_career(&cid, "cstrike", 1);
    coop::set_on(&mut c, true).unwrap();
    let mut k = coop::get(&c);
    k.host = PERSON.into();
    // (LS_COOP_PORT: a port of the run's own, where other agents' test servers bind 127.0.0.1 only and
    // free_port's 0.0.0.0 check doesn't see them)
    k.port = std::env::var("LS_COOP_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or_else(|| crate::tools::health::free_port().unwrap());
    coop::put(&mut c, &k);
    let steam = "STEAM_0:1:777001";
    let (m, _) = coop::link::test_add(&cid, "Kev", steam, "");
    let mate = coop::link::test_mate(&m.id, &cid, "Kev", steam);
    let r = coop::MakeReq { name: "Kev".into(), country: "fi".into(), age: 19, pos: "entry".into(), gun: "ak47".into(), bio: String::new(), gender: String::new(), stats: save::Stats { aim: 70, reflexes: 70, nerve: 70, teamwork: 70, aggression: 50, utility: 70 } };
    let pid = coop::make_player(&mut c, &mate, &r).unwrap();
    // into the five in a bot's place, as the host puts a friend in (Team: a starter and the bench swap)
    let clan = c.clan.id.clone();
    let out = c.players.iter().find(|p| p.clan == clan && !p.bench && p.id != "you" && p.id != pid).map(|p| p.id.clone()).expect("a starting bot");
    c.player_mut(&out).unwrap().bench = true;
    c.player_mut(&pid).unwrap().bench = false;
    let friend = clan::game_name(&c, c.player(&pid).unwrap());
    if coach {
        role::set(&mut c, Some("coach"), None, None).unwrap();
    }
    let night_id = up_to(&mut c, "match", &map);
    let mut k = coop::get(&c);
    k.ready = Some(coop::Ready { night: night_id.clone(), answers: [(m.id.clone(), "ready".to_string())].into_iter().collect(), ..Default::default() });
    coop::put(&mut c, &k);
    save::save_to(&save::dir(&c.id), &c).unwrap();
    let out = out_dir("coop");
    install_coop_launcher(out.clone(), friend.clone());
    let hidden = servers.join(".health-check").join("cstrike");
    for d in ["addons/amxmodx/logs", "logs"] {
        for e in std::fs::read_dir(hidden.join(d)).into_iter().flatten().flatten() {
            let _ = std::fs::remove_file(e.path());
        }
    }
    // the Co-op panel's Start the night
    let (st2, cid2, n2) = (st.clone(), cid.clone(), night_id.clone());
    let v = tokio::task::spawn_blocking(move || coop::nights::start(&st2, &cid2, &n2)).await.unwrap();
    println!("start-night: {v:?}");
    let v = v.expect("the co-op night starts");
    let match_id = v["match"].as_str().unwrap().to_string();
    // (TO-1: the night's feed as it goes live: "live" before round 1's end, no rounds in it yet)
    let feed = sim_dir(&load_open(&cid).unwrap(), &match_id).join(night::LIVE_FILE);
    let mut live_at_start = false;
    // until the hidden run is over (its own minutes; 50 at most)
    let t0 = Instant::now();
    loop {
        for _ in 0..5 {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let v = std::fs::read_to_string(&feed).ok().and_then(|t| night::parse_live(&t, &match_id));
            if v.as_ref().is_some_and(|v| v["phase"] == "live" && v["log"].as_array().is_some_and(|l| l.is_empty())) {
                live_at_start = true;
            }
        }
        let p = crate::tools::health::career_progress();
        let active = p.as_ref().is_some_and(|p| p["active"].as_bool().unwrap_or(false));
        if !active && t0.elapsed() > Duration::from_secs(60) {
            break;
        }
        assert!(t0.elapsed() < Duration::from_secs(50 * 60), "the co-op night ran past 50 minutes");
    }
    println!("co-op night over after {:?}", t0.elapsed());
    stop_all();
    crate::tools::health::COOP_LOCAL_TEST.store(false, Ordering::SeqCst);
    // the logs (the hidden copy keeps them), the night's files and result
    for (from, pre) in [(hidden.join("addons/amxmodx/logs"), "amx_"), (hidden.join("logs"), "hl_")] {
        for e in std::fs::read_dir(&from).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.ends_with(".log") {
                let _ = std::fs::copy(e.path(), out.join(format!("{pre}{n}")));
            }
        }
    }
    let c = load_open(&cid).unwrap();
    let n = c.night(&night_id).unwrap().clone();
    let sim = sim_dir(&c, &match_id);
    for f in [night::RESULT_FILE, night::LIVE_FILE, "career_feel_result.json", "console.log"] {
        let _ = std::fs::copy(sim.join(f), out.join(f));
    }
    std::fs::write(out.join(night::MATCH_FILE), night::match_ini(&c, &n, &match_id)).unwrap();
    // the Career page's bring-in
    let (cid2, st2) = (cid.clone(), st.clone());
    let c = blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = load_open(&cid2).unwrap();
        let live = bring_in(&st2, &mut c);
        save::save_to(&save::dir(&c.id), &c).unwrap();
        println!("bring_in: {live:?}");
        c
    })
    .await;
    let n = c.night(&night_id).unwrap();
    println!("coop: night {} state {} score {:?}", n.id, n.state, n.result.as_ref().map(|o| o.score));
    // the teams, for the host and for the friend
    let mut ok = true;
    // (both people: the host and the friend, each on their clan's side; humans= names the friend too.
    // A Coach host watches: only the friend plays)
    let who = if coach { friend.clone() } else { format!("{PERSON},{friend}") };
    let check = Command::new(python()).arg(PathBuf::from(env("LS_STANDIN")).join("teamcheck.py")).arg(out.join(night::MATCH_FILE)).arg(&who).arg(&out).output().expect("teamcheck.py");
    let text = String::from_utf8_lossy(&check.stdout).to_string();
    std::fs::write(out.join("teamcheck.txt"), &text).unwrap();
    println!("teamcheck {who}:\n{text}");
    ok &= check.status.success();
    let lines = night_lines(&out, "coop");
    let result = std::fs::read_to_string(out.join(night::RESULT_FILE)).unwrap_or_default();
    assert!(!result.is_empty(), "coop: the night has a result");
    assert!(result.contains(&friend) || result.contains("Kev"), "coop: the friend is in the result");
    assert_eq!(n.state, "done", "coop: the result came back into the career");
    let o = n.result.as_ref().unwrap();
    let people: Vec<&str> = o.teams[0].iter().filter(|l| l.bot == 0).map(|l| l.id.as_str()).collect();
    println!("coop (coach {coach}): people in the clan's lines {people:?}, live at the start {live_at_start}");
    assert!(people.contains(&pid.as_str()), "COOP-1: the friend played for the clan: {people:?}");
    if coach {
        assert!(!people.contains(&"you"), "COOP-1: the Coach host watched, he didn't play: {people:?}");
        assert_eq!(o.teams[0].len(), 5, "COOP-1: the clan played five, the friend and four bots");
        assert!(live_at_start, "TO-1: the night's feed said live from the start, so Timeout works in round 1");
    }
    assert!(ok, "coop: teamcheck failed");
    *crate::steam::TEST_LAUNCH.lock().unwrap() = None;
    println!("LOCAL COOP PASS {}", json!({"night": n.id, "score": n.result.as_ref().map(|o| o.score), "lines": lines}));
}

/// The coach for Play (playcoach.rs) the real way: the coach turned on, a Classic Quick play start
/// through the Play page's own route (app_api::api_launch, which adds the recorder and +localinfo
/// ls_coach), the stand-in person on T among 9 bots, a 10 minute time limit; when the map ends the
/// app makes the review (collect), which is printed and kept as the page's fixture
/// (LS_COACH_FIXTURE/real.json). `cargo test local_coach_real -- --ignored --nocapture`
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn local_coach_real() {
    let map = std::env::var("LS_LOCAL_MAP").unwrap_or_else(|_| "de_dust2".into());
    let hl = PathBuf::from(env("LS_LOCAL_GAME"));
    let g = crate::game::Game::new(&hl, "cstrike");
    let st = state(&g);
    let out = out_dir("coach");
    // (nothing of an earlier run: the game's coach files and the reviews)
    let simrec = g.dir.join("addons/amxmodx/data/simrec");
    for e in std::fs::read_dir(&simrec).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().starts_with("coach_") {
            let _ = std::fs::remove_file(e.path());
        }
    }
    let _ = std::fs::remove_dir_all(crate::sys::app_dir().join("coach"));
    crate::playcoach::save_settings(&crate::playcoach::Settings { on: true, ..Default::default() }).unwrap();
    // (the server copy isn't a Steam install: the recorder is built here first, as Play builds it in a game)
    let install = crate::steam::Install { hl: hl.clone(), kind: if cfg!(windows) { "windows".into() } else { "linux".into() }, bottle: None, games: vec!["cstrike".into()], dedicated: false };
    crate::tools::health::ensure_recorder(&install, &g.dir.join("addons/amxmodx"), "the server copy").expect("the recorder builds");
    install_launcher(out.clone());
    *PSCRIPT.lock().unwrap() = "1:jointeam 1;1.3:joinclass 5".into();
    let mut headers = HeaderMap::new();
    headers.insert("x-panel", "1".parse().unwrap());
    let settings = [("mp_timelimit".to_string(), "10".to_string())].into_iter().collect();
    let req = crate::app_api::LaunchReq { map: Some(map.clone()), mode: Some("classic".into()), bots: Some(9), settings, ..Default::default() };
    let (_, Json(v)) = crate::app_api::api_launch(State(st.clone()), headers, Some(axum::Extension(crate::server::OnComputer)), Json(req)).await;
    assert!(v.get("ok").is_some(), "Quick play start: {v}");
    let ini = std::fs::read_to_string(g.dir.join("addons/amxmodx/configs/plugins-gamemode.ini")).unwrap_or_default();
    assert!(ini.contains("gm_simrec.amxx"), "the recorder is listed for this start");
    // the map ends at the time limit; the review is made then (the game still open, on the next map)
    let start = Instant::now();
    let mut made: Vec<String> = vec![];
    while start.elapsed() < Duration::from_secs(16 * 60) && server_alive() {
        tokio::time::sleep(Duration::from_secs(15)).await;
        let st2 = st.clone();
        let (m, live) = blocking(move || crate::playcoach::collect(&st2)).await;
        if !m.is_empty() {
            made = m;
            break;
        }
        if start.elapsed().as_secs() % 120 < 15 {
            println!("{:?}: recording {live}", start.elapsed());
        }
    }
    stop_all();
    keep_logs(&g.dir, &out);
    *crate::steam::TEST_LAUNCH.lock().unwrap() = None;
    assert!(!made.is_empty(), "a review after the map ended (waited {:?})", start.elapsed());
    let path = crate::sys::app_dir().join("coach/reviews").join(format!("{}.json", made[0]));
    let text = std::fs::read_to_string(&path).unwrap();
    let r: Value = serde_json::from_str(&text).unwrap();
    let o = &r["outcome"];
    println!("COACH REVIEW {} map {} score {} rounds {} you {} team {} bots {} minutes {}", r["id"], r["map"], o["score"], o["rounds"], r["you"], r["team"], r["bots"], r["minutes"]);
    println!("notes: {}", o["coach"]);
    println!("swings: {}", r["swings"]);
    println!("tips: {}", r["tips"]);
    println!("round 1: {}", r["more"][0]);
    let rec = r["recording"].as_str().unwrap_or("");
    let size = std::fs::metadata(crate::localdata::dir("tools/recordings").join(rec)).map(|m| m.len()).unwrap_or(0);
    println!("recording {rec}: {size} bytes");
    // AMX run time errors (the recorder's new lines)
    let mut amx = String::new();
    for e in std::fs::read_dir(&out).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if n.starts_with("amx_") && n.ends_with(".log") {
            amx.push_str(&String::from_utf8_lossy(&std::fs::read(e.path()).unwrap_or_default()));
        }
    }
    let errors: Vec<&str> = amx.lines().filter(|l| l.contains("Run time error") || l.contains("gm_simrec")).take(8).collect();
    println!("amx lines: {errors:?}");
    std::fs::copy(&path, out.join("review.json")).unwrap();
    if let Ok(dir) = std::env::var("LS_COACH_FIXTURE") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(Path::new(&dir).join("real.json"), &text).unwrap();
    }
    assert_eq!(r["you"], PERSON);
    assert!(o["rounds"].as_u64().unwrap_or(0) >= crate::playcoach::MIN_ROUNDS as u64);
    assert!(size > 0, "the recording is kept for Replay");
    assert!(!amx.contains("Run time error"), "no AMX run time errors");
    println!("LOCAL COACH PASS");
}

/// The Coach from the bench (K-01) the real way: a scrim watched from the side (api_play how "watch": the bench
/// plays, the person spectates), the stand-in on Spectator. Once the night is live, it suggests one of its clan's
/// plans in chat ("suggest <plan>", gm_tactics: the clan's caller answers "ok <plan>" or "nah not this round", by
/// trust) until the caller takes one (gm_career_calls' taken count), then asks for the clan's timeout the way the
/// overlay's Timeout does (POST /api/scrim/action timeout: gm_scrim host_timeout, lsc_watch_side) and waits for
/// scrim_status.json to show it pending or on, then takes it off again (unpause). Passes on a taken call (and the
/// caller's "ok <plan>" in the night's log) and the clan's timeout; every step it saw is printed for a failure.
/// `cargo test local_bench_real -- --ignored --nocapture` (LS_LOCAL_GAME, LS_STANDIN, LS_LOCAL_OUT as the others)
/// LS_BENCH_FULL=1: the whole night instead (local_bench_night_real's).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn local_bench_real() {
    if std::env::var("LS_BENCH_FULL").is_ok_and(|v| v == "1") {
        return bench_night().await;
    }
    let map = std::env::var("LS_LOCAL_MAP").unwrap_or_else(|_| "de_dust2".into());
    let hl = PathBuf::from(env("LS_LOCAL_GAME"));
    let g = crate::game::Game::new(&hl, "cstrike");
    let st = state(&g);
    for f in [night::MATCH_FILE, night::RESULT_FILE, night::LIVE_FILE, "scrim_status.json"] {
        let _ = std::fs::remove_file(g.data.join(f));
    }
    let cid = format!("c-bench-{}", crate::control::random_hex(3));
    let mut c = new_career(&cid, "cstrike", 1);
    let scrim = up_to(&mut c, "scrim", &map);
    // (the Coach from the bench with one of tonight's five as the clan's caller: a person's call is a suggestion he
    // takes or not, "ok <plan>" in team chat; with the default caller "you" there's no bot to answer)
    let caller_id = c.players.iter().find(|p| p.clan == c.clan.id && !p.bench && p.id != "you").map(|p| p.id.clone()).expect("a starting bot");
    super::role::set(&mut c, Some("coach"), None, Some(&caller_id)).expect("the Coach with a bot caller");
    save::save_to(&save::dir(&c.id), &c).unwrap();
    let out = out_dir("bench");
    install_launcher(out.clone());
    // (on Spectator: watching from the side)
    *PSCRIPT.lock().unwrap() = "1:jointeam 6".into();
    let mut headers = HeaderMap::new();
    headers.insert("x-panel", "1".parse().unwrap());
    let req = PlayReq { night: scrim.clone(), how: Some("watch".into()), resume: false, lang: None };
    let (_, Json(v)) = api_play(State(st.clone()), UrlPath(cid.clone()), headers.clone(), Some(axum::Extension(crate::server::OnComputer)), Json(req)).await;
    assert!(v.get("error").is_none(), "Play (watch): {v}");
    // (the night's server is on a free port here, not the game's 27015: the app's game points at it, as the app's
    // own does at the person's game, so the overlay's route and these checks reach it)
    let port = loop {
        if let Some(p) = RUN.lock().unwrap().as_ref().map(|r| r.port) {
            break p;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    };
    *st.current.write().unwrap() = Some(Arc::new(crate::game::Game::on_port(&hl, "cstrike", port, false)));
    let g = st.game().unwrap();
    // (gm_scrim's live feed for the night: phase, round; a Career night writes no scrim_status.json)
    let status = || std::fs::read_to_string(g.data.join(night::LIVE_FILE)).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()).unwrap_or(Value::Null);
    let cvar = |name: &str| {
        let r = g.rcon.send(name).unwrap_or_default();
        r.split('"').nth(3).unwrap_or("").to_string()
    };
    let say = |line: &str| {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(out.join("standin.cmds")).unwrap();
        let _ = writeln!(f, "{line}");
        println!("stand-in: {line}");
    };
    // (LS_BENCH_HELD=1: the suggestion goes to a dead caller - bot_kill just before it - so gm_tactics holds it, tells
    // the person, and the caller answers it in team chat when he's back next round; sugdead-120)
    let held = std::env::var("LS_BENCH_HELD").is_ok_and(|v| v == "1");
    let caller_game = super::clan::game_name(&c, c.player(&caller_id).unwrap());
    let start = Instant::now();
    let (mut names, mut tried, mut last_round) = (Vec::<String>::new(), 0usize, -1i64);
    let mut taken = 0;
    while start.elapsed() < Duration::from_secs(20 * 60) && server_alive() {
        tokio::time::sleep(Duration::from_secs(4)).await;
        let s = status();
        if s["phase"] != "live" {
            continue;
        }
        if names.is_empty() {
            // the clan's plans tonight: the plan file gm_scrim pointed the brain at (career_a: your clan on T)
            let file = cvar("bot_ls_plans_file");
            let plain = |n: &str| !n.is_empty() && n.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == ' ');
            let book = |f: &str, side: &str| -> Vec<String> {
                let text = std::fs::read_to_string(g.dir.join("maps").join(f.trim_start_matches("maps/"))).unwrap_or_default();
                text.lines().filter(|l| l.starts_with(&format!("book {side} "))).filter_map(|l| l.split("name=").nth(1)).map(|n| n.trim().to_string()).filter(|n| plain(n)).collect()
            };
            // (the cvar unread: your clan's books in both files, career_a's T and career_b's CT)
            names = if file.is_empty() {
                let mut v = book(&format!("{map}.{}.lsp", super::playbook::FILE_A), "t");
                v.extend(book(&format!("{map}.{}.lsp", super::playbook::FILE_B), "ct"));
                v
            } else {
                // (the cvar names the file without the map and .lsp: "career_b" is maps/<map>.career_b.lsp)
                let f = if file.ends_with(".lsp") { file.clone() } else { format!("{map}.{file}.lsp") };
                book(&f, if file.contains("career_b") { "ct" } else { "t" })
            };
            names.dedup();
            println!("plans file {file:?}: {names:?}");
            // (no panic here: the night's server and the stand-in are stopped first, then it fails below)
            if names.is_empty() {
                break;
            }
        }
        taken = cvar("gm_career_calls").split_whitespace().nth(1).and_then(|n| n.parse().ok()).unwrap_or(0);
        if taken > 0 {
            break;
        }
        let round = s["round"].as_i64().unwrap_or(0);
        // (a few rounds of suggestions, leaving rounds for the timeout while the match is still live)
        if tried >= 5 && round != last_round {
            break;
        }
        // (held: the one suggestion, then the rounds it takes him to answer it)
        if held && tried >= 1 {
            if round != last_round {
                last_round = round;
                tried += 1;
            }
            if tried >= 4 {
                break;
            }
            continue;
        }
        if round != last_round && tried < 5 {
            last_round = round;
            // (career_live.json's round moves at the round's end, when the caller may be dead until the next one
            // starts, and a dead caller hears nothing: the suggestion goes once the next round is under way)
            tokio::time::sleep(Duration::from_secs(9)).await;
            // (he takes a suggestion with gm_career_trust's odds, else "nah not this round": chance, so the take path
            // is checked with him trusting the person fully - set each time, as gm_scrim sets it when the night goes live)
            let _ = g.rcon.send("gm_career_trust 100");
            if held {
                println!("bot_kill: {:?}", g.rcon.send(&format!("bot_kill \"{caller_game}\"")).unwrap_or_default().trim());
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
            say(&format!("say suggest {}", names[tried % names.len()]));
            tried += 1;
            tokio::time::sleep(Duration::from_secs(3)).await;
            println!("after suggestion {tried}: calls {:?}", cvar("gm_career_calls"));
        }
    }
    println!("calls (suggested taken overruled): {:?} after {tried} suggestions", cvar("gm_career_calls"));
    // the clan's timeout, as the overlay's Timeout button asks for it (pausable off first: the engine's default may be
    // on, and gm_scrim turns it on only for the pause it starts)
    println!("before the timeout: phase {} round {}", status()["phase"], status()["round"]);
    let _ = g.rcon.send("pausable 0");
    let (code, Json(t)) = crate::scrim::api_action(State(st.clone()), headers.clone(), Json(crate::scrim::ActionReq { action: "timeout".into() })).await;
    println!("timeout: {code} {t}");
    // (the clan's pause starts at the next freeze time: gm_scrim's pause_now sets pausable 1 and pauses the game)
    let mut paused = false;
    // (it starts at the next freeze time: up to a round away)
    for _ in 0..100 {
        tokio::time::sleep(Duration::from_secs(3)).await;
        if cvar("pausable") == "1" {
            println!("paused: pausable 1, round {}", status()["round"]);
            paused = true;
            break;
        }
    }
    let (code2, Json(u)) = crate::scrim::api_action(State(st.clone()), headers.clone(), Json(crate::scrim::ActionReq { action: "unpause".into() })).await;
    println!("unpause: {code2} {u}");
    tokio::time::sleep(Duration::from_secs(5)).await;
    // (the server's log file is written in blocks: closing it first puts out the last lines, the caller's answers among them)
    let _ = g.rcon.send("log off");
    tokio::time::sleep(Duration::from_secs(2)).await;
    stop_all();
    keep_logs(&g.dir, &out);
    *crate::steam::TEST_LAUNCH.lock().unwrap() = None;
    // the caller's answer in the night's log (the bot's team chat: the spectator isn't on the team)
    let mut oks = vec![];
    for e in std::fs::read_dir(&out).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().starts_with("hl_") {
            let text = String::from_utf8_lossy(&std::fs::read(e.path()).unwrap_or_default()).to_string();
            oks.extend(text.lines().filter(|l| l.contains("<BOT>") && ["say_team \"ok ", "nah not this round", "we dont have that one"].iter().any(|w| l.contains(w))).map(String::from));
        }
    }
    println!("caller's answers: {oks:?}");
    assert!(!names.is_empty(), "no plan names in the night's plan file");
    assert!(taken > 0, "the caller never took a suggested plan ({tried} suggestions)");
    if held {
        // (the held one's answer: his "ok <plan>" in team chat, after he was back; and gm_tactics' note of both steps)
        assert!(oks.iter().any(|l| l.contains("say_team \"ok ")), "the caller never answered the held suggestion in team chat: {oks:?}");
        let amx = std::fs::read_dir(&out).into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("amx_")).map(|e| String::from_utf8_lossy(&std::fs::read(e.path()).unwrap_or_default()).to_string()).collect::<String>();
        let (waits, back) = (amx.contains("calls: a suggestion for"), amx.contains("calls: the waiting suggestion to the caller, back"));
        println!("held: waits {waits} back {back}");
        assert!(waits && back, "gm_tactics didn't hold it for the dead caller (waits {waits}, back {back})");
    }
    assert!(paused, "the clan's timeout never came up: {t}");
    println!("LOCAL BENCH PASS {}", json!({"night": scrim, "taken": taken, "suggestions": tried, "ok_lines": oks.len()}));
}

/// Way to play (a), the Coach from the bench with a bot caller, a whole night: a scrim watched from the side (api_play
/// how "watch") with one of the five calling, the stand-in on Spectator all night suggesting plans and overruling the
/// caller the way a person does: typed, spoken (the voice helper's speech-to-text result into the game) and with the
/// overlay's "Suggest it to <caller>". Played to its result and brought in as the
/// Career page brings it in: the coach's half-time notes taken while it was on, the suggestions answered by the caller
/// in team chat and in the Coach's own chat, counted in the result (gm_career_calls) each way it was said, the
/// overrules run, the taken ones picked as
/// called, the teams right, and the Coach never on a team. `cargo test local_bench_night_real -- --ignored --nocapture`
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn local_bench_night_real() {
    bench_night().await;
}

async fn bench_night() {
    let map = std::env::var("LS_LOCAL_MAP").unwrap_or_else(|_| "de_dust2".into());
    let hl = PathBuf::from(env("LS_LOCAL_GAME"));
    let g = crate::game::Game::new(&hl, "cstrike");
    let st = state(&g);
    for f in [night::MATCH_FILE, night::RESULT_FILE, night::LIVE_FILE, "scrim_status.json"] {
        let _ = std::fs::remove_file(g.data.join(f));
    }
    voice_log_on(&g.dir);
    let cid = format!("c-benchn-{}", crate::control::random_hex(3));
    let mut c = new_career(&cid, "cstrike", 1);
    let scrim = up_to(&mut c, "scrim", &map);
    // (Coach, and "a bot calls" - the best caller of the five - as New career's form sets them; after the quick
    // nights up to the scrim, as local_bench_real does: a Coach's clan reopens Tryouts for a fifth, K-05)
    start_role(&mut c, "coach", "", "bot").expect("the Coach with a bot caller");
    assert_ne!(role::caller(&c), "you", "a bot calls");
    save::save_to(&save::dir(&c.id), &c).unwrap();
    let a = play_night_as(&st, &cid, &scrim, "benchnight", Calls::Coach).await;
    *crate::steam::TEST_LAUNCH.lock().unwrap() = None;
    println!("LOCAL BENCH NIGHT PASS {a}");
}

/// Way to play (b), the one most new players start with (New career's and Quick start's defaults): you play anchor
/// and the best of your four calls. A whole match night in "your game" (api_play, the stand-in on T): the caller's
/// calls made by his name (your spot each round, his plan picks - the era book's on a PROVEN map) and shown on your
/// trail; the stand-in suggests plans in some rounds (typed, and once by voice) and overrules him once ("lets do
/// <plan>"): his answers in team chat, counted in the result, the overrule's "fine. your call" and its plan run.
/// `cargo test local_botcaller_real -- --ignored --nocapture`
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn local_botcaller_real() {
    let gid = std::env::var("LS_LOCAL_GID").unwrap_or_else(|_| "cstrike".into());
    let map = std::env::var("LS_LOCAL_MAP").unwrap_or_else(|_| if gid == "czero" { "de_dust2_cz" } else { "de_dust2" }.into());
    let hl = PathBuf::from(env("LS_LOCAL_GAME"));
    let g = crate::game::Game::new(&hl, &gid);
    let st = state(&g);
    for f in [night::MATCH_FILE, night::RESULT_FILE, night::LIVE_FILE] {
        let _ = std::fs::remove_file(g.data.join(f));
    }
    voice_log_on(&g.dir);
    let cid = format!("c-botcall-{}", crate::control::random_hex(3));
    let mut c = new_career(&cid, &gid, 1);
    // (New career's form as it starts: Captain, anchor, "a bot calls")
    start_role(&mut c, "player", "anchor", "bot").expect("a bot caller");
    assert_ne!(role::caller(&c), "you", "a bot calls");
    let matchn = up_to(&mut c, "match", &map);
    save::save_to(&save::dir(&c.id), &c).unwrap();
    let b = play_night_as(&st, &cid, &matchn, "botcaller", Calls::BotCaller).await;
    *crate::steam::TEST_LAUNCH.lock().unwrap() = None;
    println!("LOCAL BOTCALLER PASS {b}");
}

/// The live match page on a real night (career/live.rs; the page: ui career/live/): a scrim in "your
/// game" (the server copy, the stand-in on T) started by api_play, with the app's own routes served
/// on 127.0.0.1:LS_LIVE_PORT (8049) so a browser can show the page (the run's Playwright script waits
/// for live/READY, then pictures the page). The feed is read every 2 s as the page reads it, and
/// each answer kept (live/feed.jsonl). Checked: everyone on the map and moving, kills in the feed by
/// the career's names, each player's kills and deaths never past the result's (and the same at the
/// end), the map's picture drawn.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
#[ignore]
async fn local_live_real() {
    use std::io::Write;
    let map = std::env::var("LS_LOCAL_MAP").unwrap_or_else(|_| "de_dust2".into());
    let hl = PathBuf::from(env("LS_LOCAL_GAME"));
    let g = crate::game::Game::new(&hl, "cstrike");
    let st = state(&g);
    let port: u16 = std::env::var("LS_LIVE_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8049);
    let ui_port = std::env::var("LS_LIVE_UI_PORT").unwrap_or_else(|_| "5250".into());
    st.hosts.write().unwrap().extend([format!("127.0.0.1:{port}"), format!("localhost:{port}"), format!("localhost:{ui_port}"), format!("127.0.0.1:{ui_port}")]);
    let listener = std::net::TcpListener::bind(("127.0.0.1", port)).expect("the page's port");
    tokio::spawn(crate::server::serve(st.clone(), listener));
    for f in [night::MATCH_FILE, night::RESULT_FILE, night::LIVE_FILE] {
        let _ = std::fs::remove_file(g.data.join(f));
    }
    // (the server copy isn't a Steam install: the recorder is built here first, as Play builds it in a game)
    let install = crate::steam::Install { hl: hl.clone(), kind: if cfg!(windows) { "windows".into() } else { "linux".into() }, bottle: None, games: vec!["cstrike".into()], dedicated: false };
    crate::tools::health::ensure_recorder(&install, &g.dir.join("addons/amxmodx"), "the server copy").expect("the recorder builds");
    let cid = format!("c-live-{}", crate::control::random_hex(3));
    let mut c = new_career(&cid, "cstrike", 1);
    let scrim = up_to(&mut c, "scrim", &map);
    save::save_to(&save::dir(&c.id), &c).unwrap();
    let out = out_dir("live");
    std::fs::write(out.join("career.txt"), format!("{cid}\n{scrim}\n")).unwrap();
    install_launcher(out.clone());
    *PSCRIPT.lock().unwrap() = "1:jointeam 1;1.3:joinclass 5;40:say /ready;50:say /ready".into();
    let mut headers = HeaderMap::new();
    headers.insert("x-panel", "1".parse().unwrap());
    let req = PlayReq { night: scrim.clone(), how: None, resume: false, lang: None };
    let (_, Json(v)) = api_play(State(st.clone()), UrlPath(cid.clone()), headers, Some(axum::Extension(crate::server::OnComputer)), Json(req)).await;
    assert!(v.get("error").is_none(), "Play: {v}");
    let start = Instant::now();
    let result = g.data.join(night::RESULT_FILE);
    let mut feed = std::fs::File::create(out.join("feed.jsonl")).unwrap();
    let ask = super::live::Ask { night: Some(scrim.clone()), match_id: None, since: None };
    let (mut ready, mut feeds, mut live_feeds, mut moved, mut most, mut last_kill, mut picture) = (false, 0, 0, 0, 0usize, 0u64, false);
    let mut spots: std::collections::HashMap<String, (f64, f64)> = Default::default();
    let mut last_live = Value::Null;
    let mut named_kills = 0;
    while start.elapsed() < Duration::from_secs(45 * 60) && server_alive() && !result.exists() {
        tokio::time::sleep(Duration::from_secs(2)).await;
        let (st2, cid2, ask2) = (st.clone(), cid.clone(), ask.clone());
        let v = blocking(move || super::live::answer(&st2, &cid2, &ask2)).await.unwrap();
        feeds += 1;
        let _ = writeln!(feed, "{}", json!({"s": start.elapsed().as_secs_f32(), "feed": v}));
        if v["picture"]["state"] == "ready" {
            picture = true;
        }
        let players = v["players"].as_array().cloned().unwrap_or_default();
        let on_map = players.iter().filter(|p| p["alive"] == true && p["x"].is_number()).count();
        most = most.max(players.len());
        for p in &players {
            if let (Some(x), Some(y), Some(n)) = (p["x"].as_f64(), p["y"].as_f64(), p["name"].as_str()) {
                if let Some(was) = spots.insert(n.to_string(), (x, y)) {
                    if (was.0 - x).abs() + (was.1 - y).abs() > 16.0 {
                        moved += 1;
                    }
                }
            }
        }
        for k in v["kills"].as_array().into_iter().flatten() {
            if k["n"].as_u64().unwrap_or(0) > last_kill && k["ofId"].as_str().is_some_and(|i| !i.is_empty()) {
                named_kills += 1;
            }
        }
        last_kill = last_kill.max(v["last"].as_u64().unwrap_or(0));
        if v["phase"] == "live" {
            live_feeds += 1;
            last_live = v.clone();
            if !ready && on_map >= 6 && picture {
                ready = true;
                std::fs::write(out.join("READY"), format!("{}\n", start.elapsed().as_secs())).unwrap();
                println!("live page ready after {:?}: {on_map} on the map", start.elapsed());
            }
        }
        if feeds % 30 == 0 {
            println!("{:?}: phase {} round {} score {} on the map {on_map} kills {last_kill} moved {moved}", start.elapsed(), v["phase"], v["round"], v["score"], );
        }
    }
    let finished = result.exists();
    println!("live: {} after {:?}", if finished { "result" } else { "NO RESULT" }, start.elapsed());
    tokio::time::sleep(Duration::from_secs(8)).await;
    stop_all();
    keep_logs(&g.dir, &out);
    let (cid2, st2, sc) = (cid.clone(), st.clone(), scrim.clone());
    let c = blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = load_open(&cid2).unwrap();
        bring_in(&st2, &mut c);
        save::save_to(&save::dir(&c.id), &c).unwrap();
        let _ = sc;
        c
    })
    .await;
    let n = c.night(&scrim).unwrap();
    let o = n.result.clone().expect("the night's result");
    // each player's kills and deaths on the page never past the result's, and the last live answer close to it
    let mut past = vec![];
    let (mut page_k, mut res_k) = (0u64, 0u64);
    for p in last_live["players"].as_array().into_iter().flatten() {
        let id = p["id"].as_str().unwrap_or("");
        // (a reconnect leaves the person two lines in the result: his numbers are both)
        let lines: Vec<&save::Line> = o.teams.iter().flatten().filter(|l| l.id == id && !id.is_empty()).collect();
        let (lk, ld) = lines.iter().fold((0u64, 0u64), |(k, d), l| (k + l.k as u64, d + l.d as u64));
        if let (false, Some(k), Some(d)) = (lines.is_empty(), p["k"].as_u64(), p["d"].as_u64()) {
            page_k += k;
            res_k += lk;
            if k > lk || d > ld {
                past.push(format!("{id} page {k}/{d} result {lk}/{ld}"));
            }
        }
    }
    println!("LIVE feeds {feeds} live {live_feeds} most players {most} moved {moved} kills {last_kill} named {named_kills} picture {picture} page kills {page_k} result kills {res_k} score {:?}", o.score);
    std::fs::write(out.join("summary.json"), json!({"feeds": feeds, "live": live_feeds, "most": most, "moved": moved, "kills": last_kill, "named": named_kills, "picture": picture, "pageK": page_k, "resultK": res_k, "past": past, "score": o.score}).to_string()).unwrap();
    *crate::steam::TEST_LAUNCH.lock().unwrap() = None;
    assert!(finished, "the night has a result");
    assert!(picture, "the map's picture was drawn");
    assert!(live_feeds > 10, "the feed followed the live match");
    assert!(most >= 10, "five a side on the map ({most})");
    assert!(moved > 50, "they moved ({moved})");
    assert!(last_kill > 5 && named_kills > 5, "kills in the feed, by the career's names ({last_kill}, {named_kills})");
    assert!(past.is_empty(), "the page's numbers never past the result's: {past:?}");
    assert!(res_k.saturating_sub(page_k) <= 4, "the page's kills close to the result's at the end ({page_k} vs {res_k})");
    println!("LOCAL LIVE PASS");
}

/// The live match page's watch speed on a real hidden-server match (career/live.rs, health.rs
/// CAREER_WATCH): a skipped night played by the night's bots on the hidden server (a server copy
/// registered in this test's app folder, LS_COOP_SERVER, as local_coop_real does; -nomaster +sv_lan 1 on
/// 127.0.0.1), its speed measured from its own recording (game seconds per real second) while nobody
/// watches, while the page says "1x" every 4 s, after it stops saying so, and at 2x. Kept in
/// live-speed/speed.json: each phase's rate and how long each change took to land.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
#[ignore]
async fn hidden_watch_speed_real() {
    let map = std::env::var("LS_LOCAL_MAP").unwrap_or_else(|_| "de_dust2".into());
    let hl = PathBuf::from(env("LS_LOCAL_GAME"));
    let src = PathBuf::from(env("LS_COOP_SERVER"));
    let g = crate::game::Game::new(&hl, "cstrike");
    let st = state(&g);
    let dir = hl.display().to_string();
    crate::app_api::edit_settings(|s| {
        if !s.game_folders.contains(&dir) {
            s.game_folders.push(dir.clone());
        }
    });
    let kind = if cfg!(windows) { "windows" } else { "linux" };
    std::fs::write(crate::sys::app_dir().join("servers.json"), json!([{"id": "speedsrc", "name": "speed source", "game": "cstrike", "port": 27998, "dir": src, "kind": kind, "ready": true}]).to_string()).unwrap();
    let cid = format!("c-speed-{}", crate::control::random_hex(3));
    let mut c = new_career(&cid, "cstrike", 1);
    let night_id = up_to(&mut c, "scrim", &map);
    save::save_to(&save::dir(&c.id), &c).unwrap();
    let out = out_dir("live-speed");
    let mut headers = HeaderMap::new();
    headers.insert("x-panel", "1".parse().unwrap());
    let (_, Json(v)) = api_skip(State(st.clone()), UrlPath(cid.clone()), headers, Json(SkipReq { night: night_id.clone(), resume: false })).await;
    assert!(v.get("error").is_none(), "Skip: {v}");
    let mid = night::match_id(&load(&cid).unwrap(), load(&cid).unwrap().night(&night_id).unwrap());
    // the run's recording, read as the page reads it: (real seconds, game seconds, the speed the run says)
    let start = Instant::now();
    let mut tail: Option<super::live::Tail> = None;
    let mut samples: Vec<(f64, f64, f32)> = vec![];
    let mut sample = |tail: &mut Option<super::live::Tail>| -> Option<(f64, f64, f32)> {
        let l = crate::tools::health::career_live().filter(|l| l.match_id == mid)?;
        let file = std::fs::read_dir(&l.simrec).ok()?.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "csv")).max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())?.path();
        if tail.as_ref().map_or(true, |t| t.path != file) {
            *tail = Some(super::live::Tail::new(&file));
        }
        let t = tail.as_mut()?;
        t.read_more().ok()?;
        (t.now > 0.0).then(|| (start.elapsed().as_secs_f64(), t.now as f64, l.now))
    };
    // (wait for the bots to be playing: a recording that grows)
    let deadline = Instant::now() + Duration::from_secs(6 * 60);
    while Instant::now() < deadline {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if let Some(s) = sample(&mut tail) {
            if s.1 > 30.0 {
                break;
            }
        }
    }
    assert!(tail.as_ref().is_some_and(|t| t.now > 30.0), "the hidden server is playing (recording at {:?})", tail.as_ref().map(|t| t.now));
    // a phase: `secs` real seconds, saying `watch` every 4 s; its rate over its last `measure` seconds, and
    // when the run's speed first read `want`
    let mut phase = |name: &'static str, secs: u64, watch: Option<f32>, want: f32| {
        let mut rows: Vec<(f64, f64, f32)> = vec![];
        let began = start.elapsed().as_secs_f64();
        let mut said = 0.0;
        let mut landed: Option<f64> = None;
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            if let Some(w) = watch {
                if start.elapsed().as_secs_f64() - said >= 4.0 || said == 0.0 {
                    assert!(crate::tools::health::career_watch(&mid, w), "the match is the one running");
                    said = start.elapsed().as_secs_f64();
                }
            }
            std::thread::sleep(Duration::from_millis(500));
            if let Some(s) = sample(&mut tail) {
                if landed.is_none() && (s.2 - want).abs() < 0.01 {
                    landed = Some(s.0 - began);
                }
                rows.push(s);
            }
        }
        // the rate once it landed (from 3 s after, a second of recorder flush aside)
        let from = began + landed.unwrap_or(0.0) + 3.0;
        let r: Vec<&(f64, f64, f32)> = rows.iter().filter(|x| x.0 >= from).collect();
        let rate = match (r.first(), r.last()) {
            (Some(a), Some(b)) if b.0 > a.0 + 5.0 && b.1 >= a.1 => (b.1 - a.1) / (b.0 - a.0),
            _ => f64::NAN,
        };
        println!("SPEED {name}: speed {want}x landed after {landed:?} s, measured {rate:.2} game s per real s over {:.0} s", r.last().map_or(0.0, |b| b.0 - r[0].0));
        samples.extend(rows.iter().copied());
        json!({"phase": name, "want": want, "landedAfter": landed, "rate": rate, "from": began, "secs": secs})
    };
    let a = phase("nobody watching", 30, None, 3.0);
    let b = phase("watched at 1x", 45, Some(1.0), 1.0);
    // (stops saying it: the app's hold is 12 s, then its own speed)
    let c3 = phase("left the page", 40, None, 3.0);
    let d = phase("watched at 2x", 30, Some(2.0), 2.0);
    let e = phase("left again", 30, None, 3.0);
    let summary = json!({"match": mid, "phases": [a, b, c3, d, e], "samples": samples.len()});
    std::fs::write(out.join("speed.json"), serde_json::to_string_pretty(&summary).unwrap()).unwrap();
    std::fs::write(out.join("samples.json"), json!(samples).to_string()).unwrap();
    crate::tools::health::stop_career();
    let stop = Instant::now() + Duration::from_secs(60);
    while Instant::now() < stop && crate::tools::health::career_progress().is_some_and(|p| p["active"].as_bool().unwrap_or(false)) {
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    println!("{summary}");
    let ok = |p: &Value, lo: f64, hi: f64| p["rate"].as_f64().is_some_and(|r| r >= lo && r <= hi);
    assert!(ok(&summary["phases"][0], 2.4, 3.4), "3x unwatched: {}", summary["phases"][0]);
    assert!(ok(&summary["phases"][1], 0.8, 1.2), "1x watched: {}", summary["phases"][1]);
    assert!(summary["phases"][1]["landedAfter"].as_f64().is_some_and(|s| s <= 2.0), "1x within a second or two");
    assert!(ok(&summary["phases"][2], 2.4, 3.4), "3x again: {}", summary["phases"][2]);
    assert!(summary["phases"][2]["landedAfter"].as_f64().is_some_and(|s| s <= 14.0), "3x again once the hold (12 s) runs out");
    assert!(ok(&summary["phases"][3], 1.6, 2.4), "2x watched: {}", summary["phases"][3]);
    println!("HIDDEN WATCH SPEED PASS");
}

/// Auto radar the real way (tools/autoradar.rs), in a server copy standing in for the game:
/// LS_LOCAL_GAME (whose maps LS_RADAR_MAPS, comma-separated, have no overview), LS_STANDIN,
/// LS_LOCAL_OUT, and LS_RADAR_PROBE (a stand-in that asks the server for its resource list,
/// "sendres", and says which of the given files are in it).
/// 1. The setting off: Play on each map makes no overview.
/// 2. On: Play on each map starts the game at once (the launch isn't held up) and the radar is made
///    in the background while it loads: overviews/<map>.txt and .bmp, marked as made automatically.
/// 3. The next load of each map: the resource list a joining player gets has both files (the map's
///    .res lists them), so players download it from the server.
///   `cargo test auto_radar_real -- --ignored --nocapture --test-threads=1`
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn auto_radar_real() {
    let hl = PathBuf::from(env("LS_LOCAL_GAME"));
    let maps: Vec<String> = env("LS_RADAR_MAPS").split(',').map(String::from).collect();
    let probe = PathBuf::from(env("LS_RADAR_PROBE"));
    let g = crate::game::Game::new(&hl, "cstrike");
    let st = state(&g);
    let out = out_dir("radar");
    install_launcher(out.clone());
    *PSCRIPT.lock().unwrap() = "1:jointeam 1;1.3:joinclass 5".into();
    let ov = hl.join("cstrike/overviews");
    let play = |map: String| {
        let st = st.clone();
        async move {
            let req = crate::app_api::LaunchReq { map: Some(map.clone()), mode: Some("classic".into()), bots: Some(2), ..Default::default() };
            let t = Instant::now();
            let r = crate::app_api::launch(&st, true, req, crate::app_api::StartExtra::default()).await;
            assert!(r.get("ok").is_some(), "Play on {map}: {r}");
            t.elapsed()
        }
    };
    let idle = || {
        let s = crate::tools::autoradar::status();
        s["working"].is_null() && s["queued"] == 0
    };
    // 1. off
    crate::tools::autoradar::test_on(false);
    for m in &maps {
        play(m.clone()).await;
        tokio::time::sleep(Duration::from_secs(20)).await;
        stop_all();
        assert!(!ov.join(format!("{m}.txt")).exists() && !ov.join(format!("{m}.bmp")).exists(), "{m}: made with the setting off");
        println!("setting off: {m} played, no overview made");
    }
    // 2. on
    crate::tools::autoradar::test_on(true);
    for m in &maps {
        let took = play(m.clone()).await;
        println!("{m}: Play returned in {:.1} s (the game started; the radar comes in the background)", took.as_secs_f32());
        let t = Instant::now();
        tokio::time::sleep(Duration::from_secs(2)).await;
        while !idle() && t.elapsed() < Duration::from_secs(300) {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        assert!(idle(), "{m}: still making it after 5 minutes");
        let txt = std::fs::read_to_string(ov.join(format!("{m}.txt"))).unwrap_or_else(|_| panic!("{m}: no overview made"));
        assert!(crate::tools::overview::is_auto(&txt) && ov.join(format!("{m}.bmp")).is_file(), "{m}: {txt}");
        println!("{m}: radar made while the game ran (about {:.0} s after Play)", t.elapsed().as_secs_f32() + 2.0);
        tokio::time::sleep(Duration::from_secs(5)).await;
        stop_all();
    }
    let made = crate::tools::autoradar::status();
    println!("notes: {}", made["made"]);
    // 3. the next load: what a joining player is sent
    for m in &maps {
        play(m.clone()).await;
        tokio::time::sleep(Duration::from_secs(15)).await;
        let port = RUN.lock().unwrap().as_ref().map(|r| r.port).unwrap();
        let files = format!("overviews/{m}.txt,overviews/{m}.bmp");
        let o = Command::new(python()).arg(&probe).arg(env("LS_STANDIN")).arg(port.to_string()).arg(&files).output().expect("the probe");
        let said = String::from_utf8_lossy(&o.stdout).to_string();
        std::fs::write(out.join(format!("probe-{m}.log")), &said).unwrap();
        println!("{m} probe:\n{said}");
        stop_all();
        assert!(o.status.success(), "{m}: the resource list a joining player gets doesn't have its overview");
    }
    crate::tools::autoradar::test_on(false);
    *crate::steam::TEST_LAUNCH.lock().unwrap() = None;
    println!("AUTO RADAR REAL PASS");
}
