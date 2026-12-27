//! Co-op Career (CAREER-PLAN.md "Co-op Career (approved 2026-12-10)"): friends play on the same
//! clan. The host's app owns the save and does the managing; friends' apps talk straight to it
//! (link.rs: invites, keys, the guard), never through any server of ours.
//!
//! - A friend is a roster member who happens to be human: a normal `Player` in the clan with
//!   `extra.coop = <mate id>`, benched and swapped like anyone (no ringer system). Their stat
//!   points only play when bots play a night without them; after each night they play, the points
//!   drift a little toward how they really played (never past the cap).
//! - The co-op state lives in `career.extra["coop"]` (settings, the ready check, availability,
//!   measured levels, stage 2's votes and suggestions): nothing secret, so exports stay safe.
//!   Keys and invites are in link.rs's own private file.
//! - Co-op nights run on the app's hidden dedicated server (night.rs here), the host joining it as
//!   a client too, so the host's game crashing doesn't end the night for everyone.
//!
//! Host (the app window and MCP): GET /api/career/:id/coop, POST /api/career/:id/coop {do, ...}.
//! Friends (the sharing listener, link.rs's guard): /api/coop/redeem and /api/coop/friend/*.
//! The friend's own app (friend.rs): /api/coop/joined*.

pub mod friend;
pub mod link;
pub mod nights;

use super::save::{Career, Line, Night, Outcome, Player};
use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Extension, Json, Router};
use link::{Clanmate, Mate};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// A co-op clan's roster cap: up to 5 people and a full five of bots besides the host (user,
/// 2026-12-10), so a skipped or all-bot night always has a complete team
pub const MAX_COOP: usize = 9;
/// How long the ready check waits before "Kev isn't here. Swap someone in?" (minutes, default)
pub const WAIT_DEFAULT: u32 = 3;
/// Chat lines a friend may send a minute
const SAY_PER_MINUTE: usize = 8;
/// A suggestion's length
const SUGGEST_MAX: usize = 160;
/// Measured level: the nights it's made from
const MEASURE_NIGHTS: usize = 6;
/// Off-night summaries a friend may send a week (stage 2), so nothing becomes a chore
pub const OFFNIGHTS_PER_WEEK: usize = 2;

fn yes() -> bool {
    true
}
fn wait_default() -> u32 {
    WAIT_DEFAULT
}
fn port_default() -> u16 {
    27015
}

/// The ready check for one night
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Ready {
    pub night: String,
    /// unix seconds it started
    pub since: u64,
    /// mate id -> "ready" | "cant"
    pub answers: BTreeMap<String, String>,
    /// extra minutes the host added ("Wait 5 more minutes")
    pub more: u32,
}

/// A friend's measured level (0-100, the bot skill scale) from their last played nights
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Measured {
    /// the last nights' levels, newest last
    pub nights: Vec<f32>,
}

impl Measured {
    pub fn level(&self) -> Option<f32> {
        if self.nights.is_empty() {
            return None;
        }
        Some(self.nights.iter().sum::<f32>() / self.nights.len() as f32)
    }
    /// how far off the level may still be (wide at first, narrower with nights played)
    pub fn range(&self) -> f32 {
        [15.0, 11.0, 8.0, 6.0, 5.0, 4.0][self.nights.len().min(5)]
    }
}

/// Stage 2: a vote on a plan pick (a side's opening plan for a map, the map veto at a LAN)
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Vote {
    pub id: String,
    /// "plan" | "veto"
    pub kind: String,
    pub night: String,
    /// what it's about, shown as written ("T opening on de_dust2")
    pub about: String,
    pub options: Vec<String>,
    /// mate id -> option index
    pub picks: BTreeMap<String, usize>,
    /// bots' opinions: (player id, option index)
    pub bots: Vec<(String, usize)>,
    /// the captain's pick when closed
    pub picked: Option<usize>,
    pub at: u64,
}

/// Stage 2: a suggestion to the captain
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Suggestion {
    pub id: String,
    pub from: String,
    /// "sign" | "rest" | "scrim" | "other"
    pub kind: String,
    pub text: String,
    /// None: not answered; Some(true) taken, Some(false) not, with why
    pub taken: Option<bool>,
    pub why: String,
    pub at: u64,
    pub week: u32,
}

/// Stage 2: a friend's off-night (aim practice or a #pickup PUG in their own game)
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct OffNight {
    pub from: String,
    /// "aim" | "pickup"
    pub kind: String,
    pub minutes: u32,
    /// pickup: kills, deaths; aim: hits share (0-100), kills, head share; utility (grenade
    /// practice): throws, landed share
    pub numbers: Vec<u32>,
    /// the season-proof week (events::abs_week; entries from before it used the season's week)
    pub week: u32,
    pub at: u64,
    /// the Practice session it came from ("" a friend's own word for it)
    #[serde(default)]
    pub session: String,
}

/// The kinds of off-night: aim practice and pickups (co-op stage 2), and grenade practice
/// (Practice > Grenades), which nudges utility
pub const OFFNIGHT_KINDS: &[&str] = &["aim", "pickup", "utility"];

/// Off-nights left this week for someone ("you" is the host)
pub fn offnights_left(c: &Career, who: &str) -> usize {
    let week = super::events::abs_week(c);
    OFFNIGHTS_PER_WEEK.saturating_sub(get(c).offnights.iter().filter(|o| o.from == who && o.week == week).count())
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Coop {
    pub on: bool,
    /// the host's name as friends see it
    pub host: String,
    /// minutes the ready check waits before the swap prompt
    #[serde(default = "wait_default")]
    pub wait: u32,
    /// believable bot pings on co-op nights (off: the scoreboard shows "BOT")
    pub pings: bool,
    /// the rival curve counts people
    #[serde(default = "yes")]
    pub balance: bool,
    /// stage 2: plan-pick votes are binding (never money, roster or kicks)
    pub binding: bool,
    /// others may watch co-op nights
    pub spectators: bool,
    /// the night server's port (UDP)
    #[serde(default = "port_default")]
    pub port: u16,
    /// where friends' games reach the night server, when it isn't the address they reach this app
    /// at with the port (a playit UDP tunnel, a virtual LAN address): host:port, or ""
    pub game_address: String,
    pub ready: Option<Ready>,
    /// mate id -> night id -> "yes" | "no" | "maybe" (Real time)
    pub avail: BTreeMap<String, BTreeMap<String, String>>,
    /// player id -> measured level
    pub measured: BTreeMap<String, Measured>,
    /// attendance this season: player id -> (nights played as a person, nights)
    pub attendance: BTreeMap<String, (u32, u32)>,
    /// the co-op shift the rival curve takes this season (between seasons only)
    pub shift: i32,
    /// people on the roster when the shift was set, and their expected strength
    pub shift_why: Value,
    /// moved one division up at the start (3+ people)
    pub started_up: bool,
    pub votes: Vec<Vote>,
    pub suggestions: Vec<Suggestion>,
    pub offnights: Vec<OffNight>,
    /// friends who left or were removed: (name, player id, how)
    pub former: Vec<(String, String, String)>,
}

impl Default for Coop {
    fn default() -> Self {
        Coop { on: false, host: String::new(), wait: WAIT_DEFAULT, pings: false, balance: true, binding: false, spectators: false, port: 27015, game_address: String::new(), ready: None, avail: BTreeMap::new(), measured: BTreeMap::new(), attendance: BTreeMap::new(), shift: 0, shift_why: Value::Null, started_up: false, votes: vec![], suggestions: vec![], offnights: vec![], former: vec![] }
    }
}

pub fn get(c: &Career) -> Coop {
    c.extra.get("coop").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default()
}

pub fn put(c: &mut Career, k: &Coop) {
    c.extra.insert("coop".into(), serde_json::to_value(k).unwrap_or(Value::Null));
}

pub fn is_on(c: &Career) -> bool {
    c.extra.get("coop").and_then(|v| v.get("on")).and_then(|v| v.as_bool()).unwrap_or(false)
}

/// The friend (mate id) a player is, if a person plays him
pub fn human_of(p: &Player) -> Option<&str> {
    p.extra.get("coop").and_then(|v| v.as_str()).filter(|s| !s.is_empty())
}

pub fn is_human(p: &Player) -> bool {
    human_of(p).is_some()
}

/// The player a friend plays
pub fn player_of<'a>(c: &'a Career, mate: &str) -> Option<&'a Player> {
    c.players.iter().find(|p| p.clan == c.clan.id && human_of(p) == Some(mate))
}

/// How many people are in the clan (the host and friends with a player)
pub fn people_count(c: &Career) -> usize {
    1 + c.players.iter().filter(|p| p.clan == c.clan.id && is_human(p)).count()
}

/// The friends who play tonight as people: in the five (not the bench), and ready in the ready
/// check (on a co-op night). (player id, game name, SteamID, position)
pub fn people(c: &Career, n: &Night) -> Vec<(String, String, String, String)> {
    if n.how != "coop" || !is_on(c) {
        return vec![];
    }
    let k = get(c);
    let ready = k.ready.as_ref().filter(|r| r.night == n.id);
    let mates = link::mates(&c.id);
    c.players
        .iter()
        .filter(|p| p.clan == c.clan.id && !p.bench)
        .filter_map(|p| {
            let mid = human_of(p)?;
            let m = mates.iter().find(|m| m.id == mid)?;
            // (not ready, or no SteamID to know them by: their player plays as a bot tonight)
            let ok = ready.is_some_and(|r| r.answers.get(mid).map(String::as_str) == Some("ready")) && !m.steam.is_empty();
            ok.then(|| (p.id.clone(), super::clan::game_name(c, p), m.steam.clone(), p.pos.clone()))
        })
        .take(link::MAX_FRIENDS)
        .collect()
}

/// career_match.ini's co-op lines (night.rs match_ini): the people tonight and the night's rules
pub fn ini_lines(c: &Career, n: &Night) -> Vec<String> {
    let ppl = people(c, n);
    if n.how != "coop" {
        return vec![];
    }
    let k = get(c);
    // (no "=" either: nothing in the line reads as a key of its own, F7-01)
    let clean = |s: &str| crate::datafile::field(s, "|;\"=");
    let host = crate::steam::own_steamid(None).map(|s| link::clean_steam(&s)).unwrap_or_default();
    vec![
        format!("host={host}"),
        // (friends through a tunnel agent on this computer would all look local: then only the SteamID says who's the host)
        format!("hostlocal={}", k.game_address.is_empty() as u8),
        format!("humans={}", ppl.iter().map(|(_, name, steam, pos)| format!("{}|{}|{}", clean(steam), clean(name), clean(pos))).collect::<Vec<_>>().join(";")),
        format!("spectators={}", k.spectators as u8),
        format!("botping={}", k.pings as u8),
        // (a Coach host watches from the side, coop/nights.rs: still tonight's host, the friends play)
        format!("hostwatch={}", n.extra.get("watch").is_some() as u8),
    ]
}

/// The names the night's bots play under: the five without tonight's people (night.rs bots0)
pub fn without_people<'a>(c: &Career, n: &Night, home: Vec<&'a Player>) -> Vec<&'a Player> {
    let ppl = people(c, n);
    home.into_iter().filter(|p| !ppl.iter().any(|(id, ..)| *id == p.id)).collect()
}

// ---- after a night ----------------------------------------------------------------------

/// A person's level from one night's line: the bot skill scale, from their rating
pub fn level_from(l: &Line) -> f32 {
    let r = super::people::rating(l);
    (50.0 + (r - 1.0) * 40.0).clamp(5.0, 99.0)
}

/// After a night: each person's measured level, attendance, and their stat points drifting a
/// little toward how they really played (never past the cap; one point per skill a night at most)
pub fn after_night(c: &mut Career, n: &Night, o: &Outcome) {
    if !is_on(c) {
        return;
    }
    let mut k = get(c);
    let played: Vec<String> = if n.how == "coop" { o.teams[0].iter().filter(|l| l.bot == 0).map(|l| l.id.clone()).collect() } else { vec![] };
    let humans: Vec<String> = c.players.iter().filter(|p| p.clan == c.clan.id && is_human(p)).map(|p| p.id.clone()).collect();
    for id in &humans {
        let a = k.attendance.entry(id.clone()).or_insert((0, 0));
        if n.kind == "match" || n.kind == "scrim" {
            a.1 += 1;
            if played.contains(id) {
                a.0 += 1;
            }
        }
    }
    for l in o.teams[0].iter().filter(|l| l.bot == 0 && humans.contains(&l.id) && l.rounds >= 6) {
        let m = k.measured.entry(l.id.clone()).or_default();
        m.nights.push((level_from(l) * 10.0).round() / 10.0);
        if m.nights.len() > MEASURE_NIGHTS {
            m.nights.remove(0);
        }
        let line = l.clone();
        let cc = c.clone();
        if let Some(p) = c.player_mut(&line.id) {
            drift(p, &line);
            super::budget::fit(&cc, p);
        }
    }
    put(c, &k);
    if n.how == "coop" {
        people_after(c, n);
    }
    let mut k = get(c);
    // the night's ready check is over
    if k.ready.as_ref().is_some_and(|r| r.night == n.id) {
        k.ready = None;
    }
    put(c, &k);
}

/// One night's pull on a person's stat points: aim from damage per round and headshots, nerve
/// from clutches, aggression from opening duels taken
pub fn drift(p: &mut Player, l: &Line) {
    if l.rounds == 0 {
        return;
    }
    let r = l.rounds as f32;
    let adr = l.dmg as f32 / r;
    let hs = if l.k > 0 { l.hs as f32 / l.k as f32 } else { 0.0 };
    // (about 80 damage a round and half headshots is a 90 in aim; 40 and a fifth is a 45)
    let aim = (20.0 + adr * 0.7 + hs * 25.0).clamp(20.0, 95.0);
    let nerve = (55.0 + l.clutch as f32 * 12.0 - (l.d as f32 / r - 0.7).max(0.0) * 40.0).clamp(20.0, 95.0);
    let entries = (l.ok + l.od) as f32 / r;
    let aggression = (30.0 + entries * 180.0).clamp(0.0, 100.0);
    let step = |v: &mut u8, target: f32, lo: u8, hi: u8| {
        let t = target.round() as i32;
        let cur = *v as i32;
        if t > cur + 2 {
            *v = (cur + 1).clamp(lo as i32, hi as i32) as u8;
        } else if t < cur - 2 {
            *v = (cur - 1).clamp(lo as i32, hi as i32) as u8;
        }
    };
    let before = (p.stats.aim, p.stats.nerve, p.stats.aggression);
    step(&mut p.stats.aim, aim, 20, 95);
    step(&mut p.stats.nerve, nerve, 20, 95);
    step(&mut p.stats.aggression, aggression, 0, 100);
    // (the card shows an arrow where real play moved a number)
    let mut moved = serde_json::Map::new();
    for (k, a, b) in [("aim", before.0, p.stats.aim), ("nerve", before.1, p.stats.nerve), ("aggression", before.2, p.stats.aggression)] {
        if a != b {
            moved.insert(k.into(), json!(b as i32 - a as i32));
        }
    }
    p.extra.insert("drift".into(), Value::Object(moved));
}

/// A co-op night's result, per person (gm_scrim's "people", per-round "yous" and "dropped"): kept
/// on the night for after_night (calls followed, drops) and the friends' views
pub fn from_result(c: &mut Career, n: &Night, text: &str, match_id: &str) {
    if n.how != "coop" {
        return;
    }
    let Ok(v) = serde_json::from_str::<Value>(text.trim()) else { return };
    if v["id"].as_str() != Some(match_id) {
        return;
    }
    let names: Vec<String> = v["people"].as_array().map(|a| a.iter().take(5).map(|x| x.as_str().unwrap_or("").chars().take(32).collect()).collect()).unwrap_or_default();
    let all: Vec<&Player> = c.players.iter().filter(|p| p.clan == c.clan.id).collect();
    let ids: Vec<String> = names.iter().enumerate().map(|(i, name)| if i == 0 { "you".to_string() } else { super::clan::who(c, &all, name).map(|p| p.id.clone()).unwrap_or_default() }).collect();
    let mut calls = vec![(0u32, 0u32); ids.len()];
    for r in v["log"].as_array().into_iter().flatten() {
        for (i, y) in r["yous"].as_array().into_iter().flatten().take(ids.len()).enumerate() {
            match y[0].as_i64() {
                Some(1) => {
                    calls[i].0 += 1;
                    calls[i].1 += 1;
                }
                Some(0) => calls[i].0 += 1,
                _ => {}
            }
        }
    }
    let people: Vec<Value> = ids.iter().zip(&calls).filter(|(id, _)| !id.is_empty()).map(|(id, (judged, went))| json!({"id": id, "judged": judged, "went": went})).collect();
    let dropped: Vec<Value> = v["dropped"].as_array().into_iter().flatten().take(20).filter_map(|d| {
        let who = super::clan::who(c, &all, d[0].as_str()?)?.id.clone();
        let how = if d[2].as_str() == Some("left") { "left" } else { "timeout" };
        Some(json!({"id": who, "round": d[1].as_u64().unwrap_or(0).min(99), "how": how}))
    }).collect();
    if let Some(nn) = c.night_mut(&n.id) {
        nn.extra.insert("coop".into(), json!({"people": people, "dropped": dropped}));
    }
}

/// After a co-op night: a person who followed the caller's calls (or ignored them) is remembered by
/// the caller like the host is (role.rs); leaving on purpose twice in a season gets the Locker room's
/// opinion and a memory, never a forfeit (a crash or a timeout never counts)
fn people_after(c: &mut Career, n: &Night) {
    let rec = c.night(&n.id).and_then(|x| x.extra.get("coop").cloned()).unwrap_or(Value::Null);
    let caller = super::role::caller(c);
    for p in rec["people"].as_array().into_iter().flatten() {
        let (id, judged, went) = (p["id"].as_str().unwrap_or(""), p["judged"].as_u64().unwrap_or(0), p["went"].as_u64().unwrap_or(0));
        if id.is_empty() || id == "you" || caller == "you" || caller.is_empty() || c.player(&caller).is_none() {
            continue;
        }
        let name = c.player(id).map(|x| x.name.clone()).unwrap_or_default();
        if judged >= 5 && went * 10 >= judged * 7 {
            super::story::remember(c, &caller, "coop.memories.followed", json!({"name": name, "went": went, "judged": judged}), 1, &n.id);
        } else if judged >= 3 && judged - went >= 3 {
            super::story::remember(c, &caller, "coop.memories.ignored", json!({"name": name, "went": went, "judged": judged}), -1, &n.id);
        }
    }
    let season = format!("{}-{}", c.year, c.season);
    let mut k = get(c);
    let mut said = false;
    for d in rec["dropped"].as_array().into_iter().flatten().filter(|d| d["how"] == "left") {
        let id = d["id"].as_str().unwrap_or("").to_string();
        let count = {
            let e = k.attendance.entry(format!("left:{season}:{id}")).or_insert((0, 0));
            e.0 += 1;
            e.0
        };
        if count >= 2 && !said {
            said = true;
            let name = c.player(&id).map(|x| x.name.clone()).unwrap_or_default();
            if let Some(bot) = c.players.iter().find(|p| p.clan == c.clan.id && !p.bench && !is_human(p)).map(|p| p.id.clone()) {
                super::story::say(c, "#clan", &bot, "coop.irc.rageQuit", json!({"name": name}), &n.id);
                super::story::remember(c, &bot, "coop.memories.rageQuit", json!({"name": name}), -1, &n.id);
            }
        }
    }
    put(c, &k);
}

/// After a co-op night's game feel came back (feel::after_result): the scrapbook card (the first
/// picture: the final scoreboard the app drew) is the one every friend gets over the link. The host's
/// own F5 shots stay his.
pub fn after_feel(c: &mut Career, night: &str) {
    let Some(n) = c.night_mut(night) else { return };
    let card = n.extra.get("scrapbook").and_then(|v| v.as_array()).and_then(|a| a.first()).and_then(|v| v.as_str()).filter(|s| s.ends_with(".png")).map(String::from);
    match card {
        Some(card) => {
            n.extra.insert("coopCard".into(), json!(card));
        }
        None => {
            n.extra.remove("coopCard");
        }
    }
}

/// A person's line from a night, as their scrapbook shows it
fn scrap_line(o: &Outcome, l: &Line) -> Value {
    json!({"k": l.k, "d": l.d, "hs": l.hs, "adr": if l.rounds > 0 { l.dmg / l.rounds } else { 0 }, "clutch": l.clutch, "rating": (super::people::rating(l) * 100.0).round() / 100.0, "mvp": o.extra_mvp() == Some(l.id.as_str())})
}

/// Each person's line from a night by their player id (kept with a past season's scrapbook night,
/// calendar.rs)
pub fn lines_of_people(c: &Career, o: &Outcome) -> Value {
    let mut m = serde_json::Map::new();
    for l in o.teams[0].iter().filter(|l| c.player(&l.id).is_some_and(is_human)) {
        m.insert(l.id.clone(), scrap_line(o, l));
    }
    Value::Object(m)
}

/// The scrapbook a friend sees: each co-op night's card (this season's, then past seasons'), with
/// their own line from it. `night` is the night's uid: unique across seasons, so the card their app
/// keeps for it is never another season's (calendar.rs)
fn friend_scrapbook(c: &Career, me: Option<&Player>) -> Vec<Value> {
    let now = c.nights.iter().rev().filter(|n| n.extra.get("coopCard").is_some()).filter_map(|n| {
        let o = n.result.as_ref()?;
        let mine = me.and_then(|p| o.teams[0].iter().find(|l| l.id == p.id)).map(|l| scrap_line(o, l));
        Some(json!({"night": super::calendar::uid(c, n), "kind": n.kind, "vs": c.clan_name(&n.vs), "map": o.map, "score": o.score, "mine": mine, "lines": n.extra.get("feelRewards").cloned().unwrap_or(json!([]))}))
    });
    let past = super::calendar::past(c).into_iter().rev().filter(|e| e.get("coopCard").is_some()).map(|e| {
        let mine = me.and_then(|p| e["mine"].get(&p.id)).cloned();
        json!({"night": e["night"], "kind": e["kind"], "vs": e["vsName"], "map": e["map"], "score": e["score"], "mine": mine, "lines": e["lines"], "season": e["season"], "year": e["year"]})
    });
    now.chain(past).take(12).collect()
}

/// A night's scrapbook card for a friend (PNG, base64), by the night's uid (this season's or a past
/// one's): only co-op nights' cards, never other pictures
pub fn card_for(c: &Career, night: &str) -> Result<Value, String> {
    use base64::Engine;
    let past = super::calendar::past(c);
    let card = match super::calendar::by_uid(c, night) {
        Some(n) => n.extra.get("coopCard").and_then(|v| v.as_str()),
        None => past.iter().find(|e| e["night"].as_str() == Some(night)).and_then(|e| e["coopCard"].as_str()),
    };
    let name = card.filter(|n| super::feel::art::scrap_name_ok(n)).ok_or_else(|| crate::i18n::Msg::new("coop.noCard", "That night has no Scoreboards card.").en())?;
    let bytes = std::fs::read(super::feel::art::scrapbook_dir(&super::save::dir(&c.id)).join(name)).map_err(|_| crate::i18n::Msg::new("coop.noCard", "That night has no Scoreboards card.").en())?;
    Ok(json!({"ok": true, "night": night, "png": base64::engine::general_purpose::STANDARD.encode(bytes)}))
}

// ---- balance: the rival curve and the number of people ----------------------------------

/// The clan's expected strength from its people (attendance-weighted measured levels), and the
/// people counted: (people besides the host with a level, expected level, range)
pub fn expected(c: &Career) -> Option<(usize, f32, f32)> {
    let k = get(c);
    let mut sum = 0.0;
    let mut w = 0.0;
    let mut range = 0.0f32;
    let mut n = 0;
    for p in c.players.iter().filter(|p| p.clan == c.clan.id && is_human(p)) {
        let Some(m) = k.measured.get(&p.id) else { continue };
        let Some(lvl) = m.level() else { continue };
        let (played, of) = k.attendance.get(&p.id).copied().unwrap_or((1, 1));
        let share = if of == 0 { 1.0 } else { (played as f32 / of as f32).clamp(0.0, 1.0) };
        sum += lvl * share;
        w += share;
        range = range.max(m.range());
        n += 1;
    }
    (n > 0 && w > 0.0).then(|| (n, sum / w, range))
}

/// Between seasons (and at the start): the co-op shift for the coming season. People on the roster
/// past the first one, weighted by how much stronger than the division they measured. Never within
/// a season, never within a match: no rubber-banding.
pub fn season_shift(c: &mut Career, division_level: f32) {
    let mut k = get(c);
    if !k.on || !k.balance {
        k.shift = 0;
        k.shift_why = Value::Null;
        put(c, &k);
        return;
    }
    let people = people_count(c);
    let (shift, why) = match expected(c) {
        Some((n, lvl, range)) => {
            let above = (lvl - division_level).max(0.0);
            // (each extra person is worth a little, more when they measure above the division)
            let s = ((people.saturating_sub(1)) as f32 * 1.5 + above * 0.25).round() as i32;
            (s.clamp(0, 12), json!({"people": people, "measured": n, "level": (lvl * 10.0).round() / 10.0, "range": range.round()}))
        }
        None => (((people.saturating_sub(1)) as f32 * 1.5).round() as i32, json!({"people": people})),
    };
    k.shift = shift;
    k.shift_why = why;
    // a new season counts attendance again
    k.attendance.clear();
    put(c, &k);
}

/// The co-op shift on new clans' levels (curve.rs level)
pub fn curve_shift(c: &Career) -> i32 {
    let k = get(c);
    if k.on && k.balance {
        k.shift
    } else {
        0
    }
}

/// The other clans' in-season growth chance with people on the roster (curve.rs after_week):
/// Normal's 30% becomes up to 40% with five strong people
pub fn growth_bonus(c: &Career) -> u32 {
    let k = get(c);
    if !k.on || !k.balance {
        return 0;
    }
    (k.shift.max(0) as u32 * 10 / 12).min(10)
}

/// "Start one division up" (3+ people): only before the first league match of the first season
pub fn may_start_up(c: &Career) -> bool {
    let k = get(c);
    // (a custom league of one tier has no division up: custom.rs)
    k.on && !k.started_up && people_count(c) >= 3 && super::custom::tier_count(c).is_none_or(|t| t >= 2) && c.league.as_ref().is_some_and(|s| (s.division.is_empty() || s.division == "open") && s.fixtures.iter().all(|f| f.score.is_none())) && super::ladder::history(c).is_empty() && !c.nights.iter().any(|n| n.state == "done" && n.kind == "match")
}

// ---- the friend's view --------------------------------------------------------------------

/// A player's card as a friend sees it (no memories of others, nothing internal)
fn card(c: &Career, p: &Player, full: bool) -> Value {
    let mut v = json!({"id": p.id, "name": p.name, "game_name": super::clan::game_name(c, p), "pos": p.pos, "gun": p.gun, "age": p.age, "region": p.region, "bench": p.bench, "human": is_human(p), "form": super::people::form_word(p)});
    if full {
        v["stats"] = json!(p.stats);
        v["morale"] = json!(p.morale);
        v["bio"] = p.extra.get("bio").cloned().unwrap_or(Value::Null);
        // (a man or a woman chosen when they made the player: "m" / "f"; "" automatic, the career's mix)
        let chosen = p.extra.get(super::people::GENDER_FROM_FILE).and_then(|v| v.as_bool()) == Some(true);
        v["gender"] = json!(if chosen { super::people::gender(p) } else { "" });
        v["drift"] = p.extra.get("drift").cloned().unwrap_or(Value::Null);
        v["awards"] = p.extra.get("awards").cloned().unwrap_or(Value::Null);
        v["memories"] = json!(p.memories.iter().rev().take(12).collect::<Vec<_>>());
    }
    v
}

/// The few lines of #clan a friend sees (the last 60), with who said them by name
fn clan_lines(c: &Career) -> Vec<Value> {
    let name = |who: &str| -> String {
        if who == "you" {
            return get(c).host;
        }
        c.player(who).map(|p| p.name.clone()).unwrap_or_else(|| who.to_string())
    };
    let mut lines: Vec<Value> = c.messages.iter().filter(|m| m.chan == "#clan").rev().take(60).map(|m| json!({"n": m.n, "who": m.who, "name": name(&m.who), "key": m.key, "args": m.args})).collect();
    // (a new season: the last lines before it, with their season, so #clan isn't empty: archive.rs)
    let more = 60usize.saturating_sub(lines.len());
    let tail = super::archive::recent(c);
    for m in tail.iter().rev().take(more) {
        let who = m["who"].as_str().unwrap_or("");
        lines.push(json!({"n": m["n"], "who": who, "name": name(who), "key": m["key"], "args": m["args"], "season": m["season"], "year": m["year"]}));
    }
    lines.reverse();
    lines
}

fn mark(c: &Career, who: &str) -> &'static str {
    // IRC marks: the captain is @, people have voice (+), bots are plain
    if who == "you" {
        return "@";
    }
    if c.player(who).is_some_and(is_human) {
        return "+";
    }
    ""
}

/// Everything a friend's app may show, built for co-op (never the raw save)
pub fn friend_view(c: &Career, m: &Mate) -> Value {
    let k = get(c);
    let me = player_of(c, &m.id);
    let roster: Vec<Value> = c.players.iter().filter(|p| p.clan == c.clan.id).map(|p| {
        let mut v = card(c, p, me.is_some_and(|x| x.id == p.id));
        v["mark"] = json!(mark(c, &p.id));
        v
    }).collect();
    let next = c.next_night().map(|n| {
        let in_five = me.is_some_and(|p| !p.bench);
        // (key: the night's uid, unique across seasons: what a friend's app keys its reminders by)
        json!({"id": n.id, "key": super::calendar::uid(c, n), "kind": n.kind, "vs": c.clan_name(&n.vs), "map": n.map, "at": super::pace::at(n), "state": n.state, "how": n.how, "in_five": in_five})
    });
    let table = c.league.as_ref().map(|s| {
        let rows = super::league::standings(&s.clans, &s.fixtures);
        json!({"name": s.name, "division": if s.division.is_empty() { "open" } else { s.division.as_str() }, "rows": rows.iter().map(|r| json!({"clan": c.clan_name(&r.clan), "ours": r.clan == c.clan.id, "played": r.played, "won": r.won, "lost": r.lost, "drawn": r.drawn, "diff": r.diff()})).collect::<Vec<_>>()})
    });
    let results: Vec<Value> = c.nights.iter().rev().filter(|n| n.state == "done").take(5).filter_map(|n| n.result.as_ref().map(|r| (n, r))).map(|(n, r)| {
        let mine = me.and_then(|p| r.teams[0].iter().find(|l| l.id == p.id)).map(|l| json!({"k": l.k, "d": l.d, "hs": l.hs, "adr": if l.rounds > 0 { l.dmg / l.rounds } else { 0 }, "mvp": r.extra_mvp() == Some(l.id.as_str())}));
        json!({"night": n.id, "kind": n.kind, "vs": c.clan_name(&n.vs), "map": r.map, "score": r.score, "how": r.how, "mine": mine})
    }).collect();
    let ready = k.ready.as_ref().map(|r| {
        let names: BTreeMap<String, String> = link::mates(&c.id).into_iter().map(|x| (x.id.clone(), x.name)).collect();
        json!({"night": r.night, "since": r.since, "wait": k.wait + r.more, "mine": r.answers.get(&m.id), "answers": r.answers.iter().map(|(id, a)| json!({"name": names.get(id).cloned().unwrap_or_default(), "answer": a})).collect::<Vec<_>>()})
    });
    let server = nights::running(&c.id).map(|n| {
        // tonight's score so far, for the friend's page, overlay and phone
        let live = c.night(&n).and_then(|nn| {
            let id = super::night::match_id(c, nn);
            std::fs::read_to_string(super::sim_dir(c, &id).join(super::night::LIVE_FILE)).ok().and_then(|t| super::night::parse_live(&t, &id))
        });
        json!({"up": true, "night": n, "in": nights::tonight_has(&c.id, &m.id), "live": live})
    });
    let votes: Vec<Value> = k.votes.iter().rev().take(6).map(|v| json!({"id": v.id, "kind": v.kind, "night": v.night, "about": v.about, "options": v.options, "mine": v.picks.get(&m.id), "count": count(v), "bots": v.bots.iter().map(|(id, i)| json!({"name": c.player(id).map(|p| p.name.clone()).unwrap_or_default(), "pick": i})).collect::<Vec<_>>(), "picked": v.picked, "binding": k.binding})).collect();
    let suggestions: Vec<Value> = k.suggestions.iter().rev().filter(|s| s.from == m.id).take(8).map(|s| json!(s)).collect();
    let week_offnights = OFFNIGHTS_PER_WEEK - offnights_left(c, &m.id);
    json!({
        // (role: the host's, a Coach watches and isn't one of the five; K-39)
        "career": {"id": c.id, "clan": c.clan.name, "tag": c.clan.tag, "game": c.game, "year": c.year, "season": c.season, "week": c.week, "consequences": super::consequences::level(c), "pace": c.pace, "role": super::role::kind(c)},
        "host": k.host,
        // (steam: whether the host's app knows their SteamID; without it their player is a bot on co-op nights)
        "me": {"id": m.id, "name": m.name, "officer": m.officer, "made": me.is_some(), "steam": !m.steam.is_empty(), "player": me.map(|p| card(c, p, true)),
               // (what the bots remember from what this friend said in #clan: theirs alone, lockermem.rs)
               "talked": me.map(|p| super::lockermem::of_person(c, &p.id).iter().map(|t| json!({"id": t.id, "who": c.player(&t.who).map(|x| x.name.clone()).unwrap_or_default(), "kind": t.kind, "state": t.state, "text": super::lockermem::talk_text(t, "you")})).collect::<Vec<_>>()).unwrap_or_default()},
        "roster": roster,
        "people": people_count(c),
        "next": next,
        "table": table,
        "results": results,
        "clan": clan_lines(c),
        "ready": ready,
        "server": server,
        "budget": {"cap": super::budget::cap(c), "min": super::rosters::MIN_STAT, "max": super::rosters::MAX_STAT, "positions": super::rosters::POSITIONS, "guns": super::rosters::GUNS, "full": player_of(c, &m.id).is_none() && super::tryouts::full(c)},
        "avail": k.avail.get(&m.id),
        "votes": votes,
        "suggestions": suggestions,
        "offnights": {"left": OFFNIGHTS_PER_WEEK.saturating_sub(week_offnights)},
        "scrapbook": friend_scrapbook(c, me),
        "version": crate::control::VERSION,
        // (the era ended: each friend's app keeps its own copy of the Hall of Fame entry, "played in")
        "hall": c.extra.get("legacy").filter(|l| !l.is_null()).map(|_| hall_copy(c)),
    })
}

trait Mvp {
    fn extra_mvp(&self) -> Option<&str>;
}
impl Mvp for Outcome {
    /// The night's MVP: a person or a bot, the best rating on the winning side (either side on a draw)
    fn extra_mvp(&self) -> Option<&str> {
        let side = if self.score[1] > self.score[0] { 1 } else { 0 };
        self.teams[side].iter().filter(|l| !l.id.is_empty()).max_by(|a, b| super::people::rating(a).partial_cmp(&super::people::rating(b)).unwrap_or(std::cmp::Ordering::Equal)).map(|l| l.id.as_str())
    }
}

/// The night's MVP by player id ("you" for the host): a person or a bot
pub fn mvp(o: &Outcome) -> Option<String> {
    o.extra_mvp().map(String::from)
}

fn count(v: &Vote) -> Vec<usize> {
    let mut out = vec![0; v.options.len()];
    for i in v.picks.values().chain(v.bots.iter().map(|(_, i)| i)) {
        if let Some(x) = out.get_mut(*i) {
            *x += 1;
        }
    }
    out
}

// ---- the host's view -------------------------------------------------------------------------

/// The host's Co-op panel: friends, invites, reach, the ready check, stage 2
pub fn host_view(c: &Career) -> Value {
    let k = get(c);
    let t = crate::sys::now() as u64;
    let friends: Vec<Value> = link::mates(&c.id).iter().map(|m| {
        let p = player_of(c, &m.id);
        json!({"id": m.id, "name": m.name, "steam": !m.steam.is_empty(), "player": p.map(|p| card(c, p, true)), "seen": m.seen, "online": m.seen.is_some_and(|s| t <= s + 90), "officer": m.officer, "version": m.version, "added": m.added,
            "ready": k.ready.as_ref().and_then(|r| r.answers.get(&m.id)), "avail": k.avail.get(&m.id), "measured": p.and_then(|p| k.measured.get(&p.id)).map(|x| json!({"level": x.level().map(|l| l.round()), "range": x.range().round(), "nights": x.nights.len()}))})
    }).collect();
    let invites: Vec<Value> = link::invites(&c.id).into_iter().map(|(id, exp)| json!({"id": id, "expires": exp})).collect();
    let (addresses, port) = crate::control::share_addresses();
    let ready = k.ready.as_ref().map(|r| {
        let due = r.since + (k.wait + r.more) as u64 * 60;
        let missing: Vec<Value> = link::mates(&c.id).into_iter().filter(|m| player_of(c, &m.id).is_some_and(|p| !p.bench) && r.answers.get(&m.id).map(String::as_str) != Some("ready")).map(|m| json!({"id": m.id, "name": m.name, "player": player_of(c, &m.id).map(|p| p.id.clone()), "cant": r.answers.get(&m.id).map(String::as_str) == Some("cant")})).collect();
        json!({"night": r.night, "since": r.since, "due": due, "late": t >= due && !missing.is_empty(), "missing": missing})
    });
    json!({
        "on": k.on, "host": k.host, "settings": {"wait": k.wait, "pings": k.pings, "balance": k.balance, "binding": k.binding, "spectators": k.spectators, "port": k.port, "game_address": k.game_address},
        "friends": friends, "invites": invites, "max_friends": link::MAX_FRIENDS, "people": people_count(c), "cap": super::tryouts::max(c) + 1,
        "reach": {"addresses": addresses, "port": port},
        "ready": ready,
        "server": nights::running(&c.id).map(|n| json!({"night": n})),
        "balance": {"shift": k.shift, "why": k.shift_why, "expected": expected(c).map(|(n, l, r)| json!({"measured": n, "level": l.round(), "range": r.round()})), "start_up": may_start_up(c), "started_up": k.started_up},
        "votes": k.votes.iter().rev().take(10).map(|v| json!({"id": v.id, "kind": v.kind, "night": v.night, "about": v.about, "options": v.options, "count": count(v), "picked": v.picked})).collect::<Vec<_>>(),
        "suggestions": k.suggestions.iter().rev().take(20).map(|s| { let mut x = json!(s); x["name"] = json!(link::mate(&s.from).map(|m| m.name).unwrap_or_default()); x }).collect::<Vec<_>>(),
        "offnights": k.offnights.iter().rev().take(20).map(|o| { let mut x = json!(o); x["name"] = json!(link::mate(&o.from).map(|m| m.name).unwrap_or_default()); x }).collect::<Vec<_>>(),
        "former": k.former,
    })
}

// ---- changes ------------------------------------------------------------------------------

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

/// One change to a career under the career lock, saved after
pub(crate) fn change<T>(id: &str, f: impl FnOnce(&mut Career) -> Result<T, String>) -> Result<(T, Career), String> {
    let _l = super::LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = super::load_open(id)?;
    let out = f(&mut c)?;
    super::save::save_to(&super::save::dir(&c.id), &c)?;
    Ok((out, c))
}

/// A friend's text, as text: no control characters, at most `max`
pub fn plain(s: &str, max: usize) -> String {
    crate::smartchat::reply::plain(s, max)
}

/// Turning co-op on (the host's name for friends) or off (everyone's access goes; their players
/// stay as bots)
pub fn set_on(c: &mut Career, on: bool) -> Result<(), String> {
    let mut k = get(c);
    if on && super::consequences::dead(c).is_some() {
        return Err(crate::i18n::Msg::new("coop.deadClan", "This clan is gone: co-op can't start in it.").en());
    }
    if on && k.host.is_empty() {
        k.host = crate::steam::player_name().unwrap_or_else(|| "Host".into()).chars().filter(|c| !c.is_control()).take(24).collect();
    }
    k.on = on;
    if !on {
        k.ready = None;
        for m in link::forget_career(&c.id) {
            leave_player(c, &mut k, &m, "bot", "off");
        }
    }
    put(c, &k);
    Ok(())
}

/// A friend's player when they go: kept as a bot (the clan stays whole) or gone (a free agent)
fn leave_player(c: &mut Career, k: &mut Coop, m: &Mate, how: &str, why: &str) {
    let me = c.clan.id.clone();
    let Some(p) = c.players.iter_mut().find(|p| p.clan == me && p.extra.get("coop").and_then(|v| v.as_str()) == Some(m.id.as_str())) else { return };
    p.extra.remove("coop");
    p.extra.insert("wasPerson".into(), json!(m.name));
    let pid = p.id.clone();
    let name = p.name.clone();
    if how == "gone" {
        p.clan = String::new();
        p.bench = true;
    }
    k.former.push((name.clone(), pid.clone(), format!("{how}/{why}")));
    if k.former.len() > 20 {
        k.former.remove(0);
    }
    k.measured.remove(&pid);
    k.avail.remove(&m.id);
    let key = if how == "gone" { "coop.irc.left" } else { "coop.irc.stays" };
    super::story::say(c, "#clan", "you", key, json!({"name": name}), "");
}

fn host_action(st: &Shared, id: &str, b: &Value) -> Result<Value, String> {
    let s = |k: &str| b[k].as_str().unwrap_or("").to_string();
    match s("do").as_str() {
        "on" => {
            let on = b["on"].as_bool().unwrap_or(false);
            change(id, |c| set_on(c, on))?;
            if on {
                crate::control::listen(st);
            }
            Ok(json!({"ok": true}))
        }
        "settings" => {
            change(id, |c| {
                let mut k = get(c);
                if let Some(w) = b["wait"].as_u64() {
                    k.wait = (w as u32).clamp(1, 30);
                }
                for (f, v) in [("pings", &mut k.pings), ("balance", &mut k.balance), ("binding", &mut k.binding), ("spectators", &mut k.spectators)] {
                    if let Some(x) = b[f].as_bool() {
                        *v = x;
                    }
                }
                if let Some(p) = b["port"].as_u64() {
                    if !(1024..=65535).contains(&p) || p as u16 == crate::control::port() {
                        return Err(crate::i18n::Msg::new("coop.badPort", "Pick a UDP port from 1024 to 65535 (not the co-op link's own).").en());
                    }
                    k.port = p as u16;
                }
                if let Some(a) = b["game_address"].as_str() {
                    let a = a.trim();
                    if !a.is_empty() && (a.len() > 120 || !a.chars().all(|ch| ch.is_ascii_alphanumeric() || ".:-".contains(ch)) || a.starts_with('-')) {
                        return Err(crate::i18n::Msg::new("coop.badGameAddress", "The game address is a host or IPv4 address with a port, like 147.185.221.10:41234.").en());
                    }
                    k.game_address = a.to_string();
                }
                put(c, &k);
                Ok(())
            })?;
            Ok(json!({"ok": true}))
        }
        "reach" => {
            let a: Vec<String> = b["addresses"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            let saved = crate::control::set_share_addresses(a)?;
            Ok(json!({"ok": true, "addresses": saved}))
        }
        "open-ports" => {
            // the router forwards the link (TCP) and the night server (UDP) to this computer
            let port = crate::control::port();
            let (ip, shared) = crate::connect::open_tcp(port)?;
            if shared {
                return Err(crate::i18n::Msg::new("control.yourRoutersInternetAddress", "Your router's internet address ({{ip}}) is shared with others by your internet provider (CGNAT), so friends can't reach it from outside. Use a virtual LAN or a tunnel instead.").arg("ip", &ip).en());
            }
            let game = super::load(id).map(|c| get(&c).port).unwrap_or(27015);
            let udp = crate::connect::open_direct(game);
            let (mut addrs, _) = crate::control::share_addresses();
            let ip = ip.to_string();
            if !addrs.contains(&ip) {
                addrs.insert(0, ip.clone());
                let _ = crate::control::set_share_addresses(addrs);
            }
            crate::control::listen(st);
            Ok(json!({"ok": true, "address": ip, "port": port, "udp": udp}))
        }
        "check" => {
            // "Reachable": the listener runs and answers on this computer at each address
            crate::control::listen(st);
            let (addrs, port) = crate::control::share_addresses();
            let fp = crate::control::tls::fingerprint()?;
            let results: Vec<Value> = addrs.iter().map(|a| json!({"address": a, "ok": friend::reachable(a, port, &fp)})).collect();
            Ok(json!({"ok": true, "results": results}))
        }
        "invite" => {
            // (careerux: inviting a friend turns co-op on; there's no separate step first)
            if !get(&super::load_open(id)?).on {
                change(id, |c| set_on(c, true))?;
            }
            let c = super::load_open(id)?;
            let k = get(&c);
            let (iid, text) = link::invite(&c.id, &c.clan.name, &c.game, &k.host)?;
            crate::control::listen(st);
            Ok(json!({"ok": true, "id": iid, "invite": text, "expires_hours": link::INVITE_HOURS}))
        }
        "cancel-invite" => {
            link::cancel_invite(id, &s("invite"))?;
            crate::control::quiet_if_unused();
            Ok(json!({"ok": true}))
        }
        "remove" => {
            let fid = s("friend");
            let how = if s("keep") == "gone" { "gone" } else { "bot" };
            let m = link::mate(&fid).filter(|m| m.career == id).ok_or_else(|| crate::i18n::Msg::new("coop.notAMate", "That friend isn't in the clan any more.").en())?;
            change(id, |c| {
                let mut k = get(c);
                leave_player(c, &mut k, &m, how, "removed");
                if let Some(r) = k.ready.as_mut() {
                    r.answers.remove(&m.id);
                }
                put(c, &k);
                Ok(())
            })?;
            link::remove(&m.id)?;
            nights::revoke(id, &m.steam);
            Ok(json!({"ok": true}))
        }
        "officer" => {
            let fid = s("friend");
            let on = b["on"].as_bool().unwrap_or(false);
            link::mate(&fid).filter(|m| m.career == id).ok_or_else(|| crate::i18n::Msg::new("coop.notAMate", "That friend isn't in the clan any more.").en())?;
            link::update(&fid, |m| m.officer = on)?;
            Ok(json!({"ok": true}))
        }
        "ready-start" => {
            let night = s("night");
            change(id, |c| start_ready(c, &night))?;
            Ok(json!({"ok": true}))
        }
        "ready-wait" => {
            change(id, |c| {
                let mut k = get(c);
                let r = k.ready.as_mut().ok_or_else(|| crate::i18n::Msg::new("coop.noReady", "There's no ready check right now.").en())?;
                r.more = (r.more + 5).min(30);
                put(c, &k);
                Ok(())
            })?;
            Ok(json!({"ok": true}))
        }
        "ready-cancel" => {
            change(id, |c| {
                let mut k = get(c);
                k.ready = None;
                put(c, &k);
                Ok(())
            })?;
            Ok(json!({"ok": true}))
        }
        "start-night" => {
            let night = s("night");
            nights::start(st, id, &night)
        }
        "rejoin" => {
            // (the host's game crashed, or the server took too long the first time: his game joins
            // the night that's on, with its password, which never shows)
            let c = super::load(id)?;
            nights::rejoin(st, id, &c.game, b["restart"].as_bool().unwrap_or(false))
        }
        "start-up" => {
            change(id, start_up)?;
            Ok(json!({"ok": true}))
        }
        // stage 2
        "vote-open" => {
            let (night, kind, about) = (s("night"), s("kind"), s("about"));
            let options: Vec<String> = b["options"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).map(|x| plain(x, 40)).filter(|x| !x.is_empty()).take(6).collect()).unwrap_or_default();
            let (vid, _) = change(id, |c| open_vote(c, &kind, &night, &plain(&about, 80), options))?;
            Ok(json!({"ok": true, "id": vid}))
        }
        "vote-close" => {
            let vid = s("vote");
            let pick = b["pick"].as_u64().map(|x| x as usize);
            change(id, |c| close_vote(c, &vid, pick))?;
            Ok(json!({"ok": true}))
        }
        "answer-suggestion" => {
            let sid = s("suggestion");
            let take = b["take"].as_bool().unwrap_or(false);
            let why = plain(&s("why"), 160);
            change(id, |c| answer_suggestion(c, &sid, take, &why))?;
            Ok(json!({"ok": true}))
        }
        _ => Err(crate::i18n::Msg::new("coop.badDo", "That isn't something the Co-op panel does.").en()),
    }
}

/// The ready check opens for the next night: friends' apps notify them
pub fn start_ready(c: &mut Career, night: &str) -> Result<(), String> {
    let mut k = get(c);
    if !k.on {
        return Err(crate::i18n::Msg::new("coop.offFirst", "Turn co-op on first.").en());
    }
    if c.next_night().map(|n| n.id.as_str()) != Some(night) {
        return Err(crate::i18n::Msg::new("career.notTonight", "That night isn't the next one.").en());
    }
    if c.night(night).is_some_and(|n| n.kind == super::rest::KIND) {
        return Err(crate::i18n::Msg::new("more.restNotPlayed", "A rest night isn't played: pass it with Rest, or start the next night.").en());
    }
    if k.ready.as_ref().is_some_and(|r| r.night == night) {
        return Ok(());
    }
    k.ready = Some(Ready { night: night.into(), since: crate::sys::now() as u64, answers: BTreeMap::new(), more: 0 });
    put(c, &k);
    Ok(())
}

/// The host kicked a friend's player through the Locker room (kick.rs fates apply to the player): the
/// friend's access ends too, and he's off tonight's server
pub fn kicked(c: &mut Career, mate: &str) {
    if let Some(p) = c.players.iter_mut().find(|p| p.extra.get("coop").and_then(|v| v.as_str()) == Some(mate)) {
        let name = link::mate(mate).map(|m| m.name).unwrap_or_default();
        p.extra.remove("coop");
        p.extra.insert("wasPerson".into(), json!(name));
    }
    let mut k = get(c);
    if let Some(r) = k.ready.as_mut() {
        r.answers.remove(mate);
    }
    k.avail.remove(mate);
    put(c, &k);
    if let Ok(m) = link::remove(mate) {
        nights::revoke(&c.id, &m.steam);
    }
}

/// Start one division up (Main), for a co-op clan of 3+ before its first league match
pub fn start_up(c: &mut Career) -> Result<(), String> {
    if !may_start_up(c) {
        return Err(crate::i18n::Msg::new("coop.cantStartUp", "Starting a division up is only for a co-op clan of three or more, before its first league match.").en());
    }
    let Some(s) = c.league.clone() else { return Err(crate::i18n::Msg::new("career.noSeason", "This career has no season.").en()) };
    // the Open season's nights not played yet go; Main's come in
    let ids: Vec<String> = s.fixtures.iter().map(super::season::night_id).collect();
    c.nights.retain(|n| n.state == "done" || !(ids.contains(&n.id) || (n.id.starts_with('s') || n.id.starts_with('r')) && n.kind != "tryout" && n.id[1..].parse::<u32>().is_ok()));
    let others = super::ladder::clans_for(c, "main");
    let name = super::ladder::league_name_in(c, "main");
    let rival = others.first().cloned().unwrap_or_default();
    let game = c.game.clone();
    super::season::start_with(c, others, &name, "main", &rival, &|m| super::map_for(&game, m));
    let mut k = get(c);
    k.started_up = true;
    put(c, &k);
    super::story::say(c, "#clan", "you", "coop.irc.startedUp", json!({"league": name}), "");
    Ok(())
}

fn rid() -> String {
    crate::control::random_hex(4)
}

/// Stage 2: a vote on a plan pick; the bots give their opinions by personality
pub fn open_vote(c: &mut Career, kind: &str, night: &str, about: &str, options: Vec<String>) -> Result<String, String> {
    if !["plan", "veto"].contains(&kind) {
        return Err(crate::i18n::Msg::new("coop.badVoteKind", "Votes are on plan picks only (a side's opening plan, the map veto).").en());
    }
    if options.len() < 2 {
        return Err(crate::i18n::Msg::new("coop.voteOptions", "A vote needs two choices at least.").en());
    }
    let mut k = get(c);
    if k.votes.iter().any(|v| v.picked.is_none() && v.night == night && v.kind == kind) {
        return Err(crate::i18n::Msg::new("coop.voteOpen", "There's already a vote on that.").en());
    }
    let id = rid();
    // bots have opinions, not votes: aggressive ones lean to the first (the fast one), steady to the last
    let bots: Vec<(String, usize)> = c.players.iter().filter(|p| p.clan == c.clan.id && !p.bench && !is_human(p)).map(|p| {
        let lean = if p.stats.aggression >= 60 { 0 } else if p.stats.teamwork >= 70 { options.len() - 1 } else { (p.id.bytes().map(|b| b as usize).sum::<usize>()) % options.len() };
        (p.id.clone(), lean)
    }).collect();
    k.votes.push(Vote { id: id.clone(), kind: kind.into(), night: night.into(), about: about.into(), options, picks: BTreeMap::new(), bots, picked: None, at: crate::sys::now() as u64 });
    if k.votes.len() > 30 {
        k.votes.remove(0);
    }
    put(c, &k);
    super::story::say(c, "#clan", "you", "coop.irc.voteOpen", json!({"about": about}), night);
    Ok(id)
}

/// Stage 2: the captain picks. Binding (a setting, plan picks only): the people's majority stands
pub fn close_vote(c: &mut Career, vid: &str, pick: Option<usize>) -> Result<(), String> {
    let mut k = get(c);
    let binding = k.binding;
    let v = k.votes.iter_mut().find(|v| v.id == vid && v.picked.is_none()).ok_or_else(|| crate::i18n::Msg::new("coop.noVote", "That vote is closed or gone.").en())?;
    let tally = count(v);
    let people_top = {
        let mut t = vec![0usize; v.options.len()];
        for i in v.picks.values() {
            if let Some(x) = t.get_mut(*i) {
                *x += 1;
            }
        }
        let max = t.iter().copied().max().unwrap_or(0);
        (max > 0 && t.iter().filter(|x| **x == max).count() == 1).then(|| t.iter().position(|x| *x == max).unwrap_or(0))
    };
    let picked = match (binding && v.kind == "plan", people_top, pick) {
        (true, Some(top), _) => top,
        (_, _, Some(p)) if p < v.options.len() => p,
        _ => tally.iter().enumerate().max_by_key(|(_, n)| **n).map(|(i, _)| i).unwrap_or(0),
    };
    v.picked = Some(picked);
    let (about, choice, night) = (v.about.clone(), v.options[picked].clone(), v.night.clone());
    let ignored: Vec<String> = v.picks.iter().filter(|(_, i)| **i != picked).map(|(m, _)| m.clone()).collect();
    put(c, &k);
    super::story::say(c, "#clan", "you", "coop.irc.votePicked", json!({"about": about, "pick": choice}), &night);
    // the Locker room reacts (within the events limits: one line, no event)
    if let Some(m) = ignored.first().and_then(|m| link::mate(m)) {
        if let Some(p) = player_of(c, &m.id).map(|p| p.id.clone()) {
            super::story::remember(c, &p, "coop.memories.overruled", json!({"about": about}), -1, &night);
        }
    }
    Ok(())
}

pub fn answer_suggestion(c: &mut Career, sid: &str, take: bool, why: &str) -> Result<(), String> {
    let mut k = get(c);
    let s = k.suggestions.iter_mut().find(|s| s.id == sid && s.taken.is_none()).ok_or_else(|| crate::i18n::Msg::new("coop.noSuggestion", "That suggestion was answered or is gone.").en())?;
    s.taken = Some(take);
    s.why = why.into();
    let (from, text) = (s.from.clone(), s.text.clone());
    put(c, &k);
    let who = player_of(c, &from).map(|p| p.id.clone()).unwrap_or_default();
    super::story::say(c, "#clan", "you", if take { "coop.irc.suggestionTaken" } else { "coop.irc.suggestionNot" }, json!({"text": text, "why": why, "who": c.player(&who).map(|p| p.name.clone()).unwrap_or_default()}), "");
    Ok(())
}

// ---- the friend's actions (through link.rs's guard) -----------------------------------------

/// The friend's career, open, with co-op still on (anything else: refused)
fn their_career(m: &Mate) -> Result<Career, String> {
    let c = super::load(&m.career).map_err(|_| crate::i18n::Msg::new("coop.careerGone", "The host's career isn't there any more.").en())?;
    if !is_on(&c) {
        return Err(crate::i18n::Msg::new("coop.off", "The host turned co-op off for this career.").en());
    }
    Ok(c)
}

fn their_change<T>(m: &Mate, f: impl FnOnce(&mut Career) -> Result<T, String>) -> Result<(T, Career), String> {
    change(&m.career, |c| {
        if !is_on(c) {
            return Err(crate::i18n::Msg::new("coop.off", "The host turned co-op off for this career.").en());
        }
        // (removed while this request was on its way: nothing of theirs is made or changed)
        if link::mate(&m.id).is_none() {
            return Err(crate::i18n::Msg::new("coop.notAMate", "That friend isn't in the clan any more.").en());
        }
        f(c)
    })
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct MakeReq {
    pub name: String,
    pub country: String,
    pub age: u8,
    pub pos: String,
    pub gun: String,
    pub bio: String,
    pub gender: String,
    pub stats: super::save::Stats,
}

/// A friend makes their player (once; afterwards only the look and position change, within limits)
pub fn make_player(c: &mut Career, m: &Mate, r: &MakeReq) -> Result<String, String> {
    let f = super::rosters::PlayerFile { format: "lsplayer".into(), version: 1, name: r.name.clone(), country: r.country.clone(), age: r.age, pos: r.pos.clone(), gun: r.gun.clone(), traits: String::new(), bio: plain(&r.bio, 240), pitch: 100, stats: r.stats.clone(), gender: r.gender.clone(), arch: String::new(), voice: String::new(), ..Default::default() };
    let me = c.clan.id.clone();
    if let Some(pid) = player_of(c, &m.id).map(|p| p.id.clone()) {
        // the look and position: name, country, age, position, gun, bio (the points stay)
        let made = super::rosters::player_from(&f, &pid, &me)?;
        if c.players.iter().any(|p| p.id != pid && p.clan == me && p.name.eq_ignore_ascii_case(&made.name)) {
            return Err(crate::i18n::Msg::new("coop.nameTaken", "Someone in the clan already has that name.").en());
        }
        let p = c.player_mut(&pid).expect("their player");
        p.name = made.name;
        p.region = made.region;
        p.age = made.age;
        p.pos = made.pos;
        p.gun = made.gun;
        match made.extra.get("bio") {
            Some(b) => p.extra.insert("bio".into(), b.clone()),
            None => p.extra.remove("bio"),
        };
        // (the look: man, woman, or the career's mix)
        match made.extra.get("g") {
            Some(g) => p.extra.insert("g".into(), g.clone()),
            None => p.extra.remove("g"),
        };
        let gfile = super::people::GENDER_FROM_FILE;
        match made.extra.get(gfile) {
            Some(g) => p.extra.insert(gfile.into(), g.clone()),
            None => p.extra.remove(gfile),
        };
        return Ok(pid);
    }
    if super::tryouts::full(c) {
        return Err(super::tryouts::full_msg(c));
    }
    let pid = format!("coop-{}", m.id);
    let mut p = super::rosters::player_from(&f, &pid, &me)?;
    if c.players.iter().any(|x| x.clan == me && x.name.eq_ignore_ascii_case(&p.name)) {
        return Err(crate::i18n::Msg::new("coop.nameTaken", "Someone in the clan already has that name.").en());
    }
    // (the gated budget: 260 points in Open, growing to 340)
    super::budget::fit(c, &mut p);
    p.extra.remove("voice");
    p.extra.insert("coop".into(), json!(m.id));
    // in the five when there's room, else on the bench (the captain sets the five)
    let starters = c.players.iter().filter(|x| x.clan == me && !x.bench).count();
    p.bench = starters >= super::tryouts::NEED;
    let name = p.name.clone();
    c.players.push(p);
    super::story::say(c, "#clan", "you", "coop.irc.joined", json!({"name": name}), "");
    Ok(pid)
}

/// Rate limit for friends' chat lines: per friend, the last minute's times
fn may_say(mate: &str) -> bool {
    static SAID: std::sync::Mutex<Option<BTreeMap<String, Vec<u64>>>> = std::sync::Mutex::new(None);
    let t = crate::sys::now() as u64;
    let mut g = SAID.lock().unwrap_or_else(|e| e.into_inner());
    let v = g.get_or_insert_with(BTreeMap::new).entry(mate.to_string()).or_default();
    v.retain(|x| t < x + 60);
    if v.len() >= SAY_PER_MINUTE {
        return false;
    }
    v.push(t);
    true
}

pub fn friend_action(path: &str, m: &Mate, b: &Value) -> Result<Value, String> {
    let s = |k: &str| b[k].as_str().unwrap_or("").to_string();
    match path {
        "player" => {
            let r: MakeReq = serde_json::from_value(b.clone()).map_err(|_| crate::i18n::Msg::new("coop.badPlayer", "That player can't be read.").en())?;
            let (pid, _) = their_change(m, |c| make_player(c, m, &r))?;
            let _ = link::update(&m.id, |x| x.player = pid.clone());
            Ok(json!({"ok": true, "player": pid}))
        }
        "ready" => {
            let night = s("night");
            let answer = match s("answer").as_str() {
                "ready" => "ready",
                "cant" => "cant",
                _ => return Err(crate::i18n::Msg::new("coop.badAnswer", "Ready or can't.").en()),
            };
            their_change(m, |c| {
                let mut k = get(c);
                let r = k.ready.as_mut().filter(|r| r.night == night).ok_or_else(|| crate::i18n::Msg::new("coop.noReady", "There's no ready check right now.").en())?;
                let was = r.answers.insert(m.id.clone(), answer.into());
                put(c, &k);
                // (one line when they first say they can't, not one per click)
                if answer == "cant" && was.as_deref() != Some("cant") {
                    if let Some(p) = player_of(c, &m.id).map(|p| p.id.clone()) {
                        super::story::say(c, "#clan", &p, "coop.irc.cant", json!({}), &night);
                    }
                }
                Ok(())
            })?;
            Ok(json!({"ok": true}))
        }
        "say" => {
            // (any language, as the host's own lines: R-034, S-016. Nothing of it goes into the
            // game; a bot's reply from the model is plain ASCII)
            let text = super::talk::line_text(&s("text"));
            if text.is_empty() {
                return Err(crate::i18n::Msg::new("career.typeSomething", "Type something first.").en());
            }
            if !may_say(&m.id) {
                return Err(crate::i18n::Msg::new("coop.slowDown", "Slow down a little: a few lines a minute.").en());
            }
            let (_, c) = their_change(m, |c| {
                let pid = player_of(c, &m.id).map(|p| p.id.clone()).ok_or_else(|| crate::i18n::Msg::new("coop.makeFirst", "Make your player first.").en())?;
                super::talk::say_raw(c, "#clan", &pid, &text, "");
                Ok(())
            })?;
            // a bot named in the line answers in his own words when AI Conversation is up (outside
            // the career's lock: the model takes a moment); otherwise the line just stands. What
            // the friend said to him is remembered as theirs (a promise, a plan, an ask...:
            // lockermem.rs; the model reads a line the rules can't place, when it's up)
            // (named the way the Locker room reads names: @nick, nick:, a name anywhere, a short form
            // or a close typo: irc.rs)
            // (v8b: a line that sounds really down gets the written support line, AI Conversation on or off; a clan bot
            // answers it even when nobody was named)
            let support = crate::smartchat::support_for(&text, &[], false, &crate::smartchat::reply::app_lang(), c.messages.len());
            let named = super::irc::read(&c, "#clan", &text).all().into_iter().filter_map(|id| c.player(&id)).find(|p| p.clan == c.clan.id && !is_human(p));
            let bot = named.or_else(|| support.as_ref().and_then(|_| c.players.iter().find(|p| p.clan == c.clan.id && !is_human(p)))).map(|p| (p.id.clone(), p.name.clone()));
            // (someone down: the support line and nothing else - no model, nothing remembered from it)
            if let (Some(line), Some((bot, _))) = (&support, &bot) {
                let _ = their_change(m, |c| {
                    super::talk::say_raw(c, "#clan", bot, line, "");
                    Ok(())
                });
                return Ok(json!({"ok": true}));
            }
            if let Some((bot, name)) = bot {
                let up = crate::smartchat::ready_for_talk();
                let pid = player_of(&c, &m.id).map(|p| p.id.clone()).unwrap_or_default();
                let history: Vec<String> = clan_lines(&c).iter().rev().take(6).rev().map(|l| format!("<{}> {}", l["name"].as_str().unwrap_or(""), l["args"]["text"].as_str().unwrap_or(""))).collect();
                let reply = if up { super::talk::request_for(&c, &bot, &pid, &text, &history, &[], super::talk::rude_now()).and_then(|r| crate::smartchat::reply_now(&r)).map(|t| super::talk::own_words(&c, &bot, &t)) } else { None };
                let ask = |p: &str| crate::smartchat::complete_now(p, 16);
                let model: Option<&dyn Fn(&str) -> Option<String>> = if up { Some(&ask) } else { None };
                let (found, src) = super::lockermem::read_typed(&name, &text, reply.as_deref(), model);
                if reply.is_some() || !found.is_empty() {
                    let _ = their_change(m, |c| {
                        if let Some(reply) = &reply {
                            super::talk::say_raw(c, "#clan", &bot, reply, "");
                        }
                        super::lockermem::keep_found(c, &bot, &pid, found.clone(), src, reply.as_deref());
                        Ok(())
                    });
                }
            }
            Ok(json!({"ok": true}))
        }
        "available" => {
            let night = s("night");
            let answer = s("answer");
            if !["yes", "no", "maybe"].contains(&answer.as_str()) {
                return Err(crate::i18n::Msg::new("coop.badAvail", "Yes, no or maybe.").en());
            }
            their_change(m, |c| {
                if c.night(&night).map_or(true, |n| n.state == "done") {
                    return Err(crate::i18n::Msg::new("career.notTonight", "That night isn't the next one.").en());
                }
                let mut k = get(c);
                let mine = k.avail.entry(m.id.clone()).or_default();
                mine.insert(night.clone(), answer.clone());
                // (only nights still to come are kept)
                let open: Vec<String> = c.nights.iter().filter(|n| n.state != "done").map(|n| n.id.clone()).collect();
                mine.retain(|n, _| open.contains(n));
                put(c, &k);
                Ok(())
            })?;
            Ok(json!({"ok": true}))
        }
        "join" => {
            let c = their_career(m)?;
            nights::join_info(&c, m)
        }
        "steam" => {
            let host = crate::steam::own_steamid(None).map(|s| link::clean_steam(&s)).unwrap_or_default();
            link::fill_steam(&m.id, &s("steam"), &host)?;
            Ok(json!({"ok": true}))
        }
        "card" => {
            let c = their_career(m)?;
            card_for(&c, &s("night"))
        }
        "forget" => {
            // what the bots remember from what this friend said in #clan: one moment ("id"), or all
            // of theirs; never anyone else's (lockermem.rs)
            let one = b["id"].as_u64().map(|i| i as u32);
            let (gone, _) = their_change(m, |c| {
                let pid = player_of(c, &m.id).map(|p| p.id.clone()).ok_or_else(|| crate::i18n::Msg::new("coop.makeFirst", "Make your player first.").en())?;
                Ok(super::lockermem::forget(c, one, None, Some(&pid)))
            })?;
            Ok(json!({"ok": true, "forgot": gone}))
        }
        "crashed" => {
            // (once per night: nights.rs keeps who said so)
            if !nights::crashed(&m.career, &m.id) {
                return Ok(json!({"ok": true}));
            }
            their_change(m, |c| {
                if let Some(p) = player_of(c, &m.id).map(|p| p.id.clone()) {
                    super::story::say(c, "#clan", &p, "coop.irc.crashed", json!({}), "");
                }
                Ok(())
            })?;
            Ok(json!({"ok": true}))
        }
        "leave" => {
            // their player stays as a bot (the clan stays whole); the host can kick him as usual
            let file = super::load(&m.career).ok().and_then(|c| player_of(&c, &m.id).map(super::rosters::player_file));
            let hall = super::load(&m.career).ok().map(|c| hall_copy(&c));
            let _ = change(&m.career, |c| {
                let mut k = get(c);
                leave_player(c, &mut k, m, "bot", "left");
                if let Some(r) = k.ready.as_mut() {
                    r.answers.remove(&m.id);
                }
                put(c, &k);
                Ok(())
            });
            link::remove(&m.id)?;
            nights::revoke(&m.career, &m.steam);
            Ok(json!({"ok": true, "player": file, "hall": hall}))
        }
        // stage 2
        "vote" => {
            let vid = s("vote");
            let pick = b["pick"].as_u64().ok_or_else(|| crate::i18n::Msg::new("coop.badPick", "Pick one.").en())? as usize;
            their_change(m, |c| {
                let mut k = get(c);
                let v = k.votes.iter_mut().find(|v| v.id == vid && v.picked.is_none()).ok_or_else(|| crate::i18n::Msg::new("coop.noVote", "That vote is closed or gone.").en())?;
                if pick >= v.options.len() {
                    return Err(crate::i18n::Msg::new("coop.badPick", "Pick one.").en());
                }
                v.picks.insert(m.id.clone(), pick);
                put(c, &k);
                Ok(())
            })?;
            Ok(json!({"ok": true}))
        }
        "suggest" => {
            let kind = s("kind");
            if !["sign", "rest", "scrim", "other"].contains(&kind.as_str()) {
                return Err(crate::i18n::Msg::new("coop.badSuggestion", "That isn't a kind of suggestion.").en());
            }
            // (any language: the captain reads it on the co-op panel, nothing of it goes into the game)
            let text = crate::smartchat::reply::plain_any(&s("text"), SUGGEST_MAX);
            if text.is_empty() {
                return Err(crate::i18n::Msg::new("career.typeSomething", "Type something first.").en());
            }
            let (id, _) = their_change(m, |c| {
                let mut k = get(c);
                if k.suggestions.iter().filter(|s| s.from == m.id && s.taken.is_none()).count() >= 3 {
                    return Err(crate::i18n::Msg::new("coop.tooManySuggestions", "Wait for the captain to answer your open suggestions first.").en());
                }
                let id = rid();
                k.suggestions.push(Suggestion { id: id.clone(), from: m.id.clone(), kind: kind.clone(), text: text.clone(), taken: None, why: String::new(), at: crate::sys::now() as u64, week: c.week });
                if k.suggestions.len() > 60 {
                    k.suggestions.remove(0);
                }
                put(c, &k);
                Ok(id)
            })?;
            Ok(json!({"ok": true, "id": id}))
        }
        "offnight" => {
            let kind = s("kind");
            if !OFFNIGHT_KINDS.contains(&kind.as_str()) {
                return Err(crate::i18n::Msg::new("coop.badOffnight", "Aim practice, grenade practice or a pickup game.").en());
            }
            let minutes = b["minutes"].as_u64().unwrap_or(0).min(600) as u32;
            let numbers: Vec<u32> = b["numbers"].as_array().map(|a| a.iter().take(3).map(|x| x.as_u64().unwrap_or(0).min(999) as u32).collect()).unwrap_or_default();
            their_change(m, |c| apply_offnight(c, m, &kind, minutes, numbers))?;
            Ok(json!({"ok": true}))
        }
        "officer" => {
            if !m.officer {
                return Err(crate::i18n::Msg::new("coop.notOfficer", "Only an officer can do that.").en());
            }
            // (the friend's app sends its own "do" as the route: what the officer does is "do2")
            let sub = if b["do2"].is_string() { s("do2") } else { s("do") };
            match sub.as_str() {
                "ready-start" => {
                    let night = s("night");
                    their_change(m, |c| start_ready(c, &night))?;
                    Ok(json!({"ok": true}))
                }
                "lineup" => {
                    let (a, bb) = (s("a"), s("b"));
                    their_change(m, |c| super::lineup::swap(c, &a, &bb))?;
                    Ok(json!({"ok": true}))
                }
                _ => Err(crate::i18n::Msg::new("coop.notOfficer", "Only an officer can do that.").en()),
            }
        }
        _ => Err(crate::i18n::Msg::new("coop.badDo", "That isn't something the Co-op panel does.").en()),
    }
}

/// Stage 2: a friend's off-night counts like solo practice and pickups: a small nudge, capped a week
pub fn apply_offnight(c: &mut Career, m: &Mate, kind: &str, minutes: u32, numbers: Vec<u32>) -> Result<(), String> {
    record_offnight(c, &m.id, kind, minutes, numbers, "")?;
    // (the points budget their player is held to: no more than it from practice, as from real
    // nights (after_night); a Custom world has none)
    let budget = (!super::budget::custom_world(c)).then(|| super::budget::cap(c));
    if let Some(pid) = player_of(c, &m.id).map(|p| p.id.clone()) {
        let p = c.player_mut(&pid).expect("their player");
        // (aim practice: a bit of form; grenade practice: a point of utility while under the
        // budget; a pickup: a little morale)
        match kind {
            "aim" => p.extra.insert("form".into(), json!(form_plus(p.extra.get("form")))),
            "utility" => {
                let cap = p.extra.get("potential").and_then(|x| x["utility"].as_u64()).unwrap_or(99).clamp(1, 99) as u8;
                if budget.is_none_or(|b| super::budget::total(p) < b) {
                    p.stats.utility = (p.stats.utility + 1).min(cap.max(p.stats.utility));
                }
                None
            }
            _ => {
                p.morale = (p.morale + 1).clamp(-5, 5);
                None
            }
        };
        super::story::say(c, "#clan", &pid, &format!("coop.irc.{kind}"), json!({"minutes": minutes}), "");
    }
    Ok(())
}

/// +0.05 on the latest form rating (a first rating of 1.0 when there's none yet), at most 2.5
fn form_plus(old: Option<&Value>) -> Vec<f64> {
    let mut f: Vec<f64> = old.and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default();
    if f.is_empty() {
        f.push(1.0);
    }
    if let Some(last) = f.last_mut() {
        *last = ((*last + 0.05) * 100.0).round() / 100.0;
        *last = last.min(2.5);
    }
    f
}

/// The week's cap, the ten minutes, the list: shared by friends' and the host's off-nights
fn record_offnight(c: &mut Career, who: &str, kind: &str, minutes: u32, numbers: Vec<u32>, session: &str) -> Result<(), String> {
    if !OFFNIGHT_KINDS.contains(&kind) {
        return Err(crate::i18n::Msg::new("coop.badOffnight", "Aim practice, grenade practice or a pickup game.").en());
    }
    let mut k = get(c);
    let week = super::events::abs_week(c);
    if k.offnights.iter().filter(|o| o.from == who && o.week == week).count() >= OFFNIGHTS_PER_WEEK {
        return Err(crate::i18n::Msg::new("coop.offnightCap", "That's enough off-nights for this week. Rest counts too.").en());
    }
    if minutes < 10 {
        return Err(crate::i18n::Msg::new("coop.offnightShort", "An off-night counts from ten minutes.").en());
    }
    if !session.is_empty() && k.offnights.iter().any(|o| o.session == session) {
        return Err(crate::i18n::Msg::new("coop.offnightTwice", "That session already counted.").en());
    }
    k.offnights.push(OffNight { from: who.into(), kind: kind.into(), minutes, numbers: numbers.into_iter().take(3).map(|x| x.min(999)).collect(), week, at: crate::sys::now() as u64, session: session.into() });
    if k.offnights.len() > 80 {
        k.offnights.remove(0);
    }
    put(c, &k);
    Ok(())
}

/// The host's own off-night (Practice > a session of 10+ active minutes): the same rule as a
/// friend's, on the person's own record (`c.extra["you"]`: form from their nights, utility)
pub fn apply_own_offnight(c: &mut Career, kind: &str, minutes: u32, numbers: Vec<u32>, session: &str) -> Result<(), String> {
    if kind == "pickup" {
        return Err(crate::i18n::Msg::new("coop.badOffnight", "Aim practice, grenade practice or a pickup game.").en());
    }
    record_offnight(c, "you", kind, minutes, numbers, session)?;
    let mut you = c.extra.get("you").cloned().unwrap_or_else(|| json!({}));
    if kind == "aim" {
        you["form"] = json!(form_plus(you.get("form")));
    } else {
        you["utility"] = json!(you["utility"].as_u64().unwrap_or(0) + 1);
    }
    c.extra.insert("you".into(), you);
    super::story::say(c, "#clan", "you", &format!("coop.irc.{kind}"), json!({"minutes": minutes}), "");
    Ok(())
}

/// The Hall of Fame copy a friend's app keeps ("played in"): the clan, the people, the settings
pub fn hall_copy(c: &Career) -> Value {
    let k = get(c);
    let people: Vec<Value> = std::iter::once(json!({"name": k.host, "host": true})).chain(c.players.iter().filter(|p| p.clan == c.clan.id && is_human(p)).map(|p| json!({"name": p.name, "pos": p.pos}))).collect();
    let done: Vec<&Night> = c.nights.iter().filter(|n| n.state == "done" && n.kind == "match").collect();
    let (w, l) = done.iter().filter_map(|n| n.result.as_ref()).fold((0, 0), |(w, l), r| if r.score[0] > r.score[1] { (w + 1, l) } else if r.score[0] < r.score[1] { (w, l + 1) } else { (w, l) });
    json!({"kind": "coop", "career": c.id, "clan": c.clan.name, "tag": c.clan.tag, "game": c.game, "year": c.year, "season": c.season, "people": people,
        "bots": c.players.iter().filter(|p| p.clan == c.clan.id && !is_human(p)).map(|p| p.name.clone()).collect::<Vec<_>>(),
        "settings": {"people": people_count(c), "consequences": super::consequences::level(c), "pace": c.pace, "host": k.host, "balance": k.balance},
        "wins": w, "losses": l, "ladder": super::ladder::history(c), "custom": super::budget::custom_world(c)})
}

/// Whether a career ever was co-op (friends in it, or co-op on)
pub fn was_coop(c: &Career) -> bool {
    let k = get(c);
    k.on || !k.former.is_empty() || c.players.iter().any(is_human)
}

/// The Hall of Fame split: solo entries, and the Co-op clans tab (this computer's co-op careers that
/// aren't Custom worlds, and the copies of clans this person played in as a friend)
pub fn hall_split(all: Vec<Value>, root: &std::path::Path) -> (Vec<Value>, Vec<Value>) {
    let mut ids: Vec<String> = vec![];
    let mut coop: Vec<Value> = vec![];
    for e in std::fs::read_dir(root).into_iter().flatten().flatten() {
        let Some((c, _)) = super::save::load_from(&e.path()) else { continue };
        if was_coop(&c) {
            ids.push(c.id.clone());
            if !super::budget::custom_world(&c) {
                let mut h = hall_copy(&c);
                h["legacies"] = json!(all.iter().filter(|x| x["career"] == json!(c.id)).cloned().collect::<Vec<_>>());
                coop.push(h);
            }
        }
    }
    coop.extend(friend::hall().into_iter().filter(|h| h["custom"].as_bool() != Some(true)));
    let solo = all.into_iter().filter(|x| !x["career"].as_str().is_some_and(|id| ids.iter().any(|i| i == id))).collect();
    (solo, coop)
}

// ---- routes ---------------------------------------------------------------------------------

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.expect("coop task")
}

/// The host: the Co-op panel
async fn api_host_get(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || match super::load(&id) {
        Ok(c) => ok(host_view(&c)),
        Err(e) => err(e),
    })
    .await
}

/// The host: a change on the Co-op panel. Invites, removing people and starting nights are the
/// app window's only (not the phone's): MCP asks the person first (mcp/routes.rs)
async fn api_host_post(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<Extension<crate::server::OnComputer>>, Json(b): Json<Value>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let computer_only = matches!(b["do"].as_str().unwrap_or(""), "on" | "invite" | "remove" | "reach" | "open-ports" | "start-night" | "rejoin");
    if computer_only && on.is_none() {
        return forbidden();
    }
    blocking(move || match host_action(&st, &id, &b) {
        Ok(v) => ok(v),
        Err(e) => err(e),
    })
    .await
}

#[derive(Deserialize)]
struct RedeemReq {
    invite: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    steam: String,
    #[serde(default)]
    version: String,
}

/// A friend's app joining with an invite (link.rs's guard: no key yet)
async fn api_redeem(Json(req): Json<RedeemReq>) -> Reply {
    if !crate::control::same_series(&req.version, crate::control::VERSION) {
        return err(crate::i18n::Msg::new("coop.versions", "The host has {{version}}: you both need the same Loner-Strike version (the first two numbers) to play together.").arg("version", &crate::control::VERSION).en());
    }
    blocking(move || {
        // (a friend can't claim the host's own SteamID: removing them would kick the host)
        let host = crate::steam::own_steamid(None).map(|s| link::clean_steam(&s)).unwrap_or_default();
        if !host.is_empty() && crate::control::common::same_steamid(&link::clean_steam(&req.steam), &host) {
            return err(crate::i18n::Msg::new("coop.hostsSteam", "That's the host's own Steam account: join from your own Steam.").en());
        }
        let may = |career: &str| -> Result<(), String> {
            let c = super::load(career).map_err(|_| crate::i18n::Msg::new("coop.careerGone", "The host's career isn't there any more.").en())?;
            if !is_on(&c) {
                return Err(crate::i18n::Msg::new("coop.off", "The host turned co-op off for this career.").en());
            }
            if super::consequences::dead(&c).is_some() {
                return Err(crate::i18n::Msg::new("coop.deadClan", "This clan is gone: co-op can't start in it.").en());
            }
            Ok(())
        };
        match link::redeem(&req.invite, &req.name, &req.steam, &req.version, &may) {
            Ok((m, key)) => {
                let c = super::load(&m.career).ok();
                let _ = change(&m.career, |c| {
                    super::story::say(c, "#clan", "you", "coop.irc.invited", json!({"name": m.name}), "");
                    Ok(())
                });
                ok(json!({"ok": true, "key": key, "mate": m.id, "career": c.as_ref().map(|c| json!({"clan": c.clan.name, "tag": c.clan.tag, "game": c.game, "host": get(c).host}))}))
            }
            Err(e) => err(e),
        }
    })
    .await
}

async fn api_friend_view(mate: Option<Extension<Clanmate>>) -> Reply {
    let Some(Extension(Clanmate(m))) = mate else { return forbidden() };
    blocking(move || match their_career(&m) {
        Ok(c) => ok(friend_view(&c, &m)),
        Err(e) => err(e),
    })
    .await
}

macro_rules! friend_post {
    ($name:ident, $path:literal) => {
        async fn $name(mate: Option<Extension<Clanmate>>, body: Option<Json<Value>>) -> Reply {
            let Some(Extension(Clanmate(m))) = mate else { return forbidden() };
            let b = body.map(|Json(v)| v).unwrap_or(json!({}));
            blocking(move || match friend_action($path, &m, &b) {
                Ok(v) => ok(v),
                Err(e) => err(e),
            })
            .await
        }
    };
}

friend_post!(api_friend_player, "player");
friend_post!(api_friend_ready, "ready");
friend_post!(api_friend_say, "say");
friend_post!(api_friend_join, "join");
friend_post!(api_friend_leave, "leave");
friend_post!(api_friend_available, "available");
friend_post!(api_friend_crashed, "crashed");
friend_post!(api_friend_vote, "vote");
friend_post!(api_friend_suggest, "suggest");
friend_post!(api_friend_offnight, "offnight");
friend_post!(api_friend_officer, "officer");
friend_post!(api_friend_card, "card");
friend_post!(api_friend_forget, "forget");
friend_post!(api_friend_steam, "steam");

/// The app window's routes (the host's panel, and the friend's own side: friend.rs)
pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/career/:id/coop", axum::routing::get(api_host_get).post(api_host_post))
        .merge(friend::local_routes())
}

/// The sharing listener's co-op routes (only through link.rs's guard)
pub fn share_routes() -> Router<Shared> {
    Router::new()
        .route("/api/coop/redeem", post(api_redeem))
        .route("/api/coop/friend/view", axum::routing::get(api_friend_view))
        .route("/api/coop/friend/player", post(api_friend_player))
        .route("/api/coop/friend/ready", post(api_friend_ready))
        .route("/api/coop/friend/say", post(api_friend_say))
        .route("/api/coop/friend/join", post(api_friend_join))
        .route("/api/coop/friend/leave", post(api_friend_leave))
        .route("/api/coop/friend/available", post(api_friend_available))
        .route("/api/coop/friend/crashed", post(api_friend_crashed))
        .route("/api/coop/friend/vote", post(api_friend_vote))
        .route("/api/coop/friend/suggest", post(api_friend_suggest))
        .route("/api/coop/friend/offnight", post(api_friend_offnight))
        .route("/api/coop/friend/officer", post(api_friend_officer))
        .route("/api/coop/friend/card", post(api_friend_card))
        .route("/api/coop/friend/forget", post(api_friend_forget))
        .route("/api/coop/friend/steam", post(api_friend_steam))
}

#[cfg(test)]
mod tests;
