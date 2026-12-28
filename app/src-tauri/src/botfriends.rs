//! Bot friends (2.0.0, docs/notes/BotFriends.md): bots you like or made, kept as friends you
//! invite to games in Play and meet in Career (first recruits, ringers).
//!
//! - The list: `<app dir>/botfriends.json`, at most 32 friends and 8 invited at once. A friend is
//!   a `.lsplayer` card (career::rosters::PlayerFile, with `arch`) plus what stays on this
//!   computer: kind (`bot` met in a game, `made`, `real` made after a real player), invited,
//!   always bring, team (with / against / random), when added, the shared history.
//! - The game's files (addons/amxmodx/data/gamemodes of the local game), written on every change
//!   and before every Play start: botfriends.ini (who they are for gm_people, and the list for
//!   gamemodes) and friends_profiles.db (the invited ones' bot profiles). At a Play start with
//!   someone invited (never a Career night), BotProfile_Friends.db = those profiles + the bot
//!   style's file, used as bot_profile_db.
//! - Read when the list is fetched: friend_events.txt (gm_people: `/friend` adds, unfriends; then
//!   emptied) and last_game.ini (who was in your last game; the friends' history from it).
//! - Friends are NOT stronger than strangers: a friend's skill comes from its card the same way a
//!   Career night does it (career::night::profile_skill).
//!
//! App window only. Errors are `{ok: false, error}` with status 200.

use crate::career::night;
use crate::career::rosters::{self, PlayerFile};
use crate::career::save::{Player, Stats};
use crate::server::Shared;
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const MAX_FRIENDS: usize = 32;
pub const MAX_INVITED: usize = 8;
const STORE_FILE: &str = "botfriends.json";
/// (not friends.ini: that's the server name and password of Server settings' Friends tab, gamesecrets.rs)
pub const FRIENDS_INI: &str = "botfriends.ini";
pub const PROFILES_FILE: &str = "friends_profiles.db";
pub const COMPOSED_FILE: &str = "BotProfile_Friends.db";
pub const LAST_GAME_FILE: &str = "last_game.ini";
pub const EVENTS_FILE: &str = "friend_events.txt";
/// where the plugins' files are, in the game folder
pub const DATA_DIR: &str = "addons/amxmodx/data/gamemodes";
pub const KINDS: &[&str] = &["bot", "made", "real"];
pub const TEAMS: &[&str] = &["with", "against", "random"];
/// how many unfriend notes are kept
const MAX_NOTES: usize = 5;

static LOCK: Mutex<()> = Mutex::new(());

/// What you and a friend did together (from last_game.ini)
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct History {
    /// games together
    pub games: u32,
    /// last played together (unix seconds)
    pub last: u64,
    /// what they think of you (gm_people's rel, -5..5)
    pub affinity: i8,
    /// their kills and deaths in your games together
    pub kills: u32,
    pub deaths: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Friend {
    pub id: String,
    pub card: PlayerFile,
    /// "bot", "made" or "real"
    pub kind: String,
    pub invited: bool,
    pub always: bool,
    /// "with", "against" or "random"
    pub team: String,
    pub added: u64,
    pub history: History,
}

/// A friend who unfriended you (shown once in Play until dismissed)
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Note {
    pub name: String,
    /// "tk" or "insult"
    pub reason: String,
    pub at: u64,
}

/// The last game counted into the history: a game goes on being written at each round end, so
/// the same game again only adds what's new
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Counted {
    pub game: String,
    pub when: u64,
    /// name (lowercase) -> kills, deaths counted so far
    pub per: Vec<(String, u32, u32)>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Store {
    pub version: u32,
    pub friends: Vec<Friend>,
    pub notes: Vec<Note>,
    pub counted: Counted,
    /// the next friend id's number
    pub next: u32,
}

impl Store {
    pub fn invited(&self) -> usize {
        self.friends.iter().filter(|f| f.invited).count()
    }
    pub fn find(&self, name: &str) -> Option<&Friend> {
        self.friends.iter().find(|f| f.card.name.eq_ignore_ascii_case(name.trim()))
    }
    fn fresh_id(&mut self) -> String {
        self.next = self.next.max(self.friends.len() as u32) + 1;
        loop {
            let id = format!("f{}", self.next);
            if !self.friends.iter().any(|f| f.id == id) {
                return id;
            }
            self.next += 1;
        }
    }
}


fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ---- the saved list ---------------------------------------------------------------------

pub fn store_path() -> PathBuf {
    crate::sys::app_dir().join(STORE_FILE)
}

pub fn load(path: &Path) -> Store {
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn save(path: &Path, s: &Store) -> Result<(), String> {
    let mut s = s.clone();
    s.version = 1;
    let text = serde_json::to_string_pretty(&s).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(path, text.as_bytes()).map_err(|e| crate::i18n::Msg::new("botfriends.couldntSave", "Couldn't save your bot friends ({{reason}}).").arg("reason", &e).en())
}

/// A card made fair (career::rosters::player_from: the name cleaned, stats within the budget)
pub fn fair_card(card: &PlayerFile) -> Result<PlayerFile, String> {
    // (a | in a name is a / everywhere the plugins write it: "GG | Glacier" is "GG / Glacier")
    let mut card = card.clone();
    card.name = card.name.replace('|', "/");
    let card = &card;
    let p = rosters::player_from(card, "friend", "")?;
    let mut f = rosters::player_file(&p);
    // (no gender given stays open: Career's slider decides)
    if card.gender != "f" && card.gender != "m" {
        f.gender = String::new();
    }
    Ok(f)
}

/// A friend's card as a Career player (its own level, its own person)
pub fn player_of(card: &PlayerFile, id: &str, clan: &str) -> Result<Player, String> {
    rosters::player_from(card, id, clan)
}

/// Adds a friend: the card made fair, the name not taken, at most 32
pub fn add(s: &mut Store, card: &PlayerFile, kind: &str, at: u64) -> Result<String, String> {
    if s.friends.len() >= MAX_FRIENDS {
        return Err(crate::i18n::Msg::new("botfriends.full", "You have 32 friends already. Remove one first.").en());
    }
    let card = fair_card(card)?;
    if s.find(&card.name).is_some() {
        return Err(crate::i18n::Msg::new("botfriends.already", "That one is your friend already.").en());
    }
    let kind = if KINDS.contains(&kind) { kind } else { "made" };
    let id = s.fresh_id();
    s.friends.push(Friend { id: id.clone(), card, kind: kind.into(), team: "random".into(), added: at, ..Default::default() });
    Ok(id)
}

/// What can change about a friend in the list
#[derive(Deserialize, Default, Debug)]
pub struct Change {
    pub invited: Option<bool>,
    pub always: Option<bool>,
    pub team: Option<String>,
    /// the mic habit on the card: "loves", "sometimes", "rarely", or "auto" (worked out from the card)
    pub mic: Option<String>,
    /// a man or a woman: "m", "f", or "" (automatic: by the name and the Men and women slider in a
    /// game, the career's own slider in Career)
    pub gender: Option<String>,
    /// the card's voice from the voice pack: an id, or "" / "auto" (the game picks one by the name).
    /// Only a voice of the card's sex; a change of sex that the voice doesn't fit sets it back to "".
    pub voice: Option<String>,
}

pub fn update(s: &mut Store, id: &str, ch: &Change) -> Result<(), String> {
    let invited_now = s.invited();
    let f = s.friends.iter_mut().find(|f| f.id == id).ok_or_else(|| crate::i18n::Msg::new("botfriends.gone", "That friend isn't in your list anymore.").en())?;
    if let Some(t) = &ch.team {
        if !TEAMS.contains(&t.as_str()) {
            return Err(crate::i18n::Msg::new("botfriends.badTeam", "A friend plays with you, against you, or on a random team.").en());
        }
        f.team = t.clone();
    }
    // (always bring means invited)
    let want = ch.invited.or(ch.always.filter(|a| *a));
    if let Some(inv) = want {
        if inv && !f.invited && invited_now >= MAX_INVITED {
            return Err(crate::i18n::Msg::new("botfriends.maxInvited", "8 friends can come at once. Uncheck one first.").en());
        }
        f.invited = inv;
        if !inv {
            f.always = false;
        }
    }
    if let Some(a) = ch.always {
        f.always = a && f.invited;
    }
    if let Some(m) = &ch.mic {
        if m != "auto" && !crate::botvoice::HABITS.contains(&m.as_str()) {
            return Err(crate::i18n::Msg::new("botfriends.badMic", "A mic habit is loves talking, sometimes, rarely, or automatic.").en());
        }
        f.card.mic = if m == "auto" { String::new() } else { m.clone() };
    }
    if let Some(g) = &ch.gender {
        if !["", "m", "f"].contains(&g.as_str()) {
            return Err(crate::i18n::Msg::new("botfriends.badGender", "A man or a woman is man, woman, or automatic.").en());
        }
        f.card.gender = g.clone();
        // (a voice of the other sex, or with the sex left automatic, isn't kept: Automatic)
        if !f.card.voice.is_empty() {
            let sex = crate::botvoice::pack::list().into_iter().find(|v| v.id == f.card.voice).map(|v| v.sex);
            if g.is_empty() || sex.is_some_and(|s| s != *g) {
                f.card.voice = String::new();
            }
        }
    }
    if let Some(v) = &ch.voice {
        if v.is_empty() || v == "auto" {
            f.card.voice = String::new();
        } else {
            if f.card.gender != "m" && f.card.gender != "f" {
                return Err(crate::i18n::Msg::new("botfriends.voiceNeedsSex", "Pick Man or Woman first: a voice is a man's or a woman's.").en());
            }
            let fits = crate::career::budget::valid_voice(v) && crate::botvoice::pack::list().iter().any(|x| x.id == *v && x.sex == f.card.gender);
            if !fits {
                return Err(crate::i18n::Msg::new("botfriends.voiceNoFit", "That voice doesn't fit: pick one of the same sex from the voice pack.").en());
            }
            f.card.voice = v.clone();
        }
    }
    Ok(())
}

/// A friend's mic habit as his card shows it: set on it, else worked out from it
pub fn friend_mic(f: &Friend) -> &'static str {
    crate::botvoice::habit_or(&f.card.mic, &f.card.name, &f.card.traits, Some(f.card.age))
}

/// (name in the game, mic habit) for the invited friends, as voice_pins
pub fn mic_habits(s: &Store) -> Vec<(String, &'static str)> {
    s.friends.iter().filter(|f| f.invited).filter_map(|f| player_of(&f.card, &f.id, "").ok().map(|p| (night::safe_name(&p.name), friend_mic(f)))).collect()
}

pub fn remove(s: &mut Store, id: &str) -> Result<Friend, String> {
    let i = s.friends.iter().position(|f| f.id == id).ok_or_else(|| crate::i18n::Msg::new("botfriends.gone", "That friend isn't in your list anymore.").en())?;
    Ok(s.friends.remove(i))
}

/// A friend as a .lsplayer file: the card only, never the history
pub fn export(s: &Store, id: &str) -> Result<PlayerFile, String> {
    let f = s.friends.iter().find(|f| f.id == id).ok_or_else(|| crate::i18n::Msg::new("botfriends.gone", "That friend isn't in your list anymore.").en())?;
    let mut card = f.card.clone();
    card.format = "lsplayer".into();
    card.version = 1;
    Ok(card)
}

/// A .lsplayer file's text as a new friend (kind made)
pub fn import(s: &mut Store, text: &str, at: u64) -> Result<String, String> {
    let r = rosters::parse(text)?;
    let bad = || crate::i18n::Msg::new("botfriends.onePlayer", "A friend comes from a .lsplayer file (one player).").en();
    let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| bad())?;
    if v["format"].as_str() != Some("lsplayer") || r.players.len() != 1 {
        return Err(bad());
    }
    add(s, &r.players[0], "made", at)
}

// ---- what gm_people writes --------------------------------------------------------------

/// Someone in your last game (last_game.ini)
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct LastPlayer {
    pub name: String,
    pub arch: String,
    pub traits: String,
    pub kills: u32,
    pub deaths: u32,
    pub rel: i8,
    pub fam: i32,
    pub bot: bool,
    pub friend: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct LastGame {
    pub map: String,
    pub mode: String,
    pub when: u64,
    pub players: Vec<LastPlayer>,
    /// a Career match's game (career=<match id>): the career's own people played in it
    pub career: bool,
}

fn num<T: std::str::FromStr + Default>(s: Option<&str>) -> T {
    s.and_then(|v| v.trim().parse().ok()).unwrap_or_default()
}

pub fn parse_last_game(text: &str) -> Option<LastGame> {
    let mut g = LastGame::default();
    let mut players = false;
    for l in text.lines() {
        let l = l.trim();
        if l.is_empty() || l.starts_with(';') || l.starts_with("//") {
            continue;
        }
        if l.starts_with('[') {
            players = l.eq_ignore_ascii_case("[players]");
            continue;
        }
        if !players {
            if let Some((k, v)) = l.split_once('=') {
                match k.trim() {
                    "map" => g.map = v.trim().chars().take(31).collect(),
                    "mode" => g.mode = v.trim().chars().take(31).collect(),
                    "when" => g.when = num(Some(v)),
                    // (a Career match's game: gm_people writes its match id)
                    "career" => g.career = !v.trim().is_empty(),
                    _ => {}
                }
            }
            continue;
        }
        let f: Vec<&str> = l.split('|').collect();
        let name = night::safe_name(&f[0].replace('|', "/"));
        if name.is_empty() || g.players.len() >= 32 {
            continue;
        }
        g.players.push(LastPlayer {
            name,
            arch: rosters::clean_arch(f.get(1).copied().unwrap_or("")),
            // (every trait, two long hobbies and the numbers: gm_people's PERSON_TRAITS, 320)
            traits: f.get(2).map(|t| t.chars().take(320).collect()).unwrap_or_default(),
            kills: num(f.get(3).copied()),
            deaths: num(f.get(4).copied()),
            rel: num::<i8>(f.get(5).copied()).clamp(-5, 5),
            fam: num(f.get(6).copied()),
            bot: f.get(7).map(|v| v.trim() == "1").unwrap_or(false),
            friend: f.get(8).map(|v| v.trim() == "1").unwrap_or(false),
        });
    }
    (!g.players.is_empty() || !g.map.is_empty()).then_some(g)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Add { name: String, arch: String, traits: String, at: u64 },
    Unfriend { name: String, reason: String, at: u64 },
}

pub fn parse_events(text: &str) -> Vec<Event> {
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.trim().split('|').collect();
            match f.first().copied() {
                Some("add") if f.len() >= 2 => Some(Event::Add { name: night::safe_name(f[1]), arch: rosters::clean_arch(f.get(2).copied().unwrap_or("")), traits: f.get(3).unwrap_or(&"").to_string(), at: num(f.get(4).copied()) }),
                Some("unfriend") if f.len() >= 2 => Some(Event::Unfriend { name: night::safe_name(f[1]), reason: if f.get(2).map(|r| r.trim()) == Some("insult") { "insult".into() } else { "tk".into() }, at: num(f.get(3).copied()) }),
                _ => None,
            }
        })
        .filter(|e| match e {
            Event::Add { name, .. } | Event::Unfriend { name, .. } => !name.is_empty(),
        })
        .collect()
}

/// A bot's card from what gm_people says about it: the archetype, its traits (style= gives the
/// position), and aim= reflexes= aggression= teamwork= (and a Career player's utility=) as its
/// numbers (nerve from its temper);
/// made fair like any card
pub fn card_from_people(name: &str, arch: &str, traits: &str) -> PlayerFile {
    let mut stats = Stats { aim: 60, reflexes: 60, nerve: 62, teamwork: 60, aggression: 50, utility: 60 };
    let mut kept = vec![];
    for t in traits.split_whitespace() {
        let Some((k, v)) = t.split_once('=') else { continue };
        let n = || v.parse::<u8>().ok().map(|x| x.min(100));
        match k {
            "aim" => stats.aim = n().unwrap_or(stats.aim),
            "reflexes" => stats.reflexes = n().unwrap_or(stats.reflexes),
            "aggression" => stats.aggression = n().unwrap_or(stats.aggression),
            "teamwork" => stats.teamwork = n().unwrap_or(stats.teamwork),
            "utility" => stats.utility = n().unwrap_or(stats.utility),
            _ => {
                if k == "temper" {
                    stats.nerve = match v {
                        "chill" => 75,
                        "tilty" => 50,
                        _ => 62,
                    };
                }
                kept.push(t.to_string());
            }
        }
    }
    let style = kept.iter().find_map(|t| t.strip_prefix("style=")).unwrap_or("").to_string();
    // (a card keeps 8 traits: the ones that make the person first; region goes in the country,
    // hobbies, role and skill are rolled from the name again)
    const ORDER: [&str; 8] = ["style", "temper", "humor", "warmth", "talk", "ego", "age", "skill"];
    let region = kept.iter().find_map(|t| t.strip_prefix("region=")).unwrap_or("").to_string();
    kept.retain(|t| t.split_once('=').is_some_and(|(k, _)| ORDER.contains(&k) && k != "age"));
    // (v8: one age= token, the youngest band any of its age= words names, any case: rosters::reconcile_age)
    let (age, one) = crate::career::rosters::reconcile_age(0, traits);
    let age = if one.split_whitespace().any(|t| t.starts_with("age=")) { age } else { 20 };
    kept.extend(one.split_whitespace().filter(|t| t.starts_with("age=")).map(String::from));
    kept.sort_by_key(|t| ORDER.iter().position(|k| t.starts_with(&format!("{k}="))).unwrap_or(9));
    kept.dedup_by(|a, b| a.split('=').next() == b.split('=').next());
    let pos = match style.as_str() {
        "rusher" | "ninja" | "knifer" => "entry",
        "awper" => "awp",
        "lurker" | "roamer" => "lurk",
        "nader" | "objective" => "support",
        "careful" | "camper" => "anchor",
        _ => "support",
    };
    PlayerFile {
        format: "lsplayer".into(),
        version: 1,
        name: name.into(),
        country: region,
        // (v8: the age its age= trait says, so the AI's safety backups see a kid or a teen as one; 20 without one)
        age,
        pos: pos.into(),
        gun: if pos == "awp" { "awp".into() } else { "ak47".into() },
        traits: kept.join(" "),
        pitch: 100,
        stats,
        arch: rosters::clean_arch(arch),
        ..Default::default()
    }
}

/// gm_people's events into the list: `/friend` adds (while there's room), unfriends (the
/// friend goes, with a note). True when anything changed.
pub fn apply_events(s: &mut Store, events: &[Event], at: u64) -> bool {
    let mut changed = false;
    for e in events {
        match e {
            Event::Add { name, arch, traits, at: when } => {
                if s.find(name).is_none() && add(s, &card_from_people(name, arch, traits), "bot", if *when > 0 { *when } else { at }).is_ok() {
                    changed = true;
                }
            }
            Event::Unfriend { name, reason, at: when } => {
                if let Some(i) = s.friends.iter().position(|f| f.card.name.eq_ignore_ascii_case(name)) {
                    let f = s.friends.remove(i);
                    s.notes.push(Note { name: f.card.name, reason: reason.clone(), at: if *when > 0 { *when } else { at } });
                    let extra = s.notes.len().saturating_sub(MAX_NOTES);
                    s.notes.drain(..extra);
                    changed = true;
                }
            }
        }
    }
    changed
}

/// The last game into the friends' history. The same game written again (a later round: same
/// map and mode, nobody's numbers went down, within 3 hours) adds only what's new.
pub fn apply_last_game(s: &mut Store, g: &LastGame) -> bool {
    if g.when == 0 || g.when <= s.counted.when && s.counted.game == format!("{}|{}", g.map, g.mode) {
        return false;
    }
    let key = format!("{}|{}", g.map, g.mode);
    let before = |n: &str| s.counted.per.iter().find(|(x, _, _)| x == n).map(|(_, k, d)| (*k, *d));
    let same = s.counted.game == key
        && g.when >= s.counted.when
        && g.when - s.counted.when < 3 * 3600
        && g.players.iter().all(|p| before(&p.name.to_lowercase()).map_or(true, |(k, d)| p.kills >= k && p.deaths >= d));
    let mut per = vec![];
    for p in &g.players {
        let low = p.name.to_lowercase();
        let (k0, d0) = if same { before(&low).unwrap_or((0, 0)) } else { (0, 0) };
        let was_counted = same && before(&low).is_some();
        per.push((low, p.kills, p.deaths));
        if let Some(f) = s.friends.iter_mut().find(|f| f.card.name.eq_ignore_ascii_case(&p.name)) {
            if !was_counted {
                f.history.games += 1;
            }
            f.history.last = g.when;
            f.history.affinity = p.rel;
            f.history.kills += p.kills.saturating_sub(k0);
            f.history.deaths += p.deaths.saturating_sub(d0);
        }
    }
    // (what's counted changed even when no friend was in it: saved, so it isn't counted again)
    s.counted = Counted { game: key, when: g.when, per };
    true
}

// ---- the game's files --------------------------------------------------------------------

fn people_line(f: &Friend) -> String {
    let c = &f.card;
    let mut traits: Vec<String> = c.traits.split_whitespace().filter(|t| t.contains('=')).map(String::from).collect();
    // (v8: one age= word agreeing with the card's age, a card saved without one too: rosters::reconcile_age)
    {
        let one = crate::career::rosters::reconcile_age(c.age, &c.traits).1.split_whitespace().find(|t| t.starts_with("age=")).map(String::from);
        let is_age = |t: &String| t.split('=').next().is_some_and(|k| k.eq_ignore_ascii_case("age"));
        let at = traits.iter().position(is_age);
        traits.retain(|t| !is_age(t));
        if let Some(one) = one {
            traits.insert(at.unwrap_or(traits.len()).min(traits.len()), one);
        }
    }
    let has = |k: &str, t: &[String]| t.iter().any(|x| x.starts_with(&format!("{k}=")));
    if !has("temper", &traits) {
        traits.push(format!("temper={}", night::temper(c.stats.nerve)));
    }
    if !has("style", &traits) {
        traits.push(format!("style={}", night::style_for(&c.pos)));
    }
    if !has("region", &traits) && !c.country.is_empty() {
        traits.push(format!("region={}", c.country));
    }
    // (a man or a woman chosen on the card: gm_people puts it ahead of the name and gm_women, and
    // voice, chat and AI Conversation follow it; automatic writes nothing)
    traits.retain(|t| !t.starts_with("sex="));
    match c.gender.as_str() {
        "f" => traits.push("sex=woman".into()),
        "m" => traits.push("sex=man".into()),
        _ => {}
    }
    // (mic spam set on the card, a Career player's carried with him: gm_botvoice reads it as a Named bot's)
    traits.retain(|t| !t.starts_with("micspam="));
    if crate::tools::people::MICSPAM.contains(&c.micspam.as_str()) {
        traits.push(format!("micspam={}", c.micspam));
    }
    // (read whole by gm_people: a long trait list never cuts the skills, sex or mic spam off; PPL-1)
    let words = format!("{} aim={} reflexes={} aggression={} teamwork={}", traits.join(" "), c.stats.aim, c.stats.reflexes, c.stats.aggression, c.stats.teamwork);
    night::people_line(&night::safe_name(&c.name), if c.arch.is_empty() { "-" } else { &c.arch }, words.split_whitespace().map(String::from).collect())
}

/// botfriends.ini: who they are for gm_people ([people]) and the whole list ([friends])
pub fn friends_ini(s: &Store) -> String {
    let mut out = vec!["; Written by Loner-Strike: your bot friends (Play > Friends). Changed by the app: don't edit.".to_string(), "[people]".into()];
    out.extend(s.friends.iter().map(people_line));
    out.push("[friends]".into());
    out.push("; name|invited|team|always|kind".into());
    // (the always-bring ones first: they come first when the bot count is short)
    let mut order: Vec<&Friend> = s.friends.iter().collect();
    order.sort_by_key(|f| (!f.always, !f.invited));
    for f in order {
        out.push(format!("{}|{}|{}|{}|{}", night::safe_name(&f.card.name), f.invited as u8, f.team, f.always as u8, f.kind));
    }
    out.join("\r\n") + "\r\n"
}

/// friends_profiles.db: the invited friends' bot profiles, with their own template so they
/// stand alone at the top of any style's file. Skill from the card (not stronger than anyone).
pub fn profiles_db(s: &Store) -> String {
    let mut out: Vec<String> = [
        "// Written by Loner-Strike: your invited bot friends. Changed by the app: don't edit.",
        "",
        "Template LSFriend",
        "\tSkill = 60", "\tAggression = 50", "\tReactionTime = 0.3", "\tAttackDelay = 0", "\tTeamwork = 75",
        "\tWeaponPreference = none", "\tCost = 0", "\tDifficulty = EASY+NORMAL+HARD+EXPERT", "\tVoicePitch = 100", "\tSkin = 0",
        "End", "",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let mut order: Vec<&Friend> = s.friends.iter().filter(|f| f.invited).collect();
    order.sort_by_key(|f| !f.always);
    for f in order {
        let Ok(p) = player_of(&f.card, &f.id, "") else { continue };
        // (quoted, as Career's are: the game's parser splits on spaces, so `LSFriend Big Joe` stopped
        // the whole file at "Joe": the friends after it and the style's own bots never loaded, the
        // bot count fell to however many friends came before it, and the rest couldn't join)
        out.push(format!("LSFriend \"{}\"", night::safe_name(&p.name)));
        out.push(format!("\tSkill = {}", night::profile_skill(&p)));
        out.push(format!("\tAggression = {}", p.stats.aggression.min(100)));
        out.push(format!("\tTeamwork = {}", p.stats.teamwork.min(100)));
        out.extend(night::guns(&p.gun).iter().map(|g| format!("\tWeaponPreference = {g}")));
        out.push(format!("\tVoicePitch = {}", p.pitch.clamp(70, 130)));
        out.push("End".into());
        out.push(String::new());
    }
    out.join("\r\n") + "\r\n"
}

/// (name in the game, voice) for invited friends whose card has a voice
pub fn voice_pins(s: &Store) -> Vec<(String, String)> {
    s.friends
        .iter()
        .filter(|f| f.invited && crate::career::budget::valid_voice(&f.card.voice))
        .filter_map(|f| player_of(&f.card, &f.id, "").ok().map(|p| (night::safe_name(&p.name), f.card.voice.clone())))
        .collect()
}

/// BotProfile_Friends.db: the friends' profiles, a blank line, then the style's own file
pub fn compose(profiles: &str, style_name: &str, style_text: &str) -> String {
    format!("// friends + {style_name}\r\n{}\r\n\r\n{style_text}", profiles.trim_end())
}

/// botfriends.ini and friends_profiles.db into a game's data folder (the profiles file only while
/// someone is invited)
pub fn write_game_files(data: &Path, s: &Store) -> std::io::Result<()> {
    write_if_changed(&data.join(FRIENDS_INI), &friends_ini(s))?;
    let prof = data.join(PROFILES_FILE);
    if s.invited() > 0 {
        write_if_changed(&prof, &profiles_db(s))?;
    } else {
        match std::fs::remove_file(&prof) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

fn write_if_changed(path: &Path, text: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(path).ok().as_deref() == Some(text) {
        return Ok(());
    }
    crate::sys::write_atomic(path, text.as_bytes())
}

/// Before a Play start (not a Career night): the friends' files written, and with someone
/// invited and a map starting, BotProfile_Friends.db composed from the style's file. Returns
/// the bot_profile_db value (a path in the game folder) when the friends' file is to be used.
pub fn before_play(game_dir: &Path, style_file: Option<&str>) -> Option<String> {
    let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    before_play_with(&load(&store_path()), game_dir, style_file)
}

fn before_play_with(s: &Store, game_dir: &Path, style_file: Option<&str>) -> Option<String> {
    let data = game_dir.join(DATA_DIR);
    // (each invited friend's voice from his card, by the name the game shows; pinned.ini rewritten on
    // every Play start, friends or not: a Career night's card voices, or a removed friend's, would
    // otherwise stay pinned onto a Play bot that happens to share the name. mic.ini isn't emptied
    // here: it adds up on purpose)
    crate::botvoice::pin_all(&crate::botvoice::dir(game_dir), &voice_pins(s));
    if s.friends.is_empty() && !data.join(FRIENDS_INI).exists() {
        return None;
    }
    // (a file that can't be written: the game starts as it would without friends)
    write_game_files(&data, s).ok()?;
    // (and how much each talks on the mic, as his card shows it)
    crate::botvoice::mic_all(&crate::botvoice::dir(game_dir), &mic_habits(s));
    let style = style_file?;
    if s.invited() == 0 {
        return None;
    }
    let style_text = crate::sys::read_latin1(&game_dir.join(style)).unwrap_or_default();
    let text = compose(&profiles_db(s), style, &style_text);
    write_if_changed(&data.join(COMPOSED_FILE), &text).ok()?;
    Some(format!("{DATA_DIR}/{COMPOSED_FILE}"))
}

/// The list fetched: gm_people's events applied (then the file emptied), the last game read
/// and counted into the history, the game's files brought up to date
fn refresh(s: &mut Store, data: Option<&Path>) -> (bool, Option<LastGame>) {
    let Some(data) = data else { return (false, None) };
    let mut changed = false;
    let ev = data.join(EVENTS_FILE);
    if let Ok(text) = crate::sys::read_latin1(&ev) {
        if !text.trim().is_empty() {
            changed |= apply_events(s, &parse_events(&text), now());
            let _ = crate::sys::write_atomic(&ev, b"");
        }
    }
    let last = crate::sys::read_latin1(&data.join(LAST_GAME_FILE)).ok().and_then(|t| parse_last_game(&t));
    if let Some(g) = &last {
        if apply_last_game(s, g) {
            changed = true;
        }
    }
    (changed, last)
}

fn view(s: &Store, last: Option<LastGame>, game: bool) -> Value {
    let last = last.map(|mut g| {
        for p in g.players.iter_mut() {
            p.friend = s.find(&p.name).is_some();
        }
        g
    });
    // (each with his mic habit as his card shows it: set, or worked out from it)
    let friends: Vec<Value> = s
        .friends
        .iter()
        .map(|f| {
            let mut v = serde_json::to_value(f).unwrap_or(Value::Null);
            v["micHabit"] = json!(friend_mic(f));
            v
        })
        .collect();
    json!({
        "friends": friends,
        "max": MAX_FRIENDS,
        "maxInvited": MAX_INVITED,
        "invited": s.invited(),
        "last": last,
        "notes": s.notes,
        "game": game,
    })
}

// ---- routes ------------------------------------------------------------------------------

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

/// The local game's plugin data folder (Play's game: never a remote or dedicated one)
fn data_dir(st: &Shared) -> Option<PathBuf> {
    st.local_game().filter(|g| g.remote.is_none() && !g.dedicated).map(|g| g.dir.join(DATA_DIR))
}

/// Loads the list, changes it, saves it and writes the game's files; the list's view back
fn change(st: &Shared, f: impl FnOnce(&mut Store) -> Result<Value, String>) -> Reply {
    let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let data = data_dir(st);
    let mut s = load(&store_path());
    let (_, last) = refresh(&mut s, data.as_deref());
    let done = match f(&mut s) {
        Ok(v) => v,
        Err(e) => return err(e),
    };
    if let Err(e) = save(&store_path(), &s) {
        return err(e);
    }
    if let Some(d) = &data {
        if let Err(e) = write_game_files(d, &s) {
            return err(crate::i18n::Msg::new("botfriends.couldntWriteGame", "Saved, but couldn't write your friends into the game ({{reason}}).").arg("reason", &e).en());
        }
    }
    let mut v = view(&s, last, data.is_some());
    v["done"] = done;
    ok(v)
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.expect("botfriends task")
}

async fn api_list(State(st): State<Shared>) -> Reply {
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let data = data_dir(&st);
        let mut s = load(&store_path());
        let (changed, last) = refresh(&mut s, data.as_deref());
        if changed {
            if let Err(e) = save(&store_path(), &s) {
                return err(e);
            }
            if let Some(d) = &data {
                let _ = write_game_files(d, &s);
            }
        }
        ok(view(&s, last, data.is_some()))
    })
    .await
}

#[derive(Deserialize)]
struct AddReq {
    /// a name from "Who was in your last game"
    #[serde(default)]
    from_last: Option<String>,
    /// or a card you made
    #[serde(default)]
    card: Option<PlayerFile>,
    /// "made" or "real" (a made card)
    #[serde(default)]
    kind: Option<String>,
}

async fn api_add(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<AddReq>) -> Reply {
    if !crate::panel_api::from_panel(&headers) {
        return forbidden();
    }
    let data = data_dir(&st);
    blocking(move || {
        change(&st, |s| {
            let id = if let Some(name) = req.from_last.as_deref() {
                let g = data.as_deref().and_then(|d| crate::sys::read_latin1(&d.join(LAST_GAME_FILE)).ok()).and_then(|t| parse_last_game(&t));
                let p = g.as_ref().and_then(|g| g.players.iter().find(|p| p.name.eq_ignore_ascii_case(name.trim()) && p.bot)).ok_or_else(|| crate::i18n::Msg::new("botfriends.notInLast", "That bot wasn't in your last game.").en())?;
                let id = add(s, &card_from_people(&p.name, &p.arch, &p.traits), "bot", now())?;
                if let Some(f) = s.friends.iter_mut().find(|f| f.id == id) {
                    // (that game counts as your first together)
                    f.history = History { games: 1, last: g.as_ref().map(|g| g.when).unwrap_or(0), affinity: p.rel, kills: p.kills, deaths: p.deaths };
                }
                id
            } else if let Some(card) = &req.card {
                let kind = if req.kind.as_deref() == Some("real") { "real" } else { "made" };
                add(s, card, kind, now())?
            } else {
                return Err(crate::i18n::Msg::new("botfriends.whoToAdd", "Pick a bot from your last game, or make one.").en());
            };
            Ok(json!(id))
        })
    })
    .await
}

#[derive(Deserialize)]
struct UpdateReq {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    invited: Option<bool>,
    #[serde(default)]
    always: Option<bool>,
    #[serde(default)]
    team: Option<String>,
    /// the unfriend notes read: gone
    #[serde(default)]
    dismiss: Option<bool>,
    /// the friend's mic habit: loves, sometimes, rarely, auto
    #[serde(default)]
    mic: Option<String>,
    /// a man or a woman: m, f, or "" (automatic)
    #[serde(default)]
    gender: Option<String>,
    /// the card's voice: an id, or "" (automatic)
    #[serde(default)]
    voice: Option<String>,
}

async fn api_update(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<UpdateReq>) -> Reply {
    if !crate::panel_api::from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        change(&st, |s| {
            if req.dismiss == Some(true) {
                s.notes.clear();
            }
            if let Some(id) = &req.id {
                update(s, id, &Change { invited: req.invited, always: req.always, team: req.team.clone(), mic: req.mic.clone(), gender: req.gender.clone(), voice: req.voice.clone() })?;
            }
            Ok(Value::Null)
        })
    })
    .await
}

#[derive(Deserialize)]
struct IdReq {
    id: String,
}

async fn api_remove(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<IdReq>) -> Reply {
    if !crate::panel_api::from_panel(&headers) {
        return forbidden();
    }
    blocking(move || change(&st, |s| remove(s, &req.id).map(|f| json!(f.card.name)))).await
}

async fn api_export(UrlPath(id): UrlPath<String>) -> Reply {
    blocking(move || {
        let s = load(&store_path());
        match export(&s, &id) {
            Ok(card) => ok(json!({"ok": true, "file": card})),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct ImportReq {
    text: String,
}

async fn api_import(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<ImportReq>) -> Reply {
    if !crate::panel_api::from_panel(&headers) {
        return forbidden();
    }
    blocking(move || change(&st, |s| import(s, &req.text, now()).map(|id| json!(id)))).await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/botfriends", get(api_list))
        .route("/api/botfriends/add", post(api_add))
        .route("/api/botfriends/update", post(api_update))
        .route("/api/botfriends/remove", post(api_remove))
        .route("/api/botfriends/import", post(api_import))
        .route("/api/botfriends/:id/export", get(api_export))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(name: &str, aim: u8) -> PlayerFile {
        PlayerFile { format: "lsplayer".into(), version: 1, name: name.into(), country: "se".into(), age: 22, pos: "lurk".into(), gun: "ak47".into(), traits: "humor=dry".into(), pitch: 100, stats: Stats { aim, reflexes: 70, nerve: 70, teamwork: 70, aggression: 40, utility: 60 }, arch: "joker".into(), ..Default::default() }
    }

    #[test]
    fn the_list_keeps_its_limits() {
        let mut s = Store::default();
        for i in 0..MAX_FRIENDS {
            add(&mut s, &card(&format!("Bot{i}"), 60), "made", 5).unwrap();
        }
        assert!(add(&mut s, &card("One more", 60), "made", 5).unwrap_err().contains("32 friends"));
        // names are one friend each, whatever the case
        let mut t = Store::default();
        add(&mut t, &card("Sable", 60), "bot", 1).unwrap();
        assert!(add(&mut t, &card("sable", 60), "made", 1).is_err());
        // eight invited at once; a ninth is refused, unticking makes room
        let ids: Vec<String> = s.friends.iter().map(|f| f.id.clone()).collect();
        for id in &ids[..MAX_INVITED] {
            update(&mut s, id, &Change { invited: Some(true), ..Default::default() }).unwrap();
        }
        assert!(update(&mut s, &ids[8], &Change { invited: Some(true), ..Default::default() }).unwrap_err().contains("8 friends"));
        update(&mut s, &ids[0], &Change { invited: Some(false), ..Default::default() }).unwrap();
        // always bring invites; unticking drops always
        update(&mut s, &ids[8], &Change { always: Some(true), ..Default::default() }).unwrap();
        let f8 = s.friends.iter().find(|f| f.id == ids[8]).unwrap();
        assert!(f8.invited && f8.always);
        assert_eq!(s.invited(), 8);
        update(&mut s, &ids[8], &Change { invited: Some(false), ..Default::default() }).unwrap();
        assert!(!s.friends.iter().find(|f| f.id == ids[8]).unwrap().always);
        assert!(update(&mut s, &ids[1], &Change { team: Some("enemy".into()), ..Default::default() }).is_err());
        // a mic habit set on the card, and back to automatic
        assert!(update(&mut s, &ids[1], &Change { mic: Some("shouty".into()), ..Default::default() }).is_err());
        update(&mut s, &ids[1], &Change { mic: Some("rarely".into()), ..Default::default() }).unwrap();
        assert_eq!(friend_mic(&s.friends[1]), "rarely");
        update(&mut s, &ids[1], &Change { mic: Some("auto".into()), ..Default::default() }).unwrap();
        assert!(s.friends[1].card.mic.is_empty());
        assert_eq!(friend_mic(&s.friends[1]), crate::botvoice::mic_habit(&s.friends[1].card.name, &s.friends[1].card.traits, Some(s.friends[1].card.age)));
        update(&mut s, &ids[1], &Change { team: Some("against".into()), ..Default::default() }).unwrap();
        // removed: gone; ids aren't given again
        let gone = remove(&mut s, &ids[3]).unwrap();
        assert_eq!(gone.card.name, "Bot3");
        let id = add(&mut s, &card("New", 60), "made", 9).unwrap();
        assert!(!ids.contains(&id), "{id}");
        assert!(remove(&mut s, "nope").is_err());
    }

    #[test]
    fn the_list_saves_and_loads() {
        let dir = std::env::temp_dir().join(format!("ls-botfriends-{}", std::process::id()));
        let path = dir.join(STORE_FILE);
        let mut s = Store::default();
        add(&mut s, &card("Sable", 60), "bot", 7).unwrap();
        s.notes.push(Note { name: "Mira".into(), reason: "tk".into(), at: 3 });
        save(&path, &s).unwrap();
        let back = load(&path);
        assert_eq!(back.friends, s.friends);
        assert_eq!(back.version, 1);
        assert_eq!(load(&dir.join("missing.json")), Store::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cards_are_made_fair_and_keep_their_person() {
        let mut s = Store::default();
        let mut c = card("Super|man", 95);
        c.stats = Stats { aim: 95, reflexes: 95, nerve: 95, teamwork: 95, aggression: 120, utility: 95 };
        c.arch = "Salty Vet!".into();
        add(&mut s, &c, "real", 1).unwrap();
        let f = &s.friends[0];
        assert_eq!(f.card.name, "Super/man", "a | is a / as the plugins write it");
        let st = &f.card.stats;
        assert!(st.aim as u32 + st.reflexes as u32 + st.nerve as u32 + st.teamwork as u32 + st.utility as u32 <= rosters::BUDGET);
        assert_eq!(st.aggression, 100);
        assert_eq!(f.card.arch, "", "an archetype gm_people can't read is dropped");
        assert_eq!(f.kind, "real");
        add(&mut s, &card("Sable", 60), "weird", 1).unwrap();
        assert_eq!((s.friends[1].card.arch.as_str(), s.friends[1].kind.as_str()), ("joker", "made"));
    }

    #[test]
    fn export_is_the_card_and_import_is_a_made_friend() {
        let mut s = Store::default();
        let id = add(&mut s, &card("Sable", 60), "bot", 1).unwrap();
        s.friends[0].history = History { games: 9, last: 5, affinity: 4, kills: 30, deaths: 20 };
        let file = export(&s, &id).unwrap();
        let text = serde_json::to_string(&file).unwrap();
        assert!(!text.contains("history") && !text.contains("affinity") && text.contains("\"arch\":\"joker\""), "{text}");
        let mut other = Store::default();
        let nid = import(&mut other, &text, 2).unwrap();
        let f = other.friends.iter().find(|f| f.id == nid).unwrap();
        assert_eq!((f.kind.as_str(), f.history.games, f.card.arch.as_str()), ("made", 0, "joker"));
        assert_eq!(f.card.stats, s.friends[0].card.stats);
        // a roster isn't a friend; junk isn't either
        let roster = json!({"format": "lsroster", "version": 1, "clan": {"name": "X"}, "players": [file.clone(), file.clone()]}).to_string();
        assert!(import(&mut other, &roster, 2).is_err());
        assert!(import(&mut other, "{}", 2).is_err());
        // an old .lsplayer without arch still reads, and arch isn't written when there's none
        let mut plain = file.clone();
        plain.arch.clear();
        plain.name = "Plain".into();
        let t = serde_json::to_string(&plain).unwrap();
        assert!(!t.contains("arch"), "{t}");
        import(&mut other, &t, 2).unwrap();
    }

    /// Invited friends whose card has a voice keep it (gm_botvoice's assigned.ini, by the name the
    /// game shows); not invited, no voice or a bad id: no pin
    #[test]
    fn invited_friends_keep_their_card_voice() {
        let mut s = Store::default();
        let mut c = card("Sable", 60);
        c.voice = "m0208".into();
        let a = add(&mut s, &c, "bot", 1).unwrap();
        let mut c2 = card("Mira", 70);
        c2.voice = "w6364_lite".into();
        add(&mut s, &c2, "made", 1).unwrap();
        let mut c3 = card("Vex", 50);
        c3.voice = "Not/Valid".into();
        let l = add(&mut s, &c3, "made", 1).unwrap();
        for id in [&a, &l] {
            update(&mut s, id, &Change { invited: Some(true), ..Default::default() }).unwrap();
        }
        assert_eq!(voice_pins(&s), vec![("Sable".to_string(), "m0208".to_string())]);
        let d = std::env::temp_dir().join(format!("ls-friends-voices-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        crate::botvoice::pin_all(&crate::botvoice::dir(&d), &voice_pins(&s));
        assert_eq!(crate::botvoice::voice_of(&crate::botvoice::dir(&d), "Sable").as_deref(), Some("m0208"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// S-026: a Play start without friends still rewrites pinned.ini: a Career night's card voices (or a
    /// removed friend's) aren't left pinned onto a Play bot of the same name
    #[test]
    fn a_play_start_without_friends_clears_old_pins() {
        let d = std::env::temp_dir().join(format!("ls-friends-unpin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let vdir = crate::botvoice::dir(&d);
        crate::botvoice::pin_all(&vdir, &[("Sable".to_string(), "m0208".to_string())]);
        assert_eq!(crate::botvoice::pinned(&vdir).get("Sable").map(String::as_str), Some("m0208"));
        assert_eq!(before_play_with(&Store::default(), &d, None), None);
        assert!(crate::botvoice::pinned(&vdir).is_empty(), "the old pin is gone");
        assert!(!d.join(DATA_DIR).join(FRIENDS_INI).exists(), "no friends' files made for a game without friends");
        // (a game that never had pins gets no pinned.ini made for it)
        let e = std::env::temp_dir().join(format!("ls-friends-nopin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&e);
        assert_eq!(before_play_with(&Store::default(), &e, None), None);
        assert!(!crate::botvoice::dir(&e).join("pinned.ini").exists());
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_dir_all(&e);
    }

    #[test]
    fn friends_ini_and_profiles_as_the_plugins_read_them() {
        let mut s = Store::default();
        let a = add(&mut s, &card("Sable", 60), "bot", 1).unwrap();
        let b = add(&mut s, &card("Mira", 80), "real", 1).unwrap();
        add(&mut s, &card("Vex", 50), "made", 1).unwrap();
        update(&mut s, &a, &Change { invited: Some(true), team: Some("with".into()), ..Default::default() }).unwrap();
        update(&mut s, &b, &Change { always: Some(true), ..Default::default() }).unwrap();
        let ini = friends_ini(&s);
        let lines: Vec<&str> = ini.lines().collect();
        assert!(lines[0].starts_with("; Written by Loner-Strike"));
        assert_eq!(lines[1], "[people]");
        assert_eq!(lines[2], "Sable|joker|humor=dry temper=normal style=lurker region=se aim=60 reflexes=70 aggression=40 teamwork=70");
        let fr = lines.iter().position(|l| *l == "[friends]").unwrap();
        assert_eq!(&lines[fr + 2..], ["Mira|1|random|1|real", "Sable|1|with|0|bot", "Vex|0|random|0|made"]);
        assert!(ini.ends_with("\r\n"));
        // a man or a woman chosen on the card goes on its line (gm_people: ahead of the name); automatic writes none
        assert!(!ini.contains("sex="));
        assert!(update(&mut s, &b, &Change { gender: Some("robot".into()), ..Default::default() }).is_err());
        update(&mut s, &b, &Change { gender: Some("f".into()), ..Default::default() }).unwrap();
        let mira = friends_ini(&s).lines().find(|l| l.starts_with("Mira|")).unwrap().to_string();
        assert!(mira.contains("sex=woman aim="), "{mira}");
        update(&mut s, &b, &Change { gender: Some(String::new()), ..Default::default() }).unwrap();
        assert!(!friends_ini(&s).contains("sex="));
        let db = profiles_db(&s);
        assert!(db.contains("Template LSFriend\r\n\tSkill = 60"));
        assert!(db.contains("\tDifficulty = EASY+NORMAL+HARD+EXPERT"));
        // invited only, always-bring first; skill from the card like a Career night's
        let mira = db.find("LSFriend \"Mira\"").unwrap();
        let nap = db.find("LSFriend \"Sable\"").unwrap();
        assert!(mira < nap && !db.contains("Vex"));
        let p = player_of(&s.friends[0].card, "x", "").unwrap();
        assert!(db.contains(&format!("LSFriend \"Sable\"\r\n\tSkill = {}\r\n\tAggression = 40\r\n\tTeamwork = 70\r\n\tWeaponPreference = ak47", night::profile_skill(&p))));
        // not stronger than a stranger with the same numbers
        let stranger = Player { stats: p.stats.clone(), ..Default::default() };
        assert_eq!(night::profile_skill(&p), night::profile_skill(&stranger));
        // composed: the friends first, then the style's file, with its first line saying so
        let c = compose(&db, "BotProfile_Pub.db", "Default\r\n\tSkill = 50\r\nEnd\r\n");
        assert!(c.starts_with("// friends + BotProfile_Pub.db\r\n// Written by Loner-Strike: your invited bot friends"));
        assert!(c.ends_with("End\r\n\r\nDefault\r\n\tSkill = 50\r\nEnd\r\n"), "{c}");
    }

    #[test]
    fn friends_with_spaces_in_their_names_dont_stop_the_profile_file() {
        // (2.0.0 bug: "LSFriend Big Joe" ended the game's reading of the file at "Joe", so the friends
        // after it and the whole style file never loaded, and the bot count fell to the friends before it)
        let mut s = Store::default();
        let names = ["Sable", "Big Joe", "[TAG] Mira", "xX dead eye Xx", "Ñandú", "End", "Vex"];
        for n in names {
            let id = add(&mut s, &card(n, 60), "made", 1).unwrap();
            update(&mut s, &id, &Change { invited: Some(true), ..Default::default() }).unwrap();
        }
        let db = profiles_db(&s);
        let style = "Default\r\n\tSkill = 50\r\nEnd\r\n\r\nTemplate Pro\r\n\tSkill = 90\r\nEnd\r\n\r\nPro Stranger\r\n\tAggression = 40\r\nEnd\r\n";
        let f = crate::tools::botprofile_db::parse(&compose(&db, "BotProfile_Pub.db", style));
        let strict: Vec<_> = f.notes.iter().filter(|n| n.strict).collect();
        assert!(strict.is_empty(), "the game would stop reading: {strict:?}\n{db}");
        let got: Vec<&str> = f.bots.iter().map(|b| b.name.as_str()).collect();
        let mut want: Vec<&str> = names.to_vec();
        want.push("Stranger");
        assert_eq!(got, want, "{db}");
        assert!(f.bots.iter().take(names.len()).all(|b| b.templates == ["LSFriend"]));
    }

    #[test]
    fn the_files_go_into_the_game() {
        let dir = std::env::temp_dir().join(format!("ls-botfriends-g-{}", std::process::id()));
        let data = dir.join(DATA_DIR);
        // the game's friends.ini (Server settings' Friends tab: server name and password) is never touched
        std::fs::create_dir_all(&data).unwrap();
        let secret = data.join(crate::gamesecrets::FRIENDS);
        std::fs::write(&secret, "{\"name\":\"x\",\"pw\":\"y\"}").unwrap();
        let mut s = Store::default();
        let a = add(&mut s, &card("Sable", 60), "bot", 1).unwrap();
        write_game_files(&data, &s).unwrap();
        assert!(data.join(FRIENDS_INI).is_file() && !data.join(PROFILES_FILE).exists(), "no profiles while nobody's invited");
        assert_eq!(FRIENDS_INI, "botfriends.ini");
        update(&mut s, &a, &Change { invited: Some(true), ..Default::default() }).unwrap();
        write_game_files(&data, &s).unwrap();
        assert!(std::fs::read_to_string(data.join(PROFILES_FILE)).unwrap().contains("LSFriend \"Sable\""));
        update(&mut s, &a, &Change { invited: Some(false), ..Default::default() }).unwrap();
        write_game_files(&data, &s).unwrap();
        assert!(!data.join(PROFILES_FILE).exists());
        assert_eq!(std::fs::read_to_string(&secret).unwrap(), "{\"name\":\"x\",\"pw\":\"y\"}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    const LAST: &str = "map=de_dust2\nmode=classic\nwhen=1000\n[players]\n; name|archetype|traits|kills|deaths|rel|fam|bot|friend\nSable|joker|humor=dry temper=chill style=lurker aim=60 reflexes=55 aggression=40 teamwork=70|12|9|3|4|1|1\nGuy|-|style=awper aim=80 reflexes=70 aggression=30 teamwork=50|3|2|-1|1|1|0\nyou|-||20|5|0|0|0|0\n";

    #[test]
    fn the_last_game_is_read() {
        let g = parse_last_game(LAST).unwrap();
        assert_eq!((g.map.as_str(), g.mode.as_str(), g.when, g.players.len()), ("de_dust2", "classic", 1000, 3));
        assert_eq!(g.players[0], LastPlayer { name: "Sable".into(), arch: "joker".into(), traits: "humor=dry temper=chill style=lurker aim=60 reflexes=55 aggression=40 teamwork=70".into(), kills: 12, deaths: 9, rel: 3, fam: 4, bot: true, friend: true });
        assert_eq!((g.players[1].arch.as_str(), g.players[1].rel, g.players[2].bot), ("", -1, false));
        assert!(parse_last_game("").is_none());
        // a bot's card from it: its person and numbers
        let c = card_from_people("Sable", "joker", &g.players[0].traits);
        assert_eq!((c.arch.as_str(), c.pos.as_str(), c.traits.as_str()), ("joker", "lurk", "style=lurker temper=chill humor=dry"));
        // every trait as the plugins write them: the person's first, hobbies and role dropped
        let all = card_from_people("Pip", "-", "warmth=warm ego=normal temper=tilty talk=chatty humor=goofy age=teen skill=good role=regular region=fi style=rusher hobby=wow hobby=cars aim=50 reflexes=60 aggression=70 teamwork=40");
        assert_eq!(all.traits, "style=rusher temper=tilty humor=goofy warmth=warm talk=chatty ego=normal age=teen skill=good");
        assert_eq!((all.country.as_str(), all.pos.as_str(), all.stats.nerve, all.arch.as_str()), ("fi", "entry", 50, ""));
        assert_eq!(fair_card(&all).unwrap().traits, all.traits, "all 8 kept");
        // a | in a name is a / (as the plugins write it)
        assert_eq!(parse_last_game("[players]\nGG / Glacier|-||1|1|0|0|1|0\n").unwrap().players[0].name, "GG / Glacier");
        assert_eq!(fair_card(&card_from_people("GG | Glacier", "", "")).unwrap().name, "GG / Glacier");
        // (v8: the age its age= trait says, not always 20)
        assert_eq!(card_from_people("Pip", "-", "age=teen talk=chatty").age, 16);
        assert_eq!(card_from_people("Pip", "-", "age=kid").age, 14);
        assert_eq!(card_from_people("Pip", "-", "age=old").age, 38);
        assert_eq!(card_from_people("Pip", "-", "talk=chatty").age, 20);
        let kc = card_from_people("Pip", "-", "age=adult talk=chatty AGE=Kid");
        assert_eq!(kc.age, 14);
        assert!(kc.traits.contains("age=kid") && !kc.traits.contains("adult"), "{}", kc.traits);
        assert_eq!((c.stats.aim, c.stats.reflexes, c.stats.nerve, c.stats.aggression, c.stats.teamwork), (60, 55, 75, 40, 70));
        let awp = card_from_people("Guy", "", &g.players[1].traits);
        assert_eq!((awp.pos.as_str(), awp.gun.as_str()), ("awp", "awp"));
    }

    #[test]
    fn the_last_game_counts_into_the_history_once() {
        let mut s = Store::default();
        add(&mut s, &card("Sable", 60), "bot", 1).unwrap();
        let mut g = parse_last_game(LAST).unwrap();
        assert!(apply_last_game(&mut s, &g));
        assert_eq!(s.friends[0].history, History { games: 1, last: 1000, affinity: 3, kills: 12, deaths: 9 });
        // read again: nothing new
        assert!(!apply_last_game(&mut s, &g));
        // the same game a round later: only what's new
        g.when = 1100;
        g.players[0].kills = 14;
        g.players[0].deaths = 10;
        g.players[0].rel = 4;
        apply_last_game(&mut s, &g);
        assert_eq!(s.friends[0].history, History { games: 1, last: 1100, affinity: 4, kills: 14, deaths: 10 });
        // the next game (numbers back down): a second game together
        g.when = 1300;
        g.players[0].kills = 2;
        g.players[0].deaths = 1;
        apply_last_game(&mut s, &g);
        assert_eq!(s.friends[0].history, History { games: 2, last: 1300, affinity: 4, kills: 16, deaths: 11 });
    }

    #[test]
    fn events_add_and_unfriend() {
        let text = "add|Sable|joker|humor=dry temper=calm aim=60 reflexes=55 aggression=40 teamwork=70|500\nnonsense\nadd||x||1\nunfriend|Mira|insult|600\nunfriend|Nobody|tk|600\n";
        let ev = parse_events(text);
        assert_eq!(ev.len(), 3);
        assert_eq!(ev[0], Event::Add { name: "Sable".into(), arch: "joker".into(), traits: "humor=dry temper=calm aim=60 reflexes=55 aggression=40 teamwork=70".into(), at: 500 });
        assert_eq!(ev[1], Event::Unfriend { name: "Mira".into(), reason: "insult".into(), at: 600 });
        let mut s = Store::default();
        add(&mut s, &card("Mira", 70), "made", 1).unwrap();
        assert!(apply_events(&mut s, &ev, 9));
        assert_eq!(s.friends.iter().map(|f| (f.card.name.as_str(), f.kind.as_str(), f.added)).collect::<Vec<_>>(), [("Sable", "bot", 500)]);
        assert_eq!(s.notes, [Note { name: "Mira".into(), reason: "insult".into(), at: 600 }]);
        // again: Sable is a friend already, Mira is gone; nothing changes
        assert!(!apply_events(&mut s, &ev, 9));
        // a full list takes no more
        let mut full = Store::default();
        for i in 0..MAX_FRIENDS {
            add(&mut full, &card(&format!("B{i}"), 60), "made", 1).unwrap();
        }
        assert!(!apply_events(&mut full, &ev[..1], 9));
    }

    /// The Playwright fixture (ui/tests/fixtures/botfriends/list.json) has the shape the list
    /// route answers with
    #[test]
    fn the_ui_fixture_matches_the_view() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/tests/fixtures/botfriends/list.json");
        let fixture: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut s = Store::default();
        add(&mut s, &card("Sable", 60), "bot", 1).unwrap();
        s.notes.push(Note::default());
        let v = view(&s, parse_last_game(LAST), true);
        let keys = |v: &Value| v.as_object().map(|o| { let mut k: Vec<String> = o.keys().cloned().collect(); k.sort(); k }).unwrap_or_default();
        assert_eq!(keys(&fixture), keys(&v));
        assert_eq!(keys(&fixture["friends"][0]), keys(&v["friends"][0]));
        assert_eq!(keys(&fixture["friends"][0]["card"]), keys(&v["friends"][0]["card"]));
        assert_eq!(keys(&fixture["friends"][0]["history"]), keys(&v["friends"][0]["history"]));
        assert_eq!(keys(&fixture["last"]), keys(&v["last"]));
        assert_eq!(keys(&fixture["last"]["players"][0]), keys(&v["last"]["players"][0]));
        assert_eq!(keys(&fixture["notes"][0]), keys(&v["notes"][0]));
        for f in fixture["friends"].as_array().unwrap() {
            let card: PlayerFile = serde_json::from_value(f["card"].clone()).unwrap();
            assert_eq!(fair_card(&card).unwrap().stats, card.stats, "{} is within the budget", card.name);
        }
    }
}
