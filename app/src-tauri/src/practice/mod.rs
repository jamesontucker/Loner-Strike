//! Play > Practice: drills for grenades, aim, target walls, deathmatch warmup, prefire, retakes and
//! executes, and the ones people build (PRACTICE-PLAN.md, BUILD-SPEC.md). The game side is
//! gm_practice.sma (the drill, menus, HUD, results) and the brain's `ls_prac` (rethrow, paths,
//! bots held on spots, the planted bomb); this is the page's data, the start, and Career
//! off-nights from real practice.

pub mod drill;
pub mod lineups;
pub mod mapfill;
pub mod sessions;

use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use drill::Drill;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;

type Reply = (StatusCode, Json<Value>);

fn answer(r: Result<Value, String>) -> Reply {
    match r {
        Ok(v) => (StatusCode::OK, Json(v)),
        Err(e) => (StatusCode::OK, Json(json!({"error": e}))),
    }
}

fn forbidden() -> Reply {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

fn no_game() -> String {
    crate::i18n::Msg::new("practice.noGame", "Couldn't find the game.").en()
}

fn valid_map(m: &str) -> bool {
    drill::valid_map(m) && m != "*"
}

/// Runs work off the async threads (files)
async fn work<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tokio::task::spawn_blocking(f).await.unwrap_or_else(|_| Err(crate::i18n::Msg::new("practice.failed", "That didn't work.").en()))
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/practice", get(api_overview))
        .route("/api/practice/lineups/:map", get(api_lineups))
        .route("/api/practice/lineups/:map/save", post(api_lineup_save))
        .route("/api/practice/lineups/:map/delete", post(api_lineup_delete))
        .route("/api/practice/drills", get(api_drills))
        .route("/api/practice/drills/save", post(api_drill_save))
        .route("/api/practice/drills/:id", get(api_drill))
        .route("/api/practice/drills/:id/delete", post(api_drill_delete))
        .route("/api/practice/routes/:map", get(api_routes).post(api_routes_save))
        .route("/api/practice/plans/:map", get(api_plans))
        .route("/api/practice/start", post(api_start))
        .route("/api/practice/do", post(api_do))
        .route("/api/practice/sessions", get(api_sessions))
        .route("/api/practice/sessions/:id", get(api_session))
        .route("/api/practice/offnight", post(api_offnight))
        .route("/api/practice/jumpthrow", post(api_jumpthrow))
        .route("/api/practice/placed", get(api_placed))
        .route("/api/practice/placed/clear", post(api_placed_clear))
}

// ---- overview ---------------------------------------------------------------------------

/// The Career a host's off-night goes to: the one played last that can still change
fn host_career() -> Option<crate::career::save::Career> {
    crate::career::save::list_in(&crate::career::save::root()).into_iter().find(|c| crate::career::consequences::check_open(c).is_ok())
}

fn career_info() -> Value {
    let host = host_career().map(|c| {
        let form: Vec<f64> = c.extra.get("you").and_then(|y| y["form"].as_array().cloned()).unwrap_or_default().iter().filter_map(|x| x.as_f64()).collect();
        json!({"id": c.id, "clan": c.clan.name, "left": crate::career::coop::offnights_left(&c, "you"), "form": form,
            "utility": c.extra.get("you").and_then(|y| y["utility"].as_u64()).unwrap_or(0)})
    });
    let joined: Vec<Value> = crate::career::coop::friend::list().into_iter().map(|j| json!({"id": j["id"], "clan": j["clan"], "host": j["host"]})).collect();
    json!({"host": host, "joined": joined, "per_week": 2, "min_active_minutes": sessions::OFFNIGHT_ACTIVE_SECS / 60})
}

async fn api_overview(State(st): State<Shared>) -> Reply {
    let g = st.local_game();
    answer(
        work(move || {
            let drills = drill::all();
            let mut maps: std::collections::BTreeMap<String, Value> = std::collections::BTreeMap::new();
            for (m, n) in lineups::library_maps() {
                maps.insert(m.clone(), json!({"map": m, "library": n, "drills": 0}));
            }
            for d in drills.iter().filter(|d| d.map != "*") {
                let e = maps.entry(d.map.clone()).or_insert_with(|| json!({"map": d.map, "library": 0, "drills": 0}));
                e["drills"] = json!(e["drills"].as_u64().unwrap_or(0) + 1);
                if d.kind == "prefire" {
                    e["routes"] = json!(e["routes"].as_u64().unwrap_or(0) + 1);
                }
            }
            let (last, running) = match &g {
                Some(g) => {
                    let last = sessions::list(g, 1).first().map(sessions::summary);
                    let running = crate::sys::game_running() && crate::app_api::current_mode(g) == "practice";
                    (last, running)
                }
                None => (None, false),
            };
            Ok(json!({
                "kinds": drill::KINDS, "drills": drills.iter().map(drill_card).collect::<Vec<_>>(),
                "maps": maps.into_values().collect::<Vec<_>>(), "last": last, "running": running, "career": career_info(),
            }))
        })
        .await,
    )
}

fn drill_card(d: &Drill) -> Value {
    // (a drill from Community: its key and page, so the page can link it and Remove uninstalls it)
    let community = drill::community_key(&d.id).and_then(crate::tools::communitylib::parse_key).map(|(m, gb)| {
        let key = crate::tools::communitylib::dir_name(m, gb);
        json!({"key": key, "model": m, "id": gb, "url": crate::tools::communitylib::Installed { model: m, gb, ..Default::default() }.url()})
    });
    json!({"id": d.id, "name": d.name, "description": d.description, "kind": d.kind, "map": d.map, "builtin": d.builtin, "source": d.source,
        "author": d.author, "spots": d.bots.len(), "spawns": d.spawns.len(), "community": community, "published": !d.uid.is_empty()})
}

// ---- lineups ----------------------------------------------------------------------------

async fn api_lineups(State(st): State<Shared>, Path(map): Path<String>) -> Reply {
    if !valid_map(&map) {
        return answer(Err(crate::i18n::Msg::new("practice.badMap", "That isn't a map name.").en()));
    }
    let Some(g) = st.local_game() else { return answer(Err(no_game())) };
    answer(
        work(move || {
            let v = lineups::for_map(&g, &map);
            let mistakes = sessions::mistakes(&g, Some(&map));
            Ok(json!({"map": map, "lineups": v, "mistakes": mistakes}))
        })
        .await,
    )
}

async fn api_lineup_save(State(st): State<Shared>, headers: HeaderMap, Path(map): Path<String>, Json(req): Json<lineups::Edit>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    if !valid_map(&map) || req.op == "delete" {
        return answer(Err(crate::i18n::Msg::new("practice.badOp", "That isn't something a lineup can do.").en()));
    }
    let Some(g) = st.local_game() else { return answer(Err(no_game())) };
    answer(work(move || lineups::edit(&g, &map, &req).map(|()| json!({"ok": true}))).await)
}

#[derive(Deserialize)]
struct DeleteLineup {
    id: u32,
}

async fn api_lineup_delete(State(st): State<Shared>, headers: HeaderMap, Path(map): Path<String>, Json(req): Json<DeleteLineup>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    if !valid_map(&map) {
        return answer(Err(crate::i18n::Msg::new("practice.badMap", "That isn't a map name.").en()));
    }
    let Some(g) = st.local_game() else { return answer(Err(no_game())) };
    let e = lineups::Edit { op: "delete".into(), id: req.id, ..Default::default() };
    answer(work(move || lineups::edit(&g, &map, &e).map(|()| json!({"ok": true}))).await)
}

// ---- drills -----------------------------------------------------------------------------

async fn api_drills() -> Reply {
    answer(work(|| Ok(json!({"drills": drill::all(), "kinds": drill::KINDS, "tools": drill::TOOLS}))).await)
}

async fn api_drill(Path(id): Path<String>) -> Reply {
    answer(work(move || drill::find(&id).map(|d| json!(d)).ok_or_else(|| crate::i18n::Msg::new("practice.noDrill", "There's no drill with that id.").en())).await)
}

async fn api_drill_save(headers: HeaderMap, Json(d): Json<Drill>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    answer(work(move || drill::save(d).map(|d| json!({"ok": true, "drill": d}))).await)
}

async fn api_drill_delete(State(st): State<Shared>, headers: HeaderMap, Path(id): Path<String>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let game = st.local_game();
    // (a drill from Community goes the way it came in, its Community note too; only ever a drill:
    // tools/drillkind.rs remove)
    answer(work(move || crate::tools::drillkind::remove(game.as_deref(), &crate::tools::communitylib::lib_dir(), &id)).await)
}

/// Prefire routes for a map: the prefire drills (shipped from the era demos and books, and yours)
async fn api_routes(Path(map): Path<String>) -> Reply {
    if !valid_map(&map) {
        return answer(Err(crate::i18n::Msg::new("practice.badMap", "That isn't a map name.").en()));
    }
    answer(work(move || Ok(json!({"map": map, "routes": drill::all().into_iter().filter(|d| d.kind == "prefire" && d.map == map).collect::<Vec<_>>()}))).await)
}

async fn api_routes_save(headers: HeaderMap, Path(map): Path<String>, Json(mut d): Json<Drill>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    if !valid_map(&map) {
        return answer(Err(crate::i18n::Msg::new("practice.badMap", "That isn't a map name.").en()));
    }
    d.kind = "prefire".into();
    d.map = map;
    answer(work(move || drill::save(d).map(|d| json!({"ok": true, "drill": d}))).await)
}

// ---- starting a drill ------------------------------------------------------------------

#[derive(Deserialize, Default)]
pub(crate) struct StartReq {
    /// the drill's id
    pub drill: String,
    /// the map (needed for a drill made for any map)
    #[serde(default)]
    pub map: Option<String>,
    /// grenades: the lineup to start on
    #[serde(default)]
    pub lineup: Option<u32>,
    /// executes: the plan to run (practice_plans lists them), your side (t or ct), the sparring
    /// style the other side plays (rush, awp, slow, fakes, plain) and whether it's a dry run (the
    /// other side stands still)
    #[serde(default)]
    pub plan: Option<String>,
    #[serde(default)]
    pub side: Option<String>,
    #[serde(default)]
    pub style: Option<String>,
    #[serde(default)]
    pub dryrun: Option<bool>,
    /// retakes and prefire on any map: the site (a or b; none: both / A)
    #[serde(default)]
    pub site: Option<String>,
}

/// Writes the drill for the game (and the map's lineup library), then starts or switches the game
async fn api_start(State(st): State<Shared>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, Json(req): Json<StartReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let Some(g) = st.local_game() else { return answer(Err(no_game())) };
    let prep = {
        let g = g.clone();
        work(move || {
            let mut d = drill::find(&req.drill).ok_or_else(|| crate::i18n::Msg::new("practice.noDrill", "There's no drill with that id.").en())?;
            let map = match (&req.map, d.map.as_str()) {
                (Some(m), "*") => m.clone(),
                (Some(m), dm) if m == dm => m.clone(),
                (None, dm) if dm != "*" => dm.to_string(),
                (Some(_), _) => return Err(crate::i18n::Msg::new("practice.wrongMap", "That drill is for {{map}}.").arg("map", &d.map).en()),
                (None, _) => return Err(crate::i18n::Msg::new("practice.pickMap", "Pick a map for this drill.").en()),
            };
            if !valid_map(&map) {
                return Err(crate::i18n::Msg::new("practice.badMap", "That isn't a map name.").en());
            }
            if let Some(why) = g.cant_load(&map) {
                return Err(why.to_string());
            }
            lineups::install(&g, &map)?;
            let mut lu = lineups::library(&map);
            lu.extend(lineups::mine(&g, &map));
            // a lineup to start on goes first in the list (gm_practice starts on the first)
            if let Some(id) = req.lineup {
                if let Some(i) = lu.iter().position(|l| l.id == id) {
                    let l = lu.remove(i);
                    lu.insert(0, l);
                }
            }
            if let Some(site) = req.site.as_deref().filter(|s| matches!(*s, "a" | "b")) {
                d.site = site.into();
            }
            // any map: spots from the map itself (nav, sites, spawns, line of sight); executes:
            // the plan file from Career's playbook machinery
            let needs_map = d.map == "*" || d.kind == "execute";
            let ctx = if needs_map { mapfill::load(&g, &map) } else { None };
            if d.map == "*" {
                if let Some(c) = &ctx {
                    mapfill::fill(&mut d, c);
                }
                if matches!(d.kind.as_str(), "prefire" | "retake") && d.bots.is_empty() && d.plants.is_empty() {
                    return Err(crate::i18n::Msg::new("practice.needsNav", "This drill needs the map's bot navigation and bomb sites. Let the bots learn the map first (Maps page).").en());
                }
                d.map = map.clone();
            }
            if d.kind == "execute" {
                let c = ctx.as_ref().ok_or_else(|| crate::i18n::Msg::new("practice.needsNav", "This drill needs the map's bot navigation and bomb sites. Let the bots learn the map first (Maps page).").en())?;
                let side = req.side.clone().filter(|s| s == "t" || s == "ct").unwrap_or_else(|| if d.plan.side.is_empty() { "t".into() } else { d.plan.side.clone() });
                let plan: String = req.plan.clone().unwrap_or_else(|| d.plan.name.clone()).chars().filter(|c| !c.is_control()).take(40).collect();
                let style = req.style.clone().unwrap_or_else(|| "plain".into());
                let text = mapfill::execute_text(&g, &map, c, &plan, &side, &style);
                crate::sys::write_atomic(&g.dir.join("maps").join(format!("{map}.practice.lsp")), text.as_bytes()).map_err(|e| e.to_string())?;
                d.plan = drill::PlanPick { name: crate::tools::tactics::format::plain(&plan).replace(' ', "_"), side };
                if let Some(dr) = req.dryrun {
                    d.rules.dryrun = dr;
                }
            }
            let dir = g.data.join("practice");
            std::fs::create_dir_all(dir.join("sessions")).map_err(|e| e.to_string())?;
            crate::sys::write_atomic(&dir.join("drill.ini"), d.to_ini(&lu).as_bytes()).map_err(|e| e.to_string())?;
            Ok((map, d.kind.clone()))
        })
        .await
    };
    let (map, kind) = match prep {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    // a game in Practice on this map takes the new drill at once; on another map or mode, it
    // changes over; no game: it starts
    if crate::sys::game_running() {
        let g2 = g.clone();
        let m2 = map.clone();
        let r = work(move || {
            let mode = crate::app_api::current_mode(&g2);
            let line = if mode == "practice" && current_map(&g2).as_deref() == Some(m2.as_str()) {
                "prac_do drill".to_string()
            } else if mode == "practice" {
                format!("gm_map {m2}")
            } else {
                format!("gm_mode practice {m2}")
            };
            if line == "prac_do drill" {
                g2.rcon.send(&line).map_err(|_| crate::i18n::Msg::new("practice.notListening", "The game didn't answer. Is it still open?").en())?;
            } else {
                let mut w = line.split_whitespace();
                let cmd = w.next().unwrap_or("").to_string();
                let args: Vec<String> = w.map(str::to_string).collect();
                g2.command(&cmd, &args).map_err(|e| format!("{e:?}"))?;
            }
            Ok(json!({"ok": true, "live": true, "map": m2, "kind": kind}))
        })
        .await;
        return answer(r);
    }
    let req = crate::app_api::LaunchReq { restart: false, map: Some(map.clone()), mode: Some("practice".into()), ..Default::default() };
    let v = crate::app_api::launch(&st, on.is_some(), req, crate::app_api::StartExtra::default()).await;
    if v.get("error").is_some() {
        return answer(Err(v["error"].as_str().unwrap_or("").to_string()));
    }
    answer(Ok(json!({"ok": true, "live": false, "map": map})))
}

fn current_map(g: &crate::game::Game) -> Option<String> {
    std::fs::read_to_string(g.data.join("lastmap.txt")).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

// ---- in-game actions ---------------------------------------------------------------------

/// What the page (and agents) can do in a running practice game: gm_practice's actions
pub const ACTIONS: &[&str] = &[
    "rethrow", "back", "next", "prev", "lineup", "save", "clear", "show", "preview", "trail", "flashcheck", "noclip", "god", "reset", "skip",
    "weapon", "bots_more", "bots_less", "move", "speed", "pattern", "jump", "crouch", "look", "armor", "hs", "fight", "respawn_fast", "regen",
    "refill", "range", "oneside", "level", "light", "metronome", "challenge", "tap", "nospread", "pen", "reload", "dmg_bots", "dmg_you",
    "targets", "stop", "end",
];

#[derive(Deserialize)]
struct DoReq {
    /// one of ACTIONS
    action: String,
    /// its argument, if it takes one (a lineup id, a weapon, "n 3"...)
    #[serde(default)]
    arg: String,
}

async fn api_do(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<DoReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    if !ACTIONS.contains(&req.action.as_str()) {
        return answer(Err(crate::i18n::Msg::new("practice.badAction", "That isn't a practice action.").en()));
    }
    let arg: String = req.arg.chars().filter(|c| c.is_ascii_alphanumeric() || " _.-".contains(*c)).take(40).collect();
    let Some(g) = st.local_game() else { return answer(Err(no_game())) };
    answer(
        work(move || {
            if !crate::sys::game_running() || crate::app_api::current_mode(&g) != "practice" {
                return Err(crate::i18n::Msg::new("practice.notRunning", "Start a practice drill first.").en());
            }
            let line = format!("prac_do {} {}", req.action, arg.trim()).trim().to_string();
            let reply = g.rcon.send(&line).map_err(|_| crate::i18n::Msg::new("practice.notListening", "The game didn't answer. Is it still open?").en())?;
            let ok = reply.contains("prac_do ok");
            if !ok && reply.contains("prac_do noplayer") {
                return Err(crate::i18n::Msg::new("practice.noPlayer", "Join the game first.").en());
            }
            Ok(json!({"ok": ok, "reply": reply.lines().map(str::trim).filter(|l| !l.is_empty()).take(4).collect::<Vec<_>>()}))
        })
        .await,
    )
}

// ---- sessions and the review --------------------------------------------------------------

async fn api_sessions(State(st): State<Shared>, Query(q): Query<HashMap<String, String>>) -> Reply {
    let Some(g) = st.local_game() else { return answer(Err(no_game())) };
    let map = q.get("map").cloned().filter(|m| valid_map(m));
    answer(
        work(move || {
            let list: Vec<Value> = sessions::list(&g, 200).iter().filter(|s| map.as_deref().is_none_or(|m| s["map"].as_str() == Some(m))).take(50).map(sessions::summary).collect();
            let counted = counted();
            let list: Vec<Value> = list
                .into_iter()
                .map(|mut s| {
                    let id = s["id"].as_str().unwrap_or("").to_string();
                    s["counted"] = counted.get(&id).cloned().unwrap_or(Value::Null);
                    s
                })
                .collect();
            Ok(json!({"sessions": list, "mistakes": sessions::mistakes(&g, map.as_deref()), "trends": sessions::trends(&g), "career": career_info()}))
        })
        .await,
    )
}

async fn api_session(State(st): State<Shared>, Path(id): Path<String>) -> Reply {
    let Some(g) = st.local_game() else { return answer(Err(no_game())) };
    answer(
        work(move || {
            let s = sessions::get(&g, &id).ok_or_else(|| crate::i18n::Msg::new("practice.noSession", "There's no session with that id.").en())?;
            let mut sum = sessions::summary(&s);
            sum["counted"] = counted().get(&id).cloned().unwrap_or(Value::Null);
            Ok(json!({"summary": sum, "session": s}))
        })
        .await,
    )
}

/// Sessions already counted as an off-night (so one session counts once, whichever career)
fn counted_path() -> std::path::PathBuf {
    crate::sys::app_dir().join("practice").join("offnights.json")
}

fn counted() -> serde_json::Map<String, Value> {
    std::fs::read(counted_path()).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| v.as_object().cloned()).unwrap_or_default()
}

#[derive(Deserialize)]
struct OffnightReq {
    /// the practice session
    session: String,
    /// a co-op clan you joined as a friend (its id); none: your own Career
    #[serde(default)]
    joined: Option<String>,
}

/// A session of 10+ active minutes as a Career off-night: aim (+0.05 form) or, for grenade
/// practice, utility; at most two a week (the Career rule). Your own player in your Career, or
/// your player in a co-op clan you joined (the host's app decides, as for any friend's off-night).
async fn api_offnight(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<OffnightReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let Some(g) = st.local_game() else { return answer(Err(no_game())) };
    answer(
        work(move || {
            let s = sessions::get(&g, &req.session).ok_or_else(|| crate::i18n::Msg::new("practice.noSession", "There's no session with that id.").en())?;
            let active = s["active_secs"].as_u64().unwrap_or(0);
            if active < sessions::OFFNIGHT_ACTIVE_SECS {
                return Err(crate::i18n::Msg::new("practice.tooShort", "An off-night needs 10 minutes of active practice (this one has {{n}}).").arg("n", active / 60).en());
            }
            if counted().contains_key(&req.session) {
                return Err(crate::i18n::Msg::new("coop.offnightTwice", "That session already counted.").en());
            }
            let (kind, numbers) = sessions::offnight_numbers(&s);
            let minutes = (active / 60).min(600) as u32;
            let (career, clan) = match &req.joined {
                Some(j) => {
                    crate::career::coop::friend::act(j, "offnight", &json!({"kind": kind, "minutes": minutes, "numbers": numbers}))?;
                    (j.clone(), String::new())
                }
                None => {
                    let c = host_career().ok_or_else(|| crate::i18n::Msg::new("practice.noCareer", "There's no Career to count it in.").en())?;
                    let id = c.id.clone();
                    let clan = c.clan.name.clone();
                    let sid = req.session.clone();
                    crate::career::coop::change(&id, |c| crate::career::coop::apply_own_offnight(c, &kind, minutes, numbers.clone(), &sid))?;
                    (id, clan)
                }
            };
            let mut all = counted();
            all.insert(req.session.clone(), json!({"career": career, "kind": kind, "at": crate::sys::now() as u64}));
            let p = counted_path();
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            crate::sys::write_atomic(&p, serde_json::to_vec(&Value::Object(all)).unwrap_or_default().as_slice()).map_err(|e| e.to_string())?;
            Ok(json!({"ok": true, "kind": kind, "career": career, "clan": clan, "minutes": minutes}))
        })
        .await,
    )
}

// ---- jump throws ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct JumpReq {
    /// the key to bind (one key name: v, mouse4, kp_enter...)
    key: String,
}

/// The jump throw block's marker lines: the shared "// >>> Loner-Strike: ... (start)" format, so
/// removing Loner-Strike from the game (setup::record::without_our_blocks) takes it out too.
pub const JT_START: &str = "// >>> Loner-Strike: jump throw (start)";
pub const JT_END: &str = "// <<< Loner-Strike: jump throw (end)";
/// The markers 1.2 betas wrote (no colon, no start/end): still taken out wherever the block is.
pub const JT_LEGACY_START: &str = "// >>> Loner-Strike jump throw";
pub const JT_LEGACY_END: &str = "// <<< Loner-Strike jump throw";

/// userconfig.cfg's text with the jump throw block on `key` (empty: no block). Both marker styles
/// are taken out first; everything else, line endings included, stays as it was.
pub fn jumpthrow_text(old: &str, key: &str) -> String {
    let (text, _) = crate::playvoice::strip_block_of(old, JT_LEGACY_START, JT_LEGACY_END);
    let block: Vec<String> = if key.is_empty() {
        vec![]
    } else {
        vec!["alias +ls_jt \"+jump;-attack\"".into(), "alias -ls_jt \"-jump\"".into(), format!("bind \"{key}\" \"+ls_jt\"")]
    };
    crate::playvoice::with_block_of(&text, &block, JT_START, JT_END)
}

/// Puts the jump throw block in (or takes it out of) `dir`'s userconfig.cfg. The file is read and
/// written byte for byte (Latin-1), so a config saved in any encoding keeps its other lines; a file
/// that can't be read is an error, never taken as empty.
pub fn set_jumpthrow(dir: &std::path::Path, key: &str) -> Result<(), String> {
    let p = dir.join("userconfig.cfg");
    let old = match crate::sys::read_latin1(&p) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(crate::i18n::Msg::new("practice.couldntReadUserconfig", "Couldn't read userconfig.cfg ({{reason}}), so the jump throw key wasn't changed.").arg("reason", &e).en()),
    };
    let new = jumpthrow_text(&old, key);
    if new == old {
        return Ok(());
    }
    crate::safety::before("Practice", "Changed userconfig.cfg", &p);
    crate::sys::make_writable(&p);
    crate::sys::write_latin1_atomic(&p, &new).map_err(|e| crate::i18n::Msg::new("practice.couldntSaveJumpThrow", "Couldn't save the jump throw key in userconfig.cfg ({{reason}}).").arg("reason", &e).en())
}

/// A jump throw key in the player's own config, with their consent (the app launches this game;
/// a server plugin never binds a client's keys): `alias +ls_jt "+jump;-attack"` etc. in
/// userconfig.cfg, kept in a marked block so it can be taken out again.
async fn api_jumpthrow(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<JumpReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let key: String = req.key.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(16).collect();
    let Some(g) = st.local_game() else { return answer(Err(no_game())) };
    answer(
        work(move || {
            set_jumpthrow(&g.dir, &key)?;
            Ok(json!({"ok": true, "key": key}))
        })
        .await,
    )
}

// ---- spots placed in game (the builder) -------------------------------------------------

/// Spots the person saved in game (F3 > Build a drill here, or .place_bot / .place_spawn /
/// .place_plant): `data/gamemodes/practice/placed.ini`, one per line: `<map> bot x y z yaw pitch
/// stance team`, `<map> spawn x y z yaw team`, `<map> plant x y z site`
fn placed_path(g: &crate::game::Game) -> std::path::PathBuf {
    g.data.join("practice").join("placed.ini")
}

pub fn read_placed(text: &str, map: Option<&str>) -> Value {
    let (mut bots, mut spawns, mut plants) = (vec![], vec![], vec![]);
    for l in text.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        if w.len() < 6 || map.is_some_and(|m| m != w[0]) {
            continue;
        }
        let f = |i: usize| w.get(i).and_then(|x| x.parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(0.0);
        match w[1] {
            "bot" => bots.push(json!({"map": w[0], "x": f(2), "y": f(3), "z": f(4), "yaw": f(5), "pitch": f(6), "stance": w.get(7).copied().unwrap_or("stand"), "team": w.get(8).copied().unwrap_or("ct")})),
            "spawn" => spawns.push(json!({"map": w[0], "x": f(2), "y": f(3), "z": f(4), "yaw": f(5), "team": w.get(6).copied().unwrap_or("t")})),
            "plant" => plants.push(json!({"map": w[0], "x": f(2), "y": f(3), "z": f(4), "site": w.get(5).copied().unwrap_or("a")})),
            _ => {}
        }
    }
    json!({"bots": bots, "spawns": spawns, "plants": plants})
}

async fn api_placed(State(st): State<Shared>, Query(q): Query<HashMap<String, String>>) -> Reply {
    let Some(g) = st.local_game() else { return answer(Err(no_game())) };
    let map = q.get("map").cloned().filter(|m| valid_map(m));
    answer(work(move || Ok(read_placed(&std::fs::read_to_string(placed_path(&g)).unwrap_or_default(), map.as_deref()))).await)
}

async fn api_placed_clear(State(st): State<Shared>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let Some(g) = st.local_game() else { return answer(Err(no_game())) };
    answer(
        work(move || {
            let p = placed_path(&g);
            if p.is_file() {
                std::fs::remove_file(p).map_err(|e| e.to_string())?;
            }
            Ok(json!({"ok": true}))
        })
        .await,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placed_spots_read_by_map() {
        let t = "de_dust2 bot 1.0 2.0 3.0 90.0 -5.0 duck ct\nde_dust2 spawn 4 5 6 180 t\nde_inferno plant 7 8 9 b\njunk\n";
        let v = read_placed(t, Some("de_dust2"));
        assert_eq!(v["bots"][0]["stance"], "duck");
        assert_eq!(v["bots"][0]["yaw"], 90.0);
        assert_eq!(v["spawns"].as_array().unwrap().len(), 1);
        assert!(v["plants"].as_array().unwrap().is_empty());
        assert_eq!(read_placed(t, None)["plants"][0]["site"], "b");
    }

    #[test]
    fn jumpthrow_keeps_the_players_lines_and_replaces_both_marker_styles() {
        let old = "bind \"x\" \"say hi\"\r\n// >>> Loner-Strike jump throw\r\nbind \"v\" \"+ls_jt\"\r\n// <<< Loner-Strike jump throw\r\nname \"J\u{f6}rg\"\r\n";
        let new = jumpthrow_text(old, "mouse4");
        assert_eq!(new, "bind \"x\" \"say hi\"\r\nname \"J\u{f6}rg\"\r\n// >>> Loner-Strike: jump throw (start)\r\nalias +ls_jt \"+jump;-attack\"\r\nalias -ls_jt \"-jump\"\r\nbind \"mouse4\" \"+ls_jt\"\r\n// <<< Loner-Strike: jump throw (end)\r\n");
        // set again: one block, on the new key
        let again = jumpthrow_text(&new, "v");
        assert_eq!(again.matches("(start)").count(), 1);
        assert!(again.contains("bind \"v\" \"+ls_jt\"") && !again.contains("mouse4"));
        // cleared: only the player's lines
        assert_eq!(jumpthrow_text(&again, ""), "bind \"x\" \"say hi\"\r\nname \"J\u{f6}rg\"\r\n");
    }

    #[test]
    fn jumpthrow_keeps_a_config_that_isnt_utf8_byte_for_byte() {
        let dir = std::env::temp_dir().join(format!("ls-jt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("userconfig.cfg");
        // an older Windows editor's Latin-1 "J\xf6rg" and "Ol\xe1": not valid UTF-8
        let mine: &[u8] = b"name \"J\xf6rg\"\nbind \"k\" \"say Ol\xe1\"\nsensitivity 2.5\n";
        std::fs::write(&p, mine).unwrap();
        set_jumpthrow(&dir, "v").unwrap();
        let after = std::fs::read(&p).unwrap();
        assert!(after.starts_with(mine), "the player's lines must stay byte for byte");
        assert!(String::from_utf8_lossy(&after[mine.len()..]).contains("bind \"v\" \"+ls_jt\""));
        set_jumpthrow(&dir, "").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), mine);
        // a folder where the file should be can't be read: an error, nothing written
        let d2 = dir.join("sub");
        std::fs::create_dir_all(d2.join("userconfig.cfg")).unwrap();
        assert!(set_jumpthrow(&d2, "v").is_err());
        assert!(d2.join("userconfig.cfg").is_dir());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// The plans an execute drill can run on a map (your Tactics plans; a side with none: the plain
/// era book) and the sparring styles
async fn api_plans(State(st): State<Shared>, Path(map): Path<String>) -> Reply {
    if !valid_map(&map) {
        return answer(Err(crate::i18n::Msg::new("practice.badMap", "That isn't a map name.").en()));
    }
    let Some(g) = st.local_game() else { return answer(Err(no_game())) };
    answer(
        work(move || {
            let c = mapfill::load(&g, &map).ok_or_else(|| crate::i18n::Msg::new("practice.needsNav", "This drill needs the map's bot navigation and bomb sites. Let the bots learn the map first (Maps page).").en())?;
            Ok(mapfill::plan_names(&g, &map, &c))
        })
        .await,
    )
}
