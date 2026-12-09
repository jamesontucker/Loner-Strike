//! Career (Loner-Strike 2.0.0): you run a CS clan around 2003-2007, and its nights are real
//! CS matches with named bots (CAREER-PLAN.md). This is the first playable slice (part 8,
//! "One scrim and one night vs Night Shift"): a pre-made clan, a scrim, a match night against
//! Night Shift played in the game, the real result back, the Locker room reacting to it, and
//! people remembering.
//!
//! - world.rs: the pre-made clans and nights
//! - save.rs: a career on disk (folder per career, checksum, three copies, journal)
//! - night.rs: the files the game plays a night from, and the result it writes
//! - story.rs: Locker room messages, events and memories
//!
//! API (the panel's Career page):
//!   GET  /api/career                      every career on this computer
//!   POST /api/career/new                  starts one (the pre-made clan)
//!   GET  /api/career/:id                  one career; brings in a finished night's result
//!   POST /api/career/:id/answer           {event, choice}: a Locker room answer
//!   POST /api/career/:id/play             {night}: starts the game for that night
//!   POST /api/career/:id/delete           removes it

pub mod night;
pub mod save;
pub mod story;
pub mod world;

use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use save::{Career, Clan, Night, Player, Stats};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Mutex;

/// One change to a career at a time (answers, a night starting, a result coming in)
static LOCK: Mutex<()> = Mutex::new(());

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn player(seed: &world::Seed, clan: &str) -> Player {
    Player {
        id: seed.id.into(),
        name: seed.name.into(),
        clan: clan.into(),
        pos: seed.pos.into(),
        stats: Stats { aim: seed.aim, reflexes: seed.reflexes, nerve: seed.nerve, teamwork: seed.teamwork, aggression: seed.aggression, utility: seed.utility },
        gun: seed.gun.into(),
        age: seed.age,
        region: seed.region.into(),
        arch: if seed.arch == "-" { String::new() } else { seed.arch.into() },
        traits: seed.traits.into(),
        pitch: seed.pitch,
        feel: seed.feel,
        bench: clan == world::HOME.id && seed.id == world::BENCH,
        ..Default::default()
    }
}

fn clan(seed: &world::ClanSeed) -> Clan {
    Clan { id: seed.id.into(), name: seed.name.into(), tag: seed.tag.into(), region: seed.region.into(), ..Default::default() }
}

/// A map for the career's game: Condition Zero has its own versions of the classics
fn map_for(game: &str, map: &str) -> String {
    match (game, map) {
        ("czero", "de_dust2") => "de_dust2_cz".into(),
        _ => map.into(),
    }
}

/// A new career from the pre-made world
pub fn new_career(id: &str, game: &str, at: u64) -> Career {
    let mut c = Career {
        version: save::VERSION,
        id: id.into(),
        name: world::HOME.name.into(),
        game: game.into(),
        created: at,
        played: at,
        year: 2004,
        season: "spring".into(),
        week: 1,
        consequences: "standard".into(),
        pace: "own".into(),
        fund: 60,
        clan: clan(&world::HOME),
        others: vec![clan(&world::RIVAL), clan(&world::SPARRING)],
        ..Default::default()
    };
    for (seed, id) in [(&world::HOME, world::HOME.id), (&world::RIVAL, world::RIVAL.id), (&world::SPARRING, world::SPARRING.id)] {
        c.players.extend(seed.players.iter().map(|p| player(p, id)));
    }
    c.nights = world::NIGHTS
        .iter()
        .map(|n| Night { id: n.id.into(), kind: n.kind.into(), vs: n.vs.into(), map: map_for(game, n.map), maxrounds: n.maxrounds, playall: n.playall, knife: n.knife, overtime: n.overtime, state: "next".into(), ..Default::default() })
        .collect();
    story::opening(&mut c);
    c
}

/// A new career's id: c-<date>-<n>, the first free one
fn fresh_id(root: &std::path::Path) -> String {
    let day = now() / 86400;
    (1..).map(|n| format!("c-{day}-{n}")).find(|id| !root.join(id).exists()).unwrap()
}

/// What the page needs besides the career itself
fn view(c: &Career, live: Option<Value>) -> Value {
    let next = c.next_night().map(|n| {
        let [home, away] = night::lineup(c, n);
        json!({"id": n.id, "home": home.iter().map(|p| &p.id).collect::<Vec<_>>(), "away": away.iter().map(|p| &p.id).collect::<Vec<_>>()})
    });
    json!({"career": c, "waiting": story::waiting(c), "next": next, "live": live, "you_pos": world::YOU_POS})
}

fn summary(c: &Career) -> Value {
    let done: Vec<&Night> = c.nights.iter().filter(|n| n.state == "done").collect();
    let (w, l) = done.iter().filter(|n| n.kind == "match").filter_map(|n| n.result.as_ref()).fold((0, 0), |(w, l), r| if r.score[0] > r.score[1] { (w + 1, l) } else if r.score[0] < r.score[1] { (w, l + 1) } else { (w, l) });
    json!({"id": c.id, "name": c.name, "clan": c.clan.name, "tag": c.clan.tag, "game": c.game, "year": c.year, "season": c.season, "week": c.week,
        "consequences": c.consequences, "pace": c.pace, "played": c.played, "nights": done.len(), "wins": w, "losses": l})
}

/// The game's gamemodes data folder and game folder for this career, if it's the game that's set up
fn game_for(st: &Shared, c: &Career) -> Result<std::sync::Arc<crate::game::Game>, String> {
    let g = st.game().ok_or_else(|| crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en())?;
    if g.name != c.game {
        let want = if c.game == "czero" { "Condition Zero" } else { "Counter-Strike 1.6" };
        return Err(crate::i18n::Msg::new("career.otherGame", "This career is played in {{game}}. Switch to it at the top of the app first.").arg("game", want).en());
    }
    if g.remote.is_some() || g.dedicated {
        return Err(crate::i18n::Msg::new("career.ownGameOnly", "Career nights are played in your own game, on this computer.").en());
    }
    Ok(g)
}

/// A night that was started: its result if the game wrote it (then it's done, and the
/// Locker room hears about it); otherwise how far it got
fn bring_in(st: &Shared, c: &mut Career) -> Option<Value> {
    let n = c.nights.iter().find(|n| n.state == "playing")?.clone();
    let g = game_for(st, c).ok()?;
    let id = night::match_id(c, &n);
    let data = g.data.clone();
    if let Some(o) = std::fs::read_to_string(data.join(night::RESULT_FILE)).ok().and_then(|t| night::parse_result(&t, &id, c, &n)) {
        story::after_night(c, &n, &o);
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "result", "night": n.id, "match": id, "score": o.score, "rounds": o.rounds}));
        let nn = c.night_mut(&n.id)?;
        nn.state = "done".into();
        nn.result = Some(o);
        c.played = now();
        if n.kind == "match" {
            c.week += 1;
        }
        return None;
    }
    std::fs::read_to_string(data.join(night::LIVE_FILE)).ok().and_then(|t| night::parse_live(&t, &id))
}

fn load(id: &str) -> Result<Career, String> {
    if !save::valid_id(id) {
        return Err(crate::i18n::Msg::new("career.notFound", "That career isn't on this computer.").en());
    }
    save::load_from(&save::dir(id)).map(|(c, _)| c).ok_or_else(|| crate::i18n::Msg::new("career.notFound", "That career isn't on this computer.").en())
}

type Reply = (StatusCode, Json<Value>);

fn ok(v: Value) -> Reply {
    (StatusCode::OK, Json(v))
}

fn err(e: impl Into<String>) -> Reply {
    (StatusCode::OK, Json(json!({"ok": false, "error": e.into()})))
}

fn forbidden() -> Reply {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.expect("career task")
}

async fn api_list() -> Reply {
    let list = blocking(|| save::list_in(&save::root())).await;
    ok(json!({"careers": list.iter().map(summary).collect::<Vec<_>>()}))
}

async fn api_new(State(st): State<Shared>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let Some(g) = st.game() else { return err(crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en()) };
    let game = g.name.clone();
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root = save::root();
        let id = fresh_id(&root);
        let c = new_career(&id, &game, now());
        match save::save_to(&save::dir(&id), &c) {
            Ok(()) => {
                save::journal(&save::dir(&id), json!({"at": now(), "what": "new", "game": game}));
                ok(view(&c, None))
            }
            Err(e) => err(e),
        }
    })
    .await
}

async fn api_get(State(st): State<Shared>, UrlPath(id): UrlPath<String>) -> Reply {
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let before = c.nights.iter().filter(|n| n.state == "done").count();
        let live = bring_in(&st, &mut c);
        if c.nights.iter().filter(|n| n.state == "done").count() != before {
            if let Err(e) = save::save_to(&save::dir(&c.id), &c) {
                return err(e);
            }
        }
        ok(view(&c, live))
    })
    .await
}

#[derive(Deserialize)]
struct AnswerReq {
    event: usize,
    choice: usize,
}

async fn api_answer(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<AnswerReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        if let Err(e) = story::answer(&mut c, req.event, req.choice) {
            return err(e);
        }
        let ev = &c.events[req.event];
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "answer", "event": ev.id, "who": ev.who, "choice": req.choice}));
        c.played = now();
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct PlayReq {
    night: String,
    /// the panel's language for the game's text (as Play sends it)
    #[serde(default)]
    lang: Option<String>,
}

async fn api_play(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, Json(req): Json<PlayReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let st2 = st.clone();
    // the files for tonight, and the night marked as started
    let prepared = blocking(move || -> Result<(Career, String, String), String> {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = load(&id)?;
        let g = game_for(&st2, &c)?;
        if crate::sys::game_running() {
            return Err(crate::i18n::Msg::new("career.closeGameFirst", "Counter-Strike is open. Close it, then start tonight from here.").en());
        }
        let next = c.next_night().map(|n| n.id.clone());
        if next.as_deref() != Some(req.night.as_str()) {
            return Err(crate::i18n::Msg::new("career.notTonight", "That night isn't the next one.").en());
        }
        if story::waiting(&c) > 0 {
            return Err(crate::i18n::Msg::new("career.answerFirst", "Someone in the Locker room is waiting for an answer first.").en());
        }
        let n = c.night_mut(&req.night).expect("the next night");
        n.starts += 1;
        n.state = "playing".into();
        let n = n.clone();
        let match_id = night::write_files(&g.dir, &g.data, &c, &n)?;
        c.played = now();
        save::save_to(&save::dir(&c.id), &c)?;
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "start", "night": n.id, "match": match_id}));
        Ok((c, match_id, n.map.clone()))
    })
    .await;
    let (c, match_id, map) = match prepared {
        Ok(v) => v,
        Err(e) => return err(e),
    };
    let req = crate::app_api::LaunchReq { restart: false, map: Some(map), menu: false, bots: None, mode: Some(crate::scrim::MODE.into()), settings: Default::default(), lang: req.lang };
    let extra = crate::app_api::StartExtra { profile: Some(night::PROFILE.into()), args: vec!["+localinfo".into(), "ls_career".into(), match_id] };
    let r = crate::app_api::launch(&st, on.is_some(), req, extra).await;
    if let Some(e) = r.get("error").and_then(|e| e.as_str()) {
        return err(e.to_string());
    }
    ok(view(&c, None))
}

async fn api_delete(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if load(&id).is_err() {
            return err(crate::i18n::Msg::new("career.notFound", "That career isn't on this computer.").en());
        }
        match std::fs::remove_dir_all(save::dir(&id)) {
            Ok(()) => ok(json!({"ok": true})),
            Err(e) => err(crate::i18n::Msg::new("career.couldntDelete", "Couldn't delete the career ({{reason}}).").arg("reason", &e).en()),
        }
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/career", get(api_list))
        .route("/api/career/new", post(api_new))
        .route("/api/career/:id", get(api_get))
        .route("/api/career/:id/answer", post(api_answer))
        .route("/api/career/:id/play", post(api_play))
        .route("/api/career/:id/delete", post(api_delete))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_career_from_the_premade_world() {
        let c = new_career("c-1", "cstrike", 7);
        assert_eq!((c.clan.name.as_str(), c.clan.tag.as_str(), c.fund, c.week), ("Basement Heroes", "bH", 60, 1));
        assert_eq!(c.others.iter().map(|o| o.name.as_str()).collect::<Vec<_>>(), ["Night Shift", "Sauna Rush"]);
        assert_eq!(c.players.len(), 15);
        assert!(c.player("ethan").unwrap().bench && !c.player("leek").unwrap().bench);
        assert_eq!(c.nights.iter().map(|n| (n.id.as_str(), n.state.as_str())).collect::<Vec<_>>(), [("scrim1", "next"), ("match1", "next")]);
        assert_eq!(c.next_night().unwrap().id, "scrim1");
        assert!(c.messages.iter().any(|m| m.key == "irc.start.0"));
        assert_eq!(new_career("c-2", "czero", 7).nights[0].map, "de_dust2_cz", "CZ's own dust2");
        assert_eq!(c.nights[1].map, "de_dust2");
        // it saves and loads as it is
        let back = save::from_text(&save::to_text(&c).unwrap()).unwrap();
        assert_eq!(back, c);
        let v = view(&c, None);
        assert_eq!(v["next"]["home"], json!(["leek", "nap", "celery", "squishy"]));
        assert_eq!(v["waiting"], 0);
        let s = summary(&c);
        assert_eq!((s["nights"].as_u64(), s["wins"].as_u64()), (Some(0), Some(0)));
    }

    /// A night's files for a bench run of the real game (the plugins read them):
    /// LS_CAREER_OUT=<dir> cargo test career_bench_files -- --ignored
    #[test]
    #[ignore]
    fn career_bench_files() {
        let out = std::path::PathBuf::from(std::env::var("LS_CAREER_OUT").expect("LS_CAREER_OUT"));
        let mut c = new_career("c-bench", "cstrike", 1);
        for id in ["scrim1", "match1"] {
            let n = c.night_mut(id).unwrap();
            n.starts = 1;
            let n = n.clone();
            let d = out.join(id);
            println!("{id}: {}", night::write_files(&d, &d.join("data"), &c, &n).unwrap());
        }
    }

    /// The Career page's test fixtures (app/ui/tests/fixtures/career), from real results the
    /// plugin wrote on the bench: LS_CAREER_RESULTS=<dir with scrim1.json and match1.json>
    /// cargo test career_ui_fixtures -- --ignored
    #[test]
    #[ignore]
    fn career_ui_fixtures() {
        let results = std::path::PathBuf::from(std::env::var("LS_CAREER_RESULTS").expect("LS_CAREER_RESULTS"));
        let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/tests/fixtures/career");
        std::fs::create_dir_all(&out).unwrap();
        let put = |name: &str, v: Value| std::fs::write(out.join(format!("{name}.json")), serde_json::to_string_pretty(&v).unwrap() + "\n").unwrap();
        let mut c = new_career("c-20430-1", "cstrike", 1_765_000_000);
        put("fresh", view(&c, None));
        put("list", json!({"careers": [summary(&c)]}));
        // the scrim being played, then its result (the real one, under this career's match id)
        let play = |c: &mut Career, id: &str, file: &str| {
            let n = c.night_mut(id).unwrap();
            n.starts = 1;
            n.state = "done".into();
            let n = n.clone();
            let text = std::fs::read_to_string(results.join(file)).unwrap();
            let v: Value = serde_json::from_str(text.trim()).unwrap();
            let text = text.replace(v["id"].as_str().unwrap(), &night::match_id(c, &n));
            let o = night::parse_result(&text, &night::match_id(c, &n), c, &n).expect("the bench result reads");
            story::after_night(c, &n, &o);
            c.night_mut(id).unwrap().result = Some(o);
            if n.kind == "match" {
                c.week += 1;
            }
        };
        let mut playing = c.clone();
        playing.night_mut("scrim1").unwrap().state = "playing".into();
        playing.night_mut("scrim1").unwrap().starts = 1;
        put("playing", view(&playing, Some(json!({"id": "c-20430-1-scrim1-1", "phase": "live", "round": 7, "maxrounds": 12, "half": 2, "overtime": 0, "score": [4, 3]}))));
        play(&mut c, "scrim1", "scrim1.json");
        put("after-scrim", view(&c, None));
        // answered: Squishy's move (moved), Leek's jerseys, and the rest with the first answer
        for i in 0..c.events.len() {
            story::answer(&mut c, i, 0).unwrap();
        }
        put("answered", view(&c, None));
        play(&mut c, "match1", "match1.json");
        put("after-match", view(&c, None));
        // what the page posts back: the fixtures are what the app would answer
        println!("fixtures in {}", out.display());
    }

    #[test]
    fn ids_are_fresh() {
        let d = std::env::temp_dir().join(format!("ls-career-ids-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let a = fresh_id(&d);
        std::fs::create_dir_all(d.join(&a)).unwrap();
        let b = fresh_id(&d);
        assert!(save::valid_id(&a) && save::valid_id(&b) && a != b);
        let _ = std::fs::remove_dir_all(&d);
    }
}
