//! What bots remember about you (2.0.0, memory step 1: BEYOND-CAREER.md section 2; docs/bot-people.md,
//! "Moments and nicknames"). gm_people keeps up to 3 moments and a nickname per bot and person in
//! its vault, and writes what the bots remember about you (the person playing in the app's game)
//! to `memories.txt` in the local game's plugin data folder. Clearing writes `memory_forget.txt`
//! there ("all|<unix>" or "bot|<name>|<unix>"), which gm_people applies at the next map start (and
//! before it writes memories.txt again), and takes those lines out of memories.txt at once.
//! The switch is the game setting `gm_memory` (Bots > Bots remember you, on by default).
//!
//! Routes (app window; MCP: reading is reading, clearing asks):
//! - `GET /api/botmemory`: `{ok, game, you, bots: [{bot, nickname, moments: [{kind, good, map,
//!   first, last, strength, detail, until, text}]}]}` (faded moments left out)
//! - `POST /api/botmemory/clear` `{bot?}`: one bot's memories of you, or (no bot) everything.

use crate::server::Shared;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const MEMORIES_FILE: &str = "memories.txt";
pub const FORGET_FILE: &str = "memory_forget.txt";
static LOCK: Mutex<()> = Mutex::new(());

/// Kinds as gm_people names them, good ones first (tk, knifed and rude are bad: they fade faster)
pub const KINDS: &[&str] = &["clutch", "trade", "knife", "tk", "knifed", "rude"];

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct Moment {
    pub kind: String,
    pub good: bool,
    pub map: String,
    /// unix seconds: when it first happened (the story), when it last happened (it fades from then)
    pub first: i64,
    pub last: i64,
    pub strength: u8,
    /// a clutch's 1vN
    pub detail: u32,
    /// unix seconds it fades at
    pub until: i64,
    /// in plain words, as the bot would remember it ("you clutched a 1v3 with Nap on inferno")
    pub text: String,
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct BotMemory {
    pub bot: String,
    pub nickname: String,
    pub moments: Vec<Moment>,
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct Memories {
    /// how gm_people knows you (a Steam ID, or h:<name> without one)
    pub you: String,
    pub bots: Vec<BotMemory>,
}

fn short_map(map: &str) -> &str {
    map.split_once('_').map(|(_, m)| m).unwrap_or(map)
}

/// A moment in plain words, from your side
pub fn moment_text(bot: &str, m: &Moment) -> String {
    let map = short_map(&m.map);
    match m.kind.as_str() {
        "clutch" => format!("you clutched a 1v{} with {bot} on your side on {map}", m.detail.max(2)),
        "trade" => format!("you traded {bot}'s death on {map}"),
        "knife" => format!("{bot} knifed you on {map}"),
        "tk" => format!("you teamkilled {bot} on {map}"),
        "knifed" => format!("you knifed {bot} on {map}"),
        _ => format!("{bot} remembers you being rude on {map}"),
    }
}

/// memories.txt as gm_people writes it; moments faded by `now` are left out, and bots with
/// nothing left too
pub fn parse(text: &str, now: i64) -> Memories {
    let mut out = Memories::default();
    let mut in_bots = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if let Some(y) = line.strip_prefix("you=") {
            out.you = y.to_string();
            continue;
        }
        if line == "[bots]" {
            in_bots = true;
            continue;
        }
        if !in_bots {
            continue;
        }
        let mut f = line.splitn(3, '|');
        let (Some(bot), nick, list) = (f.next(), f.next().unwrap_or(""), f.next().unwrap_or("")) else { continue };
        if bot.is_empty() {
            continue;
        }
        let mut b = BotMemory { bot: bot.to_string(), nickname: nick.to_string(), moments: vec![] };
        for m in list.split(',').filter(|m| !m.is_empty()) {
            let p: Vec<&str> = m.split(':').collect();
            if p.len() != 7 || !KINDS.contains(&p[0]) {
                continue;
            }
            let num = |s: &str| s.parse::<i64>().unwrap_or(0);
            let mut mo = Moment {
                kind: p[0].into(),
                good: KINDS.iter().position(|k| *k == p[0]).unwrap_or(9) < 3,
                map: p[1].into(),
                first: num(p[2]),
                last: num(p[3]),
                strength: num(p[4]).clamp(1, 5) as u8,
                detail: num(p[5]).max(0) as u32,
                until: num(p[6]),
                text: String::new(),
            };
            if mo.until <= now {
                continue;
            }
            mo.text = moment_text(bot, &mo);
            b.moments.push(mo);
        }
        if !b.moments.is_empty() || !b.nickname.is_empty() {
            out.bots.push(b);
        }
    }
    out
}

/// memories.txt without the lines being forgotten (`bot` None: every bot's)
pub fn without(text: &str, bot: Option<&str>) -> String {
    let mut out = String::new();
    let mut in_bots = false;
    for line in text.lines() {
        let t = line.trim();
        if t == "[bots]" {
            in_bots = true;
        } else if in_bots && !t.is_empty() && !t.starts_with(';') {
            let name = t.split('|').next().unwrap_or("");
            if bot.map_or(true, |b| b.eq_ignore_ascii_case(name)) {
                continue;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// A line for memory_forget.txt (names never hold `|`: gm_people writes them with `/`)
pub fn forget_line(bot: Option<&str>, now: i64) -> Result<String, String> {
    match bot {
        None => Ok(format!("all|{now}\n")),
        Some(b) => {
            let b = b.trim();
            if b.is_empty() || b.len() > 40 || b.contains(['|', '\n', '\r']) {
                return Err(crate::i18n::Msg::new("botmemory.badName", "That isn't a bot's name.").en());
            }
            Ok(format!("bot|{b}|{now}\n"))
        }
    }
}

/// Clears in the data folder: memory_forget.txt for gm_people, memories.txt at once
pub fn clear(data: &Path, bot: Option<&str>, now: i64) -> Result<(), String> {
    let line = forget_line(bot, now)?;
    std::fs::create_dir_all(data).map_err(|e| e.to_string())?;
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(data.join(FORGET_FILE)).map_err(|e| e.to_string())?;
    f.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
    let mem = data.join(MEMORIES_FILE);
    if let Ok(text) = std::fs::read_to_string(&mem) {
        std::fs::write(&mem, without(&text, bot)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

type Reply = (StatusCode, Json<Value>);

fn data_dir(st: &Shared) -> Option<PathBuf> {
    st.local_game().filter(|g| g.remote.is_none() && !g.dedicated).map(|g| g.dir.join(crate::botfriends::DATA_DIR))
}

async fn api_list(State(st): State<Shared>) -> Reply {
    let data = data_dir(&st);
    let v = tokio::task::spawn_blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mem = data.as_ref().and_then(|d| std::fs::read_to_string(d.join(MEMORIES_FILE)).ok()).map(|t| parse(&t, now())).unwrap_or_default();
        json!({"ok": true, "game": data.is_some(), "you": mem.you, "bots": mem.bots})
    })
    .await
    .unwrap_or_else(|_| json!({"ok": false, "error": "failed"}));
    (StatusCode::OK, Json(v))
}

#[derive(Deserialize, Default)]
struct ClearReq {
    /// one bot's memories of you; none: everything every bot remembers
    #[serde(default)]
    bot: Option<String>,
}

async fn api_clear(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<ClearReq>) -> Reply {
    if !crate::panel_api::from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(data) = data_dir(&st) else {
        return (StatusCode::OK, Json(json!({"ok": false, "error": crate::i18n::Msg::new("botmemory.noGame", "Set up your game first: bots' memories live in it.").en()})));
    };
    let v = tokio::task::spawn_blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        match clear(&data, req.bot.as_deref().filter(|b| !b.trim().is_empty()), now()) {
            Ok(()) => json!({"ok": true}),
            Err(e) => json!({"ok": false, "error": e}),
        }
    })
    .await
    .unwrap_or_else(|_| json!({"ok": false, "error": "failed"}));
    (StatusCode::OK, Json(v))
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/botmemory", get(api_list)).route("/api/botmemory/clear", post(api_clear))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "; Written by Loner-Strike (gm_people): what bots remember about you. The app reads it; don't edit.\n\
you=STEAM_0:1:42\n[bots]\n; bot|nickname|kind:map:first:last:strength:detail:until,...\n\
Nap|clutch god|clutch:de_inferno:1000:2000:2:3:9000,tk:de_dust2:1500:1500:2:0:1600\n\
Mira||rude:cs_office:100:100:1:0:500\n\
Kat|dave|\n";

    #[test]
    fn reads_what_gm_people_writes() {
        let m = parse(FILE, 1700);
        assert_eq!(m.you, "STEAM_0:1:42");
        assert_eq!(m.bots.len(), 2, "{m:?}"); // (Mira's only moment has faded)
        let nap = &m.bots[0];
        assert_eq!((nap.bot.as_str(), nap.nickname.as_str()), ("Nap", "clutch god"));
        assert_eq!(nap.moments.len(), 1); // (the tk faded at 1600)
        let c = &nap.moments[0];
        assert!(c.good && c.kind == "clutch" && c.detail == 3 && c.strength == 2 && c.until == 9000 && c.first == 1000);
        assert_eq!(c.text, "you clutched a 1v3 with Nap on your side on inferno");
        // (a bot with only a nickname stays)
        assert_eq!(m.bots[1].bot, "Kat");
        assert!(m.bots[1].moments.is_empty());
        // earlier, the tk is there too, and it's a bad one
        let early = parse(FILE, 1550);
        let tk = early.bots[0].moments.iter().find(|m| m.kind == "tk").unwrap();
        assert!(!tk.good);
        assert_eq!(tk.text, "you teamkilled Nap on dust2");
        // junk is skipped, nothing panics
        assert!(parse("[bots]\n|x|\nA|b|zzz:1:2,clutch:a\n", 0).bots.iter().all(|b| b.moments.is_empty()));
    }

    #[test]
    fn clearing_writes_the_forget_file_and_takes_lines_out() {
        let dir = std::env::temp_dir().join(format!("ls-botmemory-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(MEMORIES_FILE), FILE).unwrap();
        clear(&dir, Some("nap"), 5000).unwrap();
        let left = parse(&std::fs::read_to_string(dir.join(MEMORIES_FILE)).unwrap(), 0);
        assert!(left.bots.iter().all(|b| b.bot != "Nap"));
        assert_eq!(left.you, "STEAM_0:1:42");
        clear(&dir, None, 6000).unwrap();
        assert!(parse(&std::fs::read_to_string(dir.join(MEMORIES_FILE)).unwrap(), 0).bots.is_empty());
        assert_eq!(std::fs::read_to_string(dir.join(FORGET_FILE)).unwrap(), "bot|nap|5000\nall|6000\n");
        // (a name that could break the file is refused)
        assert!(clear(&dir, Some("a|b"), 1).is_err());
        assert!(forget_line(Some(""), 1).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
