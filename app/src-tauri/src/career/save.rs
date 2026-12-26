//! A career on disk (CAREER-PLAN.md 6): one folder per career under <app>/careers/<id>/ with
//! career.json (the whole state, a schema version and a checksum) and journal.jsonl (what
//! happened, appended: results, choices, memories). Written with the app's atomic write;
//! the last three good copies are kept as career.json.1-3, and a damaged file falls back to
//! the newest good copy. Unknown fields are kept (`extra`), so an older app doesn't drop
//! what a newer one wrote.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// career.json's format; a newer file than this is opened read-only (never rewritten)
pub const VERSION: u32 = 1;
const COPIES: usize = 3;
/// A career's folder name: letters, digits and dashes, short
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

pub fn root() -> PathBuf {
    crate::sys::app_dir().join("careers")
}

pub fn dir(id: &str) -> PathBuf {
    root().join(id)
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Stats {
    pub aim: u8,
    pub reflexes: u8,
    pub nerve: u8,
    pub teamwork: u8,
    pub aggression: u8,
    pub utility: u8,
}

/// Something a player remembers (plan 4): a key the panel translates, its values, and how it
/// felt (-3..3). `count` merges the same thing happening again.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Memory {
    pub week: u32,
    pub night: String,
    pub key: String,
    pub args: Map<String, Value>,
    pub weight: i8,
    pub count: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Player {
    pub id: String,
    pub name: String,
    /// the clan's id (world.rs)
    pub clan: String,
    pub pos: String,
    pub stats: Stats,
    pub gun: String,
    pub age: u8,
    pub region: String,
    pub arch: String,
    pub traits: String,
    pub pitch: u8,
    /// how they feel about you, -5..5
    pub feel: i8,
    /// morale, -5..5 (plan 2.3)
    pub morale: i8,
    /// sits out tonight (your clan's sixth)
    pub bench: bool,
    pub memories: Vec<Memory>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Clan {
    pub id: String,
    pub name: String,
    pub tag: String,
    pub region: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One player's numbers from a night (the plugin's career_result.json)
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Line {
    pub name: String,
    /// the player's id in the save ("you" for the person); empty when the name isn't known
    pub id: String,
    pub bot: u8,
    pub k: u32,
    pub d: u32,
    pub hs: u32,
    pub dmg: u32,
    pub ok: u32,
    pub od: u32,
    pub clutch: u32,
    pub k3: u32,
    pub k4: u32,
    pub k5: u32,
    pub plant: u32,
    pub defuse: u32,
    pub tk: u32,
    pub rounds: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Round {
    /// 0 your clan, 1 them, -1 a draw
    pub w: i8,
    pub side: String,
    pub why: String,
    pub clutch: String,
    pub vs: u32,
    /// each side's buy that round, [T, CT]: 0 a full buy, 1 a save, 2 a force
    pub buy: [u8; 2],
    /// the plan each side began it with, [T, CT] ("" none: Slice 5)
    pub plans: Vec<String>,
    /// where your caller sent you and whether you went (-1 not judged, 0 no, 1 yes; role.rs)
    pub you: Option<(i8, String)>,
    /// your clan's practice record that round: meetings made, timed out, throws, missed (knows.rs)
    pub rec: Vec<u8>,
    /// it ended with the clans mixed across the sides (gm_scrim couldn't put them right): the night
    /// is never taken as played from this round on (N-01)
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub mixed: bool,
}

/// A kill: the round (0 the night's first), seconds into it, who killed whom (players' ids,
/// "you" for the person, else their names), where each stood, a headshot, the weapon
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Kill {
    pub round: u32,
    pub t: f32,
    pub by: String,
    pub of: String,
    pub at: [i32; 3],
    pub fell: [i32; 3],
    pub hs: bool,
    pub gun: String,
}

/// A coach's note (CAREER-PLAN.md 2.7): a key and values the panel words, the rounds it's
/// about, and a moment to watch in Replay when the night was recorded
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Note {
    /// "keep", "cost" or "try" (keep doing this, this cost you, try this next time)
    pub kind: String,
    pub key: String,
    pub args: Map<String, Value>,
    pub rounds: Vec<u32>,
    /// the recording (Replay's id) and a game time in it, when there's one
    pub replay: Option<(String, f32)>,
    /// where on the map it happened (the coach's map: coach.rs), when it's about a place
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<[i32; 3]>,
    /// the same note in plain English, for AI Conversation's coach to say in his own words (never shown)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub plain: String,
    /// the coach's own words for it (AI Conversation), once asked; the written note otherwise
    #[serde(skip_serializing_if = "Option::is_none")]
    pub said: Option<String>,
    /// the language `said` is in (app codes; none from before 2.0.1: English, the coach's language then
    /// unless the model wrote the app's): words in another language than the coach's now aren't shown
    #[serde(skip_serializing_if = "String::is_empty")]
    pub said_lang: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Outcome {
    /// [your clan, them]
    pub score: [u32; 2],
    pub rounds: u32,
    pub overtime: bool,
    pub map: String,
    pub date: String,
    /// [your clan's lines, theirs]
    pub teams: [Vec<Line>; 2],
    pub log: Vec<Round>,
    pub kills: Vec<Kill>,
    /// "play" (you were one of the five), "watch" (you spectated) or "skip" (bots alone, on a
    /// hidden server); "quick" never: a night is always played for real
    pub how: String,
    /// rounds it started from again after stopping (0: from the start)
    pub resumed_at: u32,
    /// the coach's notes (coach.rs)
    pub coach: Vec<Note>,
    /// the full recording kept for Replay (skipped nights: the hidden server records them)
    pub recording: Option<String>,
    /// your calls over the bot caller's head: [suggested, taken, overruled] (role.rs)
    pub calls: [u32; 3],
    /// a night that stopped and went on: each earlier try's recording, with the round it starts
    /// at (`recording` holds the last try's, from `resumed_at`; N-03)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<(String, u32)>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Night {
    pub id: String,
    /// "scrim" or "match"
    pub kind: String,
    pub vs: String,
    pub map: String,
    pub maxrounds: u32,
    pub playall: bool,
    pub knife: bool,
    pub overtime: bool,
    /// "next" (not played), "playing" (the game was started for it), "simulating" (bots play
    /// it on a hidden server), "stopped" (it stopped before the end: it can go on from
    /// `so_far`), "done"
    pub state: String,
    /// how many times it was started (the match id the game gets is night id + this)
    pub starts: u32,
    /// how it's being played now ("play", "watch", "skip")
    pub how: String,
    /// when this try was started (unix seconds), and whether the game itself (hl.exe, not a
    /// launcher like CrossOver's, which exits at once) has been seen running since
    pub started: u64,
    pub seen: bool,
    /// the night so far, when it stopped before the end (a crash, the game closed, the
    /// simulation stopped): it goes on from there (the crash rule)
    pub so_far: Option<Outcome>,
    /// why the last try didn't finish (the simulation's own words), when it didn't
    pub note: String,
    pub result: Option<Outcome>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A Locker room message or event (plan 2.4): a key and its values; `who` is a player's id,
/// "*" the channel itself. Choices are keys too.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Message {
    pub n: u32,
    /// "#clan", "#find-a-scrim" or a player's id (a private message)
    pub chan: String,
    pub who: String,
    pub key: String,
    pub args: Map<String, Value>,
    /// the night it came after (empty: the start)
    pub night: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Event {
    pub id: String,
    pub who: String,
    pub chan: String,
    pub night: String,
    pub args: Map<String, Value>,
    /// the choice's index once answered
    pub answer: Option<usize>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Career {
    pub version: u32,
    pub id: String,
    pub name: String,
    /// "cstrike" or "czero"
    pub game: String,
    pub created: u64,
    pub played: u64,
    pub year: u32,
    pub season: String,
    pub week: u32,
    /// Relaxed / Standard / Hardcore and own pace / real time (plan 9.4, 9.4b)
    pub consequences: String,
    pub pace: String,
    pub fund: i32,
    pub clan: Clan,
    pub others: Vec<Clan>,
    pub players: Vec<Player>,
    pub nights: Vec<Night>,
    pub messages: Vec<Message>,
    pub events: Vec<Event>,
    /// the season: the league, its calendar and results (Slice 3; None in a career from before)
    pub league: Option<super::season::Season>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
    /// past seasons moving out to their own files, stats seasons to stats.json: written beside
    /// career.json by save_to, never in it (archive.rs)
    #[serde(skip)]
    pub moved: super::archive::Moving,
}

impl Career {
    pub fn player(&self, id: &str) -> Option<&Player> {
        self.players.iter().find(|p| p.id == id)
    }
    pub fn player_mut(&mut self, id: &str) -> Option<&mut Player> {
        self.players.iter_mut().find(|p| p.id == id)
    }
    pub fn clan_name(&self, id: &str) -> String {
        if self.clan.id == id {
            return self.clan.name.clone();
        }
        self.others.iter().find(|c| c.id == id).map(|c| c.name.clone()).unwrap_or_default()
    }
    pub fn night(&self, id: &str) -> Option<&Night> {
        self.nights.iter().find(|n| n.id == id)
    }
    pub fn night_mut(&mut self, id: &str) -> Option<&mut Night> {
        self.nights.iter_mut().find(|n| n.id == id)
    }
    /// The world's seed: what makes its generated people and clans (a world code shared from another
    /// career, else this career's own id; era.rs)
    pub fn seed(&self) -> &str {
        self.extra.get("seed").and_then(|v| v.as_str()).filter(|s| !s.is_empty()).unwrap_or(&self.id)
    }
    /// The first night not played yet
    pub fn next_night(&self) -> Option<&Night> {
        self.nights.iter().find(|n| n.state != "done")
    }
    /// The first night that's played: the next night not done that isn't a rest night (rest.rs:
    /// a rest night is passed, never played; it passes by itself when a later night starts). What
    /// Get ready, the lineup and Play are for.
    pub fn next_playable(&self) -> Option<&Night> {
        self.nights.iter().find(|n| n.state != "done" && n.kind != super::rest::KIND)
    }
    /// The next free message number (past the seasons moved out too: archive.rs)
    pub fn next_n(&self) -> u32 {
        let moved = self.extra.get(super::archive::NEXT_N).and_then(Value::as_u64).unwrap_or(0) as u32;
        self.messages.iter().map(|m| m.n).max().map_or(1, |n| n + 1).max(moved)
    }
}

/// The checksum over the file's text without its own "sum" field
fn sum_of(v: &Value) -> String {
    let mut v = v.clone();
    if let Some(o) = v.as_object_mut() {
        o.remove("sum");
    }
    let mut h = Sha256::new();
    h.update(serde_json::to_vec(&v).unwrap_or_default());
    h.finalize().iter().take(12).map(|b| format!("{b:02x}")).collect()
}

/// The file's text: the career with its checksum, compact (S-02: pretty-printed it was 2.5 times
/// the size, rewritten on every click). The stats seasons aren't in it: they're in stats.json
/// (archive.rs).
pub fn to_text(c: &Career) -> Result<String, String> {
    let mut v = serde_json::to_value(c).map_err(|e| e.to_string())?;
    let o = v.as_object_mut().ok_or("not an object")?;
    o.remove(super::archive::STATS_KEY);
    let sum = sum_of(&v);
    v.as_object_mut().ok_or("not an object")?.insert("sum".into(), Value::String(sum));
    serde_json::to_string(&v).map_err(|e| e.to_string())
}

/// A career from a file's text; None when it isn't one, its checksum is wrong, or it's empty
pub fn from_text(text: &str) -> Option<Career> {
    let v: Value = serde_json::from_str(text).ok()?;
    let sum = v.get("sum")?.as_str()?.to_string();
    if sum != sum_of(&v) {
        return None;
    }
    let mut v = v;
    v.as_object_mut()?.remove("sum");
    let mut c: Career = serde_json::from_value(v).ok()?;
    sanitize_clans(&mut c);
    (c.version >= 1 && valid_id(&c.id)).then_some(c)
}

fn copy_path(file: &Path, n: usize) -> PathBuf {
    file.with_file_name(format!("career.json.{n}"))
}

/// Loads a career: career.json, else the newest good copy (and says which)
pub fn load_from(folder: &Path) -> Option<(Career, Option<usize>)> {
    let file = folder.join("career.json");
    let found = std::fs::read_to_string(&file).ok().and_then(|t| from_text(&t)).map(|c| (c, None));
    let (mut c, copy) = found.or_else(|| (1..=COPIES).find_map(|n| std::fs::read_to_string(copy_path(&file, n)).ok().and_then(|t| from_text(&t)).map(|c| (c, Some(n)))))?;
    // (an older save whose Rival skill setting a rivalry wrote over: from the journal, curve.rs)
    if c.extra.get(super::curve::KEY).is_none() {
        super::curve::recover(&mut c, &std::fs::read_to_string(folder.join("journal.jsonl")).unwrap_or_default());
    }
    // (an older save: its calendar's number and the scrapbook its earlier seasons lost, calendar.rs)
    super::calendar::migrate(&mut c, folder);
    // (a save from before regions: placed in North America, where its leagues are; regions.rs)
    super::regions::migrate(&mut c);
    // (a bot caller benched or gone since: the best of the five calls, role.rs)
    super::role::mend_caller(&mut c);
    // (seasons on the clan and calling experience, seeded once for a career from before: together.rs)
    super::together::migrate(&mut c);
    // (#clan's opening topic from before it carried the clans' names: the save's own, story.rs)
    super::story::mend_opening(&mut c);
    Some((c, copy))
}

#[cfg(test)]
thread_local! {
    /// (tests: this thread's next saves fail, as on a full disk)
    pub static FAIL_SAVES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Saves a career: the current file moves down the copies (keeping three), then the new one
/// goes in atomically. A career from a newer app is never written over.
pub fn save_to(folder: &Path, c: &Career) -> Result<(), String> {
    #[cfg(test)]
    if FAIL_SAVES.with(|f| f.get()) {
        return Err(crate::i18n::Msg::new("career.couldntSave", "Couldn't save the career ({{reason}}).").arg("reason", "disk full (test)").en());
    }
    if c.version > VERSION {
        return Err(crate::i18n::Msg::new("career.newerSave", "This career was saved by a newer Loner-Strike. Update the app to play it.").en());
    }
    // (a bot caller benched or gone by this change: saved with the best of the five calling, role.rs)
    let mended;
    let c = if super::role::needs_mend(c) {
        let mut m = c.clone();
        super::role::mend_caller(&mut m);
        mended = m;
        &mended
    } else {
        c
    };
    let text = to_text(c)?;
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    // (the past seasons moving out and the stats seasons first: a save that fails here leaves
    // career.json holding them, archive.rs)
    super::archive::write_out(folder, c).map_err(|e| crate::i18n::Msg::new("career.couldntSave", "Couldn't save the career ({{reason}}).").arg("reason", &e).en())?;
    let file = folder.join("career.json");
    // (only a good file becomes a copy: a damaged one never pushes a good copy out)
    if std::fs::read_to_string(&file).ok().and_then(|t| from_text(&t)).is_some() {
        for n in (1..COPIES).rev() {
            let _ = std::fs::rename(copy_path(&file, n), copy_path(&file, n + 1));
        }
        let _ = std::fs::copy(&file, copy_path(&file, 1));
    }
    crate::sys::write_atomic(&file, text.as_bytes()).map_err(|e| crate::i18n::Msg::new("career.couldntSave", "Couldn't save the career ({{reason}}).").arg("reason", &e).en())
}

/// Adds a line to the career's journal (what happened, in order)
pub fn journal(folder: &Path, entry: Value) {
    use std::io::Write;
    let _ = std::fs::create_dir_all(folder);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(folder.join("journal.jsonl")) {
        let _ = writeln!(f, "{entry}");
    }
}

/// A whole career as one file to keep or move to another computer: the state and its journal
/// (recordings stay where they are: they're referenced by name), the people's own photos, the
/// past seasons' Locker room and the stats seasons (archive.rs)
pub fn export(folder: &Path, c: &Career) -> Value {
    let journal: Vec<Value> = std::fs::read_to_string(folder.join("journal.jsonl")).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    let mut career = serde_json::to_value(c).unwrap_or_default();
    if let Some(o) = career.as_object_mut() {
        o.remove(super::archive::STATS_KEY);
    }
    // (and the people's photos: persona.rs)
    serde_json::json!({"format": "lscareer", "version": VERSION, "career": career, "journal": journal, "photos": super::persona::export_photos(folder, c), "archive": super::archive::all(folder, c), "stats": super::archive::stats(folder, c)})
}

/// The biggest career file that comes back in (its text). The import route takes a body big
/// enough for this as JSON (mod.rs IMPORT_BODY), and a Hardcore transfer file is checked against
/// it before the career is locked (R-003).
pub const IMPORT_MAX: usize = 32 << 20;

/// What a career file over IMPORT_MAX is told
pub fn too_big() -> String {
    crate::i18n::Msg::new("career.fileTooBig", "That career file is too big to import.").en()
}

/// A career file back as a career (under a new id) and its journal lines; never a newer version
pub fn import(text: &str, id: &str) -> Result<(Career, Vec<Value>), String> {
    let bad = || crate::i18n::Msg::new("career.badCareerFile", "That isn't a Loner-Strike career file.").en();
    if text.len() > IMPORT_MAX {
        return Err(too_big());
    }
    let mut v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| bad())?;
    if v["format"] != "lscareer" {
        return Err(bad());
    }
    if v["version"].as_u64().unwrap_or(0) > VERSION as u64 {
        return Err(crate::i18n::Msg::new("career.newerFile", "That career was saved by a newer Loner-Strike. Update the app to open it.").en());
    }
    // (only what the app itself would have written: F7-01. A stop's evidence is the engine's and
    // the system's own words, line breaks and all: kept as plain text, never refused)
    clean_machine_text(&mut v["career"]);
    check_untrusted(&v["career"])?;
    // (the past seasons and the stats seasons it carries: shown on pages, the same checks)
    check_untrusted(&v["archive"])?;
    check_untrusted(&v["stats"])?;
    let mut c: Career = serde_json::from_value(v["career"].clone()).map_err(|_| bad())?;
    super::archive::take_in(&mut c, &v).map_err(|_| bad())?;
    // (a career this app can open: a save version it knows and one of the two games; L-12: one
    // without a version imported, then never showed, as loading refuses it)
    if c.version < 1 || c.version > VERSION || !matches!(c.game.as_str(), "cstrike" | "czero") {
        return Err(bad());
    }
    check_nights(&c)?;
    // (the league's, the regional cups' and the World Cyber Gathering's maps: names, never paths; regions.rs)
    super::regions::check_untrusted(&c)?;
    c.id = id.into();
    sanitize_clans(&mut c);
    // (skin ids are this computer's Skin Studio skins: never taken from a file)
    super::looks::strip_skin_ids(&mut c);
    // (a night that was on when it was saved isn't on here)
    for n in c.nights.iter_mut().filter(|n| n.state == "playing" || n.state == "simulating") {
        n.state = "stopped".into();
    }
    // (a recording is a file on the computer it came from: only a plain name of ours is kept, and
    // it's only used if that file is in this computer's recordings folder)
    // (a night's result and a stopped night's part so far alike, and each earlier try's recording,
    // `parts`, N-03: opened by name when the night's result comes in; STAB-C6)
    for n in c.nights.iter_mut() {
        for o in [n.result.as_mut(), n.so_far.as_mut()].into_iter().flatten() {
            if o.recording.as_deref().is_some_and(|r| !super::recordings::plain_name(r)) {
                o.recording = None;
            }
            o.parts.retain(|(r, _)| super::recordings::plain_name(r));
            for note in o.coach.iter_mut() {
                if note.replay.as_ref().is_some_and(|(r, _)| !super::recordings::plain_name(r)) {
                    note.replay = None;
                }
            }
        }
    }
    if let Some(s) = c.league.as_mut() {
        s.running = None;
    }
    Ok((c, v["journal"].as_array().cloned().unwrap_or_default()))
}

/// The night kinds the app makes: the season's matches, scrims, tryouts, Map knowledge's dry
/// runs, the World Cyber Gathering, cups and the rest night ("pub", "pickup" and "practice" are read
/// as kinds in feel.rs and rest.rs). A night in a career file is one of them, or none (F7-01).
pub const NIGHT_KINDS: &[&str] = &["match", "scrim", "tryout", "dryrun", "lan", super::cups::KIND, "pub", "pickup", "practice", super::rest::KIND];

/// Where a career keeps text with line breaks (the site's customizer: site.rs clean keeps them)
const MULTILINE: &[&str] = &["site", "custom"];

/// The first text in a career file (keys too) with a control character in it, as its place
/// ("nights.3.kind"): None when there's none. Line breaks are only kept under MULTILINE.
fn control_char_at(v: &Value, path: &mut Vec<String>) -> Option<String> {
    let ok = |s: &str, path: &[String]| {
        let multiline = path.len() >= MULTILINE.len() && path.iter().zip(MULTILINE).all(|(a, b)| a == b);
        !s.chars().any(|ch| crate::datafile::forbidden(ch) && !(multiline && ch == '\n'))
    };
    match v {
        Value::String(s) => (!ok(s, path)).then(|| path.join(".")),
        Value::Array(a) => a.iter().enumerate().find_map(|(i, x)| {
            path.push(i.to_string());
            let r = control_char_at(x, path);
            path.pop();
            r
        }),
        Value::Object(m) => m.iter().find_map(|(k, x)| {
            if !ok(k, &[]) {
                return Some(format!("{}.(a key)", path.join(".")));
            }
            path.push(k.clone());
            let r = control_char_at(x, path);
            path.pop();
            r
        }),
        _ => None,
    }
}

/// A night's stop note and stop log (crash.rs: the engine's fatal error, a dialog's title, console
/// lines, the hidden server's error) with each control character made a space. They're shown on
/// the page and never go into the game's files.
fn clean_machine_text(career: &mut Value) {
    fn plain(v: &mut Value) {
        match v {
            Value::String(s) if s.chars().any(crate::datafile::forbidden) => *s = s.chars().map(|ch| if crate::datafile::forbidden(ch) { ' ' } else { ch }).collect(),
            Value::Array(a) => a.iter_mut().for_each(plain),
            Value::Object(m) => m.values_mut().for_each(plain),
            _ => {}
        }
    }
    for n in career.get_mut("nights").and_then(Value::as_array_mut).into_iter().flatten() {
        for k in ["note", "stoplog"] {
            if let Some(x) = n.get_mut(k) {
                plain(x);
            }
        }
    }
}

fn unsafe_file(what: &str) -> String {
    crate::i18n::Msg::new("career.unsafeCareerFile", "That career file has something in it Loner-Strike never writes ({{what}}), so it wasn't imported. Ask for a new copy of it, straight from the app.").arg("what", what).en()
}

/// A career from a file someone shared holds no control character anywhere (a line break in a
/// night's kind once ended up as extra lines of career_match.ini, and a plugin sent one as a
/// console command): one pass over every text and key before it's read, so fields added later
/// are covered too (F7-01)
pub fn check_untrusted(career: &Value) -> Result<(), String> {
    match control_char_at(career, &mut Vec::new()) {
        Some(at) => Err(unsafe_file(&format!("a control character in {at}"))),
        None => Ok(()),
    }
}

/// Every night of a career file is a kind the app makes, on a plain map name (F7-01; a map name
/// also goes into file names: mod.rs, the night's .lsp files)
pub fn check_nights(c: &Career) -> Result<(), String> {
    let map_ok = |m: &str| m.is_empty() || crate::archive::safe_map(m);
    for n in &c.nights {
        if !n.kind.is_empty() && !NIGHT_KINDS.contains(&n.kind.as_str()) {
            return Err(unsafe_file(&format!("a night of the kind {:?}", n.kind)));
        }
        let maps = [Some(&n.map), n.result.as_ref().map(|o| &o.map), n.so_far.as_ref().map(|o| &o.map)];
        if let Some(m) = maps.into_iter().flatten().find(|m| !map_ok(m)) {
            return Err(unsafe_file(&format!("the map name {m:?}")));
        }
    }
    Ok(())
}

/// Every clan's look cleaned (clan.rs sanitize): on loading a career file and on importing one
pub fn sanitize_clans(c: &mut Career) {
    super::clan::sanitize(&mut c.clan);
    for o in c.others.iter_mut() {
        super::clan::sanitize(o);
    }
}

/// Every career on this computer, newest played first (from the folders: no index to go stale)
pub fn list_in(root: &Path) -> Vec<Career> {
    let mut out: Vec<Career> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| load_from(&e.path()).map(|(c, _)| c))
        .collect();
    out.sort_by(|a, b| b.played.cmp(&a.played).then(b.created.cmp(&a.created)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Career {
        Career { version: VERSION, id: "c-1".into(), name: "Basement Heroes".into(), game: "cstrike".into(), fund: 60, ..Default::default() }
    }

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ls-career-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    /// A night's kill times (f32, written as their long f64 form) read back exactly, so the checksum
    /// holds: with the fast float parser 94.30000305175781 came back as 94.3000030517578 and the
    /// saved career fell back to an older copy (a stopped night stopped again on every look)
    #[test]
    fn kill_times_read_back_exactly() {
        let mut c = sample();
        let kills: Vec<Kill> = [94.3f32, 26.7, 28.8, 41.4, 56.6, 57.2, 76.7, 125.8, 0.1, 33.333].iter().map(|t| Kill { t: *t, ..Default::default() }).collect();
        c.nights.push(Night { id: "s1".into(), state: "stopped".into(), so_far: Some(Outcome { kills, ..Default::default() }), ..Default::default() });
        let text = to_text(&c).unwrap();
        let back = from_text(&text).expect("the file reads back");
        assert_eq!(back.nights[0].so_far.as_ref().unwrap().kills[0].t, 94.3f32);
    }

    /// Careers saved by an older version (the integration's old-career check: a c8 app's careers
    /// folder) load here from career.json itself, never an older copy, show their whole view, and
    /// save and read back the same: `LS_OLD_CAREERS=<careers folder> cargo test old_careers_load
    /// -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn old_careers_load() {
        let root = PathBuf::from(std::env::var("LS_OLD_CAREERS").expect("LS_OLD_CAREERS"));
        let mut n = 0;
        for e in std::fs::read_dir(&root).expect("the careers folder").flatten().filter(|e| e.path().join("career.json").is_file()) {
            let d = e.path();
            let (c, copy) = load_from(&d).unwrap_or_else(|| panic!("{}: doesn't load", d.display()));
            assert_eq!(copy, None, "{}: loaded an older copy, not career.json", d.display());
            assert!(c.version >= 1 && c.version <= VERSION, "{}: version {}", d.display(), c.version);
            let v = super::super::view(&c, None);
            assert_eq!(v["career"]["id"].as_str(), Some(c.id.as_str()));
            // (what this version added reads as an older save's: spring 2004, normal seasons)
            assert_eq!((v["length"]["startYear"].as_u64(), v["length"]["length"].as_str()), (Some(2004), Some("normal")), "{}", d.display());
            let back = from_text(&to_text(&c).unwrap()).expect("reads back");
            assert_eq!(back, c, "{}: not the same after a save here", d.display());
            // (and as a file moved to another computer: nothing the app wrote is refused, F7-01)
            if let Err(e) = import(&export(&d, &c).to_string(), "c-oldcheck") {
                panic!("{}: refused as a career file: {e}", d.display());
            }
            println!("old career {}: {} ({}), week {} {} {}, {} nights done, fund {}", c.id, c.clan.name, c.game, c.week, c.season, c.year, c.nights.iter().filter(|n| n.state == "done").count(), c.fund);
            n += 1;
        }
        assert!(n > 0, "no careers in {}", root.display());
    }

    #[test]
    fn a_career_as_one_file_and_back() {
        let dir = std::env::temp_dir().join(format!("ls-career-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut c = super::super::new_career("c-exp", "cstrike", 1);
        c.night_mut("scrim1").unwrap().state = "playing".into();
        save_to(&dir, &c).unwrap();
        journal(&dir, serde_json::json!({"what": "new"}));
        let file = export(&dir, &c);
        let (back, j) = import(&file.to_string(), "c-imp").unwrap();
        assert_eq!(back.id, "c-imp");
        assert_eq!(back.night("scrim1").unwrap().state, "stopped", "not on here");
        assert_eq!(back.players, c.players);
        assert_eq!(j.len(), 1);
        let mut newer = file.clone();
        newer["version"] = serde_json::json!(VERSION + 1);
        assert!(import(&newer.to_string(), "x").is_err());
        assert!(import("{}", "x").is_err());
        // a recording that names a path is dropped on import
        let mut evil = file.clone();
        evil["career"]["nights"][0]["result"] = serde_json::json!({"recording": "../../etc/passwd"});
        let (back, _) = import(&evil.to_string(), "c-evil").unwrap();
        assert!(back.nights[0].result.as_ref().unwrap().recording.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// F7-01: a career file someone shared can't carry a console command into the game. A night's
    /// kind outside the app's own, a control character anywhere (a key too) and a map name that
    /// isn't plain are refused; the site's texts keep their line breaks.
    #[test]
    fn a_shared_career_file_cant_hold_a_console_command() {
        let mut c = super::super::new_career("c-f7", "cstrike", 1);
        c.extra.insert("site".into(), serde_json::json!({"custom": {"welcome": "We play hard.\nWe play fair."}}));
        // (every night a new career makes, the rest night and a cup night are kinds the file may hold)
        c.nights.push(super::super::rest::night_for(3));
        c.nights.push(Night { id: "cup_1".into(), kind: super::super::cups::KIND.into(), map: "de_nuke".into(), ..Default::default() });
        assert!(c.nights.iter().all(|n| NIGHT_KINDS.contains(&n.kind.as_str())), "{:?}", c.nights.iter().map(|n| &n.kind).collect::<Vec<_>>());
        let file = serde_json::json!({"format": "lscareer", "version": VERSION, "career": serde_json::to_value(&c).unwrap(), "journal": []});
        let (back, _) = import(&file.to_string(), "c-f7b").expect("an app-made career imports");
        assert_eq!(back.extra["site"]["custom"]["welcome"], "We play hard.\nWe play fair.");
        let refused = |edit: &dyn Fn(&mut Value)| {
            let mut f = file.clone();
            edit(&mut f["career"]);
            import(&f.to_string(), "c-f7x").err()
        };
        // the audit's attack: a line break and a quoted console command in the next night's kind
        let e = refused(&|v| v["nights"][0]["kind"] = serde_json::json!("match\r\nbots1=x\";rcon_password evil;\"")).expect("refused");
        assert!(e.contains("nights.0.kind"), "{e}");
        for (what, edit) in [
            ("an unknown kind", Box::new(|v: &mut Value| v["nights"][1]["kind"] = serde_json::json!("bots1=x")) as Box<dyn Fn(&mut Value)>),
            ("a kind with a quote", Box::new(|v: &mut Value| v["nights"][1]["kind"] = serde_json::json!("match\";quit;\""))),
            ("ESC in a player's name", Box::new(|v: &mut Value| v["players"][0]["name"] = serde_json::json!("Vex\u{1b}[2J"))),
            ("a tab in a region", Box::new(|v: &mut Value| v["players"][0]["region"] = serde_json::json!("us\tx"))),
            ("NUL in a clan name", Box::new(|v: &mut Value| v["clan"]["name"] = serde_json::json!("bH\u{0}"))),
            ("a line break in a key", Box::new(|v: &mut Value| v["extra\nkey"] = serde_json::json!(1))),
            ("CR in the site's welcome", Box::new(|v: &mut Value| v["site"]["custom"]["welcome"] = serde_json::json!("a\rb"))),
            ("LF outside the customizer", Box::new(|v: &mut Value| v["site"]["posts"] = serde_json::json!(["a\nb"]))),
            ("a path for a map", Box::new(|v: &mut Value| v["nights"][0]["map"] = serde_json::json!("../../cfg/x"))),
            ("a path for a result's map", Box::new(|v: &mut Value| v["nights"][0]["result"] = serde_json::json!({"map": "..\\x y"}))),
            ("a line separator in a bio", Box::new(|v: &mut Value| v["players"][1]["bio"] = serde_json::json!("hi\u{2028}there"))),
        ] {
            assert!(refused(&*edit).is_some(), "{what}");
        }
        // a stop's evidence in the engine's own words (line breaks, tabs) comes in as plain text
        let mut f = file.clone();
        f["career"]["nights"][0]["note"] = serde_json::json!("The hidden server crashed. (FATAL ERROR\r\nSys_Error: x\n)");
        f["career"]["nights"][0]["stoplog"] = serde_json::json!([{"kind": "crash", "evidence": {"fatal": "Host_Error:\tbad\n", "errors": ["a\nb"]}}]);
        let (back, _) = import(&f.to_string(), "c-f7c").expect("a stop's evidence doesn't refuse the file");
        assert_eq!(back.nights[0].note, "The hidden server crashed. (FATAL ERROR  Sys_Error: x )");
        assert!(!serde_json::to_string(&back.nights[0].extra["stoplog"]).unwrap().contains("\\n"));
    }

    #[test]
    fn a_career_round_trips_with_its_checksum() {
        let c = sample();
        let t = to_text(&c).unwrap();
        assert_eq!(from_text(&t), Some(c.clone()));
        // a changed value without a new checksum isn't trusted
        assert_eq!(from_text(&t.replace("\"fund\":60", "\"fund\":6000")), None);
        assert_eq!(from_text("{}"), None);
        assert_eq!(from_text("not json"), None);
    }

    #[test]
    fn unknown_fields_are_kept() {
        let mut v = serde_json::to_value(sample()).unwrap();
        v["from_the_future"] = serde_json::json!({"a": 1});
        v["players"] = serde_json::json!([{"id": "leek", "name": "Vex", "shoe_size": 44}]);
        let c: Career = serde_json::from_value(v).unwrap();
        let back = serde_json::to_value(&c).unwrap();
        assert_eq!(back["from_the_future"]["a"], 1);
        assert_eq!(back["players"][0]["shoe_size"], 44);
    }

    #[test]
    fn three_copies_and_a_damaged_file_falls_back() {
        let d = scratch("copies");
        let mut c = sample();
        for fund in [1, 2, 3, 4, 5] {
            c.fund = fund;
            save_to(&d, &c).unwrap();
        }
        assert_eq!(load_from(&d).unwrap().0.fund, 5);
        assert_eq!(from_text(&std::fs::read_to_string(d.join("career.json.1")).unwrap()).unwrap().fund, 4);
        assert_eq!(from_text(&std::fs::read_to_string(d.join("career.json.3")).unwrap()).unwrap().fund, 2);
        assert!(!d.join("career.json.4").exists());
        // damaged: the newest good copy, and saying which
        std::fs::write(d.join("career.json"), "{\"half\": ").unwrap();
        let (got, from) = load_from(&d).unwrap();
        assert_eq!((got.fund, from), (4, Some(1)));
        // saving again doesn't push a good copy out for the damaged file
        c.fund = 6;
        save_to(&d, &c).unwrap();
        assert_eq!(from_text(&std::fs::read_to_string(d.join("career.json.1")).unwrap()).unwrap().fund, 4);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_newer_career_is_never_written_over() {
        let d = scratch("newer");
        let mut c = sample();
        c.version = VERSION + 1;
        assert!(save_to(&d, &c).is_err());
        assert!(!d.join("career.json").exists());
    }

    #[test]
    fn ids_and_the_list() {
        assert!(valid_id("c-20261208-1"));
        for bad in ["", "../x", "A", "a b", "a/b", &"x".repeat(41)] {
            assert!(!valid_id(bad), "{bad}");
        }
        let d = scratch("list");
        let mut a = sample();
        a.id = "a".into();
        a.played = 5;
        let mut b = sample();
        b.id = "b".into();
        b.played = 9;
        save_to(&d.join("a"), &a).unwrap();
        save_to(&d.join("b"), &b).unwrap();
        std::fs::create_dir_all(d.join("junk")).unwrap();
        std::fs::write(d.join("junk/career.json"), "x").unwrap();
        assert_eq!(list_in(&d).iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["b", "a"]);
        let _ = std::fs::remove_dir_all(&d);
    }
}
