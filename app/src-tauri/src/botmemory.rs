//! What bots remember about you (2.0.0, memory: BEYOND-CAREER.md section 2; docs/bot-people.md,
//! "Moments and nicknames"). gm_people keeps up to 3 moments and a nickname per bot and person in
//! its vault, next to its numbers (how it feels about you, days together, kills each way), and
//! writes what the bots remember about you (the person playing in the app's game) to
//! `memories.txt` in the local game's plugin data folder. Forgetting writes `memory_forget.txt`
//! there ("all|<unix>", "bot|<name>|<unix>", or one moment: "moment|<bot>|<kind>|<first>|<unix>"),
//! which gm_people applies at once when the game is running (gm_memory_forget), else at the next
//! map start, and takes those lines out of memories.txt at once.
//! The switch is the game setting `gm_memory` (on by default, public servers included): your own
//! game's for Play, and each hosted server's own. A server's bots remember its players by Steam ID;
//! its host can clear that here too.
//!
//! The page: Bots › Memory (views/botmemory: a compact list, a row opens a bot's memories); a hosted
//! server's switch and clear are in its AI & voice tab (ServerMemory.tsx), and Bot people shows a
//! bot friend's or regular's memories of you. Routes (app window; MCP: reading is reading, the
//! switch is a change, forgetting asks and says what it forgets):
//! - `GET /api/botmemory`: `{ok, game, on, you, bots: [{bot, nickname, numbers, moments: [{kind,
//!   good, map, first, last, strength, detail, until, text}]}], servers: [{id, name, remote, on}]}`
//!   (faded moments left out)
//! - `POST /api/botmemory/forget` `{bot, kind, first}`: one moment.
//! - `POST /api/botmemory/clear` `{bot?, server?}`: one bot's memories of you, or (no bot)
//!   everything; with `server`, on that hosted server (every player there).
//! - `POST /api/botmemory/switch` `{on, server?}`: memory on or off, live when the game runs.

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

/// Kinds as gm_people names them, good ones first (tk, knifed, rude and broke are bad: they fade
/// faster). kept / broke: a drop you promised the bot in Play, given or not.
pub const KINDS: &[&str] = &["clutch", "trade", "knife", "kept", "tk", "knifed", "rude", "broke"];
/// How many of KINDS are good ones
const GOOD: usize = 4;

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct Moment {
    pub kind: String,
    pub good: bool,
    pub map: String,
    /// unix seconds: when it first happened (the story, and with the kind what a delete names),
    /// when it last happened (it fades from then)
    pub first: i64,
    pub last: i64,
    pub strength: u8,
    /// a clutch's 1vN; a promise's what (1: a drop)
    pub detail: u32,
    /// unix seconds it fades at
    pub until: i64,
    /// in plain words, as the bot would remember it ("you clutched a 1v3 with Sable on inferno")
    pub text: String,
}

/// gm_people's numbers for this bot and you
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct Numbers {
    /// how it feels about you, in tenths: -50 (can't stand you) to 50 (likes you a lot)
    pub feeling: i32,
    /// days you've played together (10 minutes or more on a day)
    pub days: u32,
    pub killed_you: u32,
    pub you_killed: u32,
    /// unix seconds of the day it last played with you (0: not yet a whole day)
    pub last_seen: i64,
    /// in plain words
    pub text: String,
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct BotMemory {
    pub bot: String,
    pub nickname: String,
    pub numbers: Option<Numbers>,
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

/// A promise's what in words (a kept / broke moment's detail)
fn promised(detail: u32) -> &'static str {
    if detail == 1 { "a drop" } else { "something" }
}

/// A moment in plain words, from your side
pub fn moment_text(bot: &str, m: &Moment) -> String {
    let map = short_map(&m.map);
    match m.kind.as_str() {
        "clutch" => format!("you clutched a 1v{} with {bot} on your side on {map}", m.detail.max(2)),
        "trade" => format!("you traded {bot}'s death on {map}"),
        "knife" => format!("{bot} knifed you on {map}"),
        "kept" => format!("you promised {bot} {} on {map} and kept your word", promised(m.detail)),
        "tk" => format!("you teamkilled {bot} on {map}"),
        "knifed" => format!("you knifed {bot} on {map}"),
        "broke" => format!("you promised {bot} {} on {map} and didn't come through", promised(m.detail)),
        _ => format!("{bot} remembers you being rude on {map}"),
    }
}

/// The numbers in plain words ("likes you, 5 days together, killed you 3 times, you killed it 7 times")
pub fn numbers_text(bot: &str, n: &Numbers) -> String {
    let feel = match n.feeling {
        30.. => "really likes you",
        10..=29 => "likes you",
        -9..=9 => "feels neutral about you",
        -29..=-10 => "doesn't like you much",
        _ => "can't stand you",
    };
    let days = match n.days {
        0 => "not a whole day together yet".to_string(),
        1 => "1 day together".to_string(),
        d => format!("{d} days together"),
    };
    format!("{bot} {feel}; {days}; killed you {} times, you killed {bot} {} times", n.killed_you, n.you_killed)
}

/// `feeling:days:killed_you:you_killed:last_day` (last_day: days since 1970)
fn parse_numbers(bot: &str, s: &str) -> Option<Numbers> {
    let p: Vec<i64> = s.split(':').map(|x| x.trim().parse::<i64>()).collect::<Result<_, _>>().ok()?;
    if p.len() != 5 {
        return None;
    }
    let mut n = Numbers {
        feeling: p[0].clamp(-50, 50) as i32,
        days: p[1].clamp(0, 100_000) as u32,
        killed_you: p[2].clamp(0, 1_000_000) as u32,
        you_killed: p[3].clamp(0, 1_000_000) as u32,
        last_seen: p[4].clamp(0, 1_000_000) * 86400,
        text: String::new(),
    };
    n.text = numbers_text(bot, &n);
    Some(n)
}

/// memories.txt as gm_people writes it (`bot|nickname|moments|numbers`); moments faded by `now`
/// are left out, and bots with nothing left too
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
        let mut f = line.splitn(4, '|');
        let (Some(bot), nick, list, nums) = (f.next(), f.next().unwrap_or(""), f.next().unwrap_or(""), f.next().unwrap_or("")) else { continue };
        if bot.is_empty() {
            continue;
        }
        let mut b = BotMemory { bot: bot.to_string(), nickname: nick.to_string(), numbers: parse_numbers(bot, nums), moments: vec![] };
        for m in list.split(',').filter(|m| !m.is_empty()) {
            let p: Vec<&str> = m.split(':').collect();
            if p.len() != 7 || !KINDS.contains(&p[0]) {
                continue;
            }
            let num = |s: &str| s.parse::<i64>().unwrap_or(0);
            let mut mo = Moment {
                kind: p[0].into(),
                good: KINDS.iter().position(|k| *k == p[0]).unwrap_or(99) < GOOD,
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
        let known = b.numbers.as_ref().is_some_and(|n| n.days >= 1);
        if !b.moments.is_empty() || !b.nickname.is_empty() || known {
            out.bots.push(b);
        }
    }
    out
}

/// memories.txt without the lines being forgotten (`bot` None: every bot's)
pub fn without(text: &str, bot: Option<&str>) -> String {
    edit_lines(text, |name, _| if bot.is_none_or(|b| b.eq_ignore_ascii_case(name)) { None } else { Some(String::new()) })
}

/// memories.txt with one moment taken out of a bot's line (the rest of the line kept)
pub fn without_moment(text: &str, bot: &str, kind: &str, first: i64) -> String {
    edit_lines(text, |name, line| {
        if !bot.eq_ignore_ascii_case(name) {
            return Some(String::new());
        }
        let mut parts: Vec<String> = line.splitn(4, '|').map(String::from).collect();
        if parts.len() >= 3 {
            let kept: Vec<&str> = parts[2]
                .split(',')
                .filter(|m| {
                    let p: Vec<&str> = m.split(':').collect();
                    !(p.len() == 7 && p[0] == kind && p[2].parse::<i64>().ok() == Some(first))
                })
                .collect();
            parts[2] = kept.join(",");
        }
        Some(parts.join("|"))
    })
}

/// Goes over the [bots] lines: `f(name, line)` gives None to drop the line, Some("") to keep it as
/// it is, or Some(new line)
fn edit_lines(text: &str, f: impl Fn(&str, &str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut in_bots = false;
    for line in text.lines() {
        let t = line.trim();
        if t == "[bots]" {
            in_bots = true;
        } else if in_bots && !t.is_empty() && !t.starts_with(';') {
            let name = t.split('|').next().unwrap_or("");
            match f(name, t) {
                None => continue,
                Some(new) if !new.is_empty() => {
                    out.push_str(&new);
                    out.push('\n');
                    continue;
                }
                Some(_) => {}
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// A bot's name as the file has it (names never hold `|`: gm_people writes them with `/`)
fn check_name(b: &str) -> Result<&str, String> {
    let b = b.trim();
    if b.is_empty() || b.len() > 40 || b.contains(['|', '\n', '\r']) {
        return Err(crate::i18n::Msg::new("botmemory.badName", "That isn't a bot's name.").en());
    }
    Ok(b)
}

/// A line for memory_forget.txt
pub fn forget_line(bot: Option<&str>, now: i64) -> Result<String, String> {
    match bot {
        None => Ok(format!("all|{now}\n")),
        Some(b) => Ok(format!("bot|{}|{now}\n", check_name(b)?)),
    }
}

/// A line for memory_forget.txt that forgets one moment (its kind and when it first happened)
pub fn moment_line(bot: &str, kind: &str, first: i64, now: i64) -> Result<String, String> {
    let bot = check_name(bot)?;
    if !KINDS.contains(&kind) || first <= 0 {
        return Err(crate::i18n::Msg::new("botmemory.badMoment", "That memory isn't there anymore.").en());
    }
    Ok(format!("moment|{bot}|{kind}|{first}|{now}\n"))
}

fn append_forget(data: &Path, line: &str) -> Result<(), String> {
    std::fs::create_dir_all(data).map_err(|e| e.to_string())?;
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(data.join(FORGET_FILE)).map_err(|e| e.to_string())?;
    f.write_all(line.as_bytes()).map_err(|e| e.to_string())
}

fn rewrite_memories(data: &Path, edit: impl FnOnce(&str) -> String) -> Result<(), String> {
    let mem = data.join(MEMORIES_FILE);
    if let Ok(text) = std::fs::read_to_string(&mem) {
        std::fs::write(&mem, edit(&text)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Clears in the data folder: memory_forget.txt for gm_people, memories.txt at once
pub fn clear(data: &Path, bot: Option<&str>, now: i64) -> Result<(), String> {
    let line = forget_line(bot, now)?;
    append_forget(data, &line)?;
    rewrite_memories(data, |t| without(t, bot))
}

/// Forgets one moment: memory_forget.txt for gm_people, memories.txt at once
pub fn forget_moment(data: &Path, bot: &str, kind: &str, first: i64, now: i64) -> Result<(), String> {
    let line = moment_line(bot, kind, first, now)?;
    append_forget(data, &line)?;
    rewrite_memories(data, |t| without_moment(t, bot, kind, first))
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

type Reply = (StatusCode, Json<Value>);

/// What the bots remember about you, from a game's plugin data folder (faded moments left out):
/// Bot people's Played with reads it too
pub fn read_local(data: &Path) -> Memories {
    let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    std::fs::read_to_string(data.join(MEMORIES_FILE)).ok().map(|t| parse(&t, now())).unwrap_or_default()
}

/// Your own game on this computer (Play), the one whose bots remember you
fn local(st: &Shared) -> Option<std::sync::Arc<crate::game::Game>> {
    st.local_game().filter(|g| g.remote.is_none() && !g.dedicated)
}

fn data_of(g: &crate::game::Game) -> PathBuf {
    g.dir.join(crate::botfriends::DATA_DIR)
}

/// gm_memory as the game starts with it (and as a running game wrote it back): on unless "0"
pub fn memory_on(g: &crate::game::Game) -> bool {
    crate::app_api::effective(g, &crate::app_api::current_mode(g), "gm_memory").is_none_or(|v| v.trim() != "0")
}

/// A hosted server's game, by its id
fn server_game(id: &str) -> Result<(crate::servers::Entry, std::sync::Arc<crate::game::Game>), String> {
    let not_there = || crate::i18n::Msg::new("botmemory.noServer", "That server isn't there anymore.").en();
    let e = crate::servers::get(id).filter(|e| e.ready).ok_or_else(not_there)?;
    let g = crate::servers::game_for(id, || None).ok_or_else(not_there)?;
    Ok((e, g))
}

/// The game's plugin forgets now, when it's running (else at its next map start)
fn apply_now(g: &crate::game::Game) {
    let _ = g.rcon.send("gm_memory_forget");
}

/// Turns memory on or off: live in a running game (the plugin saves it), else in the settings the
/// game starts with. "live" or "saved".
fn set_switch(g: &crate::game::Game, on: bool) -> Result<&'static str, String> {
    let v = if on { "1" } else { "0" };
    if g.state()["online"] == json!(true) {
        return match g.command("gm_set", &["gm_memory".into(), v.into()]) {
            Ok(_) => Ok("live"),
            Err(crate::game::CmdError::Bad(e) | crate::game::CmdError::Game(e)) => Err(e),
        };
    }
    if let Some(why) = crate::saved::blocked(g) {
        return Err(why.into());
    }
    std::fs::create_dir_all(&g.data).map_err(|e| e.to_string())?;
    crate::app_api::set_cfg_values(&g.data.join("global.cfg"), &[("gm_memory".into(), v.into())])
        .map_err(|e| crate::i18n::Msg::new("crashes.couldntSaveSettingWhy", "Couldn't save the setting ({{reason}}).").arg("reason", &e).en())?;
    Ok("saved")
}

async fn api_list(State(st): State<Shared>) -> Reply {
    let game = local(&st);
    let v = tokio::task::spawn_blocking(move || {
        let data = game.as_deref().map(data_of);
        let mem = {
            let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
            data.as_ref().and_then(|d| std::fs::read_to_string(d.join(MEMORIES_FILE)).ok()).map(|t| parse(&t, now())).unwrap_or_default()
        };
        let servers: Vec<Value> = crate::servers::load()
            .into_iter()
            .filter(|e| e.ready)
            .map(|e| {
                let on = crate::servers::game_for(&e.id, || None).map(|g| memory_on(&g));
                json!({"id": e.id, "name": e.name, "remote": e.remote.is_some(), "on": on})
            })
            .collect();
        json!({"ok": true, "game": data.is_some(), "on": game.as_deref().is_none_or(memory_on), "you": mem.you, "bots": mem.bots, "servers": servers})
    })
    .await
    .unwrap_or_else(|_| json!({"ok": false, "error": "failed"}));
    (StatusCode::OK, Json(v))
}

fn no_game() -> Reply {
    (StatusCode::OK, Json(json!({"ok": false, "error": crate::i18n::Msg::new("botmemory.noGame", "Set up your game first: bots' memories live in it.").en()})))
}

fn forbidden() -> Reply {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

async fn blocking(f: impl FnOnce() -> Result<Value, String> + Send + 'static) -> Reply {
    let v = tokio::task::spawn_blocking(f).await.unwrap_or_else(|_| Err("failed".into()));
    (StatusCode::OK, Json(v.unwrap_or_else(|e| json!({"ok": false, "error": e}))))
}

#[derive(Deserialize, Default)]
struct ClearReq {
    /// one bot's memories of you; none: everything every bot remembers
    #[serde(default)]
    bot: Option<String>,
    /// a hosted server's id: forgets there (every player's), not in your own game
    #[serde(default)]
    server: Option<String>,
}

async fn api_clear(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<ClearReq>) -> Reply {
    if !crate::panel_api::from_panel(&headers) {
        return forbidden();
    }
    let bot = req.bot.filter(|b| !b.trim().is_empty());
    if let Some(id) = req.server.filter(|s| !s.trim().is_empty()) {
        return blocking(move || {
            let (e, g) = server_game(&id)?;
            {
                let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
                clear(&data_of(&g), bot.as_deref(), now())?;
            }
            if e.remote.is_some() {
                crate::servers::sync_settings(&e.id);
            }
            apply_now(&g);
            Ok(json!({"ok": true}))
        })
        .await;
    }
    let Some(g) = local(&st) else { return no_game() };
    blocking(move || {
        {
            let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
            clear(&data_of(&g), bot.as_deref(), now())?;
        }
        apply_now(&g);
        Ok(json!({"ok": true}))
    })
    .await
}

#[derive(Deserialize, Default)]
struct ForgetReq {
    /// the bot that remembers it
    bot: String,
    /// the moment's kind and when it first happened (unix seconds), as GET lists them
    kind: String,
    first: i64,
}

async fn api_forget(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<ForgetReq>) -> Reply {
    if !crate::panel_api::from_panel(&headers) {
        return forbidden();
    }
    let Some(g) = local(&st) else { return no_game() };
    blocking(move || {
        {
            let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
            forget_moment(&data_of(&g), &req.bot, &req.kind, req.first, now())?;
        }
        apply_now(&g);
        Ok(json!({"ok": true}))
    })
    .await
}

#[derive(Deserialize, Default)]
struct SwitchReq {
    /// memory on (bots remember moments and nicknames, and bring them up) or off
    on: bool,
    /// a hosted server's id: its own switch; none: your own game's (Play)
    #[serde(default)]
    server: Option<String>,
}

async fn api_switch(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<SwitchReq>) -> Reply {
    if !crate::panel_api::from_panel(&headers) {
        return forbidden();
    }
    let server = req.server.filter(|s| !s.trim().is_empty());
    let mine = local(&st);
    blocking(move || {
        let g = match &server {
            Some(id) => server_game(id)?.1,
            None => mine.ok_or_else(|| crate::i18n::Msg::new("botmemory.noGame", "Set up your game first: bots' memories live in it.").en())?,
        };
        let how = set_switch(&g, req.on)?;
        Ok(json!({"ok": true, "on": req.on, "how": how}))
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/botmemory", get(api_list))
        .route("/api/botmemory/clear", post(api_clear))
        .route("/api/botmemory/forget", post(api_forget))
        .route("/api/botmemory/switch", post(api_switch))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "; Written by Loner-Strike (gm_people): what bots remember about you. The app reads it; don't edit.\n\
you=STEAM_0:1:42\n[bots]\n; bot|nickname|kind:map:first:last:strength:detail:until,...|feeling:days:killed_you:you_killed:last_seen\n\
Sable|clutch god|clutch:de_inferno:1000:2000:2:3:9000,tk:de_dust2:1500:1500:2:0:1600|25:4:3:7:20000\n\
Mira||rude:cs_office:100:100:1:0:500\n\
Kat|dave|\n\
Zed|||5:2:0:1:20001\n";

    #[test]
    fn reads_what_gm_people_writes() {
        let m = parse(FILE, 1700);
        assert_eq!(m.you, "STEAM_0:1:42");
        assert_eq!(m.bots.len(), 3, "{m:?}"); // (Mira's only moment has faded)
        let nap = &m.bots[0];
        assert_eq!((nap.bot.as_str(), nap.nickname.as_str()), ("Sable", "clutch god"));
        assert_eq!(nap.moments.len(), 1); // (the tk faded at 1600)
        let c = &nap.moments[0];
        assert!(c.good && c.kind == "clutch" && c.detail == 3 && c.strength == 2 && c.until == 9000 && c.first == 1000);
        assert_eq!(c.text, "you clutched a 1v3 with Sable on your side on inferno");
        let n = nap.numbers.as_ref().unwrap();
        assert_eq!((n.feeling, n.days, n.killed_you, n.you_killed, n.last_seen), (25, 4, 3, 7, 20000 * 86400));
        assert_eq!(n.text, "Sable likes you; 4 days together; killed you 3 times, you killed Sable 7 times");
        // (a bot with only a nickname stays, and one with only days together)
        assert_eq!(m.bots[1].bot, "Kat");
        assert!(m.bots[1].moments.is_empty() && m.bots[1].numbers.is_none());
        assert_eq!(m.bots[2].bot, "Zed");
        assert_eq!(m.bots[2].numbers.as_ref().map(|n| n.days), Some(2));
        // earlier, the tk is there too, and it's a bad one
        let early = parse(FILE, 1550);
        let tk = early.bots[0].moments.iter().find(|m| m.kind == "tk").unwrap();
        assert!(!tk.good);
        assert_eq!(tk.text, "you teamkilled Sable on dust2");
        // junk is skipped, nothing panics
        assert!(parse("[bots]\n|x|\nA|b|zzz:1:2,clutch:a|1:2\n", 0).bots.iter().all(|b| b.moments.is_empty() && b.numbers.is_none()));
    }

    #[test]
    fn promises_kept_and_broken_are_moments() {
        let m = parse("you=x\n[bots]\nSable||kept:de_dust2:10:10:2:1:900,broke:de_aztec:20:20:2:1:900\n", 0);
        let ms = &m.bots[0].moments;
        assert!(ms[0].good && ms[0].kind == "kept");
        assert_eq!(ms[0].text, "you promised Sable a drop on dust2 and kept your word");
        assert!(!ms[1].good && ms[1].kind == "broke");
        assert_eq!(ms[1].text, "you promised Sable a drop on aztec and didn't come through");
    }

    #[test]
    fn clearing_writes_the_forget_file_and_takes_lines_out() {
        let dir = std::env::temp_dir().join(format!("ls-botmemory-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(MEMORIES_FILE), FILE).unwrap();
        clear(&dir, Some("sable"), 5000).unwrap();
        let left = parse(&std::fs::read_to_string(dir.join(MEMORIES_FILE)).unwrap(), 0);
        assert!(left.bots.iter().all(|b| b.bot != "Sable"));
        assert_eq!(left.you, "STEAM_0:1:42");
        clear(&dir, None, 6000).unwrap();
        assert!(parse(&std::fs::read_to_string(dir.join(MEMORIES_FILE)).unwrap(), 0).bots.is_empty());
        assert_eq!(std::fs::read_to_string(dir.join(FORGET_FILE)).unwrap(), "bot|sable|5000\nall|6000\n");
        // (a name that could break the file is refused)
        assert!(clear(&dir, Some("a|b"), 1).is_err());
        assert!(forget_line(Some(""), 1).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_moment_is_forgotten_and_the_rest_stays() {
        let dir = std::env::temp_dir().join(format!("ls-botmemory-one-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(MEMORIES_FILE), FILE).unwrap();
        forget_moment(&dir, "Sable", "clutch", 1000, 7000).unwrap();
        let left = parse(&std::fs::read_to_string(dir.join(MEMORIES_FILE)).unwrap(), 1550);
        let nap = left.bots.iter().find(|b| b.bot == "Sable").unwrap();
        // (the tk and the numbers and nickname stay; the clutch is gone)
        assert_eq!(nap.moments.iter().map(|m| m.kind.as_str()).collect::<Vec<_>>(), ["tk"]);
        assert_eq!(nap.nickname, "clutch god");
        assert_eq!(nap.numbers.as_ref().map(|n| n.days), Some(4));
        assert!(left.bots.iter().any(|b| b.bot == "Kat"));
        assert_eq!(std::fs::read_to_string(dir.join(FORGET_FILE)).unwrap(), "moment|Sable|clutch|1000|7000\n");
        // (a kind gm_people doesn't have, or no time, is refused: nothing written)
        assert!(forget_moment(&dir, "Sable", "hug", 1000, 1).is_err());
        assert!(forget_moment(&dir, "Sable", "tk", 0, 1).is_err());
        assert!(forget_moment(&dir, "N|ap", "tk", 1500, 1).is_err());
        assert_eq!(std::fs::read_to_string(dir.join(FORGET_FILE)).unwrap().lines().count(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
