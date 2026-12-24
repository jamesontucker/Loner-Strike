//! Bot chat: the lines bots say, browsed by section, and the person's own lines, edited with pickers
//! instead of the ini syntax (docs/bot-chat-style.md, "Your own lines").
//!
//! - Loner-Strike's lines are configs/gamemodes/botchat.ini and botchat-*.ini (English), and
//!   botchat/<lang>/*.ini for each language bots type in (docs/TRANSLATING.md). An update replaces
//!   them, so they're only read here.
//! - The person's own lines are botchat-user.ini beside them (English) and botchat/<lang>/botchat-user.ini:
//!   gm_botchat reads that file last. Its sections add to Loner-Strike's; `[_off]` turns shipped lines
//!   off ("section|conditions|text" one line, "section" all of a section's shipped lines); `[_hobby]`
//!   ("*|id=word") is what bots call a hobby in that language ({hobby}), the hobbies of Bot people's
//!   Hobbies tab. Loner-Strike never ships the file, so updates leave it alone.
//! - The file round-trips: its comments, blank lines, unknown lines and order stay; an unchanged file
//!   is written byte for byte (CRLF, a BOM, no newline at the end).
//! - Checks follow gm_botchat's limits: a section name of 47 characters, 1024 sections, 95 characters of
//!   conditions, 127 bytes a line in English (its lines are kept in 128-cell arrays), 255 in a language
//!   (LANG_LINE), 100 characters of text (180 bytes in a language), 256 lines a section can pick from
//!   (MAX_CANDIDATES), and the conditions and placeholders scripts/botchat-lint.py knows.
//! - Preview: which of a sample of the regulars (people.rs `who`) would say a line, what it waits on
//!   (the moment, the one it's said to), and the line with its placeholders filled in.
//!
//! App window only (merged into tools::local_routes). Errors are `{error}` with status 200; POSTs
//! need the panel header.

use super::people::{self, People};
use crate::server::Shared;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

pub const USER_FILE: &str = "botchat-user.ini";
const NO_GAME: &str = "Set up the game on this computer first.";
const NOT_SET_UP: &str = "Loner-Strike isn't set up in this game yet, so there are no bot chat lines to edit. Set it up in Settings › Setup first.";
const INTERNAL: &str = "Loner-Strike hit an internal error with the bot chat lines. Try again, and copy the diagnostics from Settings if it keeps happening.";
/// NOT_SET_UP and INTERNAL as messages (the same English), so the replies that carry them get their keys
#[allow(dead_code)]
const FIXED_TEXTS: [crate::i18n::Msg; 2] = [
    crate::i18n::Msg::new("tools.botchat.notSetUp", "Loner-Strike isn't set up in this game yet, so there are no bot chat lines to edit. Set it up in Settings › Setup first."),
    crate::i18n::Msg::new("tools.botchat.internal", "Loner-Strike hit an internal error with the bot chat lines. Try again, and copy the diagnostics from Settings if it keeps happening."),
];
const KEEP: usize = 10;
const MAX_FILE: u64 = 4 << 20;

/// gm_botchat's limits (see the top)
pub const MAX_SECTIONS: usize = 1024;
pub const MAX_SECTION_NAME: usize = 47;
pub const MAX_COND: usize = 95;
pub const MAX_LINE_EN: usize = 127;
pub const MAX_LINE_LANG: usize = 255;
pub const MAX_TEXT_CHARS: usize = 100;
pub const MAX_TEXT_BYTES_LANG: usize = 180;
pub const MAX_CANDIDATES: usize = 256;
/// how many lines of their own a file may hold (not the plugin's: a sane size for a hand-made list)
pub const MAX_MINE: usize = 5000;

/// The personality letters and mood marks a condition word can be made of (gm_botchat PERSONAS, `- + ^ =`).
const MOODS: &str = "-+^=";

/// What a key=value condition can be (scripts/botchat-lint.py, gm_botchat fact_match, gm_people n_match).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    /// one of the values, in order: compared by place (>= works)
    Trait,
    /// one of a list of words: = or != only
    Words(&'static [&'static str]),
    /// a number
    Number,
    /// a kind of person (people.ini archetypes)
    Arch,
    /// one of people.ini's hobbies
    Hobby,
    /// any word (map: part of the map's name; flag: one a line set with !set)
    Free,
    /// the start of a mode's id in modes.ini
    Mode,
    /// a bot language code
    Lang,
}

/// group: who (the bot itself), moment (what's going on), other (the one it's said to or about)
const FACTS: &[(&str, &str, Kind)] = &[
    ("warmth", "who", Kind::Trait),
    ("ego", "who", Kind::Trait),
    ("temper", "who", Kind::Trait),
    ("talk", "who", Kind::Trait),
    ("humor", "who", Kind::Trait),
    ("age", "who", Kind::Trait),
    ("skill", "who", Kind::Trait),
    ("role", "who", Kind::Trait),
    ("region", "who", Kind::Trait),
    ("style", "who", Kind::Trait),
    ("arch", "who", Kind::Arch),
    ("hobby", "who", Kind::Hobby),
    ("sex", "who", Kind::Words(&["man", "woman"])),
    ("lang", "who", Kind::Lang),
    ("minor", "who", Kind::Number),
    ("phase", "moment", Kind::Words(&["dead", "freeze", "live", "end"])),
    ("kills", "moment", Kind::Number),
    ("deaths", "moment", Kind::Number),
    ("frags", "moment", Kind::Number),
    ("kd", "moment", Kind::Number),
    ("alive", "moment", Kind::Number),
    ("enemies", "moment", Kind::Number),
    ("diff", "moment", Kind::Number),
    ("round", "moment", Kind::Words(&["pistol", "eco", "force", "full", "last"])),
    // what the mode is played for (ls_modetraits.inc, gm_botchat mode_plays): CS's buy rounds, the map's sites or
    // hostages between two CS sides, callouts
    ("play", "moment", Kind::Words(&["buy", "obj", "call"])),
    ("team", "moment", Kind::Words(&["t", "ct", "spec"])),
    ("time", "moment", Kind::Words(&["night", "morning", "day", "evening"])),
    ("joined", "moment", Kind::Number),
    ("map", "moment", Kind::Free),
    ("mode", "moment", Kind::Mode),
    ("rude", "moment", Kind::Number),
    ("flag", "moment", Kind::Free),
    ("other", "other", Kind::Words(&["human", "bot", "none"])),
    ("rel", "other", Kind::Number),
    ("fam", "other", Kind::Number),
    ("days", "other", Kind::Number),
    ("rival", "other", Kind::Number),
    ("lop", "other", Kind::Number),
    ("lkills", "other", Kind::Number),
    ("ldeaths", "other", Kind::Number),
    ("vs", "other", Kind::Number),
    ("vsby", "other", Kind::Number),
    ("clanmate", "other", Kind::Number),
    ("friend", "other", Kind::Number),
    ("moment", "other", Kind::Number),
    ("mgood", "other", Kind::Number),
    ("mbad", "other", Kind::Number),
    ("mkind", "other", Kind::Words(&["clutch", "trade", "knife", "kept", "tk", "knifed", "rude", "broke"])),
    ("mdays", "other", Kind::Number),
    ("nick", "other", Kind::Number),
];
const OPTIONS: &[&str] = &["odds", "cd", "once", "set"];
/// placeholders lines may use (lint PLACEHOLDERS)
pub const PLACEHOLDERS: &[&str] = &[
    "name", "other", "map", "place", "weapon", "hs", "carrier", "us", "them", "diff", "timeleft", "nextmap", "tag", "hobby", "age", "city", "job", "money", "gun", "hp", "left", "ago", "site", "kills",
    "nickname", "moment_map", "moment_kind", "moment_detail", "moment_when", "days", "spot", "item", "plan", "said", "ask", "nick",
];

fn fact(k: &str) -> Option<(&'static str, Kind)> {
    FACTS.iter().find(|(n, _, _)| *n == k).map(|(_, g, kind)| (*g, *kind))
}

fn trait_values(k: &str) -> Option<&'static [&'static str]> {
    // (gm_people's own list for region: a bot of another language is from where it's spoken)
    if k == "region" {
        return Some(&["us", "uk", "de", "se", "pl", "ru", "br", "fr", "nl", "es", "au", "fi", "dk", "lv", "tr", "ua", "cn", "ro", "bg", "rs", "hr", "cz", "sk", "hu", "lt", "it", "pt", "kz", "az", "uz", "vn", "id", "mn", "gr", "ee", "by", "ph", "my", "tw", "jp", "kr"]);
    }
    people::TRAITS.iter().find(|(n, _)| *n == k).map(|(_, v)| *v)
}

// ---- the files ----------------------------------------------------------------------------

/// Where a game keeps the bot chat files.
#[derive(Clone)]
pub struct Files {
    /// configs/gamemodes
    pub cfg: PathBuf,
    pub app: PathBuf,
    pub label: String,
}

impl Files {
    pub fn lang_dir(&self, lang: &str) -> PathBuf {
        if lang == "en" { self.cfg.clone() } else { self.cfg.join("botchat").join(lang) }
    }
    pub fn user(&self, lang: &str) -> PathBuf {
        self.lang_dir(lang).join(USER_FILE)
    }
    /// Loner-Strike's files for a language, in the order the lists are kept: botchat.ini then the
    /// rest by name (English); every .ini of the folder by name (a language)
    pub fn shipped(&self, lang: &str) -> Vec<PathBuf> {
        let dir = self.lang_dir(lang);
        let mut v: Vec<PathBuf> = std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .filter(|p| {
                let n = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase();
                n.ends_with(".ini") && n != USER_FILE && (lang != "en" || n == "botchat.ini" || (n.starts_with("botchat-") && n.len() > 12))
            })
            .collect();
        v.sort_by_key(|p| {
            let n = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase();
            (n != "botchat.ini", n)
        });
        v
    }
}

/// A language's files are UTF-8; English is read byte for byte (Latin-1)
fn read_file(p: &Path, lang: &str) -> Result<Option<String>, String> {
    match std::fs::metadata(p) {
        Err(_) => Ok(None),
        Ok(m) if m.len() > MAX_FILE => Err(crate::i18n::Msg::new("tools.botchat.fileTooBig", "{{file}} is too big to be a bot chat file.").arg("file", p.display()).en()),
        Ok(_) => {
            if lang == "en" {
                crate::sys::read_latin1(p).map(Some).map_err(|e| crate::i18n::Msg::new("tools.creatures.couldntRead", "Couldn't read {{path}}: {{reason}}").arg("path", p.display()).arg("reason", &e).en())
            } else {
                std::fs::read(p).map(|b| Some(String::from_utf8_lossy(&b).into_owned())).map_err(|e| crate::i18n::Msg::new("tools.creatures.couldntRead", "Couldn't read {{path}}: {{reason}}").arg("path", p.display()).arg("reason", &e).en())
            }
        }
    }
}

fn file_bytes(text: &str, lang: &str) -> Vec<u8> {
    if lang == "en" {
        text.chars().map(|c| if (c as u32) < 256 { c as u8 } else { b'?' }).collect()
    } else {
        text.as_bytes().to_vec()
    }
}

// ---- Loner-Strike's lines -------------------------------------------------------------------

/// A shipped line: its conditions and text, where it is
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Line {
    pub cond: String,
    pub text: String,
    pub file: String,
    /// its line in the file (from 1)
    pub n: usize,
}

/// A section as the shipped files have it
#[derive(Debug, Clone, Serialize, Default)]
pub struct Section {
    pub name: String,
    /// the "; ---- heading" it's under in the English files ("coming and going")
    pub group: String,
    /// the comment right above it, if any
    pub note: String,
    pub lines: Vec<Line>,
}

/// gm_botchat's line read: trimmed, a | after the first character
fn split_line(t: &str) -> Option<(String, String)> {
    let bar = t.find('|')?;
    if bar == 0 {
        return None;
    }
    Some((t[..bar].trim().to_string(), t[bar + 1..].trim().to_string()))
}

fn strip_bom(t: &str) -> &str {
    t.strip_prefix('\u{feff}').or_else(|| t.strip_prefix("\u{ef}\u{bb}\u{bf}")).unwrap_or(t)
}

/// The lists the Bot chat page puts sections under (chatlines.json group.<id>), by the English files'
/// "; ---- heading" a section is first under. A heading not here shows as itself, less its "(notes)".
const GROUPS: &[(&str, &[&str])] = &[
    ("comingGoing", &["coming and going", "a person back within half an hour of leaving"]),
    ("kills", &["kills"]),
    ("rounds", &["rounds", "the round coming", "a match: half-time and overtime"]),
    ("dying", &["dying"]),
    ("teamkills", &["teamkills"]),
    ("friendlyFire", &["a teammate's flash", "a teammate keeps shooting this bot (friendly fire on): more each time"]),
    ("bomb", &["the bomb"]),
    ("mapEnd", &["the end of a map", "voting for the next map"]),
    ("rivals", &["rivals, clans"]),
    ("server", &["other plugins"]),
    ("micSpam", &["mic spammers (gm_botvoice: a bot playing music or spamming a clip on the mic, the hldj / hlss"]),
    ("unlucky", &["in the way", "a whiffed spray: ten shots, nothing hit (said once out of the fight)"]),
    ("hackers", &["hackers"]),
    ("modes", &["gun game: someone is on the knife (the last level)", "the mode's own talk"]),
    ("person", &["a person's kill, said by a teammate", "how a person plays"]),
    ("callouts", &["spotted: what a bot first sees this round (team chat)", "callouts (dead, to the team)", "callouts from people (\"two long\", \"awp mid\", \"they are b\")"]),
    ("drops", &["drops (gm_botfun)", "drops when broke"]),
    ("answers", &[
        "answers to people",
        "someone typing a lot",
        "a line to everyone, no clear topic (\"who up playin with they worm\", \"who wants pizza\")",
        "\"you guys awake\", \"is this server dead\", \"can you hear me\"",
        "the map, the server",
        "the team",
        "anyone here",
        "nice round, gj all",
    ]),
    ("gameState", &[
        "answers with game state",
        "who killed me",
        "where to go",
        "how the round was lost",
        "enemies left",
        "where (more lines for [r_where], which botchat-replies.ini starts)",
        "what they have (\"are they eco\", \"what do they have\")",
    ]),
    ("selfAsk", &["money", "guns", "health", "kills and armor (\"how many kills u got\", \"do u have armor\")"]),
    ("mates", &["\"what is pickle doing\", \"wheres pickle\", \"is pickle alive\": a teammate (often dead, watching)"]),
    ("botAnswers", &[
        "answers between bots (asked for with >tag)",
        "bots answering each other ({other} is the bot it answers)",
        "follow-ups between bots: {other} is the bot that just spoke",
    ]),
    ("t", &["threads: carrying on with a person who answers back"]),
    ("smallTalk", &["small talk: the rest of 2004"]),
    ("personal", &[
        "\"how old are you guys\", \"are you 12\"",
        "\"where are you guys from\", \"anyone from cali\"",
        "\"hows the weather\"",
        "\"what do you guys do for work\", \"you in school\"",
        "personal small talk, by topic (anything else personal: [r_irl])",
    ]),
    ("irl", &["small talk (gm_botchat_banter.inc): nothing here is about the game", "someone who sounds really down: plain and kind, never preachy"]),
    ("stories", &["ai conversation (run 9): asked for a story, a life story, a fun thing, the lobby's vibe"]),
    ("rude", &["crude bait: \"send nudes\", \"any girls here\", \"be my gf\"", "harsh gamer trash talk, only with \"bots can be rude\" on", "kys"]),
    ("reqDo", &["requests: doing it", "\"go hostages\""]),
    ("reqNo", &["requests: not now, won't, can't"]),
    ("reqOther", &["more lines for the small answers"]),
    ("bombAsks", &["the bomb, asked of the one carrying it (\"plant\", \"plant b\", \"give me the bomb\")"]),
    ("buying", &["buy calls (\"eco\", \"force\", \"full buy\")", "grenades asked for (\"flash for me\", \"smoke mid\", \"nade them\")", "\"someone buy me an awp\""]),
    ("orders", &["orders: fake, flank, fall back, defuse", "the everyday orders and the rest of the fun (gm_botchat_casual.inc)"]),
    ("fun", &["fun asks: \"do something crazy\", \"shoot each other\", \"conga line\""]),
    ("games", &["teamwork and games: trade, boost, knife duel, race, hide and seek, roast"]),
    ("jb", &["jailbreak (gm_jail says when)"]),
    ("friend", &[
        "a friend joins and you're here",
        "you join and a friend is here",
        "talking to you (dead, freeze time, the round's end)",
        "to another of your friends",
        "someone trash-talks you ({other} is them)",
        "sticking with you this round (team chat)",
        "you added this bot with /friend",
        "unfriended: you kept teamkilling it / insulting it",
    ]),
    ("memory", &[
        "you join (or a friend says hi), and it remembers something from another day",
        "a friend talks to you about a shared moment (dead, freeze time, the round's end)",
        "it happens again (said by the bot it happens to, when the first time was another day)",
    ]),
    ("locker", &[
        "a promise to hold a spot (a ct round)",
        "a promise to drop him a gun",
        "the gun reached him",
        "another promise: to carry, to entry, a start, \"we win this one\"",
        "the plan agreed for tonight",
        "an ask he took (stop rushing: he slows down tonight)",
        "an ask he turned down",
        "an argument in the locker room (a rival brings it up too)",
        "praise",
        "a joke",
        "the nickname you gave him",
        "the promise broken in the match (twice: called out once)",
        "the promise kept three rounds",
    ]),
];

/// A "; ---- heading" as the list it goes under: its id in GROUPS, else the heading less "(...)" notes
fn group_id(heading: &str) -> String {
    let h = heading.trim().to_lowercase();
    if let Some((id, _)) = GROUPS.iter().find(|(_, hs)| hs.contains(&h.as_str())) {
        return id.to_string();
    }
    let mut out = String::new();
    let mut depth = 0usize;
    for c in heading.chars() {
        match c {
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Every shipped section of a language (English group headings and notes; a language's own sections)
pub fn read_shipped(f: &Files, lang: &str) -> Result<BTreeMap<String, Section>, String> {
    let mut out: BTreeMap<String, Section> = BTreeMap::new();
    for p in f.shipped(lang) {
        let Some(text) = read_file(&p, lang)? else { continue };
        let file = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let (mut cur, mut group, mut note): (Option<String>, String, Vec<String>) = (None, String::new(), vec![]);
        for (i, raw) in text.lines().enumerate() {
            let t = strip_bom(raw).trim();
            if t.is_empty() {
                note.clear();
                continue;
            }
            if let Some(c) = t.strip_prefix(';') {
                let c = c.trim();
                if c.starts_with("----") {
                    group = c.trim_matches(|ch: char| ch == '-' || ch == ' ').to_string();
                    note.clear();
                } else {
                    note.push(c.to_string());
                }
                continue;
            }
            if t.starts_with('[') {
                let name = t[1..].split(']').next().unwrap_or("").to_ascii_lowercase();
                let s = out.entry(name.clone()).or_insert_with(|| Section { name: name.clone(), ..Default::default() });
                if s.group.is_empty() {
                    s.group = group_id(&group);
                }
                if s.note.is_empty() && !note.is_empty() {
                    s.note = note.join(" ");
                }
                note.clear();
                cur = Some(name);
                continue;
            }
            note.clear();
            if let (Some(sec), Some((cond, text))) = (&cur, split_line(t)) {
                out.get_mut(sec).unwrap().lines.push(Line { cond, text, file: file.clone(), n: i + 1 });
            }
        }
    }
    Ok(out)
}

// ---- the person's own file ----------------------------------------------------------------------

/// One of their lines
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct MyLine {
    pub section: String,
    pub cond: String,
    pub text: String,
}

/// A shipped line turned off: `line` is "conditions|text" as the shipped file has it; "" is every
/// shipped line of the section
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Off {
    pub section: String,
    pub line: String,
}

/// What bots call a hobby in this language ([_hobby])
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Word {
    pub hobby: String,
    pub word: String,
}

/// Everything in their file for one language
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Mine {
    pub lines: Vec<MyLine>,
    pub off: Vec<Off>,
    pub words: Vec<Word>,
}

#[derive(Debug, Clone)]
enum Item {
    /// a comment, a blank line or one the game skips, as it was
    Raw(String),
    Header(String),
    Line(String),
    Off(String),
    Word(String),
}

/// Their file as read: the model, plus everything needed to write it back as it was
#[derive(Debug, Clone, Default)]
pub struct UserDoc {
    pub mine: Mine,
    items: Vec<(Item, String)>,
    crlf: bool,
    bom: bool,
    end_newline: bool,
}

fn parse_off(t: &str) -> Option<Off> {
    let (sec, line) = match t.split_once('|') {
        Some((s, l)) => (s.trim(), l.trim()),
        None => (t.trim(), ""),
    };
    if sec.is_empty() {
        return None;
    }
    Some(Off { section: sec.to_ascii_lowercase(), line: line.to_string() })
}

fn parse_word(t: &str) -> Option<Word> {
    let (_, kv) = split_line(t)?;
    let (k, v) = kv.split_once('=')?;
    Some(Word { hobby: k.trim().to_ascii_lowercase(), word: v.trim().to_string() })
}

fn line_text(l: &MyLine) -> String {
    format!("{}|{}", l.cond.trim(), l.text.trim())
}
fn off_text(o: &Off) -> String {
    if o.line.is_empty() { o.section.clone() } else { format!("{}|{}", o.section, o.line) }
}
fn word_text(w: &Word) -> String {
    format!("*|{}={}", w.hobby, w.word)
}

/// Reads their file (or any bot chat file: the format is the same).
pub fn parse_user(text: &str) -> UserDoc {
    let bom = text.starts_with('\u{feff}');
    let body = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut d = UserDoc { crlf: body.contains("\r\n"), bom, end_newline: body.ends_with('\n') || body.is_empty(), ..Default::default() };
    let mut sec = String::new();
    let lines: Vec<&str> = if body.is_empty() { vec![] } else { body.strip_suffix('\n').unwrap_or(body).split('\n').collect() };
    for raw in lines {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        let t = raw.trim();
        let item = if t.is_empty() || t.starts_with(';') {
            Item::Raw(raw.to_string())
        } else if t.starts_with('[') {
            sec = t[1..].split(']').next().unwrap_or("").to_ascii_lowercase();
            Item::Header(raw.to_string())
        } else if sec == "_off" {
            match parse_off(t) {
                Some(o) => {
                    d.mine.off.push(o);
                    Item::Off(raw.to_string())
                }
                None => Item::Raw(raw.to_string()),
            }
        } else if sec == "_hobby" {
            match parse_word(t) {
                Some(w) => {
                    d.mine.words.push(w);
                    Item::Word(raw.to_string())
                }
                None => Item::Raw(raw.to_string()),
            }
        } else if !sec.is_empty() && !sec.starts_with('_') {
            match split_line(t) {
                Some((cond, text)) => {
                    d.mine.lines.push(MyLine { section: sec.clone(), cond, text });
                    Item::Line(raw.to_string())
                }
                None => Item::Raw(raw.to_string()),
            }
        } else {
            Item::Raw(raw.to_string())
        };
        d.items.push((item, sec.clone()));
    }
    d
}

const NEW_FILE_HEAD: &str = "; Your own bot chat lines (gm_botchat reads this file after Loner-Strike's own; updates never touch it).\n; Made in Loner-Strike's Bot chat page; you can edit it by hand too: docs/bot-chat-style.md, \"Your own lines\".\n; [section] then conditions|text adds lines; [_off] section|conditions|text (or just section) turns shipped lines\n; off; [_hobby] *|id=word is what bots call a hobby.";

impl UserDoc {
    /// Their file with `mine` in it: what didn't change stays as it was, where it was (a line kept is
    /// matched to its own place in the file; a changed or new one goes after the one before it in the
    /// list; a section the file hasn't got goes at the end)
    pub fn write(&self, mine: &Mine) -> String {
        type Q = std::collections::VecDeque<String>;
        // the model's entries per section, in order (and the order sections first come in)
        let mut model: HashMap<String, Vec<String>> = HashMap::new();
        let mut order: Vec<String> = vec![];
        let entries = mine
            .lines
            .iter()
            .map(|l| (l.section.to_ascii_lowercase(), line_text(l)))
            .chain(mine.off.iter().map(|o| ("_off".to_string(), off_text(o))))
            .chain(mine.words.iter().map(|w| ("_hobby".to_string(), word_text(w))));
        for (sec, text) in entries {
            if !model.contains_key(&sec) {
                order.push(sec.clone());
            }
            model.entry(sec).or_default().push(text);
        }
        // the file's entries: where each is, as the model writes it, and as the file had it
        let canon = |item: &Item, sec: &str| -> Option<String> {
            match item {
                Item::Line(r) => split_line(r.trim()).map(|(c, t)| line_text(&MyLine { section: sec.to_string(), cond: c, text: t })),
                Item::Off(r) => parse_off(r.trim()).map(|o| off_text(&o)),
                Item::Word(r) => parse_word(r.trim()).map(|w| word_text(&w)),
                _ => None,
            }
        };
        let mut places: HashMap<String, Vec<(usize, String)>> = HashMap::new();
        let mut raws: HashMap<(String, String), Q> = HashMap::new();
        let mut header: HashMap<String, usize> = HashMap::new();
        for (i, (item, sec)) in self.items.iter().enumerate() {
            if let Item::Header(_) = item {
                header.insert(sec.clone(), i);
            }
            if let (Some(c), Item::Line(r) | Item::Off(r) | Item::Word(r)) = (canon(item, sec), item) {
                places.entry(sec.clone()).or_default().push((i, c.clone()));
                raws.entry((sec.clone(), c)).or_default().push_back(r.clone());
            }
        }
        // what goes where: each of the file's entries is kept, replaced or dropped; the rest after a header
        let mut at: HashMap<usize, Vec<String>> = HashMap::new();
        let mut after: HashMap<usize, Vec<String>> = HashMap::new();
        let mut fresh: Vec<(String, Vec<String>)> = vec![];
        for sec in &order {
            let m = &model[sec];
            let p = places.get(sec).cloned().unwrap_or_default();
            let mut slots: Vec<Vec<String>> = vec![vec![]; p.len()];
            let (mut next, mut last, mut pending) = (0usize, None::<usize>, vec![]);
            for c in m {
                if let Some(k) = (next..p.len()).find(|&k| p[k].1 == *c) {
                    slots[k].append(&mut pending);
                    slots[k].push(c.clone());
                    next = k + 1;
                    last = Some(k);
                } else if let Some(k) = last {
                    slots[k].push(c.clone());
                } else {
                    pending.push(c.clone());
                }
            }
            if !pending.is_empty() {
                if !p.is_empty() {
                    pending.append(&mut slots[0]);
                    slots[0] = pending;
                } else if let Some(h) = header.get(sec) {
                    after.insert(*h, pending);
                } else {
                    fresh.push((sec.clone(), pending));
                }
            }
            for (k, (i, _)) in p.iter().enumerate() {
                at.insert(*i, std::mem::take(&mut slots[k]));
            }
        }
        let mut out: Vec<String> = vec![];
        let mut shown = |sec: &str, c: String, out: &mut Vec<String>| {
            let r = raws.get_mut(&(sec.to_string(), c.clone())).and_then(|q| q.pop_front()).unwrap_or(c);
            out.push(r);
        };
        for (i, (item, sec)) in self.items.iter().enumerate() {
            match item {
                Item::Raw(r) | Item::Header(r) => out.push(r.clone()),
                // (an entry of a section the model has none of: dropped)
                _ => {
                    for c in at.remove(&i).unwrap_or_default() {
                        shown(sec, c, &mut out);
                    }
                }
            }
            for c in after.remove(&i).unwrap_or_default() {
                shown(sec, c, &mut out);
            }
        }
        // (a file made now gets a heading saying what it is)
        let new_file = self.items.is_empty() && !fresh.is_empty();
        if new_file {
            out.extend(NEW_FILE_HEAD.lines().map(String::from));
        }
        for (sec, list) in fresh {
            if out.last().is_some_and(|l| !l.trim().is_empty()) {
                out.push(String::new());
            }
            out.push(format!("[{sec}]"));
            out.extend(list);
        }
        let nl = if self.crlf { "\r\n" } else { "\n" };
        let mut s = out.join(nl);
        if (self.end_newline || new_file) && !out.is_empty() {
            s.push_str(nl);
        }
        if self.bom {
            s.insert(0, '\u{feff}');
        }
        s
    }
}

// ---- conditions ---------------------------------------------------------------------------------

/// A condition word as the page shows it
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Token {
    /// any | letters | fact | option | bad
    pub kind: &'static str,
    pub key: String,
    pub op: String,
    pub value: String,
    /// who | moment | other (facts), or "" for the rest
    pub group: &'static str,
    /// letters: the personality letters and the mood marks in it
    pub letters: String,
    pub moods: String,
}

/// Where a condition's operator is (gm_botchat op_at: >= <= != = < >)
fn op_at(t: &str) -> Option<(usize, usize)> {
    let b = t.as_bytes();
    for i in 1..b.len() {
        match b[i] {
            b'>' | b'<' | b'!' | b'=' => {
                if b[i] == b'!' && b.get(i + 1) != Some(&b'=') {
                    continue;
                }
                let two = (b[i] != b'=') && b.get(i + 1) == Some(&b'=');
                return Some((i, if two { 2 } else { 1 }));
            }
            _ => {}
        }
    }
    None
}

pub fn tokens(cond: &str) -> Vec<Token> {
    cond.split_whitespace()
        .map(|t| {
            let mut tok = Token { kind: "bad", key: String::new(), op: String::new(), value: String::new(), group: "", letters: String::new(), moods: String::new() };
            if let Some(o) = t.strip_prefix('!') {
                let (k, v) = o.split_once('=').unwrap_or((o, ""));
                tok.kind = "option";
                tok.key = k.to_string();
                tok.op = "=".into();
                tok.value = v.to_string();
            } else if t == "*" {
                tok.kind = "any";
            } else if let Some((i, n)) = op_at(t) {
                tok.kind = "fact";
                tok.key = t[..i].to_string();
                tok.op = t[i..i + n].to_string();
                tok.value = t[i + n..].to_string();
                tok.group = fact(&tok.key).map(|(g, _)| g).unwrap_or("");
            } else {
                tok.kind = "letters";
                tok.letters = t.chars().filter(|c| !MOODS.contains(*c)).collect();
                tok.moods = t.chars().filter(|c| MOODS.contains(*c)).collect();
            }
            tok
        })
        .collect()
}

/// What a check knows besides the line: the hobbies, kinds, modes and reply sections there are
pub struct Known {
    pub hobbies: Vec<String>,
    pub kinds: Vec<String>,
    pub modes: Vec<String>,
    /// every section bots can say from: the shipped ones (English) and theirs
    pub sections: std::collections::HashSet<String>,
}

fn is_number(v: &str) -> bool {
    let v = v.strip_prefix('-').unwrap_or(v);
    !v.is_empty() && v.split_once('.').map_or(v.bytes().all(|c| c.is_ascii_digit()), |(a, b)| !a.is_empty() && !b.is_empty() && (a.to_string() + b).bytes().all(|c| c.is_ascii_digit()))
}

/// The conditions' problems: (text, error)
pub fn check_cond(cond: &str, k: &Known) -> Vec<(String, bool)> {
    let mut out = vec![];
    if cond.trim().is_empty() {
        out.push((crate::i18n::Msg::new("tools.botchat.check.needsCondition", "A line needs at least one condition: * is anyone.").en(), true));
        return out;
    }
    if cond.len() > MAX_COND {
        out.push((crate::i18n::Msg::new("tools.botchat.check.condLong", "The conditions are {{count}} characters; the game reads {{max}}.").arg("count", cond.len()).arg("max", MAX_COND).en(), true));
    }
    if cond.contains(['|', '\r', '\n']) || cond.chars().any(char::is_control) {
        out.push((crate::i18n::Msg::new("tools.botchat.check.condChars", "The conditions can't have a | or a line break in them.").en(), true));
    }
    for t in tokens(cond) {
        match t.kind {
            "option" => {
                if !OPTIONS.contains(&t.key.as_str()) || t.value.is_empty() {
                    out.push((crate::i18n::Msg::new("tools.botchat.check.badOption", "!{{option}} isn't an option: !odds=, !cd=, !once= or !set=.").arg("option", &t.key).en(), true));
                } else if (t.key == "odds" || t.key == "cd") && !is_number(&t.value) {
                    out.push((crate::i18n::Msg::new("tools.botchat.check.optionNumber", "!{{option}} needs a number.").arg("option", &t.key).en(), true));
                } else if t.key == "odds" && t.value.parse::<f64>().is_ok_and(|v| !(1.0..=100.0).contains(&v)) {
                    out.push((crate::i18n::Msg::new("tools.botchat.check.oddsRange", "!odds is a percent from 1 to 100.").en(), true));
                } else if t.key == "once" && t.value != "map" && t.value != "session" {
                    out.push((crate::i18n::Msg::new("tools.botchat.check.onceValues", "!once is once=map or once=session.").en(), true));
                } else if t.key == "set" && !t.value.split('/').next().is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')) {
                    out.push((crate::i18n::Msg::new("tools.botchat.check.setName", "!set=name/seconds: a flag's name is letters, digits and _.").en(), true));
                }
            }
            "any" => {}
            "fact" => {
                let Some((_, kind)) = fact(&t.key) else {
                    out.push((crate::i18n::Msg::new("tools.botchat.check.unknownCond", "\"{{cond}}\" isn't a condition the game knows.").arg("cond", &t.key).en(), true));
                    continue;
                };
                let eq_only = !matches!(kind, Kind::Trait | Kind::Number);
                if eq_only && t.op != "=" && t.op != "!=" {
                    out.push((crate::i18n::Msg::new("tools.botchat.check.eqOnly", "{{cond}} takes = or != only.").arg("cond", &t.key).en(), true));
                }
                if t.value.is_empty() {
                    out.push((crate::i18n::Msg::new("tools.botchat.check.needsValue", "{{cond}} needs a value.").arg("cond", &t.key).en(), true));
                    continue;
                }
                match kind {
                    Kind::Trait => {
                        let vals = trait_values(&t.key).unwrap_or(&[]);
                        if !vals.contains(&t.value.as_str()) && !t.value.bytes().all(|c| c.is_ascii_digit()) {
                            out.push((crate::i18n::Msg::new("tools.botchat.check.noValue", "{{cond}} has no value \"{{value}}\" ({{values}}).").arg("cond", &t.key).arg("value", &t.value).arg("values", vals.join(" ")).en(), true));
                        }
                    }
                    Kind::Words(w) => {
                        if !w.contains(&t.value.as_str()) {
                            out.push((crate::i18n::Msg::new("tools.botchat.check.oneOf", "{{cond}} is one of {{values}}.").arg("cond", &t.key).arg("values", w.join(", ")).en(), true));
                        }
                    }
                    Kind::Number => {
                        if !is_number(&t.value) {
                            out.push((crate::i18n::Msg::new("tools.botchat.check.condNumber", "{{cond}} needs a number.").arg("cond", &t.key).en(), true));
                        }
                    }
                    Kind::Arch => {
                        if !k.kinds.iter().any(|x| x.eq_ignore_ascii_case(&t.value)) {
                            out.push((crate::i18n::Msg::new("tools.botchat.check.noKind", "There's no kind of person called {{kind}} (Bot people), so no bot would say it.").arg("kind", &t.value).en(), false));
                        }
                    }
                    Kind::Hobby => {
                        // (Loner-Strike's own 16 are always known to the game, taken out or not: Career's
                        // players and bot friends can still be into them. Another unknown one is only a
                        // note, like an unknown kind: the game never says the line, and a hobby taken
                        // out in Bot people mustn't stop every later save of the language)
                        let builtin = people::HOBBIES.iter().any(|x| x.eq_ignore_ascii_case(&t.value));
                        if !builtin && !k.hobbies.iter().any(|x| x.eq_ignore_ascii_case(&t.value)) {
                            out.push((crate::i18n::Msg::new("tools.botchat.check.noHobby", "There's no hobby called {{hobby}} (Bot people › Hobbies), so no bot would say it.").arg("hobby", &t.value).en(), false));
                        }
                    }
                    Kind::Mode => {
                        if !k.modes.is_empty() && !k.modes.iter().any(|m| m.starts_with(&t.value)) {
                            out.push((crate::i18n::Msg::new("tools.botchat.check.noMode", "No game mode's id starts with {{mode}}.").arg("mode", &t.value).en(), true));
                        }
                    }
                    Kind::Lang => {
                        if crate::smartchat::lang::LANGS.iter().all(|l| !l.eq_ignore_ascii_case(&t.value)) && !LANG_CODES.contains(&t.value.as_str()) {
                            out.push((crate::i18n::Msg::new("tools.botchat.check.noLang", "{{lang}} isn't a language bots type in.").arg("lang", &t.value).en(), true));
                        }
                    }
                    Kind::Free => {
                        if t.key == "flag" && !t.value.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
                            out.push((crate::i18n::Msg::new("tools.botchat.check.flagName", "A flag's name is letters, digits and _.").en(), true));
                        }
                    }
                }
            }
            _ => {
                let bad: String = t.letters.chars().filter(|c| !people::LETTERS.contains(*c)).collect();
                if !bad.is_empty() {
                    out.push((crate::i18n::Msg::new("tools.botchat.check.badLetters", "\"{{word}}\" isn't a condition: unknown personality letters {{letters}}.").arg("word", format!("{}{}", t.letters, t.moods)).arg("letters", &bad).en(), true));
                } else if t.letters.chars().count() > 15 {
                    out.push((crate::i18n::Msg::new("tools.botchat.check.tooManyLetters", "Up to 15 personality letters in one word.").en(), true));
                }
            }
        }
    }
    out
}

/// gm_botchat's LS_LANG_CODE (lang= takes these as well as the folder names)
const LANG_CODES: &[&str] = &["en", "de", "es", "lv", "pl", "bp", "ru", "tr", "ua", "cn", "ro", "bg", "sr", "hr", "cz", "sk", "hu", "lt", "fr", "it", "pt", "kz", "az", "uz", "vi", "id", "mn", "gr", "nl", "sv", "fi", "et", "be", "tl", "ms", "tw", "jp", "ko"];

/// The text's problems: (text, error)
pub fn check_text(text: &str, lang: &str, k: &Known) -> Vec<(String, bool)> {
    let mut out = vec![];
    let t = text.trim();
    if t.is_empty() {
        out.push((crate::i18n::Msg::new("tools.botchat.check.writeText", "Write what the bot says.").en(), true));
        return out;
    }
    if t.chars().any(char::is_control) {
        out.push((crate::i18n::Msg::new("tools.botchat.check.textChars", "The text can't have a line break or a control character in it.").en(), true));
    }
    let body = t.split('>').next().unwrap_or("").trim_end();
    if lang == "en" && t.chars().any(|c| (c as u32) > 126) {
        out.push((crate::i18n::Msg::new("tools.botchat.check.englishPlain", "English lines are plain letters (no accents or other alphabets): the game's chat and the bots' typing expect that.").en(), true));
    }
    if body.chars().count() > MAX_TEXT_CHARS {
        out.push((crate::i18n::Msg::new("tools.botchat.check.tooLong", "Over {{max}} characters: keep pub chat short (most lines are a few words).").arg("max", MAX_TEXT_CHARS).en(), true));
    } else if body.chars().count() > 60 {
        out.push((crate::i18n::Msg::new("tools.botchat.check.longish", "Long for pub chat: most real lines were a few words.").en(), false));
    }
    if lang != "en" && body.len() > MAX_TEXT_BYTES_LANG {
        out.push((crate::i18n::Msg::new("tools.botchat.check.tooManyBytes", "Over {{max}} bytes: the game's chat would cut it.").arg("max", MAX_TEXT_BYTES_LANG).en(), true));
    }
    if t.matches('>').count() > 1 {
        out.push((crate::i18n::Msg::new("tools.botchat.check.oneReply", "Only one > (asking for a reply) in a line.").en(), true));
    }
    if let Some((_, tag)) = t.split_once('>') {
        let tag = tag.trim();
        if tag.is_empty() || !tag.bytes().all(|c| c.is_ascii_lowercase() || c == b'_') {
            out.push((crate::i18n::Msg::new("tools.botchat.check.replyTag", "After > comes the reply section's tag in small letters and _ (\"{{tag}}\").").arg("tag", &tag).en(), true));
        } else if !k.sections.contains(&format!("r_{tag}")) {
            out.push((crate::i18n::Msg::new("tools.botchat.check.replyEmpty", "It asks for a reply from [r_{{tag}}], which has no lines: nobody would answer.").arg("tag", &tag).en(), false));
        }
    }
    let mut depth = 0i32;
    let mut outside = String::new();
    let mut cur = String::new();
    for c in body.chars() {
        match c {
            '{' => {
                depth += 1;
                cur.clear();
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    if !cur.contains('|') && !PLACEHOLDERS.contains(&cur.as_str()) {
                        out.push((crate::i18n::Msg::new("tools.botchat.check.badPlaceholder", "{{name}} isn't a placeholder the game fills in.").arg("name", format!("{{{cur}}}")).en(), true));
                    } else if cur.contains('|') && cur.split('|').filter(|o| !o.trim().is_empty()).count() < 2 {
                        out.push((crate::i18n::Msg::new("tools.botchat.check.choiceTwo", "A choice {a|b} needs at least two options.").en(), true));
                    }
                }
            }
            _ if depth > 0 => cur.push(c),
            _ => outside.push(c),
        }
        if !(0..=1).contains(&depth) {
            break;
        }
    }
    if depth != 0 || body.matches('{').count() != body.matches('}').count() {
        out.push((crate::i18n::Msg::new("tools.botchat.check.bracesPair", "The { } don't pair up.").en(), true));
    }
    if outside.contains('|') {
        out.push((crate::i18n::Msg::new("tools.botchat.check.barOutside", "A | in the text only goes inside a choice like {nice|ns|good one}.").en(), true));
    }
    // (the game's chat: a # at the start would be looked up as one of the game's own texts, and % starts a format;
    // the game and gm_botchat's dead-bot chat change them, so the line shows differently than written)
    if body.trim_start_matches('@').trim_start().starts_with('#') {
        out.push((crate::i18n::Msg::new("tools.botchat.check.hashStart", "It starts with #, which the game shows as ＃ (a # there could pass for one of the game's own messages).").en(), false));
    }
    if body.as_bytes().windows(2).any(|w| w[0] == b'%' && w[1] != b' ') {
        out.push((crate::i18n::Msg::new("tools.botchat.check.percent", "A % right before a letter, number or sign shows as a space in game chat (\"50% hp\" is fine).").en(), false));
    }
    out
}

// ---- checks ---------------------------------------------------------------------------------------

#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct Problem {
    /// "line:<i>", "off:<i>", "word:<i>", or "" for the whole file
    #[serde(rename = "where")]
    pub at: String,
    pub text: String,
    pub error: bool,
}

fn problem(at: impl Into<String>, text: impl Into<String>, error: bool) -> Problem {
    Problem { at: at.into(), text: text.into(), error }
}

/// The problems with their lines for a language, against what's shipped (`shipped`: that language's,
/// `english`: English's, for the section names and the 1024)
pub fn check(mine: &Mine, lang: &str, shipped: &BTreeMap<String, Section>, english: &BTreeMap<String, Section>, k: &Known) -> Vec<Problem> {
    let mut out = vec![];
    if mine.lines.len() > MAX_MINE {
        out.push(problem("", crate::i18n::Msg::new("tools.botchat.check.tooManyLines", "That's {{count}} lines of your own; {{max}} at most.").arg("count", mine.lines.len()).arg("max", MAX_MINE).en(), true));
    }
    let max_line = if lang == "en" { MAX_LINE_EN } else { MAX_LINE_LANG };
    let mut seen = std::collections::HashSet::new();
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for (i, l) in mine.lines.iter().enumerate() {
        let at = format!("line:{i}");
        let sec = l.section.as_str();
        if sec.is_empty() || sec.len() > MAX_SECTION_NAME || !sec.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_') || sec.starts_with('_') {
            out.push(problem(&at, crate::i18n::Msg::new("tools.botchat.check.badSection", "\"{{section}}\" isn't a section name the game reads: small letters, digits and _, up to {{max}}.").arg("section", &sec).arg("max", MAX_SECTION_NAME).en(), true));
        } else if !english.contains_key(sec) && !k.sections.contains(sec) {
            out.push(problem(&at, crate::i18n::Msg::new("tools.botchat.check.unusedSection", "Nothing in the game asks for [{{section}}], so bots never say these.").arg("section", &sec).en(), false));
        }
        for (t, e) in check_cond(&l.cond, k) {
            out.push(problem(&at, t, e));
        }
        for (t, e) in check_text(&l.text, lang, k) {
            out.push(problem(&at, t, e));
        }
        let whole = line_text(l);
        if whole.len() > max_line {
            out.push(problem(&at, crate::i18n::Msg::new("tools.botchat.check.lineBytes", "The whole line is {{count}} bytes; the game keeps {{max}}. Take out a condition or some words.").arg("count", whole.len()).arg("max", max_line).en(), true));
        }
        if !seen.insert((sec, l.cond.trim(), l.text.trim())) {
            out.push(problem(&at, crate::i18n::Msg::new("tools.botchat.check.lineTwice", "You have this line twice.").en(), false));
        }
        if shipped.get(sec).is_some_and(|s| s.lines.iter().any(|x| x.cond == l.cond.trim() && x.text == l.text.trim())) && !mine.off.iter().any(|o| o.section == sec && (o.line.is_empty() || o.line == whole)) {
            out.push(problem(&at, crate::i18n::Msg::new("tools.botchat.check.lineShipped", "Loner-Strike's own lines have this one already.").en(), false));
        }
        *counts.entry(sec).or_default() += 1;
    }
    let new_sections = counts.keys().filter(|s| !english.contains_key(**s)).count();
    if lang == "en" && english.len() + new_sections > MAX_SECTIONS {
        out.push(problem("", crate::i18n::Msg::new("tools.botchat.check.tooManySections", "The game reads {{max}} sections; with yours there are {{count}}.").arg("max", MAX_SECTIONS).arg("count", english.len() + new_sections).en(), true));
    }
    for (sec, n) in &counts {
        let off_all = mine.off.iter().any(|o| o.section == *sec && o.line.is_empty());
        let shipped_n = if off_all { 0 } else { shipped.get(*sec).map_or(0, |s| s.lines.len()) };
        if shipped_n + n > MAX_CANDIDATES {
            out.push(problem("", crate::i18n::Msg::new("tools.botchat.check.tooManyCandidates", "[{{section}}] would have {{count}} lines; a bot picks from the first {{max}} that fit.").arg("section", &sec).arg("count", shipped_n + n).arg("max", MAX_CANDIDATES).en(), false));
        }
    }
    let mut seen_off = std::collections::HashSet::new();
    for (i, o) in mine.off.iter().enumerate() {
        let at = format!("off:{i}");
        if !seen_off.insert(o) {
            out.push(problem(&at, crate::i18n::Msg::new("tools.botchat.check.offTwice", "Turned off twice.").en(), false));
        }
        match shipped.get(&o.section) {
            None => out.push(problem(&at, crate::i18n::Msg::new("tools.botchat.check.offGone", "Loner-Strike has no [{{section}}] here any more, so this turns nothing off.").arg("section", &o.section).en(), false)),
            Some(s) if !o.line.is_empty() && !s.lines.iter().any(|x| format!("{}|{}", x.cond, x.text) == o.line) => {
                out.push(problem(&at, crate::i18n::Msg::new("tools.botchat.check.offChanged", "\"{{line}}\" isn't one of Loner-Strike's lines any more (an update changed it), so it's said as written now if it's there.").arg("line", &o.line).en(), false))
            }
            _ => {}
        }
        if o.section.contains(['|', '[', ']']) || o.section.chars().any(char::is_control) || o.line.chars().any(char::is_control) {
            out.push(problem(&at, crate::i18n::Msg::new("tools.botchat.check.oneLine", "That can't be written on one line.").en(), true));
        }
    }
    let mut seen_word = std::collections::HashSet::new();
    for (i, w) in mine.words.iter().enumerate() {
        let at = format!("word:{i}");
        if !people::hobby_id_ok(&w.hobby) {
            out.push(problem(&at, crate::i18n::Msg::new("tools.botchat.check.notHobbyId", "\"{{hobby}}\" isn't a hobby id.").arg("hobby", &w.hobby).en(), true));
            continue;
        } else if !seen_word.insert(w.hobby.clone()) {
            out.push(problem(&at, crate::i18n::Msg::new("tools.botchat.check.wordTwice", "{{hobby}} has two names here; the game uses the last.").arg("hobby", &w.hobby).en(), false));
        }
        if w.word.trim().is_empty() {
            out.push(problem(&at, crate::i18n::Msg::new("tools.botchat.check.writeWord", "{{hobby}}: write what bots call it.").arg("hobby", &w.hobby).en(), true));
        } else if let Some(why) = word_why(lang, &w.hobby, &w.word) {
            out.push(problem(&at, why.sentence(&w.hobby), true));
        }
    }
    out
}

/// The most a hobby's word can be (gm_botchat's and gm_people's buffers), in bytes
pub const MAX_WORD: usize = 40;

/// What's wrong with `word` as what bots call `hobby` in `lang` (their [_hobby]), or None when the game
/// can use it. An empty word is fine: theirs goes. The reason alone ("too long: …"), for the caller to
/// say whose word it is. Bot people's save and Bot chat's checks both go by it.
pub fn word_problem(lang: &str, hobby: &str, word: &str) -> Option<String> {
    word_why(lang, hobby, word).map(|w| w.fragment(hobby))
}

/// Why a hobby's word can't be used (word_problem's reasons), for whole messages
pub enum WordWhy {
    /// not a language bots type in (as asked)
    Lang(String),
    Id,
    Control,
    Chars,
    Plain,
    Long,
}

impl WordWhy {
    /// The reason alone ("too long: …"), the same English as before; each a message, so one
    /// inside a {{text}} is translated too
    pub fn fragment(&self, hobby: &str) -> String {
        use crate::i18n::Msg;
        match self {
            WordWhy::Lang(l) => Msg::new("tools.botchat.word.lang", "Bots don't type in \"{{lang}}\"").arg("lang", l).en(),
            WordWhy::Id => Msg::new("tools.botchat.word.id", "\"{{hobby}}\" isn't a hobby id").arg("hobby", hobby).en(),
            WordWhy::Control => Msg::new("tools.botchat.word.control", "no line breaks or other control characters").en(),
            WordWhy::Chars => Msg::new("tools.botchat.word.chars", "no | { } or >").en(),
            WordWhy::Plain => Msg::new("tools.botchat.word.plain", "English is plain letters only (no accents or other alphabets)").en(),
            WordWhy::Long => Msg::new("tools.botchat.word.long", "too long: at most {{max}} bytes (about 20 Cyrillic or Greek letters, or 13 Chinese, Japanese or Korean ones)").arg("max", MAX_WORD).en(),
        }
    }

    /// "{hobby}: {reason}." as one message
    pub fn sentence(&self, hobby: &str) -> String {
        use crate::i18n::Msg;
        let m = match self {
            WordWhy::Lang(l) => Msg::new("tools.botchat.word.langOf", "{{hobby}}: Bots don't type in \"{{lang}}\".").arg("lang", l),
            WordWhy::Id => Msg::new("tools.botchat.word.idOf", "{{hobby}}: \"{{hobby}}\" isn't a hobby id."),
            WordWhy::Control => Msg::new("tools.botchat.word.controlOf", "{{hobby}}: no line breaks or other control characters."),
            WordWhy::Chars => Msg::new("tools.botchat.word.charsOf", "{{hobby}}: no | { } or >."),
            WordWhy::Plain => Msg::new("tools.botchat.word.plainOf", "{{hobby}}: English is plain letters only (no accents or other alphabets)."),
            WordWhy::Long => Msg::new("tools.botchat.word.longOf", "{{hobby}}: too long: at most {{max}} bytes (about 20 Cyrillic or Greek letters, or 13 Chinese, Japanese or Korean ones).").arg("max", MAX_WORD),
        };
        m.arg("hobby", hobby).en()
    }
}

/// word_problem's reason, or None when the game can use the word
pub fn word_why(lang: &str, hobby: &str, word: &str) -> Option<WordWhy> {
    if norm_lang(lang).is_err() {
        return Some(WordWhy::Lang(if lang.is_empty() { "en".into() } else { lang.to_string() }));
    }
    let lang = norm_lang(lang).unwrap_or_default();
    if !people::hobby_id_ok(hobby) {
        return Some(WordWhy::Id);
    }
    let w = word.trim();
    // (a control character would garble the chat line, or end it: \x02-\x04 are colors in the game's chat)
    if w.chars().any(char::is_control) {
        return Some(WordWhy::Control);
    }
    if w.contains(['|', '{', '}', '>']) {
        return Some(WordWhy::Chars);
    }
    if lang == "en" && w.chars().any(|c| !(' '..='~').contains(&c)) {
        return Some(WordWhy::Plain);
    }
    if w.len() > MAX_WORD {
        return Some(WordWhy::Long);
    }
    None
}

// ---- preview ------------------------------------------------------------------------------------------

/// A sample bot: who it is (people.rs who), for the preview
#[derive(Debug, Clone, Serialize)]
pub struct Sample {
    pub name: String,
    pub arch: String,
    pub letter: String,
    pub traits: BTreeMap<String, String>,
    pub hobbies: [String; 2],
    pub woman: bool,
}

pub fn samples(p: &People, hints: &[(String, bool)], names: &[String], women: u32) -> Vec<Sample> {
    let ids = people::known_hobby_ids(p);
    names
        .iter()
        .filter_map(|n| {
            let (a, t, h, woman) = people::who_is(p, hints, women, n)?;
            let arch = &p.archetypes[a];
            Some(Sample {
                name: n.clone(),
                arch: arch.name.clone(),
                letter: arch.letter.clone(),
                traits: people::TRAITS.iter().enumerate().map(|(i, (k, v))| (k.to_string(), v.get(t[i]).copied().unwrap_or("").to_string())).collect(),
                hobbies: [ids.get(h[0]).cloned().unwrap_or_default(), ids.get(h[1]).cloned().unwrap_or_default()],
                woman,
            })
        })
        .collect()
}

/// Whether a sample bot fits a person condition: Some(fits), None when it isn't about who the bot is
fn fits(s: &Sample, t: &Token) -> Option<bool> {
    let neg = t.op == "!=";
    match t.kind {
        "any" => Some(true),
        "letters" => {
            let has = t.letters.contains(s.letter.as_str()) && !s.letter.is_empty();
            if has {
                Some(true)
            } else if !t.moods.is_empty() {
                None
            } else {
                Some(false)
            }
        }
        "fact" => match fact(&t.key)?.1 {
            Kind::Trait => {
                let vals = trait_values(&t.key)?;
                let have = vals.iter().position(|v| s.traits.get(&t.key).is_some_and(|x| x == v))? as i64;
                let want = vals.iter().position(|v| *v == t.value).map(|x| x as i64).or_else(|| t.value.parse().ok())?;
                Some(match t.op.as_str() {
                    ">=" => have >= want,
                    "<=" => have <= want,
                    ">" => have > want,
                    "<" => have < want,
                    "!=" => have != want,
                    _ => have == want,
                })
            }
            Kind::Arch => Some(s.arch.eq_ignore_ascii_case(&t.value) != neg),
            Kind::Hobby => Some(s.hobbies.iter().any(|h| h.eq_ignore_ascii_case(&t.value)) != neg),
            Kind::Words(_) if t.key == "sex" => Some((if s.woman { "woman" } else { "man" } == t.value) != neg),
            _ => None,
        },
        _ => None,
    }
}

/// Example values for the placeholders (the preview's, not the game's)
fn example(key: &str, s: &Sample, word: &dyn Fn(&str) -> String, hobby: &str) -> String {
    match key {
        "name" => people::bare_name(&s.name),
        "other" | "carrier" => "Sam".into(),
        "map" | "moment_map" => "dust2".into(),
        "nextmap" => "inferno".into(),
        "place" => "Long A".into(),
        "weapon" | "gun" => "ak".into(),
        "hs" => "hs".into(),
        "us" => "7".into(),
        "them" => "5".into(),
        "diff" => "2".into(),
        "timeleft" => "12 min".into(),
        "tag" => "XyZ".into(),
        "hobby" => word(hobby),
        "age" => "17".into(),
        "city" => "stockholm".into(),
        "job" => "school".into(),
        "money" => "$3200".into(),
        "hp" => "54".into(),
        "left" => "2".into(),
        "ago" => "5 sec ago".into(),
        "site" => "B".into(),
        "kills" => "3".into(),
        "nickname" | "nick" => "clutch god".into(),
        "moment_kind" => "clutch".into(),
        "moment_detail" => "1v3".into(),
        "moment_when" => "last week".into(),
        "days" => "6".into(),
        "spot" => "B site".into(),
        "item" => "awp".into(),
        "plan" => "B rush".into(),
        "said" => "nice one".into(),
        "ask" => "drop me".into(),
        _ => format!("{{{key}}}"),
    }
}

/// The line as a sample bot might type it: placeholders filled in, the n-th of each choice
pub fn render(text: &str, s: &Sample, word: &dyn Fn(&str) -> String, hobby: &str, n: usize) -> String {
    let body = text.split('>').next().unwrap_or("").trim_end();
    let body = body.strip_prefix('@').unwrap_or(body).trim_start();
    let mut out = String::new();
    let mut rest = body;
    while let Some(a) = rest.find('{') {
        out.push_str(&rest[..a]);
        let Some(b) = rest[a..].find('}') else {
            out.push_str(&rest[a..]);
            rest = "";
            break;
        };
        let inner = &rest[a + 1..a + b];
        if inner.contains('|') {
            let opts: Vec<&str> = inner.split('|').collect();
            out.push_str(opts[n % opts.len()]);
        } else {
            out.push_str(&example(inner, s, word, hobby));
        }
        rest = &rest[a + b + 1..];
    }
    out.push_str(rest);
    out
}

/// Which samples would say the line, what it waits on, and how it reads
pub fn preview(line: &MyLine, samples: &[Sample], word: &dyn Fn(&str) -> String) -> Value {
    let toks = tokens(&line.cond);
    let mut fit = vec![];
    for s in samples {
        if toks.iter().all(|t| fits(s, t) != Some(false)) {
            fit.push(s);
        }
    }
    // (the moment, the one it's said to, and the odds: what the line waits on besides who says it)
    let waits: Vec<&Token> = toks.iter().filter(|t| t.kind == "option" || (t.kind == "fact" && samples.first().is_none_or(|s| fits(s, t).is_none())) || (t.kind == "letters" && !t.moods.is_empty())).collect();
    let want_hobby = toks.iter().find(|t| t.kind == "fact" && t.key == "hobby" && t.op == "=").map(|t| t.value.clone());
    let examples: Vec<Value> = fit
        .iter()
        .take(4)
        .enumerate()
        .map(|(i, s)| {
            let hobby = want_hobby.clone().unwrap_or_else(|| s.hobbies[0].clone());
            json!({"name": s.name, "arch": s.arch, "says": render(&line.text, s, word, &hobby, i)})
        })
        .collect();
    let text = line.text.trim();
    json!({
        "of": samples.len(),
        "fit": fit.iter().map(|s| json!({"name": s.name, "arch": s.arch, "hobbies": s.hobbies, "woman": s.woman})).collect::<Vec<_>>(),
        "waits": waits,
        "examples": examples,
        "team": text.starts_with('@'),
        "reply": text.split_once('>').map(|(_, t)| format!("r_{}", t.trim())),
        "choices": text.contains('{') && text.split('{').skip(1).any(|p| p.split('}').next().is_some_and(|x| x.contains('|'))),
    })
}

// ---- what a game has, for the page ---------------------------------------------------------------

/// The hobby words for a language: Loner-Strike's [_hobby] (style.ini) and theirs
pub fn hobby_words(f: &Files, lang: &str) -> Result<(BTreeMap<String, String>, BTreeMap<String, String>), String> {
    let shipped = read_shipped(f, lang)?;
    let ship: BTreeMap<String, String> = shipped.get("_hobby").map(|s| s.lines.iter().filter_map(|l| l.text.split_once('=').map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))).collect()).unwrap_or_default();
    let mine = read_user(f, lang)?.mine;
    Ok((ship, mine.words.into_iter().map(|w| (w.hobby, w.word)).collect()))
}

pub fn read_user(f: &Files, lang: &str) -> Result<UserDoc, String> {
    Ok(read_file(&f.user(lang), lang)?.map(|t| parse_user(&t)).unwrap_or_default())
}

/// The game modes in modes.ini: each one's id and its quoted menu name ("csdm", "Deathmatch"); a line
/// without a quoted name goes by its id
fn modes(f: &Files) -> Vec<(String, String)> {
    let read = |l: &str| {
        let id = l.split_whitespace().next()?.to_string();
        let rest = l[id.len()..].trim_start();
        let name = rest.strip_prefix('"').and_then(|r| r.split('"').next()).map(str::trim).filter(|n| !n.is_empty()).unwrap_or(&id).to_string();
        Some((id, name))
    };
    crate::sys::read_latin1(&f.cfg.join("modes.ini"))
        .map(|t| t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(';')).filter_map(read).collect())
        .unwrap_or_default()
}

/// The people.ini the checks and previews go by (the game's), and its [names] hints
fn people_of(f: &Files) -> (People, Vec<(String, bool)>) {
    let text = crate::sys::read_latin1(&f.cfg.join("people.ini")).unwrap_or_default();
    let d = people::parse(&text);
    let hints = people::name_hints(&d);
    (d.people, hints)
}

fn known(f: &Files, p: &People, english: &BTreeMap<String, Section>, mine: &Mine) -> Known {
    let mut sections: std::collections::HashSet<String> = english.keys().cloned().collect();
    sections.extend(mine.lines.iter().map(|l| l.section.clone()));
    Known { hobbies: people::hobby_ids(p), kinds: p.archetypes.iter().map(|a| a.name.clone()).collect(), modes: modes(f).into_iter().map(|(id, _)| id).collect(), sections }
}

/// The languages bots type in, with what each has
fn langs(f: &Files) -> Vec<Value> {
    crate::smartchat::lang::LANGS
        .iter()
        .map(|l| json!({"code": l, "shipped": *l == "en" || f.lang_dir(l).is_dir(), "mine": f.user(l).is_file()}))
        .collect()
}

pub fn status(f: &Files, lang: &str) -> Result<Value, String> {
    if !f.cfg.join("botchat.ini").is_file() {
        return Err(NOT_SET_UP.into());
    }
    let lang = norm_lang(lang)?;
    let english = read_shipped(f, "en")?;
    let shipped = if lang == "en" { english.clone() } else { read_shipped(f, &lang)? };
    let doc = read_user(f, &lang)?;
    let (p, hints) = people_of(f);
    let k = known(f, &p, &english, &doc.mine);
    let problems = check(&doc.mine, &lang, &shipped, &english, &k);
    let ids = people::hobby_ids(&p);
    // (what bots call each hobby here: Loner-Strike's words, theirs over them)
    let (mut ship_words, _) = hobby_words(f, &lang)?;
    ship_words.extend(doc.mine.words.iter().map(|w| (w.hobby.clone(), w.word.clone())));
    // (every section: the language's own, English's for the ones it hasn't, theirs)
    let mut names: Vec<String> = english.keys().chain(shipped.keys()).cloned().collect();
    names.extend(doc.mine.lines.iter().map(|l| l.section.clone()));
    names.sort();
    names.dedup();
    let sections: Vec<Value> = names
        .iter()
        .filter(|n| !n.starts_with('_'))
        .map(|n| {
            let en = english.get(n);
            let here = shipped.get(n);
            json!({
                "name": n,
                "group": en.map(|s| s.group.as_str()).unwrap_or(""),
                "note": en.map(|s| s.note.as_str()).unwrap_or(""),
                "lines": here.map(|s| s.lines.clone()).unwrap_or_default(),
                // (a language without the section says English's)
                "english": if lang != "en" && here.is_none() { en.map(|s| s.lines.len()).unwrap_or(0) } else { 0 },
            })
        })
        .collect();
    let samples_v = samples(&p, &hints, &sample_names(f, &p), 10);
    Ok(json!({
        "game": f.label,
        // (its translated display: the English above stays what drafts compare)
        "game_key": super::label_key(&f.label).0,
        "game_args": super::label_key(&f.label).1,
        "lang": lang,
        "langs": langs(f),
        "sections": sections,
        "mine": doc.mine,
        "problems": super::people::problems_json(&problems),
        "hobbies": ids,
        "hobbyWords": ship_words,
        "kinds": p.archetypes.iter().map(|a| json!({"name": a.name, "letter": a.letter})).collect::<Vec<_>>(),
        "letters": people::LETTERS.chars().zip(people::LETTER_DESC.iter()).map(|(l, d)| json!({"letter": l.to_string(), "desc": d})).collect::<Vec<_>>(),
        "modes": modes(f).iter().map(|(id, name)| json!({"id": id, "name": name})).collect::<Vec<_>>(),
        "facts": FACTS.iter().map(|(k, g, kind)| json!({"key": k, "group": g, "type": kind_name(*kind), "values": kind_values(*kind, k)})).collect::<Vec<_>>(),
        "placeholders": PLACEHOLDERS,
        "samples": samples_v.len(),
        "canRestore": !backups(&f.app, &backup_name(&lang)).is_empty(),
        "limits": {"cond": MAX_COND, "line": if lang == "en" { MAX_LINE_EN } else { MAX_LINE_LANG }, "text": MAX_TEXT_CHARS, "sections": MAX_SECTIONS, "candidates": MAX_CANDIDATES},
    }))
}

fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Trait => "trait",
        Kind::Words(_) => "words",
        Kind::Number => "number",
        Kind::Arch => "kind",
        Kind::Hobby => "hobby",
        Kind::Free => "text",
        Kind::Mode => "mode",
        Kind::Lang => "lang",
    }
}

fn kind_values(k: Kind, key: &str) -> Vec<&'static str> {
    match k {
        Kind::Trait => trait_values(key).map(|v| v.to_vec()).unwrap_or_default(),
        Kind::Words(w) => w.to_vec(),
        Kind::Lang => crate::smartchat::lang::LANGS.to_vec(),
        _ => vec![],
    }
}

/// A language code the page sends ("en", "pt-BR"): one bots type in
fn norm_lang(lang: &str) -> Result<String, String> {
    let l = if lang.is_empty() { "en" } else { lang };
    crate::smartchat::lang::LANGS.iter().find(|x| x.eq_ignore_ascii_case(l)).map(|x| x.to_string()).ok_or_else(|| crate::i18n::Msg::new("tools.botchat.botsDontType", "Bots don't type in \"{{lang}}\".").arg("lang", &l).en())
}

/// The regulars the preview goes by: the named bots, then the regulars' names (60 in all)
fn sample_names(f: &Files, p: &People) -> Vec<String> {
    let mut v: Vec<String> = p.fixed.iter().map(|x| x.name.clone()).collect();
    let names = crate::sys::read_latin1(&f.cfg.join("regular_names.ini")).map(|t| people::names(&t)).unwrap_or_default();
    v.extend(names);
    v.truncate(60);
    v
}

/// The word a hobby gets in this language: theirs, Loner-Strike's, else its id
fn word_fn(ship: BTreeMap<String, String>, mine: &Mine) -> impl Fn(&str) -> String {
    let own: BTreeMap<String, String> = mine.words.iter().map(|w| (w.hobby.clone(), w.word.clone())).collect();
    move |id: &str| own.get(id).or_else(|| ship.get(id)).cloned().unwrap_or_else(|| id.to_string())
}

// ---- saving ---------------------------------------------------------------------------------------------

fn backup_dir(app: &Path) -> PathBuf {
    app.join("botchat").join("backups")
}

fn backup_name(lang: &str) -> String {
    format!("botchat-user.{lang}.ini")
}

fn backups(app: &Path, name: &str) -> Vec<PathBuf> {
    let prefix = format!("{name}-");
    let mut v: Vec<PathBuf> = std::fs::read_dir(backup_dir(app))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(&prefix)))
        .collect();
    v.sort();
    v.reverse();
    v
}

/// Writes their file for a language (the old one kept first when `backup`). Returns the copy kept, if
/// one was (there was a file and `backup`).
fn put(f: &Files, lang: &str, text: &str, backup: bool) -> Result<Option<PathBuf>, String> {
    let path = f.user(lang);
    crate::safety::before("Bot chat", &if backup { format!("Saved your {lang} bot chat lines") } else { format!("Put back your previous {lang} bot chat lines") }, &path);
    let mut kept = None;
    if backup && path.is_file() {
        let b = backup_dir(&f.app);
        std::fs::create_dir_all(&b).map_err(|e| crate::i18n::Msg::new("tools.people.couldntKeepCopyWhy", "Couldn't keep a copy of {{file}}: {{reason}}").arg("file", USER_FILE).arg("reason", &e).en())?;
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let name = backup_name(lang);
        // (two saves in the same millisecond, Bot people's languages one after another: never the same name)
        let mut at = b.join(format!("{name}-{ms:015}"));
        let mut n = 1;
        while at.exists() {
            at = b.join(format!("{name}-{ms:015}-{n}"));
            n += 1;
        }
        std::fs::copy(&path, &at).map_err(|e| crate::i18n::Msg::new("tools.people.couldntKeepCopyWhy", "Couldn't keep a copy of {{file}}: {{reason}}").arg("file", USER_FILE).arg("reason", &e).en())?;
        for old in backups(&f.app, &name).into_iter().skip(KEEP) {
            let _ = std::fs::remove_file(old);
        }
        kept = Some(at);
    }
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| crate::i18n::Msg::new("tools.creatures.couldntSave", "Couldn't save {{file}}: {{reason}}").arg("file", USER_FILE).arg("reason", &e).en())?;
    }
    crate::sys::make_writable(&path);
    crate::sys::write_atomic(&path, &file_bytes(text, lang)).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => crate::i18n::Msg::new("tools.classes.notAllowed", "Loner-Strike isn't allowed to change {{file}}.").arg("file", USER_FILE).en(),
        _ => format!("Couldn't save {USER_FILE}: {e}"),
    })?;
    Ok(kept)
}

/// Saves their lines for a language: checked first (errors stop it). Ok(true) when the file changed.
pub fn save(f: &Files, lang: &str, mine: &Mine) -> Result<bool, String> {
    let lang = norm_lang(lang)?;
    let english = read_shipped(f, "en")?;
    let shipped = if lang == "en" { english.clone() } else { read_shipped(f, &lang)? };
    let (p, _) = people_of(f);
    let k = known(f, &p, &english, mine);
    let errors: Vec<String> = check(mine, &lang, &shipped, &english, &k).into_iter().filter(|x| x.error).map(|x| x.text).collect();
    if let Some(first) = errors.first() {
        return Err(if errors.len() == 1 { format!("Not saved: {first}") } else { format!("Not saved: {first} (and {} more to fix)", errors.len() - 1) });
    }
    write_mine(f, &lang, mine)
}

/// Writes a language's model into their file as it is (no checks: hobby words from Bot people's
/// save, checked there). Ok(true) when the file changed.
pub fn write_mine(f: &Files, lang: &str, mine: &Mine) -> Result<bool, String> {
    match plan_mine(f, lang, mine)? {
        Some(p) => write_planned(f, &[p]).map(|_| true),
        None => Ok(false),
    }
}

/// One language's file as a save will write it: what it was (None: no file) and what it becomes
#[derive(Debug, Clone)]
pub struct Planned {
    pub lang: String,
    pub old: Option<String>,
    pub new: String,
}

/// What writing a planned file did, so it can be undone: the copy kept of what was there (None: there was
/// no file) and the SHA-256 of what was written
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Written {
    pub lang: String,
    pub kept: Option<String>,
    pub sha256: String,
}

fn sha256_hex(b: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// A language's file with `mine` in it, or None when that changes nothing
fn plan_mine(f: &Files, lang: &str, mine: &Mine) -> Result<Option<Planned>, String> {
    let old = read_file(&f.user(lang), lang)?;
    if old.is_none() && *mine == Mine::default() {
        return Ok(None);
    }
    let doc = old.as_deref().map(parse_user).unwrap_or_default();
    let new = doc.write(mine);
    if old.as_deref() == Some(new.as_str()) {
        return Ok(None);
    }
    Ok(Some(Planned { lang: lang.to_string(), old, new }))
}

/// Writes planned files, each one's old file kept first. If one can't be written, the ones before it
/// are put back as they were (and their copies dropped), so it's all or nothing.
pub fn write_planned(f: &Files, plan: &[Planned]) -> Result<Vec<Written>, String> {
    let mut done: Vec<(&Planned, Option<PathBuf>)> = vec![];
    for p in plan {
        match put(f, &p.lang, &p.new, true) {
            Ok(kept) => done.push((p, kept)),
            Err(e) => {
                undo_planned(f, &done);
                return Err(e);
            }
        }
    }
    Ok(done
        .iter()
        .map(|(p, kept)| Written { lang: p.lang.clone(), kept: kept.as_ref().and_then(|k| k.file_name()).map(|n| n.to_string_lossy().into_owned()), sha256: sha256_hex(&file_bytes(&p.new, &p.lang)) })
        .collect())
}

/// Puts files written by write_planned back as they were (a save that failed further on)
fn undo_planned(f: &Files, done: &[(&Planned, Option<PathBuf>)]) {
    for (p, kept) in done.iter().rev() {
        let path = f.user(&p.lang);
        match &p.old {
            Some(old) => {
                let _ = crate::sys::write_atomic(&path, &file_bytes(old, &p.lang));
            }
            None => {
                let _ = std::fs::remove_file(&path);
            }
        }
        if let Some(k) = kept {
            let _ = std::fs::remove_file(k);
        }
    }
}

/// Puts back what write_planned wrote (a later file of the same save couldn't be written)
pub fn unwrite(f: &Files, plan: &[Planned], written: &[Written]) {
    let done: Vec<(&Planned, Option<PathBuf>)> = written.iter().filter_map(|w| plan.iter().find(|p| p.lang == w.lang).map(|p| (p, w.kept.as_ref().map(|k| backup_dir(&f.app).join(k))))).collect();
    undo_planned(f, &done);
}

/// Puts back what a Bot people save wrote into a language's file (people::restore): the copy kept
/// before it, when the file is still exactly what that save wrote. Ok(false) when it changed since
/// (Bot chat saved more lines): then it's left as it is.
pub fn undo_written(f: &Files, w: &Written) -> Result<bool, String> {
    let lang = norm_lang(&w.lang)?;
    let path = f.user(&lang);
    let now = std::fs::read(&path).ok();
    if now.as_deref().map(sha256_hex).as_deref() != Some(w.sha256.as_str()) {
        return Ok(false);
    }
    match &w.kept {
        Some(name) => {
            // (only a copy of this language's file, in the copies' folder)
            if name.contains(['/', '\\']) || !name.starts_with(&format!("{}-", backup_name(&lang))) {
                return Ok(false);
            }
            let kept = backup_dir(&f.app).join(name);
            let Ok(bytes) = std::fs::read(&kept) else { return Ok(false) };
            let text = if lang == "en" { bytes.iter().map(|&b| b as char).collect() } else { String::from_utf8_lossy(&bytes).into_owned() };
            put(f, &lang, &text, false)?;
            let _ = std::fs::remove_file(&kept);
        }
        None => {
            crate::safety::before("Bot chat", &format!("Put back your previous {lang} bot chat lines"), &path);
            std::fs::remove_file(&path).map_err(|e| crate::i18n::Msg::new("tools.botchat.couldntPutBack", "Couldn't put back {{file}}: {{reason}}").arg("file", USER_FILE).arg("reason", &e).en())?;
        }
    }
    Ok(true)
}

/// Bot people's hobby changes, as their bot chat files will have them: hobbies taken out (their words
/// go; lines that name them stay, and are never said), hobbies whose id changed ([from, to], from the
/// ids in the file: their lines' hobby= and their words follow, all at once, so a chain of renames or
/// an id given to another hobby comes out right), then words per language (lang, hobby, word; "" takes
/// theirs out). Every word is checked and every file read first; nothing is written. The languages
/// that change, in LANGS order.
pub fn plan_hobby_edits(f: &Files, renamed: &[(String, String)], removed: &[String], words: &[(String, String, String)]) -> Result<Vec<Planned>, String> {
    let mut by_lang: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (l, h, w) in words {
        if let Some(why) = word_problem(l, h, w) {
            return Err(crate::i18n::Msg::new("tools.botchat.word.cantBe", "\"{{word}}\" can't be what bots call {{hobby}} in {{lang}}: {{text}}.").arg("word", w.trim()).arg("hobby", h).arg("lang", crate::smartchat::lang::english_name(l)).arg("text", why).en());
        }
        by_lang.entry(norm_lang(l)?).or_default().push((h.clone(), w.trim().to_string()));
    }
    for (from, to) in renamed {
        if !people::hobby_id_ok(to) {
            return Err(crate::i18n::Msg::new("tools.botchat.check.notHobbyId", "\"{{hobby}}\" isn't a hobby id.").arg("hobby", to).en());
        }
        let _ = from;
    }
    let to_of = |id: &str| renamed.iter().find(|(from, _)| from.eq_ignore_ascii_case(id)).map(|(_, to)| to.clone());
    let mut plan = vec![];
    for l in crate::smartchat::lang::LANGS {
        let changes = by_lang.get(l);
        if changes.is_none() && !f.user(l).is_file() {
            continue;
        }
        let mut mine = read_user(f, l)?.mine;
        mine.words.retain(|w| !removed.contains(&w.hobby));
        if !renamed.is_empty() {
            for line in mine.lines.iter_mut() {
                line.cond = line
                    .cond
                    .split_whitespace()
                    .map(|t| match t.split_once('=') {
                        Some((k, v)) if k == "hobby" || k == "hobby!" => to_of(v).map_or_else(|| t.to_string(), |to| format!("{k}={to}")),
                        _ => t.to_string(),
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
            }
            for w in mine.words.iter_mut() {
                if let Some(to) = to_of(&w.hobby) {
                    w.hobby = to;
                }
            }
        }
        for (h, w) in changes.into_iter().flatten() {
            mine.words.retain(|x| &x.hobby != h);
            if !w.is_empty() {
                mine.words.push(Word { hobby: h.clone(), word: w.clone() });
            }
        }
        if let Some(p) = plan_mine(f, l, &mine)? {
            plan.push(p);
        }
    }
    Ok(plan)
}

/// Their hobby words changed in some languages (Bot people's Hobbies): (lang, hobby, word; "" takes
/// theirs out). Every change is checked before any file is written. Returns the languages written.
pub fn set_words(f: &Files, changes: &[(String, String, String)]) -> Result<Vec<String>, String> {
    let plan = plan_hobby_edits(f, &[], &[], changes)?;
    Ok(write_planned(f, &plan)?.into_iter().map(|w| w.lang).collect())
}

pub fn restore(f: &Files, lang: &str) -> Result<(), String> {
    let lang = norm_lang(lang)?;
    let Some(newest) = backups(&f.app, &backup_name(&lang)).into_iter().next() else { return Err(crate::i18n::Msg::new("tools.botchat.theresNoEarlierCopy", "There's no earlier copy of your {{lang}} lines kept.").arg("lang", &lang).en()) };
    let bytes = std::fs::read(&newest).map_err(|e| crate::i18n::Msg::new("tools.people.couldntReadTheKeptCopy", "Couldn't read the kept copy: {{reason}}").arg("reason", &e).en())?;
    let text = if lang == "en" { bytes.iter().map(|&b| b as char).collect() } else { String::from_utf8_lossy(&bytes).into_owned() };
    put(f, &lang, &text, false)?;
    let _ = std::fs::remove_file(&newest);
    Ok(())
}

/// What uses a hobby in the chat lines: Loner-Strike's lines per language (only counted) and theirs
pub fn hobby_uses(f: &Files, id: &str) -> Result<Value, String> {
    let uses = |cond: &str| tokens(cond).iter().any(|t| t.kind == "fact" && t.key == "hobby" && t.value.eq_ignore_ascii_case(id));
    let mut shipped = BTreeMap::new();
    let mut mine = vec![];
    let mut words = vec![];
    for l in crate::smartchat::lang::LANGS {
        if l != "en" && !f.lang_dir(l).is_dir() {
            continue;
        }
        let n: usize = read_shipped(f, l)?.values().map(|s| s.lines.iter().filter(|x| uses(&x.cond)).count()).sum();
        if n > 0 {
            shipped.insert(l.to_string(), n);
        }
        let u = read_user(f, l)?.mine;
        mine.extend(u.lines.iter().filter(|x| uses(&x.cond)).map(|x| json!({"lang": l, "section": x.section, "cond": x.cond, "text": x.text})));
        words.extend(u.words.iter().filter(|w| w.hobby == id).map(|w| json!({"lang": l, "word": w.word})));
    }
    Ok(json!({"shipped": shipped, "mine": mine, "words": words}))
}

// ---- routes ----------------------------------------------------------------------------------------------

fn answer(r: Result<Value, String>) -> Response {
    match r {
        Ok(v) => Json(v).into_response(),
        Err(e) => Json(json!({"error": e})).into_response(),
    }
}

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))).into_response()
}

async fn blocking(f: impl FnOnce() -> Result<Value, String> + Send + 'static) -> Response {
    answer(tokio::task::spawn_blocking(f).await.unwrap_or_else(|_| Err(INTERNAL.into())))
}

pub fn target(st: &Shared) -> Result<(std::sync::Arc<crate::game::Game>, Files), String> {
    let g = st.local_game().ok_or(NO_GAME)?;
    if g.remote.is_some() {
        return Err(crate::i18n::Msg::new("tools.botchat.serverAnotherComputerEdit", "This server is on another computer: edit its bot chat there.").en().into());
    }
    let label = if g.dedicated { super::server_label(g.port) } else if g.name == "czero" { "Condition Zero".into() } else { "Counter-Strike 1.6".into() };
    let f = Files { cfg: g.dir.join("addons/amxmodx/configs/gamemodes"), app: g.app.clone(), label };
    Ok((g, f))
}

/// Asks the running game to read the lines again; false when it isn't running.
pub fn reload(g: &crate::game::Game) -> bool {
    g.rcon.send("gm_botchat_reload").is_ok()
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct LangQ {
    lang: String,
}

async fn api_status(State(st): State<Shared>, Query(q): Query<LangQ>) -> Response {
    match target(&st) {
        Ok((_, f)) => blocking(move || status(&f, &q.lang)).await,
        Err(e) => answer(Err(e)),
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct CheckReq {
    lang: String,
    /// their lines as the page has them (unsaved); none: the saved ones
    mine: Option<Mine>,
    /// a line to preview
    line: Option<MyLine>,
}

/// The problems with their lines (`mine`: unsaved, else the saved ones), and a line's checks, condition
/// words and preview
pub fn check_answer(f: &Files, lang: &str, mine: Option<Mine>, line: Option<MyLine>) -> Result<Value, String> {
    let lang = norm_lang(lang)?;
    let english = read_shipped(f, "en")?;
    let shipped = if lang == "en" { english.clone() } else { read_shipped(f, &lang)? };
    let mine = match mine {
        Some(m) => m,
        None => read_user(f, &lang)?.mine,
    };
    let (p, hints) = people_of(f);
    let k = known(f, &p, &english, &mine);
    let mut v = json!({"problems": check(&mine, &lang, &shipped, &english, &k)});
    if let Some(line) = line {
        let mut one = vec![];
        for (t, e) in check_cond(&line.cond, &k).into_iter().chain(check_text(&line.text, &lang, &k)) {
            one.push(problem("", t, e));
        }
        let (ship_words, _) = hobby_words(f, &lang)?;
        let word = word_fn(ship_words, &mine);
        let s = samples(&p, &hints, &sample_names(f, &p), 10);
        v["line"] = json!({"problems": one, "tokens": tokens(&line.cond), "preview": preview(&line, &s, &word)});
    }
    Ok(v)
}

/// The problems with their (unsaved) lines, and a line's preview
async fn api_check(State(st): State<Shared>, h: HeaderMap, Json(r): Json<CheckReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let f = match target(&st) {
        Ok((_, f)) => f,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || check_answer(&f, &r.lang, r.mine, r.line)).await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SaveReq {
    lang: String,
    mine: Mine,
}

async fn api_save(State(st): State<Shared>, h: HeaderMap, Json(r): Json<SaveReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (g, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || {
        let wrote = save(&f, &r.lang, &r.mine)?;
        if !wrote {
            return Ok(super::people::keyed(json!({"ok": true, "message": crate::i18n::Msg::new("tools.people.nothingChanged", "Nothing changed.").en(), "status": status(&f, &r.lang)?}), "message"));
        }
        let live = reload(&g);
        let msg = if live { crate::i18n::Msg::new("tools.botchat.savedLive", "Saved. The bots in the game say your lines now.").en() } else { crate::i18n::Msg::new("tools.people.afterSave.next", "Saved. Used from the next game.").en() };
        Ok(super::people::keyed(json!({"ok": true, "message": msg, "live": live, "status": status(&f, &r.lang)?}), "message"))
    })
    .await
}

async fn api_restore(State(st): State<Shared>, h: HeaderMap, Json(r): Json<LangQ>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (g, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || {
        restore(&f, &r.lang)?;
        let live = reload(&g);
        Ok(super::people::keyed(json!({"ok": true, "message": if live { crate::i18n::Msg::new("tools.botchat.restoredLive", "Your previous lines are back, and the game is using them.").en() } else { crate::i18n::Msg::new("tools.botchat.restored", "Your previous lines are back.").en() }, "status": status(&f, &r.lang)?}), "message"))
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/botchat", get(api_status))
        .route("/api/tools/botchat/check", post(api_check))
        .route("/api/tools/botchat/save", post(api_save))
        .route("/api/tools/botchat/restore", post(api_restore))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gamemodes() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/configs/gamemodes")
    }

    fn files() -> Files {
        Files { cfg: gamemodes(), app: std::env::temp_dir(), label: "repo".into() }
    }

    /// Every shipped bot chat file, in every language, read as a user file and written back: byte for byte
    #[test]
    fn every_real_file_round_trips() {
        let f = files();
        let mut n = 0;
        for l in crate::smartchat::lang::LANGS {
            for p in f.shipped(l) {
                let text = read_file(&p, l).unwrap().unwrap();
                let d = parse_user(&text);
                assert_eq!(d.write(&d.mine), text, "{}", p.display());
                // CRLF, a BOM and no newline at the end too
                let crlf = text.replace('\n', "\r\n");
                let d = parse_user(&crlf);
                assert_eq!(d.write(&d.mine), crlf, "{} (CRLF)", p.display());
                n += 1;
            }
        }
        assert!(n > 300, "{n} files");
        for t in ["\u{feff}[greet]\n*|hi", "; only a note", "", "[greet]\r\n*|hi\r\n; end"] {
            let d = parse_user(t);
            assert_eq!(d.write(&d.mine), t, "{t:?}");
        }
    }

    #[test]
    fn shipped_english_reads_like_the_game() {
        let s = read_shipped(&files(), "en").unwrap();
        assert!(s.len() > 500, "{}", s.len());
        let greet = &s["greet"];
        assert_eq!(greet.group, "comingGoing");
        assert!(greet.lines.iter().any(|l| l.cond == "*" && l.text == "hi"));
        assert_eq!(greet.lines[0].file, "botchat.ini");
        assert!(s["noscope"].note.contains("without the scope"), "{}", s["noscope"].note);
        // a language: its own sections, its style ones too
        let ru = read_shipped(&files(), "ru").unwrap();
        assert!(ru["_hobby"].lines.iter().any(|l| l.text.starts_with("wc3=")));
        assert!(!f_has_user(&files()), "no botchat-user.ini is shipped");
    }

    /// Every section in the English files has a plain label on the Bot chat page (chatlines.json
    /// section.<name>), and goes under a list with its own heading (group.<id>): no file names or
    /// developer notes shown. (sectionLabel's made-up label is only for sections a person adds.)
    #[test]
    fn every_shipped_section_has_a_plain_label() {
        let en: Value = serde_json::from_str(&std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/src/locales/en/chatlines.json")).unwrap()).unwrap();
        let s = read_shipped(&files(), "en").unwrap();
        let unlabeled: Vec<&String> = s.keys().filter(|n| !n.starts_with('_') && en["section"][n.as_str()].as_str().map_or(true, |t| t.trim().is_empty())).collect();
        assert!(unlabeled.is_empty(), "add chatlines.json section.<name> for {} sections: {unlabeled:?}", unlabeled.len());
        let ungrouped: Vec<String> = s.values().filter(|x| !x.name.starts_with('_') && !x.group.is_empty() && !GROUPS.iter().any(|(id, _)| *id == x.group)).map(|x| format!("{}: {}", x.name, x.group)).collect();
        assert!(ungrouped.is_empty(), "map these headings in GROUPS: {ungrouped:?}");
        for (id, _) in GROUPS {
            assert!(en["group"][*id].as_str().is_some_and(|t| !t.trim().is_empty()), "chatlines.json group.{id}");
        }
        assert_eq!(group_id("answers between bots (asked for with >tag)"), "botAnswers");
        assert_eq!(group_id("new ones (a note) here"), "new ones here");
    }

    fn f_has_user(f: &Files) -> bool {
        crate::smartchat::lang::LANGS.iter().any(|l| f.user(l).exists())
    }

    #[test]
    fn edits_keep_the_rest_of_the_file() {
        let text = "; my lines\r\n\r\n[greet]\r\n*|yo all\r\n; a note about the next one\r\narch=sk8  |  sup dudes\r\n\r\n[_off]\r\ngreet|*|hey\r\n[_hobby]\r\n*|skate=skateboarding\r\n[weird\r\nno bar here\r\n";
        let d = parse_user(text);
        assert_eq!(d.mine.lines.len(), 2);
        assert_eq!(d.mine.lines[1], MyLine { section: "greet".into(), cond: "arch=sk8".into(), text: "sup dudes".into() });
        assert_eq!(d.mine.off, vec![Off { section: "greet".into(), line: "*|hey".into() }]);
        assert_eq!(d.mine.words, vec![Word { hobby: "skate".into(), word: "skateboarding".into() }]);
        assert_eq!(d.write(&d.mine), text);
        // one taken out, one added to greet, a new section, a word changed, another line off
        let mut m = d.mine.clone();
        m.lines.remove(0);
        m.lines.push(MyLine { section: "greet".into(), cond: "hobby=skate".into(), text: "kickflip".into() });
        m.lines.push(MyLine { section: "kill".into(), cond: "*".into(), text: "sick".into() });
        m.words[0].word = "skating".into();
        m.off.push(Off { section: "death".into(), line: String::new() });
        let out = d.write(&m);
        assert_eq!(out, "; my lines\r\n\r\n[greet]\r\n; a note about the next one\r\narch=sk8  |  sup dudes\r\nhobby=skate|kickflip\r\n\r\n[_off]\r\ngreet|*|hey\r\ndeath\r\n[_hobby]\r\n*|skate=skating\r\n[weird\r\nno bar here\r\n\r\n[kill]\r\n*|sick\r\n");
        assert_eq!(parse_user(&out).mine, m);
        // a new file has a heading
        let out = UserDoc::default().write(&Mine { lines: vec![MyLine { section: "greet".into(), cond: "*".into(), text: "yo".into() }], ..Default::default() });
        assert!(out.starts_with("; Your own bot chat lines") && out.ends_with("\n\n[greet]\n*|yo\n"), "{out}");
        assert_eq!(parse_user(&out).mine.lines.len(), 1);
    }

    fn k() -> Known {
        let p = people::parse(&std::fs::read_to_string(gamemodes().join("people.ini")).unwrap()).people;
        let english = read_shipped(&files(), "en").unwrap();
        known(&files(), &p, &english, &Mine::default())
    }

    /// A line starting with # or with a % format in it: a note (the game's chat changes them), never an error (review r4 U-045)
    #[test]
    fn hash_and_percent_are_notes() {
        let k = k();
        let notes = |t: &str| check_text(t, "en", &k);
        for t in ["#Cstrike_Chat_All hi", "@#1 noob", "%s owned", "100%%"] {
            let n = notes(t);
            assert!(n.iter().any(|x| !x.1) && n.iter().all(|x| !x.1), "{t}: {n:?}");
        }
        for t in ["hp 50% left", "100%", "we're #1", "nice"] {
            assert!(notes(t).is_empty(), "{t}: {:?}", notes(t));
        }
    }

    #[test]
    fn checks_follow_the_game() {
        let k = k();
        let errs = |c: &str| check_cond(c, &k).into_iter().filter(|x| x.1).map(|x| x.0).collect::<Vec<_>>();
        for ok in ["*", "ts", "-s", "temper>=normal hobby=wow !odds=40", "arch=just_plays phase=dead kd>=1.5", "!once=map !cd=60 sex=woman", "mode=csdm lang=ru other=human", "rel<=-2 mkind=clutch flag=x !set=x/120", "play=obj 8", "play!=buy"] {
            assert!(errs(ok).is_empty(), "{ok}: {:?}", errs(ok));
        }
        for bad in ["", "colour=red", "temper=angry", "!odds=abc", "!once=round", "!then=x", "phase>=dead", "kills=lots", "qQ!", "lang=xx", "mode=nosuchmode", "play=site"] {
            assert!(!errs(bad).is_empty(), "{bad} passed");
        }
        // a kind or a hobby there isn't: a note, not an error (U-040)
        assert!(check_cond("arch=nobody", &k).iter().any(|x| !x.1));
        assert!(errs("hobby=knitting").is_empty() && check_cond("hobby=knitting", &k).iter().any(|x| !x.1));
        let terr = |t: &str, l: &str| check_text(t, l, &k).into_iter().filter(|x| x.1).map(|x| x.0).collect::<Vec<_>>();
        for ok in ["hi", "nice {weapon} shot", "{nice|ns|good one}", "@go b", "ns {other} >ns_thanks", "into {hobby} lol"] {
            assert!(terr(ok, "en").is_empty(), "{ok}: {:?}", terr(ok, "en"));
        }
        for bad in ["", "a|b", "{nope}", "{a}", "{x|}", "unbalanced {", "two > tags > here", "ñ", &"x".repeat(101), "bad > Tag"] {
            assert!(!terr(bad, "en").is_empty(), "{bad} passed");
        }
        assert!(terr("привет", "ru").is_empty());
        assert!(!terr(&"я".repeat(95), "ru").is_empty(), "190 bytes");
        // a reply that nobody answers: a note
        assert!(check_text("hi >nosuch", "en", &k).iter().any(|x| !x.1 && x.0.contains("r_nosuch")));
    }

    #[test]
    fn whole_file_checks() {
        let k = k();
        let english = read_shipped(&files(), "en").unwrap();
        let mine = Mine {
            lines: vec![
                MyLine { section: "greet".into(), cond: "*".into(), text: "hi".into() },
                MyLine { section: "greet".into(), cond: "*".into(), text: "hi".into() },
                MyLine { section: "Bad Name".into(), cond: "*".into(), text: "x".into() },
                MyLine { section: "my_new".into(), cond: "*".into(), text: "x".into() },
                MyLine { section: "kill".into(), cond: "temper>=normal hobby=wow skill>=good age!=kid style=awper humor=goofy warmth=warm ego=showoff talk=chatty".into(), text: "x".repeat(60) },
            ],
            off: vec![Off { section: "greet".into(), line: "*|not a shipped line".into() }, Off { section: "nosuch".into(), line: String::new() }],
            words: vec![Word { hobby: "skate".into(), word: "skate|boarding".into() }],
        };
        let p = check(&mine, "en", &english, &english, &k);
        let at = |w: &str, e: bool| p.iter().any(|x| x.at == w && x.error == e);
        assert!(at("line:1", false), "twice: {p:?}");
        assert!(p.iter().any(|x| x.at == "line:0" && x.text.contains("already")), "shipped already: {p:?}");
        assert!(at("line:2", true), "{p:?}");
        assert!(at("line:3", false), "nothing asks for it: {p:?}");
        assert!(p.iter().any(|x| x.at == "line:4" && x.error && x.text.contains("bytes")), "too long: {p:?}");
        assert!(at("off:0", false) && at("off:1", false));
        assert!(at("word:0", true));
    }

    #[test]
    fn previews_say_who_would_say_it() {
        let f = files();
        let (p, hints) = people_of(&f);
        let names = sample_names(&f, &p);
        let s = samples(&p, &hints, &names, 10);
        assert_eq!(s.len(), 60);
        let word = |h: &str| if h == "wc3" { "warcraft".to_string() } else { h.to_string() };
        // (a hobby some of the samples are into: with 2.0's 50, any one is rarer than wow was among 16)
        let mut by: std::collections::BTreeMap<&String, usize> = Default::default();
        for x in &s {
            for h in &x.hobbies {
                *by.entry(h).or_default() += 1;
            }
        }
        let hob = by.iter().filter(|(h, _)| h.as_str() != "wc3").max_by_key(|(_, n)| **n).map(|(h, _)| (*h).clone()).unwrap();
        let fits = s.iter().filter(|x| x.hobbies.contains(&hob)).count();
        let v = preview(&MyLine { section: "greet".into(), cond: format!("hobby={hob} phase=dead !odds=50"), text: "{hi|yo} {other}, back to {hobby} after this".into() }, &s, &word);
        assert_eq!(v["fit"].as_array().unwrap().len(), fits);
        assert_eq!(v["waits"].as_array().unwrap().len(), 2, "{v}");
        let ex = v["examples"][0]["says"].as_str().unwrap();
        assert!(ex == format!("hi Sam, back to {hob} after this") || ex == format!("yo Sam, back to {hob} after this"), "{ex}");
        assert_eq!(v["choices"], true);
        let one = &s[0];
        let v = preview(&MyLine { section: "greet".into(), cond: format!("arch={}", one.arch), text: "@{hobby} >ns".into() }, &s, &word);
        assert!(v["fit"].as_array().unwrap().iter().any(|x| x["name"] == one.name.as_str()));
        assert_eq!((v["team"].as_bool(), v["reply"].as_str()), (Some(true), Some("r_ns")));
        // everyone, no one
        assert_eq!(preview(&MyLine { section: "greet".into(), cond: "*".into(), text: "hi".into() }, &s, &word)["fit"].as_array().unwrap().len(), 60);
        assert_eq!(preview(&MyLine { section: "greet".into(), cond: "arch=nobody_at_all".into(), text: "hi".into() }, &s, &word)["fit"].as_array().unwrap().len(), 0);
        // a woman's line goes to the women only
        let women = s.iter().filter(|x| x.woman).count();
        assert_eq!(preview(&MyLine { section: "greet".into(), cond: "sex=woman".into(), text: "hi".into() }, &s, &word)["fit"].as_array().unwrap().len(), women);
    }

    /// A game for the page's fixtures: Loner-Strike's botchat.ini, people.ini with a hobby of the
    /// person's own (skate), German's style and lines, and their own lines in English and German
    fn fixture_game(root: &Path) -> (Files, people::Files) {
        let _ = std::fs::remove_dir_all(root);
        let cfg = root.join("cfg");
        std::fs::create_dir_all(cfg.join("botchat/de")).unwrap();
        for n in ["botchat.ini", "botchat-social.ini", "modes.ini", "regular_names.ini"] {
            std::fs::copy(gamemodes().join(n), cfg.join(n)).unwrap();
        }
        let people = std::fs::read_to_string(gamemodes().join("people.ini")).unwrap().replace("metal|10\n", "metal|10\nskate|10\n");
        std::fs::write(cfg.join("people.ini"), people).unwrap();
        for n in ["style.ini", "botchat.ini", "botchat-social.ini"] {
            std::fs::copy(gamemodes().join("botchat/de").join(n), cfg.join("botchat/de").join(n)).unwrap();
        }
        std::fs::write(cfg.join(USER_FILE), "; my lines\n[greet]\nhobby=skate|yo, anyone up for {hobby} later\n[kill]\narch=metalhead !odds=50|{nice|sick} one, {hobby} power\n[_off]\ngreet|*|hey\n[_hobby]\n*|skate=skateboarding\n").unwrap();
        std::fs::write(cfg.join("botchat/de").join(USER_FILE), "[_hobby]\n*|skate=skaten\n").unwrap();
        let f = Files { cfg: cfg.clone(), app: root.join("app"), label: "Counter-Strike 1.6".into() };
        let pf = people::Files { cfg, data: root.join("data"), app: root.join("app"), label: "Counter-Strike 1.6".into() };
        (f, pf)
    }

    /// The UI's fixtures (tests/fixtures/botchat/*.json) are what the app answers for fixture_game:
    /// Bot chat's status in English and German, a line's check and preview, Bot people's status,
    /// hobby words and what uses a hobby. LS_WRITE_FIXTURES=1 writes them again.
    #[test]
    fn the_ui_fixtures_are_what_the_app_answers() {
        let root = std::env::temp_dir().join(format!("ls-botchat-fx-{}", std::process::id()));
        let (f, pf) = fixture_game(&root);
        let line = MyLine { section: "greet".into(), cond: "hobby=skate phase=dead".into(), text: "brb, {hobby} {time|break}".into() };
        let answers = [
            ("status-en", status(&f, "en").unwrap()),
            ("status-de", status(&f, "de").unwrap()),
            ("check-line", check_answer(&f, "en", None, Some(line)).unwrap()),
            ("people-status", people::status(&pf).unwrap()),
            ("hobby-words-en", people::hobby_words_answer(&pf, "en").unwrap()),
            ("hobby-words-de", people::hobby_words_answer(&pf, "de").unwrap()),
            ("hobby-uses-wow", people::hobby_uses_answer(&pf, "wow", None).unwrap()),
        ];
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/tests/fixtures/botchat");
        for (name, v) in answers {
            let path = dir.join(format!("{name}.json"));
            if std::env::var_os("LS_WRITE_FIXTURES").is_some() {
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(&path, serde_json::to_string_pretty(&v).unwrap() + "\n").unwrap();
            }
            let fx: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(fx, v, "{name}.json: run with LS_WRITE_FIXTURES=1 to write it again");
        }
        std::fs::remove_dir_all(&root).ok();
    }

    /// U-005 / U-045: what a hobby's word can be; U-040: a hobby that isn't there is only a note
    #[test]
    fn hobby_words_and_unknown_hobbies() {
        assert_eq!(word_problem("en", "skate", "skateboarding"), None);
        assert_eq!(word_problem("en", "skate", ""), None, "empty: theirs goes");
        assert_eq!(word_problem("ru", "skate", "скейтборд"), None);
        assert!(word_problem("ru", "skate", &"ы".repeat(21)).unwrap().contains("at most 40 bytes"));
        assert_eq!(word_problem("ru", "skate", &"ы".repeat(20)), None);
        assert!(word_problem("en", "skate", "Fußball").unwrap().contains("plain letters"));
        assert!(word_problem("de", "skate", "a\u{4}b").unwrap().contains("control"));
        assert!(word_problem("de", "skate", "a\tb").unwrap().contains("control"));
        assert!(word_problem("de", "skate", "a|b").is_some() && word_problem("de", "skate", "{x}").is_some());
        assert!(word_problem("xx", "skate", "a").is_some() && word_problem("en", "Bad Id", "a").is_some());
        let k = Known { hobbies: vec!["skate".into()], kinds: vec![], modes: Default::default(), sections: Default::default() };
        assert!(check_cond("hobby=skate", &k).is_empty());
        // (Loner-Strike's own are always known to the game, even out of the list)
        assert!(check_cond("hobby=wow", &k).is_empty() && check_cond("hobby!=metal", &k).is_empty());
        let p = check_cond("hobby=bmx", &k);
        assert_eq!(p.len(), 1);
        assert!(!p[0].1 && p[0].0.contains("no bot would say it"), "{p:?}");
    }

    /// Renames all at once (a chain, an id freed and taken by another), words removed, then set
    #[test]
    fn hobby_edits_follow_every_rename_at_once() {
        let root = std::env::temp_dir().join(format!("ls-botchat-plan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("cfg")).unwrap();
        let f = Files { cfg: root.join("cfg"), app: root.join("app"), label: "test".into() };
        std::fs::write(f.user("en"), "[greet]\nhobby=a|one\nhobby!=b|two\nhobby=c lang=en|three\n[_hobby]\n*|a=alpha\n*|b=bravo\n*|gone=x\n").unwrap();
        let plan = plan_hobby_edits(&f, &[("b".into(), "a".into()), ("a".into(), "z".into())], &["gone".into()], &[("en".into(), "c".into(), "charlie".into())]).unwrap();
        assert_eq!(plan.len(), 1);
        let t = &plan[0].new;
        assert!(t.contains("hobby=z|one") && t.contains("hobby!=a|two") && t.contains("hobby=c lang=en|three"), "{t}");
        assert!(t.contains("*|z=alpha") && t.contains("*|a=bravo") && t.contains("*|c=charlie") && !t.contains("gone"), "{t}");
        // nothing written yet
        assert!(std::fs::read_to_string(f.user("en")).unwrap().contains("hobby=a|one"));
        let w = write_planned(&f, &plan).unwrap();
        assert_eq!(w.len(), 1);
        assert!(w[0].kept.is_some());
        assert!(undo_written(&f, &w[0]).unwrap());
        assert!(std::fs::read_to_string(f.user("en")).unwrap().contains("hobby=a|one"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn save_words_and_restore() {
        let root = std::env::temp_dir().join(format!("ls-botchat-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let cfg = root.join("cfg");
        std::fs::create_dir_all(cfg.join("botchat/ru")).unwrap();
        for n in ["botchat.ini", "botchat-social.ini", "people.ini", "modes.ini", "regular_names.ini"] {
            std::fs::copy(gamemodes().join(n), cfg.join(n)).unwrap();
        }
        std::fs::copy(gamemodes().join("botchat/ru/style.ini"), cfg.join("botchat/ru/style.ini")).unwrap();
        let f = Files { cfg: cfg.clone(), app: root.join("app"), label: "test".into() };
        let v = status(&f, "en").unwrap();
        assert_eq!(v["mine"], json!({"lines": [], "off": [], "words": []}));
        assert!(v["sections"].as_array().unwrap().iter().any(|s| s["name"] == "greet"));
        // nothing: no file
        assert!(!save(&f, "en", &Mine::default()).unwrap());
        assert!(!f.user("en").exists());
        // an error stops it
        let bad = Mine { lines: vec![MyLine { section: "greet".into(), cond: "colour=red".into(), text: "hi".into() }], ..Default::default() };
        assert!(save(&f, "en", &bad).unwrap_err().starts_with("Not saved:"));
        let mine = Mine { lines: vec![MyLine { section: "greet".into(), cond: "*".into(), text: "yo dudes".into() }], off: vec![Off { section: "greet".into(), line: "*|hey".into() }], words: vec![] };
        assert!(save(&f, "en", &mine).unwrap());
        assert_eq!(read_user(&f, "en").unwrap().mine, mine);
        assert!(!save(&f, "en", &mine).unwrap(), "unchanged");
        // words in English and Russian (UTF-8), Russian's file new
        let wrote = set_words(&f, &[("en".into(), "skate".into(), "skateboarding".into()), ("ru".into(), "skate".into(), "скейт".into())]).unwrap();
        assert_eq!(wrote, vec!["en".to_string(), "ru".to_string()]);
        assert!(String::from_utf8(std::fs::read(f.user("ru")).unwrap()).unwrap().contains("*|skate=скейт"));
        let (ship, own) = hobby_words(&f, "ru").unwrap();
        assert_eq!((ship.get("wc3").map(String::as_str), own.get("skate").map(String::as_str)), (Some("варик"), Some("скейт")));
        assert!(set_words(&f, &[("en".into(), "skate".into(), "café".into())]).is_err());
        // every change is checked before any file is written (U-005): a good Russian word with a bad German one
        let before = std::fs::read(f.user("ru")).unwrap();
        let e = set_words(&f, &[("ru".into(), "skate".into(), "доска".into()), ("de".into(), "skate".into(), "x".repeat(41))]).unwrap_err();
        assert!(e.contains("German") && e.contains("at most 40 bytes"), "{e}");
        assert_eq!(std::fs::read(f.user("ru")).unwrap(), before);
        assert!(!f.user("de").exists());
        assert_eq!(read_user(&f, "en").unwrap().mine.lines, mine.lines, "the lines stay");
        // put back the one before the words
        restore(&f, "en").unwrap();
        assert_eq!(read_user(&f, "en").unwrap().mine, mine);
        let u = hobby_uses(&f, "wow").unwrap();
        assert!(u["shipped"]["en"].as_u64().unwrap() > 0, "{u}");
        std::fs::remove_dir_all(&root).ok();
    }
}
