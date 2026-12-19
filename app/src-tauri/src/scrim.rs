//! Match mode ("Match (5v5)", gm_scrim.amxx): scrims and pick-up games.
//!
//! - Settings (round limit, overtime, knife round, bots, players, pauses) live in
//!   <data>/scrim.json; <data>/scrim.cfg is what the plugin runs, on every map and on
//!   gm_scrimreload.
//! - Live state: gm_scrimstatus makes the plugin write <data>/scrim_status.json.
//! - Past matches: the plugin adds one JSON object per line to <data>/matches.json.
//!
//! Only fixed commands are sent to the game: the reload, the status and the
//! gm_scrim actions in ACTIONS.

use crate::game::Game;
use crate::panel_api::from_panel;
use crate::rcon::latin1;
use crate::server::Shared;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Mutex;

pub const MODE: &str = "match";
const RELOAD: &str = "gm_scrimreload";
const STATUS: &str = "gm_scrimstatus";
const STATUS_DONE: &str = "Scrim status written";
/// The app's buttons: each becomes "gm_scrim <action>".
const ACTIONS: &[&str] = &["start", "restart", "warmup", "pause", "unpause", "timeout"];
const MAX_ROUNDS: &[u32] = &[24, 30];
const OT_MONEY: &[u32] = &[10000, 16000];
const OT_HALF: &[u32] = &[3, 5];
const MAX_MATCHES: usize = 50;
static LOCK: Mutex<()> = Mutex::new(());

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// 30 (MR15) or 24 (MR12)
    pub max_rounds: u32,
    /// MR3 overtime on a tie
    pub overtime: bool,
    /// a knife round picks the sides
    pub knife: bool,
    /// bots play, as the game's own bot settings say (false: people only)
    pub bots: bool,
    /// players needed (ready) to start, both teams together
    pub players: u32,
    /// tactical pauses per team per match
    pub pauses: u32,
    /// seconds before anyone can end a tactical pause
    pub pause_seconds: u32,
    /// overtime: each block's start money ($10000 or $16000)
    pub ot_money: u32,
    /// overtime: rounds a half (MR3 or MR5)
    pub ot_half: u32,
    /// bot teams save, force-buy and buy together like a real team (false: they always buy)
    pub bot_eco: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { max_rounds: 30, overtime: true, knife: true, bots: true, players: 10, pauses: 2, pause_seconds: 60, ot_money: 10000, ot_half: 3, bot_eco: true }
    }
}

/// Settings brought into range.
pub fn tidy(mut s: Settings) -> Settings {
    if !MAX_ROUNDS.contains(&s.max_rounds) {
        s.max_rounds = 30;
    }
    s.players = s.players.clamp(2, 32);
    s.pauses = s.pauses.min(5);
    s.pause_seconds = s.pause_seconds.clamp(15, 300);
    if !OT_MONEY.contains(&s.ot_money) {
        s.ot_money = 10000;
    }
    if !OT_HALF.contains(&s.ot_half) {
        s.ot_half = 3;
    }
    s
}

/// scrim.cfg, run by gm_scrim.amxx.
pub fn cfg(s: &Settings) -> String {
    let b = |v: bool| if v { 1 } else { 0 };
    [
        "// Written by Loner-Strike's Match page. Change it there.".to_string(),
        format!("gm_scrim_maxrounds {}", s.max_rounds),
        format!("gm_scrim_overtime {}", b(s.overtime)),
        format!("gm_scrim_knife {}", b(s.knife)),
        format!("gm_scrim_bots {}", b(s.bots)),
        format!("gm_scrim_players {}", s.players),
        format!("gm_scrim_pauses {}", s.pauses),
        format!("gm_scrim_pausetime {}", s.pause_seconds),
        format!("gm_scrim_ot_money {}", s.ot_money),
        format!("gm_scrim_ot_half {}", s.ot_half),
        format!("gm_scrim_boteco {}", b(s.bot_eco)),
        String::new(),
    ]
    .join("\r\n")
}

fn load(data: &Path) -> Settings {
    std::fs::read_to_string(data.join("scrim.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).map(tidy).unwrap_or_default()
}

fn save(data: &Path, s: &Settings) -> Result<(), String> {
    std::fs::create_dir_all(data).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    std::fs::write(data.join("scrim.json"), text).map_err(|e| crate::i18n::Msg::new("community.couldntSaveTheSettings", "Couldn't save the settings ({{reason}}).").arg("reason", &e).en())?;
    std::fs::write(data.join("scrim.cfg"), cfg(s)).map_err(|e| crate::i18n::Msg::new("scrim.couldntWriteScrimCfg", "Couldn't write scrim.cfg ({{reason}}).").arg("reason", &e).en())
}

/// matches.json: one match per line, newest first. Lines that aren't a match are skipped.
pub fn parse_matches(text: &str) -> Vec<Value> {
    let mut out: Vec<Value> = text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok())
        .filter(|v| v["map"].is_string() && v["teams"].as_array().is_some_and(|t| t.len() == 2))
        .collect();
    out.reverse();
    out.truncate(MAX_MATCHES);
    out
}

/// The game writes names as the players typed them: UTF-8 mostly, older clients Latin-1.
pub fn decode(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap_or_else(|e| latin1(e.as_bytes()))
}

/// Past matches, from the machine for a server on another one (the plugin adds them there).
fn matches(g: &Game) -> Vec<Value> {
    let bytes = match &g.remote {
        Some(_) => crate::remote::game_file(g, &format!("{DATA}/matches.json")).ok().flatten(),
        None => std::fs::read(g.data.join("matches.json")).ok(),
    };
    parse_matches(&decode(bytes.unwrap_or_default()))
}

/// Where the plugin keeps its files, relative to the game folder.
const DATA: &str = "addons/amxmodx/data/gamemodes";

fn current_mode(g: &Game) -> String {
    crate::extras::current_mode(g)
}

/// The plugin's live state, when the game is running this mode and answers.
fn live(g: &Game, mode: &str) -> Value {
    if mode != MODE {
        return Value::Null;
    }
    // on another machine the file it writes comes back in the same SSH command
    let file = g.remote.as_ref().map(|(_, dir)| format!("{dir}/{DATA}/scrim_status.json"));
    let sent = match &file {
        Some(f) => g.rcon.send_then_cat(STATUS, f, STATUS_MARK),
        None => g.rcon.send(STATUS).map(|r| (r, None)),
    };
    match sent {
        Ok((reply, file)) if reply.contains(STATUS_DONE) => {
            let bytes = file.unwrap_or_else(|| std::fs::read(g.data.join("scrim_status.json")).unwrap_or_default());
            serde_json::from_str(decode(bytes).trim()).unwrap_or(Value::Null)
        }
        _ => Value::Null,
    }
}

/// Splits the reply from the status file sent after it (a server on another machine).
const STATUS_MARK: &str = "\n@@LS-SCRIM-FILE@@\n";

fn mode_installed(g: &Game) -> bool {
    crate::extras::parse_modes(&crate::sys::read_game_text(&g.dir.join("addons/amxmodx/configs/gamemodes/modes.ini")).unwrap_or_default())
        .iter()
        .any(|(id, _)| id == MODE)
}

fn listing(g: &Game) -> Value {
    let mode = current_mode(g);
    json!({
        "settings": load(&g.data),
        "status": live(g, &mode),
        "matches": matches(g),
        "current_mode": mode,
        "installed": mode_installed(g),
        "plugin": g.dir.join("addons/amxmodx/plugins/gm_scrim.amxx").exists(),
    })
}

// ---- API ------------------------------------------------------------------------------

type Reply = (StatusCode, Json<Value>);

fn bad(msg: impl Into<String>) -> Reply {
    (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": msg.into()})))
}

fn forbidden() -> Reply {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

fn answer(r: Option<Result<Value, String>>) -> Reply {
    match r {
        None => (StatusCode::SERVICE_UNAVAILABLE, Json(json!({"ok": false, "error": crate::i18n::Msg::new("admins.noGameFound", "No game found.").en()}))),
        Some(Ok(v)) => (StatusCode::OK, Json(v)),
        Some(Err(e)) => bad(e),
    }
}

async fn with_game<T: Send + 'static>(st: &Shared, f: impl FnOnce(&Game) -> T + Send + 'static) -> Option<T> {
    let g = st.game()?;
    tokio::task::spawn_blocking(move || f(&g)).await.ok()
}

async fn api_get(State(st): State<Shared>) -> Reply {
    answer(with_game(&st, |g| Ok(listing(g))).await)
}

async fn api_settings(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<Settings>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let s = tidy(req);
    answer(
        with_game(&st, move |g| {
            let _l = LOCK.lock().unwrap();
            save(&g.data, &s)?;
            let _ = g.rcon.send(RELOAD);
            Ok(listing(g))
        })
        .await,
    )
}

#[derive(Deserialize)]
pub(crate) struct ActionReq {
    pub(crate) action: String,
}

/// The fixed command for an app button, if it is one.
pub fn action_command(action: &str) -> Option<String> {
    ACTIONS.contains(&action).then(|| format!("gm_scrim {action}"))
}

pub(crate) async fn api_action(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<ActionReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let Some(line) = action_command(req.action.trim()) else { return bad(crate::i18n::Msg::new("community.unknownAction", "Unknown action.").en()) };
    answer(
        with_game(&st, move |g| {
            if current_mode(g) != MODE {
                return Err(crate::i18n::Msg::new("scrim.switchToMatchModeFirst", "Switch to Match mode first.").en());
            }
            // (the game only takes a timeout in a live match: said here, or the overlay would say it was called)
            if line == "gm_scrim timeout" && !live_now(&g.data) {
                return Err(crate::i18n::Msg::new("scrim.pausesOnlyLive", "Timeouts are for a live match: this one isn't live (warmup, or it's over).").en());
            }
            g.rcon.send(&line).map_err(|_| crate::i18n::Msg::new("scrim.gameIsntRunningDidnt", "The game isn't running, or didn't answer.").en())?;
            Ok(listing(g))
        })
        .await,
    )
}

/// Whether the match the game plays now is live: the newer of gm_scrim's status (a match) and its Career night feed
/// (career_live.json) says so. Neither there: yes (nothing to go by, the game answers for itself).
fn live_now(data: &std::path::Path) -> bool {
    let newest = ["scrim_status.json", crate::career::night::LIVE_FILE]
        .iter()
        .filter_map(|f| {
            let p = data.join(f);
            let t = std::fs::metadata(&p).and_then(|m| m.modified()).ok()?;
            Some((t, p))
        })
        .max_by_key(|(t, _)| *t);
    let Some((_, p)) = newest else { return true };
    let phase = std::fs::read_to_string(&p).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()).and_then(|v| v["phase"].as_str().map(String::from));
    phase.is_none_or(|ph| ph == "live")
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/scrim", get(api_get))
        .route("/api/scrim/settings", post(api_settings))
        .route("/api/scrim/action", post(api_action))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrim_settings_are_tidied() {
        let t = tidy(Settings { max_rounds: 17, players: 0, pauses: 99, pause_seconds: 1, ..Settings::default() });
        assert_eq!((t.max_rounds, t.players, t.pauses, t.pause_seconds), (30, 2, 5, 15));
        let t = tidy(Settings { max_rounds: 24, players: 64, pause_seconds: 9999, ..Settings::default() });
        assert_eq!((t.max_rounds, t.players, t.pause_seconds), (24, 32, 300));
        let t = tidy(Settings { ot_money: 5000, ot_half: 4, ..Settings::default() });
        assert_eq!((t.ot_money, t.ot_half), (10000, 3), "overtime as classic matches play it unless a choice is picked");
        assert_eq!(tidy(Settings::default()), Settings::default());
        // missing fields take the defaults
        let s: Settings = serde_json::from_str(r#"{"max_rounds": 24}"#).unwrap();
        assert_eq!(s, Settings { max_rounds: 24, ..Settings::default() });
        assert!(Settings::default().bots, "bots play by default, as the game's own bot settings say");
    }

    #[test]
    fn scrim_cfg_file() {
        let s = Settings { max_rounds: 24, overtime: false, knife: true, bots: true, players: 4, pauses: 1, pause_seconds: 30, ot_money: 16000, ot_half: 5, bot_eco: false };
        let c = cfg(&s);
        for line in ["gm_scrim_maxrounds 24", "gm_scrim_overtime 0", "gm_scrim_knife 1", "gm_scrim_bots 1", "gm_scrim_players 4", "gm_scrim_pauses 1", "gm_scrim_pausetime 30", "gm_scrim_ot_money 16000", "gm_scrim_ot_half 5", "gm_scrim_boteco 0"] {
            assert!(c.contains(&format!("{line}\r\n")), "{line}");
        }
        let dir = std::env::temp_dir().join(format!("ls-scrim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        save(&dir, &s).unwrap();
        assert_eq!(load(&dir), s);
        assert!(dir.join("scrim.cfg").is_file());
        std::fs::write(dir.join("scrim.json"), "not json").unwrap();
        assert_eq!(load(&dir), Settings::default(), "a damaged file gives the defaults");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scrim_actions_are_fixed() {
        assert_eq!(action_command("pause").as_deref(), Some("gm_scrim pause"));
        assert_eq!(action_command("start").as_deref(), Some("gm_scrim start"));
        assert_eq!(action_command("timeout").as_deref(), Some("gm_scrim timeout"), "the overlay's Timeout");
    }

    #[test]
    fn a_timeout_only_in_a_live_match() {
        let d = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "scrimlive-").unwrap();
        assert!(live_now(&d), "nothing to go by");
        std::fs::write(d.join(crate::career::night::LIVE_FILE), r#"{"phase":"live","round":4}"#).unwrap();
        assert!(live_now(&d));
        std::fs::write(d.join(crate::career::night::LIVE_FILE), r#"{"phase":"over","round":12}"#).unwrap();
        assert!(!live_now(&d), "a Career night that's over");
        std::thread::sleep(std::time::Duration::from_millis(1100));
        std::fs::write(d.join("scrim_status.json"), r#"{"phase":"warmup"}"#).unwrap();
        assert!(!live_now(&d), "a match in warmup, newer than the night's feed");
        let _ = std::fs::remove_dir_all(d);
        for bad in ["", "quit", "start; quit", "pause\nquit", "START"] {
            assert!(action_command(bad).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn scrim_match_history() {
        let line = |map: &str, a: u32, b: u32| {
            format!(
                r#"{{"date":"2026-11-06 21:04","ts":1,"map":"{map}","maxrounds":30,"rounds":{},"overtime":0,"winner":{},"teams":[{{"name":"Team amy","score":{a},"players":["amy","Bob \"B\""]}},{{"name":"Team 2","score":{b},"players":[]}}]}}"#,
                a + b,
                if a > b { 1 } else if b > a { 2 } else { 0 }
            )
        };
        let text = format!("{}\r\n\r\ngarbage\n{{\"map\":\"x\"}}\n{}\n", line("de_dust2", 16, 12), line("de_inferno", 15, 15));
        let m = parse_matches(&text);
        assert_eq!(m.len(), 2, "broken and partial lines are skipped");
        assert_eq!(m[0]["map"], "de_inferno", "newest first");
        assert_eq!(m[1]["teams"][0]["players"][1], "Bob \"B\"");
        assert_eq!(m[1]["winner"], 1);
        let many: String = (0..80).map(|i| line(&format!("de_{i}"), 16, 3) + "\n").collect();
        let m = parse_matches(&many);
        assert_eq!(m.len(), MAX_MATCHES);
        assert_eq!(m[0]["map"], "de_79");
        // names in UTF-8 or Latin-1 both read
        let utf = line("de_nuke", 16, 0).replace("amy", "am\u{e9}");
        assert_eq!(parse_matches(&decode(utf.clone().into_bytes()))[0]["teams"][0]["players"][0], "am\u{e9}");
        let lat: Vec<u8> = utf.chars().map(|c| c as u32 as u8).collect();
        assert_eq!(parse_matches(&decode(lat))[0]["teams"][0]["players"][0], "am\u{e9}");
    }
}
