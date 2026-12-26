//! Bot personality editor: who the bots are, edited with real controls instead of in ini files.
//!
//! The bots' people come from three files (docs/bot-people.md):
//! - `configs/gamemodes/people.ini` (gm_people): the kinds of people ("archetypes": a name, how
//!   common, the old chat letter it acts as, a play style, a few fixed traits), how common each
//!   trait's values are when rolled ("weights") and what never goes together ("conflicts").
//!   Every bot's person is worked out from its name (so a regular is the same person every
//!   time): an archetype is picked by weight, the rest rolled. gm_people_reload re-reads it.
//! - `configs/gamemodes/regular_names.ini` (gm_pubserver): the names the bot regulars get.
//! - `data/gamemodes/regulars.ini` (gm_pubserver): which bot profile got which name, for good.
//!
//! The page edits people.ini as a model (archetypes keep the comment heading they're under);
//! the file's header and any section we don't know are kept as they are. regular_names.ini is
//! edited line by line (rename in place, remove, add at the end), so its comments stay.
//! Every save keeps the old file in the app's folder (people/backups) first.
//!
//! "Who is this name": `who` repeats gm_people's working out (its random sequence, archetype
//! roll, trait rolls and conflicts) for a plain lobby (Normal mood, no home region, no
//! gm_humanbots aim style); the live game may lean a bot a little from there, and a name the
//! game has already met keeps the archetype it first got (gm_people's memory).
//!
//! Setup treats people.ini and regular_names.ini as the player's once changed (setup::core
//! EDITABLE): an update leaves them and puts its own version beside them as <name>.new.
//!
//! App window only (merged into tools::local_routes). Errors are `{error}` with status 200;
//! POSTs need the panel header.

use crate::server::Shared;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Bot people › Played with: the regulars you've played with, and making one a named bot
mod played;

const NO_GAME: &str = "Set up the game on this computer first.";
const NOT_SET_UP: &str = "Loner-Strike isn't set up in this game yet, so there are no bot people to edit. Set it up in Settings › Setup first.";
const INTERNAL: &str = "Loner-Strike hit an internal error with the bot people. Try again, and copy the diagnostics from Settings if it keeps happening.";
/// NOT_SET_UP and INTERNAL as messages (the same English), so the replies that carry them get their keys
#[allow(dead_code)]
const FIXED_TEXTS: [crate::i18n::Msg; 2] = [
    crate::i18n::Msg::new("tools.people.notSetUp", "Loner-Strike isn't set up in this game yet, so there are no bot people to edit. Set it up in Settings › Setup first."),
    crate::i18n::Msg::new("tools.people.internal", "Loner-Strike hit an internal error with the bot people. Try again, and copy the diagnostics from Settings if it keeps happening."),
];
const KEEP: usize = 10;
const MAX_FILE: u64 = 4 << 20;

/// gm_people's traits and their values, in its order (TRAIT_NAME / TRAIT_VALUES).
pub const TRAITS: [(&str, &[&str]); 10] = [
    ("warmth", &["cold", "neutral", "warm"]),
    ("ego", &["humble", "normal", "showoff"]),
    ("temper", &["chill", "normal", "tilty"]),
    ("talk", &["silent", "quiet", "normal", "chatty", "spammer"]),
    ("humor", &["none", "dry", "goofy", "troll"]),
    ("age", &["kid", "teen", "adult", "old"]),
    ("skill", &["newbie", "average", "good", "pro"]),
    ("role", &["regular", "drifter", "admin", "clan", "afk"]),
    // (2.0.1: every country a bot can be from, the 13 of before first; gm_people reads the [weights] by place,
    // so a new one only ever goes at the end)
    ("region", &["us", "uk", "de", "se", "pl", "ru", "br", "fr", "nl", "es", "au", "fi", "dk", "lv", "tr", "ua", "cn", "ro", "bg", "rs", "hr", "cz", "sk", "hu", "lt", "it", "pt", "kz", "az", "uz", "vn", "id", "mn", "gr", "ee", "by", "ph", "my", "tw", "jp", "kr", "th"]),
    ("style", &["rusher", "roamer", "lurker", "careful", "camper", "awper", "knifer", "nader", "ninja", "objective", "weirdgun"]),
];
const T_STYLE: usize = 9;
/// how many region weights a people.ini from before 2.0.1 has (us to dk)
const REGION_WEIGHTS_BEFORE: usize = 13;
/// gm_people's own hobbies (BUILTIN_HOBBIES): what the game uses without a [hobbies] section, and the
/// places the hobby draws are made in (a bot keeps the hobbies its name gave it before 2.0).
pub const HOBBIES: [&str; 16] = ["wc3", "wow", "halo", "school", "work", "cars", "music", "lan", "cz", "source", "awp", "sleep", "food", "girlfriend", "footy", "metal"];
/// how common each built-in hobby is (HOBBY_WEIGHT), the most one can be (HOBBY_MAX_WEIGHT)
pub const HOBBY_WEIGHT: u32 = 10;
pub const HOBBY_MAX_WEIGHT: u32 = 100;
/// how many of those "region=uk:12" weights a hobby has at most (gm_people's HOBBY_MODS)
pub const HOBBY_MODS: usize = 32;
/// gm_people's MAX_HOBBIES and an id's room (HOBBY_LEN - 1)
pub const MAX_HOBBIES: usize = 160;
pub const HOBBY_ID_LEN: usize = 15;

/// A hobby ([hobbies] "id|how common"): what bots can be into, two each. Hobbies aren't for men or
/// women (2.0, U-038): they never decide who is a woman (gm_women and [names] do), and an older file's third field
/// ("man", "woman", "-") is read past and not written again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hobby {
    pub id: String,
    /// how common, 0-100 (10 is usual; 0: only a kind or a named bot that names it is into it)
    pub weight: u32,
    /// how common for some people: "region=uk:12 age=kid:0" (trait=value:weight, the last that fits a bot
    /// wins; gm_people hobby_w); empty: the weight for everyone
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mods: String,
}

impl Hobby {
    pub fn new(id: &str, weight: u32) -> Hobby {
        Hobby { id: id.to_string(), weight, mods: String::new() }
    }
}

/// The built-in 16 as a [hobbies] section has them.
pub fn builtin_hobbies() -> Vec<Hobby> {
    HOBBIES.iter().map(|id| Hobby::new(id, HOBBY_WEIGHT)).collect()
}

/// Loner-Strike's hobbies new in 2.0 and how common each is, after the 16 in the shipped people.ini.
/// Their ids are what bots type in English chat ({hobby}), and Loner-Strike's chat lines name them. They
/// aren't among the 16 places the hobby draws are made in, so each takes some bots, as a host's own would;
/// setup adds them once to a people.ini the person changed (add_new_hobbies).
/// How common some of the 16 are for some people in the shipped list (their weight stays 10)
pub const SHIPPED_16_MODS: [(&str, &str); 4] = [
    ("school", "age=kid:14 age=teen:14 age=adult:2"),
    ("work", "age=teen:4 age=adult:14 age=old:12"),
    ("girlfriend", "age=teen:12 age=old:3"),
    ("footy", "region=us:3 region=au:5 region=uk:14 region=de:12 region=br:16 region=es:14 region=it:16 region=pt:16 region=tr:16 region=hr:16 region=rs:14 region=ro:14 region=hu:12 region=bg:12 region=cz:12 region=ua:12 region=uz:12 region=th:10 region=kz:8 region=kr:6 region=jp:5 region=cn:5 region=gr:14 region=sk:12 region=az:8 region=vn:8 region=id:8 region=my:8"),
];

pub const MORE_HOBBIES: [(&str, u32, &str); 107] = [
    ("starcraft", 6, "region=kr:16"),
    ("diablo", 6, ""),
    ("runescape", 4, "age=kid:10 age=teen:8 age=adult:2 age=old:0"),
    ("gta", 6, "age=kid:4"),
    ("pokemon", 3, "age=kid:14 age=teen:5 age=adult:2 age=old:0"),
    ("mapping", 4, ""),
    ("surf", 5, "age=old:1"),
    ("hltv", 5, ""),
    ("skins", 4, "age=old:1"),
    ("skatepark", 4, "age=kid:6 age=teen:10 age=adult:3 age=old:0"),
    ("snowboarding", 3, "region=se:6 region=fi:5 age=old:0"),
    ("basketball", 4, "region=us:8 region=lt:14 region=gr:6 region=ph:14 region=rs:12 region=hr:10 region=lv:10 region=cn:10 region=tw:8 region=tr:6 region=ee:6"),
    ("nfl", 2, "region=us:12"),
    ("hockey", 2, "region=fi:14 region=se:12 region=ru:8 region=cz:10 region=sk:10 region=lv:10 region=by:8 region=us:4 region=kz:6 region=ee:6"),
    ("paintball", 3, "age=old:1"),
    ("gym", 4, "age=adult:7 age=kid:1"),
    ("guitar", 6, ""),
    ("rap", 5, "region=us:8 age=old:1"),
    ("djing", 2, "region=nl:5 region=de:4 age=teen:3 age=adult:4 age=kid:0"),
    ("punk", 5, "age=teen:7 age=old:1"),
    ("overclocking", 5, ""),
    ("linux", 2, "region=fi:6 region=de:5 age=kid:0"),
    ("irc", 5, "region=fi:8 region=se:7"),
    ("limewire", 5, "age=old:1"),
    ("anime", 4, "region=jp:14 region=kr:6 region=ph:8 region=tw:8 region=th:6 region=cn:5 region=vn:4 region=id:4 region=my:4 age=old:1"),
    ("simpsons", 6, ""),
    ("wrestling", 3, "region=us:6 age=kid:8 age=teen:6"),
    ("fishing", 2, "region=fi:5 region=se:5 age=old:12"),
    ("poker", 3, "age=adult:5 age=kid:0"),
    ("cooking", 3, ""),
    ("mall", 2, "age=teen:8 age=adult:3 age=kid:0"),
    ("college", 3, "age=teen:7 age=adult:6 age=kid:0 age=old:0"),
    ("army", 1, "age=adult:3 age=kid:0"),
    ("dog", 5, ""),
    ("cricket", 1, "region=uk:10 region=au:12"),
    ("rugby", 1, "region=uk:7 region=au:8 region=fr:6"),
    ("baseball", 2, "region=us:9 region=jp:14 region=kr:10 region=tw:10"),
    ("golf", 2, "age=adult:3 age=old:12 age=kid:0"),
    ("cycling", 2, "region=nl:10 region=dk:8 region=fr:5"),
    ("ufc", 3, "region=us:6 region=br:8 age=kid:1"),
    ("tennis", 2, ""),
    ("swimming", 2, "age=kid:5"),
    ("climbing", 2, ""),
    ("hunting", 2, "region=us:5 region=fi:5 region=se:4 age=kid:0"),
    ("camping", 2, ""),
    ("motocross", 2, "age=teen:4"),
    ("karting", 1, "age=kid:3 age=teen:3"),
    ("surfing", 1, "region=au:8 region=br:5 region=us:3"),
    ("f1", 2, "region=de:6 region=fi:6 region=it:6 region=es:5 region=uk:4 region=br:5 region=us:1"),
    ("karate", 2, "age=kid:7 age=teen:3 age=adult:1 age=old:0"),
    ("warhammer", 2, "region=uk:6"),
    ("mtg", 3, ""),
    ("dnd", 2, ""),
    ("finalfantasy", 3, "region=jp:6"),
    ("zelda", 3, ""),
    ("smash", 3, "age=kid:5 age=teen:5 age=old:0"),
    ("tonyhawk", 3, "age=kid:5 age=teen:6 age=old:0"),
    ("guitarhero", 3, "age=teen:5"),
    ("newgrounds", 3, "age=kid:6 age=teen:6 age=adult:1 age=old:0"),
    ("myspace", 3, "age=kid:2 age=teen:8 age=adult:3 age=old:0"),
    ("emulators", 2, ""),
    ("yugioh", 2, "age=kid:10 age=teen:3 age=adult:0 age=old:0"),
    ("neopets", 1, "age=kid:8 age=teen:3 age=adult:0 age=old:0"),
    ("habbo", 1, "region=fi:6 age=kid:4 age=teen:5 age=adult:0 age=old:0"),
    ("sims", 2, ""),
    ("maplestory", 1, "age=kid:5 age=teen:4 region=kr:10 region=tw:8 region=cn:6 region=jp:5 age=old:0"),
    ("retro", 2, "age=adult:3 age=old:12 age=kid:0"),
    ("chess", 2, "region=ru:6 region=ua:6 region=hu:6 region=uz:5 region=az:6 region=by:5 region=mn:3 age=old:4"),
    ("modding", 3, "age=kid:1"),
    ("tuning", 2, "age=teen:4 age=adult:3"),
    ("photography", 2, ""),
    ("drawing", 3, "age=kid:5"),
    ("writing", 2, ""),
    ("hamradio", 1, "age=old:5 age=kid:0"),
    ("modelkits", 1, "age=old:3"),
    ("webdesign", 2, ""),
    ("collecting", 2, ""),
    ("drums", 3, ""),
    ("karaoke", 1, "region=jp:8 region=kr:8 region=ph:12 region=th:12 region=tw:10 region=cn:6 region=vn:8 region=id:6 region=my:6"),
    ("farming", 2, "region=pl:5 region=ua:5 region=ro:5 age=kid:1"),
    ("nightshift", 2, "age=adult:5 age=kid:0 age=teen:1"),
    ("mechanic", 2, "age=adult:4 age=kid:0"),
    ("mcdonalds", 2, "age=teen:6 age=adult:2 age=kid:0 age=old:0"),
    ("delivery", 1, "age=teen:4 age=adult:2 age=kid:0"),
    ("construction", 2, "age=adult:4 age=kid:0"),
    ("trucking", 1, "age=adult:2 age=old:3 age=kid:0 age=teen:0"),
    ("baby", 1, "age=adult:5 age=kid:0 age=teen:0"),
    ("dating", 3, "age=teen:5 age=adult:3 age=kid:0"),
    ("divorce", 1, "age=adult:2 age=old:3 age=kid:0 age=teen:0"),
    ("church", 2, "region=us:4 region=pl:5 region=br:4 region=ph:6"),
    ("cat", 4, ""),
    ("aquarium", 1, ""),
    ("gardening", 1, "age=old:8"),
    ("motorbike", 2, "age=adult:3 age=kid:0"),
    ("netcafe", 2, "region=kr:10 region=cn:10 region=ru:4 region=br:5 region=ph:8 region=vn:8 region=id:6 region=th:10 region=tw:8 region=kz:5 region=ro:4 region=bg:4 region=ua:4 region=my:6 region=mn:5 region=by:4 region=az:4"),
    ("animecon", 1, "region=us:2 age=teen:2 age=kid:0"),
    ("kids", 2, "age=adult:5 age=old:2 age=kid:0 age=teen:0"),
    ("beer", 3, "age=adult:5 region=de:7 region=cz:8 region=uk:6 age=kid:0 age=teen:1"),
    ("paperround", 1, "age=kid:4 age=teen:3 age=adult:0 age=old:0"),
    ("driving", 2, "age=teen:8 age=kid:0 age=old:0"),
    ("grandkids", 1, "age=old:12 age=kid:0 age=teen:0 age=adult:0"),
    ("falconry", 1, ""),
    ("beekeeping", 1, ""),
    ("juggling", 1, ""),
    ("magictricks", 1, ""),
    ("metaldetecting", 1, ""),
    ("birdwatching", 1, "age=old:3"),
];

/// Every hobby Loner-Strike ships, as its people.ini lists them: the 16, then MORE_HOBBIES. Its chat
/// lines name these ids, so Bot people's rename keeps the id and changes only what bots type.
pub fn shipped_hobbies() -> Vec<Hobby> {
    let mut out = builtin_hobbies();
    for h in out.iter_mut() {
        if let Some((_, m)) = SHIPPED_16_MODS.iter().find(|(id, _)| *id == h.id) {
            h.mods = m.to_string();
        }
    }
    out.extend(MORE_HOBBIES.iter().map(|(id, w, m)| Hobby { id: id.to_string(), weight: *w, mods: m.to_string() }));
    out
}

/// Whether a line is a section heading as gm_people reads it ("[bH]Vex|-|..." is a person, not one)
fn heading(t: &str) -> Option<&str> {
    if t.starts_with('[') && !t.contains('|') {
        t[1..].split(']').next()
    } else {
        None
    }
}

/// A person's own people.ini (one setup keeps, putting the new version beside it) with Loner-Strike's
/// hobbies it was never offered added: `shipped` is this version's people.ini, `offered` the ids an earlier
/// setup offered (a hobby they took out stays out). A [hobbies] list gets them after its last line, up to
/// the 64 the game reads; a file without one (the game's 16) gets a list after [weights]: the 16 as the
/// game had them, then the new ones. Everything else in the file stays as it is. None: nothing to add.
pub fn add_new_hobbies(text: &str, shipped: &str, offered: &[String]) -> Option<String> {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut ship: Vec<Hobby> = Vec::new();
    let mut on = false;
    for line in shipped.lines() {
        let t = line.trim();
        if let Some(name) = heading(t) {
            on = name.eq_ignore_ascii_case("hobbies");
        } else if on && !t.is_empty() && !t.starts_with(';') {
            let h = parse_hobby(t);
            if hobby_id_ok(&h.id) && !ship.iter().any(|x| x.id == h.id) {
                ship.push(h);
            }
        }
    }
    let mut lines: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
    let ends = text.ends_with('\n');
    if ends {
        lines.pop();
    }
    let heads: Vec<(usize, String)> = lines.iter().enumerate().filter_map(|(i, l)| heading(l.trim()).map(|n| (i, n.to_ascii_lowercase()))).collect();
    let fresh = |have: &[String]| -> Vec<&Hobby> { ship.iter().filter(|h| !have.contains(&h.id) && !offered.contains(&h.id)).collect() };
    if let Some(k) = heads.iter().position(|(_, n)| n == "hobbies") {
        let start = heads[k].0;
        let end = heads.get(k + 1).map_or(lines.len(), |h| h.0);
        let mut have = Vec::new();
        let mut last = start;
        for (i, l) in lines.iter().enumerate().take(end).skip(start + 1) {
            let t = l.trim();
            if !t.is_empty() && !t.starts_with(';') {
                have.push(parse_hobby(t).id.to_ascii_lowercase());
                last = i;
            }
        }
        let room = MAX_HOBBIES.saturating_sub(have.len());
        let add: Vec<String> = fresh(&have).into_iter().take(room).map(hobby_line).collect();
        if add.is_empty() {
            return None;
        }
        lines.splice(last + 1..last + 1, add);
    } else {
        let have: Vec<String> = HOBBIES.iter().map(|s| s.to_string()).collect();
        let add = fresh(&have);
        if add.is_empty() {
            return None;
        }
        let mut sec = vec!["[hobbies]".to_string()];
        // (the 16 as this version ships them: the same weights the game used, and their own for some people)
        sec.extend(HOBBIES.iter().map(|id| ship.iter().find(|h| h.id == *id).cloned().unwrap_or_else(|| Hobby::new(id, HOBBY_WEIGHT))).map(|h| hobby_line(&h)));
        sec.extend(add.into_iter().map(hobby_line));
        // (after [weights], before the section that follows it; at the end without one)
        let at = heads.iter().position(|(_, n)| n == "weights").and_then(|k| heads.get(k + 1)).map_or(lines.len(), |h| h.0);
        if at == lines.len() {
            if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                sec.insert(0, String::new());
            }
        } else {
            sec.push(String::new());
            if at > 0 && !lines[at - 1].trim().is_empty() {
                sec.insert(0, String::new());
            }
        }
        lines.splice(at..at, sec);
    }
    let mut out = lines.join(nl);
    if ends {
        out.push_str(nl);
    }
    Some(out)
}

/// The region weights every people.ini had before 2.0.1 (us to dk)
const OLD_REGION_WEIGHTS: &str = "25 12 10 6 7 6 6 5 5 5 4 4 5";

/// A person's own people.ini with 2.0.1's countries in its region weights, when its region line is still the one
/// every file had before (the person never changed where bots are from): that line becomes this version's
/// (`shipped`), which keeps the 13 countries' mix and adds the new ones. A region line they changed stays as it
/// is (the countries after its 13 aren't rolled there). None: nothing to change.
pub fn add_new_regions(text: &str, shipped: &str) -> Option<String> {
    let region_line = |l: &str| -> Option<String> {
        let t = l.trim();
        let (k, v) = t.split_once('|')?;
        k.trim().eq_ignore_ascii_case("region").then(|| v.split_whitespace().collect::<Vec<_>>().join(" "))
    };
    let new = shipped.lines().find_map(|l| region_line(l).map(|_| l.trim().to_string()))?;
    let mut on = false;
    let mut out = Vec::new();
    let mut changed = false;
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);
        if let Some(name) = heading(body.trim()) {
            on = name.eq_ignore_ascii_case("weights");
        } else if on && !changed && region_line(body).as_deref() == Some(OLD_REGION_WEIGHTS) {
            out.push(format!("{new}{}", &line[body.len()..]));
            changed = true;
            continue;
        }
        out.push(line.to_string());
    }
    changed.then(|| out.concat())
}

/// Whether an id is one gm_people reads (read_hobby): a letter, then letters, digits or _, 15 at most.
pub fn hobby_id_ok(id: &str) -> bool {
    !id.is_empty() && id.len() <= HOBBY_ID_LEN && id.starts_with(|c: char| c.is_ascii_alphabetic()) && id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

/// The hobbies as gm_people ends up with them from a [hobbies] section (None: no section): ids it
/// can read, the first line for an id, 64 at most; Loner-Strike's 16 when fewer than two can be rolled.
pub fn game_hobbies(list: Option<&[Hobby]>) -> Vec<Hobby> {
    let Some(list) = list else { return builtin_hobbies() };
    let mut out: Vec<Hobby> = Vec::new();
    for h in list {
        let id = h.id.to_ascii_lowercase();
        if out.len() >= MAX_HOBBIES || !hobby_id_ok(&id) || out.iter().any(|x| x.id == id) {
            continue;
        }
        out.push(Hobby { id, weight: h.weight.min(HOBBY_MAX_WEIGHT), mods: h.mods.clone() });
    }
    if out.iter().filter(|h| h.weight > 0).count() < 2 {
        return builtin_hobbies();
    }
    out
}

/// The hobby ids of the list as the game reads the file (what bots roll, what the page lists).
pub fn hobby_ids(p: &People) -> Vec<String> {
    game_hobbies(p.hobbies.as_deref()).into_iter().map(|h| h.id).collect()
}

/// Every hobby the game knows (gm_people keep_builtin_ids): the list, then any of the built-in 16 it
/// left out at "how common" 0, never rolled but still there for a [people] line, a kind, a Career
/// player or a bot friend written into one. A bot's hobbies (who) are places in this.
pub fn known_hobbies(list: Option<&[Hobby]>) -> Vec<Hobby> {
    let mut out = game_hobbies(list);
    for id in HOBBIES {
        if !out.iter().any(|h| h.id == id) {
            out.push(Hobby::new(id, 0));
        }
    }
    out
}

/// The ids of known_hobbies: what hobby= in a kind, a pair or [people] can name.
pub fn known_hobby_ids(p: &People) -> Vec<String> {
    known_hobbies(p.hobbies.as_deref()).into_iter().map(|h| h.id).collect()
}
/// gm_botchat's personality letters (PERSONAS) and what each one is (PERSONA_DESC).
pub const LETTERS: &str = "ftsjqncokxhzpbiduwrmABCDEFGHLMNOPSTYIJKQRUVWXZ0123aeglvy456789";
pub const LETTER_DESC: [&str; 62] = [
    "friendly", "tryhard", "salty", "joker", "quiet", "new player", "chill", "old-timer", "kid", "English isn't their first language", "hype", "zoomer", "streamer wannabe", "backseat gamer",
    "the team's caller", "half asleep", "blames themselves", "wholesome", "military roleplay", "meme lord", "anime fan", "Brit", "conspiracy theorist", "dad who games after the kids are in bed",
    "esports wannabe", "foodie", "grammar nerd", "sees hackers everywhere", "lurker", "music fan", "stats nerd", "overconfident", "pacifist", "movement nerd", "map tourist", "yapper", "works in IT",
    "gym regular", "wants the admin", "trivia nerd", "patient coach", "pirate", "villain roleplay", "philosopher", "extreme 2000s gamer", "clutch hero", "jokes about being a bot", "cowboy", "detective",
    "leetspeak", "awper", "rusher", "nade spammer", "lagger", "map voter", "weird guns", "camper", "knifer", "ninja", "clan recruiter", "objective player", "spray artist",
];
/// gm_people's limits (MAX_ARCH, MAX_CONFLICTS, its 256-character line and field sizes).
const MAX_ARCH: usize = 200;
const MAX_CONFLICTS: usize = 64;
const MAX_LINE: usize = 250;
const MAX_FIXED: usize = 159;

fn trait_index(k: &str) -> Option<usize> {
    TRAITS.iter().position(|(n, _)| n.eq_ignore_ascii_case(k))
}

/// A value's index in a trait (or a hobby among `hobbies`, `t` None) by name or number, like
/// value_index / hobby_index.
fn value_index(t: Option<usize>, v: &str, hobbies: &[String]) -> Option<usize> {
    let n = match t {
        Some(t) => TRAITS[t].1.len(),
        None => hobbies.len(),
    };
    if v.starts_with(|c: char| c.is_ascii_digit()) {
        return v.parse::<usize>().ok().filter(|&i| i < n);
    }
    match t {
        Some(t) => TRAITS[t].1.iter().position(|x| x.eq_ignore_ascii_case(v)),
        None => hobbies.iter().position(|x| x.eq_ignore_ascii_case(v)),
    }
}

// ---- the model --------------------------------------------------------------------------

/// `key=value`: a trait (or `hobby`) and one of its values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pair {
    pub key: String,
    pub value: String,
}

impl Pair {
    /// `hobbies`: the file's hobby ids, for a hobby given as a number
    fn parse(tok: &str, hobbies: &[String]) -> Option<Pair> {
        let (k, v) = tok.split_once('=')?;
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
        if k.is_empty() {
            return None;
        }
        // numbers become names (gm_people reads both)
        let t = if k == "hobby" { None } else { Some(trait_index(&k)?) };
        let value = match value_index(t, v, hobbies) {
            Some(i) if v.starts_with(|c: char| c.is_ascii_digit()) => t.map(|t| TRAITS[t].1[i].to_string()).unwrap_or_else(|| hobbies[i].clone()),
            _ => v.to_string(),
        };
        Some(Pair { key: k, value })
    }
    fn index(&self, hobbies: &[String]) -> Option<(Option<usize>, usize)> {
        let t = if self.key == "hobby" { None } else { Some(trait_index(&self.key)?) };
        Some((t, value_index(t, &self.value, hobbies)?))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Arch {
    pub name: String,
    pub weight: u32,
    pub letter: String,
    /// a play style, or "-" (rolled)
    pub style: String,
    pub fixed: Vec<Pair>,
    /// the comment heading it's under ("; ---- jokers and trolls"), as written
    #[serde(default)]
    pub group: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Weight {
    #[serde(rename = "trait")]
    pub key: String,
    pub weights: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Conflict {
    pub a: Pair,
    pub b: Pair,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct People {
    pub archetypes: Vec<Arch>,
    pub weights: Vec<Weight>,
    pub conflicts: Vec<Conflict>,
    /// named bots ([people]): the same person in every game, whatever the name would roll
    #[serde(default)]
    pub fixed: Vec<Fixed>,
    /// [hobbies], as written (None: the file has none, and the game uses Loner-Strike's 16)
    #[serde(default)]
    pub hobbies: Option<Vec<Hobby>>,
    /// [sex]: a man or a woman chosen for anyone with a name (Bot people > Names' Man or woman); a
    /// name without one is automatic ([names], then the Men and women slider). A named bot's own
    /// `sex` comes first.
    #[serde(default)]
    pub sexes: Vec<NameSex>,
}

/// A [sex] line: "name|man" or "name|woman"
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NameSex {
    pub name: String,
    /// "man" or "woman"
    pub sex: String,
}

/// "man" / "woman" (and m / f, any case) as the file writes them; None for anything else
pub fn sex_word(w: &str) -> Option<&'static str> {
    match w.trim().to_ascii_lowercase().as_str() {
        "man" | "m" => Some("man"),
        "woman" | "f" => Some("woman"),
        _ => None,
    }
}

/// A [people] line: "name|archetype|trait=value ... aim= reflexes= aggression= teamwork=". The
/// kind ("-": rolled from the name) and every trait named are theirs in every lobby; aim and
/// reflexes (0-100) are how gm_humanbots aims and reacts with them, aggression and teamwork what
/// the bot brain is told. None: worked out as for anyone else.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Fixed {
    pub name: String,
    /// a kind of person's name, or "-"
    pub arch: String,
    pub traits: Vec<Pair>,
    pub aim: Option<u8>,
    pub reflexes: Option<u8>,
    pub aggression: Option<u8>,
    pub teamwork: Option<u8>,
    /// a man or a woman chosen for them: "man", "woman", or "" (automatic: [sex], [names], then the
    /// Men and women slider). sex= on the line; an older gm_people skips it.
    pub sex: String,
    /// their voice from the bot voice pack, picked for them (Named bots' Voice): a voice id, or ""
    /// (automatic: the game picks one by the name). voice= on the line; gm_people skips it, and
    /// gm_botvoice asks for it (people_voice) and keeps it as a card's voice.
    pub voice: String,
    /// whether they spam the mic (Named bots' Mic spam): "never", "music", "sound", or "" (by personality:
    /// gm_botvoice's traits scoring). micspam= on the line; gm_people keeps it for gm_botvoice (people_micspam).
    /// A mic spammer still plays only while the server has mic spam on.
    pub micspam: String,
    /// words on the line we don't know, kept as they were
    pub other: Vec<String>,
}

/// A named bot's Mic spam besides "" (by personality): gm_people's micspam= words
pub const MICSPAM: [&str; 3] = ["never", "music", "sound"];

/// How many [people] lines people.ini may hold: gm_people reads MAX_FIXED (512) in all, and bot
/// friends (32) and a Career night's players share them.
pub const MAX_PEOPLE: usize = 440;

/// What an unknown word on a named bot's line holds none of (besides spaces and control
/// characters): it may be "key=value", but never a quote, a ";" or a bar (F7-03)
const OTHER_WORD: &str = "\";|";

/// A word we don't know, as it goes on the line: one word, nothing that splits a field or a line
fn other_word(w: &str) -> String {
    crate::datafile::field(w, OTHER_WORD).split_whitespace().collect()
}

fn fixed_line(f: &Fixed) -> String {
    use crate::datafile::word;
    // (every part one field on one line, whatever the request or the file had: F7-03; check()
    // refuses what this would change, so a saved file is what the person sees)
    let mut words: Vec<String> = f.traits.iter().map(|p| format!("{}={}", word(&p.key), word(&p.value))).collect();
    if let Some(sex) = sex_word(&f.sex) {
        words.push(format!("sex={sex}"));
    }
    if crate::botvoice::valid_id(&f.voice) {
        words.push(format!("voice={}", f.voice));
    }
    if MICSPAM.contains(&f.micspam.as_str()) {
        words.push(format!("micspam={}", f.micspam));
    }
    for (k, v) in [("aim", f.aim), ("reflexes", f.reflexes), ("aggression", f.aggression), ("teamwork", f.teamwork)] {
        if let Some(v) = v {
            words.push(format!("{k}={}", v.min(100)));
        }
    }
    words.extend(f.other.iter().map(|w| other_word(w)).filter(|w| !w.is_empty()));
    let arch = word(&f.arch);
    format!("{}|{}|{}", crate::datafile::field(&f.name, "\""), if arch.is_empty() { "-" } else { &arch }, words.join(" "))
}

/// gm_people's read_fixed: with more than two bars the name is everything before the last two
/// fields ("bH|Vex|-|..." is bH|Vex).
fn parse_fixed(t: &str, hobbies: &[String]) -> Option<Fixed> {
    let parts: Vec<&str> = t.split('|').collect();
    let (name, arch, rest) = match parts.len() {
        0 => return None,
        1 => (parts[0].to_string(), "", ""),
        2 => (parts[0].to_string(), parts[1], ""),
        n => (parts[..n - 2].join("|"), parts[n - 2], parts[n - 1]),
    };
    let name = name.trim().to_string();
    if name.is_empty() {
        return None;
    }
    let arch = arch.trim();
    let mut f = Fixed { name, arch: if arch.is_empty() { "-".into() } else { arch.to_string() }, ..Default::default() };
    for w in rest.split_whitespace() {
        let num = |v: &str| v.trim().parse::<i64>().ok().map(|n| n.clamp(0, 100) as u8);
        match w.split_once('=') {
            Some(("aim", v)) => f.aim = num(v),
            Some(("reflexes", v)) => f.reflexes = num(v),
            Some(("aggression", v)) => f.aggression = num(v),
            Some(("teamwork", v)) => f.teamwork = num(v),
            Some(("sex", v)) if sex_word(v).is_some() => f.sex = sex_word(v).unwrap_or_default().into(),
            Some(("voice", v)) if crate::botvoice::valid_id(v) => f.voice = v.to_string(),
            Some(("micspam", v)) if MICSPAM.contains(&v) => f.micspam = v.to_string(),
            _ => match Pair::parse(w, hobbies) {
                Some(p) => f.traits.push(p),
                None => f.other.push(w.to_string()),
            },
        }
    }
    Some(f)
}

/// people.ini as read: the model, plus what we keep as it was.
#[derive(Debug, Clone, Default)]
pub struct Doc {
    pub people: People,
    /// lines before the first section
    head: Vec<String>,
    /// the sections in file order: (name, comment lines in it we keep, blank lines after it,
    /// the lines of a section we don't know)
    sections: Vec<Section>,
    crlf: bool,
}

#[derive(Debug, Clone, Default)]
struct Section {
    name: String,
    notes: Vec<String>,
    gap: usize,
    raw: Vec<String>,
}

const KNOWN: [&str; 3] = ["weights", "conflicts", "archetypes"];

/// "id|how common" (read_hobby: an empty weight is 10; anything after, an older file's "|man",
/// "|woman" or "|-", is read past)
fn parse_hobby(t: &str) -> Hobby {
    let f: Vec<&str> = t.splitn(3, '|').map(str::trim).collect();
    let weight = match f.get(1).copied().unwrap_or("") {
        "" => HOBBY_WEIGHT,
        w => w.parse::<i64>().unwrap_or(0).clamp(0, HOBBY_MAX_WEIGHT as i64) as u32,
    };
    // (a third field with trait=value:weight words; an older file's "man", "woman" or "-" has no =)
    let mods = f.get(2).filter(|m| m.contains('=')).map(|m| m.split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default();
    Hobby { id: f[0].to_string(), weight, mods }
}

fn hobby_line(h: &Hobby) -> String {
    if h.mods.is_empty() {
        format!("{}|{}", h.id, h.weight)
    } else {
        format!("{}|{}|{}", h.id, h.weight, h.mods)
    }
}

/// A hobby's trait=value:weight words as gm_people reads them (read_hobby: 8 at most, a word it can't read
/// skipped): (trait, value, weight)
fn hobby_mods(mods: &str) -> Vec<(usize, usize, i32)> {
    mods.split_whitespace()
        .filter_map(|w| {
            let (pair, n) = w.split_once(':')?;
            let (k, v) = pair.split_once('=')?;
            let t = trait_index(&k.to_ascii_lowercase())?;
            let v = value_index(Some(t), v, &[])?;
            Some((t, v, n.trim().parse::<i64>().unwrap_or(0).clamp(0, HOBBY_MAX_WEIGHT as i64) as i32))
        })
        .take(HOBBY_MODS)
        .collect()
}

/// The hobby ids the game reads from a file's text (its [hobbies], wherever it is), before the rest:
/// what a number in hobby=3 means.
fn file_hobby_ids(text: &str) -> Vec<String> {
    let mut list = None::<Vec<Hobby>>;
    let mut on = false;
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with(';') {
            continue;
        }
        // (a heading has no bar: "[bH]Vex|-|..." is a person in [people])
        if t.starts_with('[') && !t.contains('|') {
            on = t[1..].split(']').next().unwrap_or("").eq_ignore_ascii_case("hobbies");
            if on {
                list.get_or_insert_with(Vec::new);
            }
            continue;
        }
        if on {
            list.get_or_insert_with(Vec::new).push(parse_hobby(t));
        }
    }
    game_hobbies(list.as_deref()).into_iter().map(|h| h.id).collect()
}

fn arch_line(a: &Arch) -> String {
    let fixed: Vec<String> = a.fixed.iter().map(|p| format!("{}={}", p.key, p.value)).collect();
    format!("{}|{}|{}|{}|{}", a.name, a.weight, a.letter, if a.style.is_empty() { "-" } else { &a.style }, fixed.join(" "))
}

fn field(s: &str) -> String {
    s.trim().to_string()
}

pub fn parse(text: &str) -> Doc {
    let mut d = Doc { crlf: text.contains("\r\n"), ..Default::default() };
    let hob = file_hobby_ids(text);
    let mut cur: Option<Section> = None;
    let mut group = String::new();
    let mut blanks = 0;
    for line in text.lines() {
        let t = line.trim();
        // (gm_people read_people_file: a heading has no bar; "[bH]Vex|-|..." is a person in [people])
        if t.starts_with('[') && !t.contains('|') {
            if let Some(mut s) = cur.take() {
                s.gap = blanks;
                d.sections.push(s);
            }
            blanks = 0;
            let name = t[1..].split(']').next().unwrap_or("").to_string();
            if name == "hobbies" {
                d.people.hobbies.get_or_insert_with(Vec::new);
            }
            cur = Some(Section { name, ..Default::default() });
            group.clear();
            continue;
        }
        let Some(s) = cur.as_mut() else {
            d.head.push(line.to_string());
            continue;
        };
        let known = KNOWN.contains(&s.name.as_str()) || s.name == "people" || s.name == "hobbies" || s.name == "sex";
        if !known {
            s.raw.push(line.to_string());
            continue;
        }
        if t.is_empty() {
            blanks += 1;
            // (a blank line ends a heading's group: a kind after one has no heading)
            group.clear();
            continue;
        }
        let pending = std::mem::take(&mut blanks);
        if t.starts_with(';') {
            if s.name == "archetypes" {
                group = line.to_string();
            } else {
                s.notes.push(line.to_string());
            }
            continue;
        }
        // a blank line inside a section that isn't before a heading: nothing to keep
        let _ = pending;
        match s.name.as_str() {
            "weights" => {
                let (k, rest) = t.split_once('|').unwrap_or((t, ""));
                d.people.weights.push(Weight { key: field(k).to_ascii_lowercase(), weights: rest.split_whitespace().map(|w| w.parse::<i64>().unwrap_or(0).max(0) as u32).collect() });
            }
            "conflicts" => {
                let mut w = t.split_whitespace();
                if let (Some(a), Some(b)) = (w.next().and_then(|x| Pair::parse(x, &hob)), w.next().and_then(|x| Pair::parse(x, &hob))) {
                    d.people.conflicts.push(Conflict { a, b });
                }
            }
            "people" => d.people.fixed.extend(parse_fixed(t, &hob)),
            "sex" => {
                // (gm_people read_sex: a later line for a name replaces it; "name|-" takes it out)
                let (name, word) = t.rsplit_once('|').unwrap_or((t, ""));
                let name = name.trim();
                let bare = bare_name(name).to_ascii_lowercase();
                if !bare.is_empty() {
                    d.people.sexes.retain(|x| bare_name(&x.name).to_ascii_lowercase() != bare);
                    if let Some(sex) = sex_word(word) {
                        d.people.sexes.push(NameSex { name: name.to_string(), sex: sex.into() });
                    }
                }
            }
            "hobbies" => d.people.hobbies.get_or_insert_with(Vec::new).push(parse_hobby(t)),
            _ => {
                let f: Vec<&str> = t.splitn(5, '|').collect();
                let get = |i: usize| f.get(i).map(|s| field(s)).unwrap_or_default();
                let style = get(3);
                d.people.archetypes.push(Arch {
                    name: get(0),
                    weight: get(1).parse::<i64>().unwrap_or(0).max(0) as u32,
                    letter: get(2).chars().next().map(String::from).unwrap_or_default(),
                    style: if style.is_empty() { "-".into() } else { style },
                    fixed: get(4).split_whitespace().filter_map(|x| Pair::parse(x, &hob)).collect(),
                    group: group.clone(),
                });
            }
        }
    }
    if let Some(mut s) = cur.take() {
        s.gap = blanks;
        d.sections.push(s);
    }
    d
}

impl Doc {
    /// The file for `people`, keeping this file's header, section order and other sections.
    pub fn write(&self, people: &People) -> String {
        let mut out: Vec<String> = self.head.clone();
        let mut sections = self.sections.clone();
        for k in KNOWN {
            if !sections.iter().any(|s| s.name == k) {
                if let Some(last) = sections.last_mut() {
                    last.gap = last.gap.max(1);
                }
                sections.push(Section { name: k.into(), ..Default::default() });
            }
        }
        // (hobbies only once there's a list: a file without one keeps having none, and the game its
        // own 16; a new one goes after [weights])
        if people.hobbies.is_some() && !sections.iter().any(|s| s.name == "hobbies") {
            let at = sections.iter().position(|s| s.name == "weights").map(|i| i + 1).unwrap_or(sections.len());
            if at > 0 {
                sections[at - 1].gap = sections[at - 1].gap.max(1);
            }
            sections.insert(at, Section { name: "hobbies".into(), gap: if at < sections.len() { 1 } else { 0 }, ..Default::default() });
        }
        if people.hobbies.is_none() {
            sections.retain(|s| s.name != "hobbies");
        }
        // (named bots only when there are some: a file without them keeps having no [people])
        if !people.fixed.is_empty() && !sections.iter().any(|s| s.name == "people") {
            if let Some(last) = sections.last_mut() {
                last.gap = last.gap.max(1);
            }
            let notes = vec!["; Named bots: the same person in every game (Bot people > Named bots). name|kind|traits".to_string()];
            sections.push(Section { name: "people".into(), notes, ..Default::default() });
        }
        // (the same for [sex], a man or a woman chosen for a name: Bot people > Names)
        if !people.sexes.is_empty() && !sections.iter().any(|s| s.name == "sex") {
            if let Some(last) = sections.last_mut() {
                last.gap = last.gap.max(1);
            }
            let notes = vec!["; A man or a woman chosen for a name (Bot people > Names: Man or woman). name|man or name|woman".to_string()];
            sections.push(Section { name: "sex".into(), notes, ..Default::default() });
        }
        for s in &sections {
            out.push(format!("[{}]", s.name));
            out.extend(s.notes.iter().cloned());
            match s.name.as_str() {
                "weights" => out.extend(people.weights.iter().map(|w| format!("{}|{}", w.key, w.weights.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" ")))),
                "conflicts" => out.extend(people.conflicts.iter().map(|c| format!("{}={} {}={}", c.a.key, c.a.value, c.b.key, c.b.value))),
                "people" => out.extend(people.fixed.iter().map(fixed_line)),
                "sex" => out.extend(people.sexes.iter().filter_map(|x| sex_word(&x.sex).map(|w| format!("{}|{w}", crate::datafile::field(&x.name, "\""))))),
                "hobbies" => out.extend(people.hobbies.iter().flatten().map(hobby_line)),
                "archetypes" => {
                    let mut group: Option<&str> = None;
                    for (i, a) in people.archetypes.iter().enumerate() {
                        if group != Some(a.group.as_str()) {
                            if !a.group.is_empty() {
                                if i > 0 {
                                    out.push(String::new());
                                }
                                out.push(a.group.clone());
                            } else if i > 0 {
                                out.push(String::new());
                            }
                            group = Some(a.group.as_str());
                        }
                        out.push(arch_line(a));
                    }
                }
                _ => out.extend(s.raw.iter().cloned()),
            }
            out.extend(std::iter::repeat(String::new()).take(s.gap));
        }
        let nl = if self.crlf { "\r\n" } else { "\n" };
        out.join(nl) + nl
    }
}

// ---- checks -----------------------------------------------------------------------------

/// Something wrong with the people: `error` stops a save, otherwise it's a warning.
#[derive(Debug, Serialize, PartialEq)]
pub struct Problem {
    /// "arch:<index>", "weight:<trait>", "conflict:<index>", "names", or "" for the whole file
    #[serde(rename = "where")]
    pub at: String,
    pub text: String,
    pub error: bool,
    /// text's key and values when it was made with one (lp: a "Kind 3" label inside is a message
    /// too, label_key / label_args, which the page translates first)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_key: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_args: Option<Value>,
}

/// A kind's or a named bot's name in a problem, or "Kind 3" / "Named bot 2" (its own message)
/// for one without a name
struct Label {
    text: String,
    msg: Option<crate::i18n::Msg>,
}

impl Label {
    fn of(name: &str, unnamed: crate::i18n::Msg) -> Label {
        if name.is_empty() {
            Label { text: unnamed.en(), msg: Some(unnamed) }
        } else {
            Label { text: name.to_string(), msg: None }
        }
    }
}

/// A problem about a kind or a named bot: `m` with {{label}}, its key and values beside the text
fn lp(at: &str, m: crate::i18n::Msg, label: &Label, error: bool) -> Problem {
    let m = m.arg("label", &label.text);
    let j = m.error_json();
    let mut args = j["error_args"].clone();
    if let Some(lm) = &label.msg {
        let lj = lm.error_json();
        args["label_key"] = lj["error_key"].clone();
        args["label_args"] = lj["error_args"].clone();
    }
    Problem { at: at.into(), text: m.en(), error, text_key: Some(j["error_key"].clone()), text_args: Some(args) }
}

/// A reply with a status in it can be bigger than the middleware's annotate reads: `field`'s key
/// added here
pub(crate) fn keyed(mut v: Value, field: &str) -> Value {
    if let Some((k, a)) = v[field].as_str().and_then(crate::i18n::key_of) {
        v[format!("{field}_key")] = json!(k);
        v[format!("{field}_args")] = a;
    }
    v
}

/// The problems with their messages' keys (a status reply is too big for the middleware's annotate)
pub(crate) fn problems_json<T: Serialize>(list: T) -> Value {
    let mut v = json!(list);
    crate::i18n::annotate(&mut v);
    v
}

fn problem(at: impl Into<String>, text: impl Into<String>, error: bool) -> Problem {
    Problem { at: at.into(), text: text.into(), error, text_key: None, text_args: None }
}

/// A trait pair's problem; `label` (a kind's or a named bot's) in front when it's given
fn pair_problem(p: &Pair, hob: &[String], label: bool) -> Option<crate::i18n::Msg> {
    use crate::i18n::Msg;
    Some(if p.key != "hobby" && trait_index(&p.key).is_none() {
        let m = if label { Msg::new("tools.people.check.notTraitOf", "{{label}}: \"{{trait}}\" isn't a trait.") } else { Msg::new("tools.people.check.notTrait", "\"{{trait}}\" isn't a trait.") };
        m.arg("trait", &p.key)
    } else if p.index(hob).is_none() && p.key == "hobby" {
        let m = if label { Msg::new("tools.people.check.noHobbyOf", "{{label}}: there's no hobby called \"{{hobby}}\" (Hobbies).") } else { Msg::new("tools.people.check.noHobby", "there's no hobby called \"{{hobby}}\" (Hobbies).") };
        m.arg("hobby", &p.value)
    } else if p.index(hob).is_none() {
        let m = if label { Msg::new("tools.people.check.badValueOf", "{{label}}: \"{{value}}\" isn't a value for {{trait}}.") } else { Msg::new("tools.people.check.badValue", "\"{{value}}\" isn't a value for {{trait}}.") };
        m.arg("value", &p.value).arg("trait", &p.key)
    } else {
        return None;
    })
}

/// The [hobbies] list's problems ("hobby:<index>", or "hobbies" for the whole list)
fn check_hobbies(list: &[Hobby], out: &mut Vec<Problem>) {
    use crate::i18n::Msg;
    if list.len() > MAX_HOBBIES {
        out.push(problem("hobbies", Msg::new("tools.people.check.tooManyHobbies", "The game reads {{max}} hobbies at most; there are {{count}}.").arg("max", MAX_HOBBIES).arg("count", list.len()).en(), true));
    }
    if list.iter().filter(|h| h.weight > 0).count() < 2 {
        out.push(problem("hobbies", Msg::new("tools.people.check.twoHobbies", "Every bot has two hobbies, so at least two need \"how common\" above 0.").en(), true));
    }
    let mut seen = std::collections::HashSet::new();
    for (i, h) in list.iter().enumerate() {
        let at = format!("hobby:{i}");
        if h.id.is_empty() {
            out.push(problem(&at, Msg::new("tools.people.check.hobbyName", "Give the hobby a name.").en(), true));
        } else if !hobby_id_ok(&h.id) {
            out.push(problem(&at, Msg::new("tools.people.check.hobbyId", "{{id}}: the game knows a hobby by a short id: up to {{max}} small letters, digits and _, starting with a letter.").arg("id", &h.id).arg("max", HOBBY_ID_LEN).en(), true));
        } else if !seen.insert(h.id.clone()) {
            out.push(problem(&at, Msg::new("tools.people.check.hobbyTwice", "{{id}}: two hobbies have this id.").arg("id", &h.id).en(), true));
        }
        if h.weight > HOBBY_MAX_WEIGHT {
            out.push(problem(&at, Msg::new("tools.people.check.hobbyWeight", "{{id}}: \"how common\" goes up to {{max}}.").arg("id", &h.id).arg("max", HOBBY_MAX_WEIGHT).en(), true));
        }
    }
}

pub fn check(p: &People) -> Vec<Problem> {
    use crate::i18n::Msg;
    let mut out = Vec::new();
    if let Some(list) = &p.hobbies {
        check_hobbies(list, &mut out);
    }
    let hob = known_hobby_ids(p);
    if p.archetypes.is_empty() {
        out.push(problem("", Msg::new("tools.people.check.noKinds", "There are no kinds of people: every bot would be a plain player.").en(), true));
    }
    if p.archetypes.len() > MAX_ARCH {
        out.push(problem("", Msg::new("tools.people.check.tooManyKinds", "The game reads {{max}} kinds of people at most; there are {{count}}.").arg("max", MAX_ARCH).arg("count", p.archetypes.len()).en(), true));
    }
    if !p.archetypes.is_empty() && p.archetypes.iter().all(|a| a.weight == 0) {
        out.push(problem("", Msg::new("tools.people.check.allZero", "Every kind of person has \"how common\" at 0, so none would ever be picked.").en(), true));
    }
    let mut seen = std::collections::HashSet::new();
    for (i, a) in p.archetypes.iter().enumerate() {
        let at = format!("arch:{i}");
        let label = Label::of(&a.name, Msg::new("tools.people.check.kindN", "Kind {{n}}").arg("n", i + 1));
        if a.name.is_empty() {
            out.push(problem(&at, Msg::new("creatures.check.giveName", "Give it a name.").en(), true));
        } else if a.name.len() > 31 || !a.name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
            out.push(lp(&at, Msg::new("tools.people.check.kindNameChars", "{{label}}: a name is up to 31 letters, digits and _ (no spaces)."), &label, true));
        } else if !seen.insert(a.name.to_ascii_lowercase()) {
            out.push(lp(&at, Msg::new("tools.people.check.kindNameTwice", "{{label}}: another kind has this name. Bots remember their kind by name, so each needs its own."), &label, true));
        }
        if a.weight > 1000 {
            out.push(lp(&at, Msg::new("tools.people.check.kindWeightMax", "{{label}}: \"how common\" goes up to 1000."), &label, true));
        } else if a.weight == 0 {
            out.push(lp(&at, Msg::new("tools.people.check.kindWeightZero", "{{label}}: \"how common\" is 0, so it's never picked for a new bot."), &label, false));
        }
        if a.letter.chars().count() != 1 || !LETTERS.contains(a.letter.as_str()) {
            out.push(lp(&at, Msg::new("tools.people.check.kindLetter", "{{label}}: pick how it chats (its chat personality)."), &label, true));
        }
        if a.style != "-" && value_index(Some(T_STYLE), &a.style, &hob).is_none() {
            out.push(lp(&at, Msg::new("tools.people.check.kindStyle", "{{label}}: \"{{style}}\" isn't a play style.").arg("style", &a.style), &label, true));
        }
        let mut keys = std::collections::HashSet::new();
        for f in &a.fixed {
            if let Some(e) = pair_problem(f, &hob, true) {
                out.push(lp(&at, e, &label, true));
            } else if f.key == "style" {
                out.push(lp(&at, Msg::new("tools.people.check.styleField", "{{label}}: set the play style in its own field, not as a fixed trait."), &label, true));
            } else if !keys.insert(f.key.clone()) {
                out.push(lp(&at, Msg::new("tools.people.check.fixedTwice", "{{label}}: {{trait}} is fixed twice.").arg("trait", &f.key), &label, true));
            }
        }
        let line = arch_line(a);
        let fixed_len = line.splitn(5, '|').nth(4).map(str::len).unwrap_or(0);
        if line.len() > MAX_LINE || fixed_len > MAX_FIXED {
            out.push(lp(&at, Msg::new("tools.people.check.tooManyFixed", "{{label}}: too many fixed traits for the game to read. Take some out."), &label, true));
        }
        // fixed on both sides of a never-together pair: the game can't fix that
        for c in &p.conflicts {
            let has = |q: &Pair| a.fixed.iter().any(|f| f.key == q.key && f.index(&hob) == q.index(&hob) && f.index(&hob).is_some()) || (q.key == "style" && a.style == q.value);
            if has(&c.a) && has(&c.b) {
                out.push(lp(&at, Msg::new("tools.people.check.fixesConflict", "{{label}}: fixes {{a}}={{av}} and {{b}}={{bv}}, which never go together.").arg("a", &c.a.key).arg("av", &c.a.value).arg("b", &c.b.key).arg("bv", &c.b.value), &label, false));
            }
        }
    }
    for (t, (name, values)) in TRAITS.iter().enumerate() {
        let at = format!("weight:{name}");
        match p.weights.iter().find(|w| w.key == *name) {
            None => out.push(problem(&at, Msg::new("tools.people.check.noWeights", "{{trait}}: no weights, so every bot gets \"{{value}}\".").arg("trait", name).arg("value", values[0]).en(), false)),
            Some(w) => {
                // (region: a file from before 2.0.1 has the first 13 countries' weights; the ones after them are 0, never
                // rolled, as the game reads it)
                let short_ok = *name == "region" && w.weights.len() >= REGION_WEIGHTS_BEFORE && w.weights.len() < values.len();
                if w.weights.len() != values.len() && !short_ok {
                    out.push(problem(&at, Msg::new("tools.people.check.weightCount", "{{trait}}: needs {{need}} weights, one per value; it has {{have}}.").arg("trait", name).arg("need", values.len()).arg("have", w.weights.len()).en(), true));
                }
                if w.weights.iter().all(|&n| n == 0) {
                    out.push(problem(&at, Msg::new("tools.people.check.weightsZero", "{{trait}}: every weight is 0.").arg("trait", name).en(), true));
                }
                if w.weights.iter().any(|&n| n > 1000) {
                    out.push(problem(&at, Msg::new("tools.people.check.weightMax", "{{trait}}: a weight goes up to 1000.").arg("trait", name).en(), true));
                }
            }
        }
        let _ = t;
    }
    for w in &p.weights {
        if trait_index(&w.key).is_none() {
            out.push(problem(format!("weight:{}", w.key), Msg::new("tools.people.check.notTrait", "\"{{trait}}\" isn't a trait.").arg("trait", &w.key).en(), true));
        }
    }
    if p.conflicts.len() > MAX_CONFLICTS {
        out.push(problem("", Msg::new("tools.people.check.tooManyPairs", "The game reads {{max}} never-together pairs at most; there are {{count}}.").arg("max", MAX_CONFLICTS).arg("count", p.conflicts.len()).en(), true));
    }
    for (i, c) in p.conflicts.iter().enumerate() {
        let at = format!("conflict:{i}");
        for e in [pair_problem(&c.a, &hob, false), pair_problem(&c.b, &hob, false)].into_iter().flatten() {
            out.push(problem(&at, e.en(), true));
        }
        if c.a.key == c.b.key && c.a.key != "hobby" {
            out.push(problem(&at, Msg::new("tools.people.check.sameTrait", "{{trait}} can only have one value, so {{trait}}={{a}} and {{trait}}={{b}} are never together anyway.").arg("trait", &c.a.key).arg("a", &c.a.value).arg("b", &c.b.value).en(), false));
        }
    }
    if p.fixed.len() > MAX_PEOPLE {
        out.push(problem("", Msg::new("tools.people.check.tooManyNamed", "The game reads {{max}} named bots here at most; there are {{count}}.").arg("max", MAX_PEOPLE).arg("count", p.fixed.len()).en(), true));
    }
    let mut seen = std::collections::HashMap::new();
    for (i, f) in p.fixed.iter().enumerate() {
        let at = format!("fixed:{i}");
        let label = Label::of(&f.name, Msg::new("tools.people.check.namedBotN", "Named bot {{n}}").arg("n", i + 1));
        if f.name.trim().is_empty() {
            out.push(problem(&at, Msg::new("creatures.check.giveName", "Give it a name.").en(), true));
        } else if f.name.len() >= 32 || f.name.contains('"') || f.name.chars().any(char::is_control) {
            out.push(lp(&at, Msg::new("tools.people.check.botNameChars", "{{label}}: a name is under 32 characters, with no quotes."), &label, true));
        }
        if let Some(j) = seen.insert(bare_name(&f.name).to_ascii_lowercase(), i) {
            out.push(lp(&at, Msg::new("tools.people.check.botNamedTwice", "{{label}}: named twice (also line {{line}}); the game goes by the later one.").arg("line", j + 1), &label, false));
        }
        // (a kind or a word that would split the line, or add one: F7-03)
        if f.arch != "-" && !f.arch.is_empty() && (crate::datafile::word(&f.arch) != f.arch) {
            out.push(lp(&at, Msg::new("tools.people.check.botKindWord", "{{label}}: a kind of person's name is one word, with no spaces, bars, quotes, = or ;."), &label, true));
        } else if f.arch != "-" && !f.arch.is_empty() && !p.archetypes.iter().any(|a| a.name.eq_ignore_ascii_case(&f.arch)) {
            out.push(lp(&at, Msg::new("tools.people.check.botNoKind", "{{label}}: there's no kind of person called {{kind}}, so the game rolls one from the name.").arg("kind", &f.arch), &label, false));
        }
        if !f.sex.is_empty() && sex_word(&f.sex).is_none() {
            out.push(lp(&at, Msg::new("tools.people.check.botSex", "{{label}}: a man or a woman is \"man\", \"woman\", or nothing (automatic)."), &label, true));
        }
        if !f.micspam.is_empty() && !MICSPAM.contains(&f.micspam.as_str()) {
            out.push(lp(&at, Msg::new("tools.people.check.botMicspam", "{{label}}: Mic spam is By personality, Never, Music or Sound clips."), &label, true));
        }
        if !f.voice.is_empty() && !crate::botvoice::valid_id(&f.voice) {
            out.push(lp(&at, Msg::new("tools.people.check.botVoice", "{{label}}: a voice is one of the voice pack's, or Automatic."), &label, true));
        } else if !f.voice.is_empty() && sex_word(&f.sex).is_none() {
            out.push(lp(&at, Msg::new("tools.people.check.botVoiceSex", "{{label}}: pick Man or Woman before a voice (a voice is a man's or a woman's)."), &label, true));
        } else if let Some(v) = crate::botvoice::pack::list().into_iter().find(|v| v.id == f.voice) {
            if (v.sex == "f") != (sex_word(&f.sex) == Some("woman")) {
                out.push(lp(&at, if v.sex == "f" { Msg::new("tools.people.check.voiceWoman", "{{label}}: that voice is a woman's; pick one that fits, or Automatic.") } else { Msg::new("tools.people.check.voiceMan", "{{label}}: that voice is a man's; pick one that fits, or Automatic.") }, &label, true));
            }
        }
        if let Some(w) = f.other.iter().find(|w| w.is_empty() || other_word(w) != **w) {
            out.push(lp(&at, Msg::new("tools.people.check.botWord", "{{label}}: {{word}} can't go on the line (each word is one word, with no bars, quotes or ;).").arg("word", format!("{w:?}")), &label, true));
        }
        for t in &f.traits {
            if let Some(e) = pair_problem(t, &hob, true) {
                out.push(lp(&at, e, &label, true));
            }
        }
        if fixed_line(f).len() > MAX_LINE {
            out.push(lp(&at, Msg::new("tools.people.check.botLine", "{{label}}: too much on one line for the game to read. Take some traits out."), &label, true));
        }
    }
    if p.sexes.len() > MAX_SEXES {
        out.push(problem("names", Msg::new("tools.people.check.tooManySexes", "The game reads {{max}} names with a man or a woman chosen at most; there are {{count}}.").arg("max", MAX_SEXES).arg("count", p.sexes.len()).en(), true));
    }
    for x in &p.sexes {
        if bare_name(&x.name).trim().is_empty() || x.name.len() >= 32 || x.name.contains('"') || x.name.chars().any(char::is_control) {
            out.push(problem("names", Msg::new("tools.people.check.sexNameChars", "{{name}}: a name with a man or a woman chosen is under 32 characters, with no quotes.").arg("name", format!("{:?}", x.name)).en(), true));
        } else if sex_word(&x.sex).is_none() {
            out.push(problem("names", Msg::new("tools.people.check.sexWord", "{{name}}: a man or a woman is \"man\" or \"woman\".").arg("name", &x.name).en(), true));
        }
    }
    out
}

/// How many [sex] lines gm_people reads (MAX_SEX)
pub const MAX_SEXES: usize = 512;

// ---- regular names ----------------------------------------------------------------------

/// A name gm_pubserver hands out (load_names): no quote, not a comment, under 32 characters,
/// no year in it.
pub fn name_problem(n: &str) -> Option<crate::i18n::Msg> {
    use crate::i18n::Msg;
    let m = if n.trim().is_empty() {
        Msg::new("tools.people.nameEmpty", "The name {{name}} is empty.")
    } else if n.trim() != n {
        Msg::new("tools.people.nameSpace", "The name {{name}} starts or ends with a space.")
    } else if n.contains('"') {
        Msg::new("tools.people.nameQuote", "The name {{name}} has a quote in it (the game couldn't kick that bot).")
    } else if n.starts_with(';') || n.starts_with('#') {
        Msg::new("tools.people.nameNote", "The name {{name}} starts with ; or # (read as a note).")
    } else if n.len() >= 32 {
        Msg::new("tools.people.nameLong", "The name {{name}} is 32 characters or more.")
    } else if n.chars().any(|c| c.is_control()) {
        Msg::new("tools.people.nameControl", "The name {{name}} has a control character in it.")
    } else if has_year(n) {
        Msg::new("tools.people.nameYear", "The name {{name}} has a year in it (1950 to 2039), which the game skips.")
    } else {
        return None;
    };
    Some(m.arg("name", format!("{:?}", n)))
}

fn has_year(n: &str) -> bool {
    let b = n.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() && (i == 0 || !b[i - 1].is_ascii_digit()) {
            let mut j = i;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            if j - i == 4 {
                let v: u32 = n[i..j].parse().unwrap_or(0);
                if (1950..=2039).contains(&v) {
                    return true;
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    false
}

/// The names in regular_names.ini, in order.
pub fn names(text: &str) -> Vec<String> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(';') && !l.starts_with('#')).map(String::from).collect()
}

/// Changes to the names: renamed in place, removed, added at the end.
#[derive(Debug, Deserialize, Default, Clone)]
#[serde(default)]
pub struct NameEdits {
    pub renamed: Vec<(String, String)>,
    pub removed: Vec<String>,
    pub added: Vec<String>,
}

impl NameEdits {
    fn is_empty(&self) -> bool {
        self.renamed.is_empty() && self.removed.is_empty() && self.added.is_empty()
    }
}

/// regular_names.ini with the edits made; its comments and order stay.
pub fn edit_names(text: &str, e: &NameEdits) -> Result<String, String> {
    for n in e.renamed.iter().map(|(_, n)| n).chain(e.added.iter()) {
        if let Some(why) = name_problem(n) {
            return Err(why.en());
        }
    }
    let crlf = text.contains("\r\n");
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let mut existing: std::collections::HashSet<String> = names(text).into_iter().collect();
    for (old, new) in &e.renamed {
        let Some(l) = lines.iter_mut().find(|l| l.trim() == old) else { return Err(crate::i18n::Msg::new("tools.people.renameGone", "{{name}} isn't in the list any more.").arg("name", old).en()) };
        if old != new && existing.contains(new) {
            return Err(crate::i18n::Msg::new("tools.people.renameTaken", "{{name}} is already in the list.").arg("name", new).en());
        }
        *l = new.clone();
        existing.remove(old);
        existing.insert(new.clone());
    }
    for r in &e.removed {
        if let Some(i) = lines.iter().position(|l| l.trim() == r) {
            lines.remove(i);
            existing.remove(r);
        }
    }
    for a in &e.added {
        if existing.insert(a.clone()) {
            lines.push(a.clone());
        }
    }
    let nl = if crlf { "\r\n" } else { "\n" };
    Ok(lines.join(nl) + nl)
}

/// regulars.ini: `profile = name`, the names given out for good.
pub fn regulars(text: &str) -> Vec<(String, String)> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with(';'))
        .filter_map(|l| l.split_once('=').map(|(p, n)| (p.trim().to_string(), n.trim().to_string())))
        .filter(|(p, n)| !p.is_empty() && !n.is_empty())
        .collect()
}

/// regulars.ini without the given profiles (they get a fresh name next time).
pub fn forget_regulars(text: &str, profiles: &[String]) -> String {
    let crlf = text.contains("\r\n");
    let keep: Vec<&str> = text.lines().filter(|l| !l.split_once('=').is_some_and(|(p, _)| profiles.iter().any(|f| f == p.trim()))).collect();
    if keep.is_empty() {
        return String::new();
    }
    let nl = if crlf { "\r\n" } else { "\n" };
    keep.join(nl) + nl
}

// ---- who a name is (gm_people's working out) ---------------------------------------------

/// A name without its clan tag (ls_bare_name).
pub fn bare_name(name: &str) -> String {
    const OPENS: &[u8] = b"[({<|";
    const CLOSES: &[u8] = b"])}>|";
    let s = name.as_bytes();
    let (mut a, mut b) = (0usize, s.len());
    for _ in 0..2 {
        while a < b && s[a] == b' ' {
            a += 1;
        }
        if let Some(o) = (a < b).then(|| OPENS.iter().position(|&c| c == s[a])).flatten() {
            if let Some(k) = (a + 1..b).find(|&k| s[k] == CLOSES[o]) {
                a = k + 1;
            }
        } else if b - a > 4 && s[a] == b'-' && s[a + 1] == b'=' {
            if let Some(k) = (a + 2..b.saturating_sub(1)).find(|&k| s[k] == b'=' && s[k + 1] == b'-') {
                a = k + 2;
            }
        }
        while b > a && s[b - 1] == b' ' {
            b -= 1;
        }
        if let Some(c) = (b > a).then(|| CLOSES.iter().position(|&c| c == s[b - 1])).flatten() {
            if let Some(k) = (a..b - 1).rev().find(|&k| s[k] == OPENS[c]) {
                b = k;
            }
        }
    }
    if b <= a {
        a = 0;
        b = s.len();
    }
    let m = (b - a).min(31);
    String::from_utf8_lossy(&s[a..a + m]).trim().to_string()
}

fn name_seed(name: &str) -> i32 {
    let mut h: i32 = 2166136261u32 as i32;
    // (Pawn cells from a C string: bytes over 127 come in negative)
    for &c in name.as_bytes() {
        h = (h ^ (c as i8 as i32)).wrapping_mul(16777619);
    }
    h & 0x7FFF_FFFF
}

fn next_rand(rnd: &mut i32) -> i32 {
    *rnd = rnd.wrapping_mul(1103515245).wrapping_add(12345) & 0x7FFF_FFFF;
    *rnd >> 8
}

/// gm_people's hobby tables (hobby_tables): the list, each one's place among the built-in 16, the
/// built-in ones' places in the list, and the usual "how common".
pub struct HobbyTable {
    pub hobbies: Vec<Hobby>,
    builtin: Vec<i32>,
    of: [i32; 16],
    base: i32,
    /// each one's id as a number (name_seed: its extra draw's tickets)
    idh: Vec<i32>,
    /// each one's weights for some people (hobby_mods), and who is being worked out (gm_people g_HobbyCtx;
    /// None: the plain weights)
    mods: Vec<Vec<(usize, usize, i32)>>,
    ctx: std::cell::Cell<Option<[usize; 10]>>,
}

/// hobby_hash: 16 bits from the name for one purpose (two steps of its random sequence)
fn hobby_hash(seed: i32, salt: i32) -> i32 {
    let mut r = seed ^ salt;
    next_rand(&mut r);
    next_rand(&mut r) & 0xFFFF
}

/// hobby_mix / hobby_ticket: a number for one ticket of a hobby's extra draw, from the name (seed), the
/// draw (slot), the hobby's id (idh: name_seed of it) and which of its tickets (j); 31 bits
fn hobby_mix(x: u32) -> u32 {
    let x = (x ^ (x >> 16)).wrapping_mul(0x045D_9F3B);
    let x = (x ^ (x >> 16)).wrapping_mul(0x045D_9F3B);
    x ^ (x >> 16)
}

/// gm_people's HOBBY_KEEP_ID: the tickets for keeping the bot's own hobby ("KEEP")
const HOBBY_KEEP_ID: i32 = 1262830928;

fn hobby_ticket(seed: i32, slot: i32, idh: i32, j: i32) -> i32 {
    let x = hobby_mix((seed ^ idh) as u32 ^ ((slot + 1) as u32).wrapping_mul(0x27D4_EB2F));
    (hobby_mix(x ^ (j as u32).wrapping_mul(0x9E37_79B1)) & 0x7FFF_FFFF) as i32
}

impl HobbyTable {
    pub fn new(hobbies: Vec<Hobby>) -> HobbyTable {
        let idh = hobbies.iter().map(|h| name_seed(&h.id)).collect();
        let mods = hobbies.iter().map(|h| hobby_mods(&h.mods)).collect();
        let mut t = HobbyTable { builtin: vec![-1; hobbies.len()], of: [-1; 16], base: 0, idh, mods, ctx: Default::default(), hobbies };
        for (i, h) in t.hobbies.iter().enumerate() {
            if let Some(b) = HOBBIES.iter().position(|x| *x == h.id) {
                t.builtin[i] = b as i32;
                t.of[b] = i as i32;
            }
        }
        // (the weight most of the built-in ones have; a tie: the smaller)
        let mut best = 0;
        for (i, h) in t.hobbies.iter().enumerate() {
            let w = h.weight as i32;
            if t.builtin[i] < 0 || w <= 0 {
                continue;
            }
            let n = t.hobbies.iter().enumerate().filter(|(j, x)| t.builtin[*j] >= 0 && x.weight as i32 == w).count();
            if n > best || (n == best && w < t.base) {
                best = n;
                t.base = w;
            }
        }
        t
    }
    /// hobby_w: how common for the one being worked out (the last of its own weights that fits them)
    fn w(&self, i: usize) -> i32 {
        let mut w = self.hobbies[i].weight as i32;
        if let Some(c) = self.ctx.get() {
            for &(t, v, n) in &self.mods[i] {
                if c[t] == v {
                    w = n;
                }
            }
        }
        w
    }
    /// Whether any hobby has its own weights for some people (gm_people g_HobbyAnyMods)
    pub fn any_mods(&self) -> bool {
        self.mods.iter().any(|m| !m.is_empty())
    }
    fn extra_of(&self, i: usize) -> i32 {
        if self.builtin[i] < 0 { self.w(i) } else { (self.w(i) - self.base).max(0) }
    }
    /// hobby_from: a hobby from a draw made in the built-in 16's places
    fn from(&self, seed: i32, anchor: i32, slot: i32) -> usize {
        let n = self.hobbies.len();
        let total: i32 = (0..n).map(|i| self.w(i)).sum();
        let extra: i32 = (0..n).map(|i| self.extra_of(i)).sum();
        if total <= 0 {
            return 0;
        }
        if extra > 0 {
            // (one draw of tickets: the bot's own hobby holds as many as all the rest of the weight, each extra
            // hobby as many as its extra weight; the lowest wins, so an edit only moves draws to or from the hobby
            // it changed)
            let mut low = (0..total - extra).map(|j| hobby_ticket(seed, slot, HOBBY_KEEP_ID, j)).min().unwrap_or(i32::MAX);
            let mut best = None;
            for i in 0..n {
                for j in 0..self.extra_of(i) {
                    let t = hobby_ticket(seed, slot, self.idh[i], j);
                    if t < low {
                        low = t;
                        best = Some(i);
                    }
                }
            }
            if let Some(i) = best {
                return i;
            }
        }
        let h = if (0..16).contains(&anchor) { self.of[anchor as usize] } else { -1 };
        if h >= 0 && self.w(h as usize) > 0 {
            let keep = self.w(h as usize).min(self.base);
            if keep >= self.base || hobby_hash(seed, 0x0D3F4A53 + slot) * self.base < keep * 65536 {
                return h as usize;
            }
        }
        let sum: i32 = (0..n).filter(|&i| self.builtin[i] >= 0).map(|i| self.w(i).min(self.base)).sum();
        if sum <= 0 {
            return self.pick(hobby_hash(seed, 0x1E405B64 + slot), None);
        }
        let mut r = hobby_hash(seed, 0x2F516C75 + slot) * sum / 65536;
        for i in 0..n {
            if self.builtin[i] < 0 {
                continue;
            }
            let w = self.w(i).min(self.base);
            if r < w {
                return i;
            }
            r -= w;
        }
        0
    }
    /// hobby_pick: by how common each is, never `skip`
    fn pick(&self, h: i32, skip: Option<usize>) -> usize {
        let n = self.hobbies.len();
        let total: i32 = (0..n).filter(|i| Some(*i) != skip).map(|i| self.w(i)).sum();
        if total <= 0 {
            return skip.map(|s| self.step(s)).unwrap_or(0);
        }
        let mut r = h * total / 65536;
        for i in 0..n {
            if Some(i) == skip {
                continue;
            }
            if r < self.w(i) {
                return i;
            }
            r -= self.w(i);
        }
        0
    }
    /// hobby_other: a second one that isn't the first
    fn other(&self, seed: i32, first: usize) -> usize {
        self.pick(hobby_hash(seed, 0x40627D86), Some(first))
    }
    /// hobby_step: the next one in the list someone can be into
    fn step(&self, mut h: usize) -> usize {
        let n = self.hobbies.len();
        for _ in 0..n {
            h = (h + 1) % n;
            if self.w(h) > 0 {
                return h;
            }
        }
        h
    }
}

/// The model in gm_people's numbers: archetypes' fixed traits (-1 rolled) and the weights.
struct Rules {
    weight: Vec<i32>,
    total: i32,
    fixed: Vec<[i32; 10]>,
    hobby: Vec<i32>,
    weights: Vec<Vec<i32>>,
    conflicts: Vec<(usize, usize, usize, usize)>,
    hobbies: HobbyTable,
}

const HOBBY_T: usize = 10;

impl Rules {
    fn new(p: &People) -> Rules {
        let take = p.archetypes.len().min(MAX_ARCH);
        let table = HobbyTable::new(known_hobbies(p.hobbies.as_deref()));
        let hob: Vec<String> = table.hobbies.iter().map(|h| h.id.clone()).collect();
        let mut r = Rules { weight: Vec::new(), total: 0, fixed: Vec::new(), hobby: Vec::new(), weights: vec![Vec::new(); 10], conflicts: Vec::new(), hobbies: table };
        for a in &p.archetypes[..take] {
            let mut fx = [-1i32; 10];
            let mut hobby = -1;
            if a.style != "-" {
                fx[T_STYLE] = value_index(Some(T_STYLE), &a.style, &hob).map(|v| v as i32).unwrap_or(-1);
            }
            for f in &a.fixed {
                match f.index(&hob) {
                    Some((None, v)) => hobby = v as i32,
                    Some((Some(t), v)) => fx[t] = v as i32,
                    None => {}
                }
            }
            r.weight.push(a.weight.min(i32::MAX as u32) as i32);
            r.total += a.weight as i32;
            r.fixed.push(fx);
            r.hobby.push(hobby);
        }
        for w in &p.weights {
            if let Some(t) = trait_index(&w.key) {
                r.weights[t] = w.weights.iter().take(TRAITS[t].1.len()).map(|&n| n as i32).collect();
            }
        }
        for c in p.conflicts.iter().take(MAX_CONFLICTS) {
            if let (Some((ta, va)), Some((tb, vb))) = (c.a.index(&hob), c.b.index(&hob)) {
                r.conflicts.push((ta.unwrap_or(HOBBY_T), va, tb.unwrap_or(HOBBY_T), vb));
            }
        }
        r
    }

    fn roll_arch(&self, rnd: &mut i32) -> usize {
        let mut r = next_rand(rnd) % self.total.max(1);
        let n = self.weight.len();
        let mut a = 0;
        while a + 1 < n {
            if r < self.weight[a] {
                break;
            }
            r -= self.weight[a];
            a += 1;
        }
        a
    }

    fn roll(&self, t: usize, rnd: &mut i32) -> usize {
        let w = &self.weights[t];
        let total: i32 = w.iter().sum();
        if w.is_empty() || total <= 0 {
            return 0;
        }
        let mut r = next_rand(rnd) % total;
        for (i, &x) in w.iter().enumerate() {
            if r < x {
                return i;
            }
            r -= x;
        }
        w.len() - 1
    }
}

/// Who a name is in a plain lobby: (archetype index, traits, hobbies: places in known_hobbies), with
/// the game's usual share of women (10%) and no [names] hints.
pub fn who(p: &People, name: &str) -> Option<(usize, [usize; 10], [usize; 2])> {
    who_is(p, &[], 10, name).map(|(a, t, h, _)| (a, t, h))
}

/// A word of the name that people.ini's [names] knows (gm_people name_hint): Some(woman)
fn name_hint(hints: &[(String, bool)], bare: &str) -> Option<bool> {
    bare.split(|c: char| !c.is_ascii_lowercase()).filter(|w| !w.is_empty()).find_map(|w| hints.iter().find(|(h, _)| h == w).map(|(_, woman)| *woman))
}

/// gm_people's decide_woman: a name that says so ([names]), else the name's own number against the
/// share of women. Hobbies have no say, and are rolled without regard to it.
fn decide_woman(hints: &[(String, bool)], pct: i32, name: &str) -> bool {
    let bare = bare_name(name).to_ascii_lowercase();
    if let Some(w) = name_hint(hints, &bare) {
        return w && pct > 0;
    }
    (name_seed(&bare) ^ 0x6A09E667) % 100 < pct
}

/// The [sex] line for a name (gm_people sex_index: the bare name, any case): "man" or "woman"
pub fn chosen_sex<'a>(p: &'a People, name: &str) -> Option<&'a str> {
    let bare = bare_name(name);
    p.sexes.iter().rev().find(|x| bare_name(&x.name).eq_ignore_ascii_case(&bare)).and_then(|x| sex_word(&x.sex))
}

/// Who a name is in a plain lobby and whether it's a woman (gm_people person): (archetype index,
/// traits, hobbies: places in known_hobbies, woman). `hints`: people.ini's [names] (name_hints);
/// `pct`: the share of women (gm_women, percent).
pub fn who_is(p: &People, hints: &[(String, bool)], pct: u32, name: &str) -> Option<(usize, [usize; 10], [usize; 2], bool)> {
    let pct = pct.min(100) as i32;
    let r = Rules::new(p);
    if r.weight.is_empty() {
        return None;
    }
    let mut bare = bare_name(name);
    // (a second bot with the same name, "(1)Dave", is someone else: "Dave#2")
    let nb = name.as_bytes();
    if nb.len() > 1 && nb[0] == b'(' && nb[1].is_ascii_digit() {
        let n: u32 = name[1..].chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0);
        bare = format!("{bare}#{}", n + 1);
    }
    let seed = name_seed(&bare);
    let mut rnd = seed;
    // someone named in [people] (the last line for the name wins, as in the game)
    let fix = p.fixed.iter().rev().find(|f| bare_name(&f.name).eq_ignore_ascii_case(&bare));
    let fix_arch = fix.and_then(|f| p.archetypes.iter().take(MAX_ARCH).position(|a| a.name.eq_ignore_ascii_case(&f.arch)));
    let rolled = r.roll_arch(&mut rnd);
    let a = fix_arch.unwrap_or(rolled);
    let mut rnd = seed ^ 0x2545F491;
    let mut traits = [0usize; 10];
    for t in 0..10 {
        traits[t] = if r.fixed[a][t] >= 0 { r.fixed[a][t] as usize } else { r.roll(t, &mut rnd) };
    }
    // hobbies: the draws made before 2.0 in the built-in 16's places, then the list's hobbies
    let ht = &r.hobbies;
    let arch_hobby = r.hobby[a];
    let old0 = if arch_hobby >= 0 { ht.builtin[arch_hobby as usize] } else { next_rand(&mut rnd) % 16 };
    let mut old1 = next_rand(&mut rnd) % 16;
    if old1 == old0 {
        old1 = (old1 + 1 + next_rand(&mut rnd) % 15) % 16;
    }
    let mut hob = [0i32; 2];
    hob[0] = if arch_hobby >= 0 { arch_hobby } else { ht.from(seed, old0, 0) as i32 };
    hob[1] = ht.from(seed, old1, 1) as i32;
    if hob[1] == hob[0] {
        hob[1] = ht.other(seed, hob[0] as usize) as i32;
    }
    // conflicts: roll again whichever side the archetype didn't fix
    for tries in 0..12 {
        let has = |traits: &[usize; 10], hob: &[i32; 2], t: usize, v: usize| if t == HOBBY_T { hob[0] == v as i32 || hob[1] == v as i32 } else { traits[t] == v };
        let Some(&(ta, _, tb, _)) = r.conflicts.iter().find(|&&(ta, va, tb, vb)| has(&traits, &hob, ta, va) && has(&traits, &hob, tb, vb)) else { break };
        let mut t = tb;
        if t == HOBBY_T || r.fixed[a][t] >= 0 {
            t = ta;
            if t == HOBBY_T || r.fixed[a][t] >= 0 {
                let h = if (tries & 1) == 1 && r.hobby[a] < 0 { 0 } else { 1 };
                hob[h] = ht.step(hob[h] as usize) as i32;
                if hob[h] == hob[1 - h] {
                    hob[h] = ht.step(hob[h] as usize) as i32;
                }
                continue;
            }
        }
        traits[t] = r.roll(t, &mut rnd);
    }
    // a man or a woman: the name and the share only (the hobbies have no say, nor the other way round)
    let ids: Vec<String> = ht.hobbies.iter().map(|h| h.id.clone()).collect();
    let woman = match fix.and_then(|f| sex_word(&f.sex)) {
        Some(w) => w == "woman",
        None => chosen_sex(p, name).map(|w| w == "woman").unwrap_or_else(|| decide_woman(hints, pct, name)),
    };
    // a clan tag: in a clan, most of the time; no tag: not a clan player
    if r.fixed[a][7] < 0 {
        // (the bare name as the plugin has it here, "#2" and all: "(1)Dave" counts as tagged there too)
        let tagged = name != bare && {
            let pos = name.find(bare.as_str());
            name.char_indices().any(|(i, c)| c.is_ascii_alphabetic() && !pos.is_some_and(|p| i >= p && i < p + bare.len()))
        };
        if tagged && (seed / 17) % 100 < 75 {
            traits[7] = 3;
        } else if !tagged && traits[7] == 3 {
            traits[7] = 0;
        }
    }
    if let Some(f) = fix {
        // (gm_people's align_skill: known by their aim; a skill= of their own still wins)
        if let Some(aim) = f.aim {
            traits[6] = if aim < 50 { 0 } else if aim < 65 { 1 } else if aim < 78 { 2 } else { 3 };
        }
        for t in &f.traits {
            if let Some((Some(i), v)) = t.index(&ids) {
                traits[i] = v;
            }
        }
    }
    // (gm_people hobbies_for: hobbies with their own weights for some people, the same draws again for who
    // they turned out to be; a pair that never goes together moves a hobby)
    if ht.any_mods() {
        ht.ctx.set(Some(traits));
        hob[0] = if arch_hobby >= 0 { arch_hobby } else { ht.from(seed, old0, 0) as i32 };
        hob[1] = ht.from(seed, old1, 1) as i32;
        if hob[1] == hob[0] {
            hob[1] = ht.other(seed, hob[0] as usize) as i32;
        }
        for _ in 0..12 {
            let has = |t: usize, v: usize| if t == HOBBY_T { hob[0] == v as i32 || hob[1] == v as i32 } else { traits[t] == v };
            let Some(&(ta, va, tb, vb)) = r.conflicts.iter().find(|&&(ta, va, tb, vb)| has(ta, va) && has(tb, vb)) else { break };
            if ta != HOBBY_T && tb != HOBBY_T {
                break;
            }
            let hv = if ta == HOBBY_T { va } else { vb } as i32;
            let h = if hob[0] == hv && arch_hobby < 0 { 0 } else { 1 };
            hob[h] = ht.step(hob[h] as usize) as i32;
            if hob[h] == hob[1 - h] {
                hob[h] = ht.step(hob[h] as usize) as i32;
            }
        }
        ht.ctx.set(None);
    }
    if let Some(f) = fix {
        let mut hobbies = 0;
        for t in &f.traits {
            if let Some((None, v)) = t.index(&ids) {
                if hobbies < 2 {
                    hob[hobbies] = v as i32;
                    hobbies += 1;
                }
            }
        }
        if hob[0] == hob[1] && hobbies < 2 {
            hob[1] = ht.step(hob[1] as usize) as i32;
        }
    }
    Some((a, traits, [hob[0] as usize, hob[1] as usize], woman))
}

/// people.ini's [names] (gm_people read_hints): (word, woman) for names that say who someone is.
pub fn name_hints(d: &Doc) -> Vec<(String, bool)> {
    let mut out = vec![];
    for s in d.sections.iter().filter(|s| s.name == "names") {
        for l in s.raw.iter().map(|l| l.trim()).filter(|l| !l.is_empty() && !l.starts_with(';')) {
            let (kind, rest) = l.split_once('|').unwrap_or((l, ""));
            let woman = kind.trim().eq_ignore_ascii_case("woman");
            if !woman && !kind.trim().eq_ignore_ascii_case("man") {
                continue;
            }
            for w in rest.split(' ').map(str::trim).filter(|w| !w.is_empty()) {
                // (gm_people keeps 11 letters of a word)
                out.push((w.to_ascii_lowercase().chars().take(11).collect(), woman));
            }
        }
    }
    out
}

/// gm_humanbots' name_hash: the bare name, h = h * 131 + c (24 bits).
fn hb_name_hash(name: &str) -> i32 {
    let mut h: i32 = 33;
    for &c in bare_name(name).as_bytes() {
        h = (h.wrapping_mul(131).wrapping_add(c as i8 as i32)) & 0xFF_FFFF;
    }
    h
}

/// The cheats this bot uses as a hacker (gm_humanbots' kit_level and make_kit, every cheat
/// allowed, gm_hack_level Mixed): its level (0 closet, 1 mixed, 2 rage) and the cheats.
pub fn hacker_kit(name: &str, traits: &[usize; 10]) -> (usize, Vec<&'static str>) {
    let h = hb_name_hash(name);
    let mut score = h % 5 - 2;
    let (ego, temper, humor, style) = (traits[1], traits[2], traits[4], traits[9]);
    if ego == 2 {
        score += 2;
    }
    if ego == 0 {
        score -= 1;
    }
    if humor == 3 {
        score += 2;
    } else if humor == 2 {
        score += 1;
    }
    if temper == 2 {
        score += 1;
    }
    if matches!(style, 2..=4) {
        score -= 2;
    }
    if style == 0 || style == 10 {
        score += 1;
    }
    let lvl = if score >= 2 { 2 } else if score <= -2 { 0 } else { 1 };
    const CHEATS: [&str; 10] = ["wallhack", "aimbot", "triggerbot", "spinbot", "no recoil", "no flash", "wallbangs", "bhop", "no spread", "backtrack"];
    const PCT: [[i32; 3]; 10] = [[100, 100, 100], [60, 100, 100], [90, 80, 90], [0, 35, 90], [50, 85, 100], [30, 70, 100], [20, 60, 95], [20, 60, 90], [0, 50, 100], [0, 0, 40]];
    let mut r = h;
    let mut kit = vec![];
    for (i, c) in CHEATS.iter().enumerate() {
        r = r.wrapping_mul(1103515245).wrapping_add(12345) & 0x7FFF_FFFF;
        if (r / 7) % 100 < PCT[i][lvl] && kit.len() < 11 {
            kit.push(*c);
        }
    }
    (lvl, kit)
}

fn who_json(p: &People, name: &str) -> Value {
    match who(p, name) {
        None => json!({"name": name}),
        Some((a, t, h)) => {
            let mut traits = serde_json::Map::new();
            for (i, (k, vals)) in TRAITS.iter().enumerate() {
                traits.insert(k.to_string(), json!(vals[t[i]]));
            }
            let (lvl, kit) = hacker_kit(name, &t);
            let level = ["closet", "mixed", "rage"][lvl];
            let hacker = json!({"level": level, "cheats": kit});
            let bare = bare_name(name);
            let named = p.fixed.iter().any(|f| bare_name(&f.name).eq_ignore_ascii_case(&bare));
            let ids = known_hobby_ids(p);
            let id = |i: usize| ids.get(i).cloned().unwrap_or_default();
            json!({"name": name, "arch": p.archetypes[a].name, "archIndex": a, "traits": traits, "hobbies": [id(h[0]), id(h[1])], "hacker": hacker, "named": named})
        }
    }
}

// ---- files ------------------------------------------------------------------------------

/// Where the game keeps the files.
#[derive(Clone)]
pub struct Files {
    pub cfg: PathBuf,
    pub data: PathBuf,
    pub app: PathBuf,
    pub label: String,
}

impl Files {
    fn people(&self) -> PathBuf {
        self.cfg.join("people.ini")
    }
    /// the people.ini an update put beside the person's own (setup core.rs configs)
    fn people_new(&self) -> PathBuf {
        self.cfg.join("people.ini.new")
    }
    fn names(&self) -> PathBuf {
        self.cfg.join("regular_names.ini")
    }
    fn regulars(&self) -> PathBuf {
        self.data.join("regulars.ini")
    }
}

fn read_text(p: &Path) -> Result<Option<String>, String> {
    match std::fs::metadata(p) {
        Err(_) => Ok(None),
        Ok(m) if m.len() > MAX_FILE => Err(crate::i18n::Msg::new("tools.people.fileTooBig", "{{file}} is too big to be a settings file.").arg("file", p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).en()),
        Ok(_) => crate::sys::read_latin1(p).map(Some).map_err(|e| crate::i18n::Msg::new("tools.creatures.couldntRead", "Couldn't read {{path}}: {{reason}}").arg("path", &p.display()).arg("reason", &e).en()),
    }
}

fn backup_dir(app: &Path) -> PathBuf {
    app.join("people").join("backups")
}

fn backups(app: &Path, file: &str) -> Vec<PathBuf> {
    let prefix = format!("{file}-");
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

/// Writes a file whole, the old one kept in the app's folder first (when `backup`). Returns the copy
/// kept, if one was.
fn put(app: &Path, path: &Path, text: &str, backup: bool) -> Result<Option<PathBuf>, String> {
    let file = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    crate::safety::before("Bot people", &if backup { format!("Saved {file}") } else { format!("Put back the previous {file}") }, path);
    let mut kept = None;
    if backup && path.is_file() {
        let b = backup_dir(app);
        std::fs::create_dir_all(&b).map_err(|e| crate::i18n::Msg::new("tools.people.couldntKeepCopyWhy", "Couldn't keep a copy of {{file}}: {{reason}}").arg("file", &file).arg("reason", &e).en())?;
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let mut at = b.join(format!("{file}-{ms:015}"));
        let mut n = 1;
        while at.exists() {
            at = b.join(format!("{file}-{ms:015}-{n}"));
            n += 1;
        }
        std::fs::copy(path, &at).map_err(|e| crate::i18n::Msg::new("tools.people.couldntKeepCopyWhy", "Couldn't keep a copy of {{file}}: {{reason}}").arg("file", &file).arg("reason", &e).en())?;
        for old in backups(app, &file).into_iter().skip(KEEP) {
            let _ = std::fs::remove_file(old);
        }
        // (what a save changed in the bot chat files goes with its people.ini copy: SaveUndo)
        let kept_names: Vec<String> = backups(app, &file).iter().filter_map(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).collect();
        for m in std::fs::read_dir(&b).into_iter().flatten().flatten() {
            let n = m.file_name().to_string_lossy().into_owned();
            if let Some(of) = n.strip_prefix("save-").and_then(|x| x.strip_suffix(".json")) {
                if of.starts_with(&format!("{file}-")) && !kept_names.iter().any(|k| k == of) {
                    let _ = std::fs::remove_file(m.path());
                }
            }
        }
        kept = Some(at);
    }
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| crate::i18n::Msg::new("tools.creatures.couldntSave", "Couldn't save {{file}}: {{reason}}").arg("file", &file).arg("reason", &e).en())?;
    }
    crate::sys::make_writable(path);
    crate::sys::write_latin1_atomic(path, text).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => format!("Loner-Strike isn't allowed to change {file}."),
        _ => format!("Couldn't save {file}: {e}"),
    })?;
    Ok(kept)
}

/// What a Bot people save changed in the bot chat files, kept beside its people.ini copy
/// (backups/save-<that copy's name>.json), so "Put back the previous file" puts both back
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(default)]
struct SaveUndo {
    chat: Vec<super::botchat::Written>,
    /// the hobbies renamed in that save ([from, to]): when a chat file changed since, its lines get the
    /// old ids back at least
    renamed: Vec<(String, String)>,
}

fn undo_path(app: &Path, kept: &Path) -> PathBuf {
    backup_dir(app).join(format!("save-{}.json", kept.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()))
}

fn catalog(p: &People) -> Value {
    json!({
        "traits": TRAITS.iter().map(|(k, v)| json!({"key": k, "values": v})).collect::<Vec<_>>(),
        // (the file's hobbies as the game reads them; Loner-Strike's own, for a file without any)
        "hobbies": hobby_ids(p),
        "builtinHobbies": builtin_hobbies(),
        // (every hobby Loner-Strike's chat lines name: a rename keeps the id)
        "shippedHobbies": shipped_hobbies().into_iter().map(|h| h.id).collect::<Vec<_>>(),
        "letters": LETTERS.chars().zip(LETTER_DESC.iter()).map(|(l, d)| json!({"letter": l.to_string(), "desc": d})).collect::<Vec<_>>(),
    })
}

pub fn status(f: &Files) -> Result<Value, String> {
    let Some(text) = read_text(&f.people())? else { return Err(NOT_SET_UP.into()) };
    let doc = parse(&text);
    let names_text = read_text(&f.names())?.unwrap_or_default();
    let regs = read_text(&f.regulars())?.unwrap_or_default();
    Ok(json!({
        "game": f.label,
        // (its translated display: the English above stays what drafts compare)
        "game_key": super::label_key(&f.label).0,
        "game_args": super::label_key(&f.label).1,
        "people": doc.people,
        "problems": problems_json(check(&doc.people)),
        "names": names(&names_text),
        "regulars": regulars(&regs).into_iter().map(|(p, n)| json!({"profile": p, "name": n})).collect::<Vec<_>>(),
        "newBeside": f.people_new().is_file(),
        "canRestore": !backups(&f.app, "people.ini").is_empty(),
        "catalog": catalog(&doc.people),
        // (what they call hobbies in English chat: their botchat-user.ini [_hobby])
        "hobbyWords": super::botchat::hobby_words(&f.chat(), "en").map(|(_, mine)| mine).unwrap_or_default(),
    }))
}

#[derive(Debug, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct SaveReq {
    pub people: Option<People>,
    pub names: NameEdits,
    /// bot profiles whose regular name is forgotten (a fresh one next time)
    pub forget: Vec<String>,
    /// what bots call a hobby, per language (their botchat-user.ini [_hobby]; "" takes theirs out)
    pub words: Vec<WordChange>,
    /// hobbies whose id changed: their chat lines' hobby= and their words follow
    pub renamed_hobbies: Vec<(String, String)>,
    /// hobbies taken out: their words go
    pub removed_hobbies: Vec<String>,
    /// the people came from Loner-Strike's own ("Start from Loner-Strike's" over the people.ini.new an
    /// update put beside the person's): written in the new file's layout, and the .new goes
    pub take_new: bool,
}

#[derive(Debug, Deserialize, Default, Clone)]
#[serde(default)]
pub struct WordChange {
    pub lang: String,
    pub hobby: String,
    pub word: String,
}

impl Files {
    fn chat(&self) -> super::botchat::Files {
        super::botchat::Files { cfg: self.cfg.clone(), app: self.app.clone(), label: self.label.clone() }
    }
}

/// What bots call a hobby in a message: its English word (theirs, else Loner-Strike's), else its id
fn hobby_name_for(f: &Files, req: &SaveReq, id: &str) -> String {
    // (their new English word, when it's one the game can use)
    if let Some(w) = req.words.iter().rev().find(|w| w.lang.eq_ignore_ascii_case("en") && w.hobby == id && !w.word.trim().is_empty() && super::botchat::word_problem("en", id, &w.word).is_none()) {
        return w.word.trim().to_string();
    }
    super::botchat::hobby_words(&f.chat(), "en").ok().and_then(|(ship, mine)| mine.get(id).or_else(|| ship.get(id)).cloned()).unwrap_or_else(|| id.replace('_', " "))
}

/// Saves what changed: everything is checked and read first, then written; if a file can't be written,
/// the ones written before it are put back, so a save is all or nothing. Returns which files were
/// written.
pub fn save(f: &Files, req: &SaveReq) -> Result<Vec<&'static str>, String> {
    // check everything before writing anything
    let people = match &req.people {
        Some(p) => {
            let problems: Vec<String> = check(p).into_iter().filter(|x| x.error).map(|x| x.text).collect();
            if let Some(first) = problems.first() {
                return Err(if problems.len() == 1 { format!("Not saved: {first}") } else { format!("Not saved: {first} (and {} more to fix)", problems.len() - 1) });
            }
            let Some(old) = read_text(&f.people())? else { return Err(NOT_SET_UP.into()) };
            // (taking the update's people.ini: written over its layout, so untouched it is that file
            // as shipped and the next setup doesn't put it beside again)
            let base = if req.take_new { read_text(&f.people_new())?.unwrap_or_else(|| old.clone()) } else { old.clone() };
            let new = parse(&base).write(p);
            (new != old).then_some((old, new))
        }
        None => None,
    };
    let names = if req.names.is_empty() {
        None
    } else {
        let old = read_text(&f.names())?;
        let new = edit_names(old.as_deref().unwrap_or_default(), &req.names)?;
        (old.as_deref().unwrap_or_default() != new).then_some((old, new))
    };
    // (what bots call each hobby: named as the page names it, with the limit it went over)
    for w in &req.words {
        if let Some(why) = super::botchat::word_problem(&w.lang, &w.hobby, &w.word) {
            let lang = crate::smartchat::lang::english_name(&w.lang);
            return Err(crate::i18n::Msg::new("tools.people.notSavedWhatBots", "Not saved: what bots call {{name}} in {{lang}} (\"{{word}}\"): {{text}}.").arg("name", hobby_name_for(f, req, &w.hobby)).arg("lang", &lang).arg("word", w.word.trim()).arg("text", &why).en());
        }
    }
    for (_, to) in &req.renamed_hobbies {
        if !hobby_id_ok(to) {
            return Err(crate::i18n::Msg::new("tools.people.notSavedIsntHobby", "Not saved: \"{{id}}\" isn't a hobby id.").arg("id", &to).en());
        }
    }
    let chat = f.chat();
    let changes: Vec<(String, String, String)> = req.words.iter().map(|w| (w.lang.clone(), w.hobby.clone(), w.word.clone())).collect();
    let plan = super::botchat::plan_hobby_edits(&chat, &req.renamed_hobbies, &req.removed_hobbies, &changes).map_err(|e| crate::i18n::Msg::new("tools.people.notSaved", "Not saved: {{text}}").arg("text", &e).en())?;
    let regulars = if req.forget.is_empty() {
        None
    } else {
        let old = read_text(&f.regulars())?;
        let new = forget_regulars(old.as_deref().unwrap_or_default(), &req.forget);
        (old.as_deref().unwrap_or_default() != new).then_some((old, new))
    };

    // then write, in order; a failure puts back what was written before it
    let mut done: Vec<(PathBuf, Option<String>, Option<PathBuf>)> = vec![];
    let mut wrote = Vec::new();
    fn undo(done: &[(PathBuf, Option<String>, Option<PathBuf>)]) {
        for (path, old, kept) in done.iter().rev() {
            match old {
                Some(t) => {
                    let _ = crate::sys::write_latin1_atomic(path, t);
                }
                None => {
                    let _ = std::fs::remove_file(path);
                }
            }
            if let Some(k) = kept {
                let _ = std::fs::remove_file(k);
            }
        }
    }
    let mut people_kept = None;
    if let Some((old, new)) = &people {
        let kept = put(&f.app, &f.people(), new, true)?;
        people_kept = kept.clone();
        done.push((f.people(), Some(old.clone()), kept));
        wrote.push("people");
    }
    // (the hobbies' words and the chat lines that name them: the person's own bot chat files)
    let written = match super::botchat::write_planned(&chat, &plan) {
        Ok(w) => w,
        Err(e) => {
            undo(&done);
            return Err(e);
        }
    };
    if !written.is_empty() {
        wrote.push("words");
    }
    let mut rest = || -> Result<(), String> {
        if let Some((old, new)) = &names {
            let kept = put(&f.app, &f.names(), new, true)?;
            done.push((f.names(), old.clone(), kept));
            wrote.push("names");
        }
        if let Some((old, new)) = &regulars {
            let kept = put(&f.app, &f.regulars(), new, true)?;
            done.push((f.regulars(), old.clone(), kept));
            wrote.push("regulars");
        }
        Ok(())
    };
    if let Err(e) = rest() {
        super::botchat::unwrite(&chat, &plan, &written);
        undo(&done);
        return Err(e);
    }
    // Put back goes by the people.ini copy: the chat files this save changed go back with it
    if let (Some(kept), false) = (&people_kept, written.is_empty()) {
        let u = SaveUndo { chat: written, renamed: req.renamed_hobbies.clone() };
        if let Ok(t) = serde_json::to_string_pretty(&u) {
            let _ = crate::sys::write_atomic(&undo_path(&f.app, kept), t.as_bytes());
        }
    }
    // the update's people.ini is taken: it isn't offered any more (setup puts it beside again only
    // when a later update ships one the saved file isn't)
    if req.take_new && req.people.is_some() {
        let _ = std::fs::remove_file(f.people_new());
    }
    Ok(wrote)
}

/// What "Put back the previous file" did: the bot chat languages put back with people.ini, and those
/// whose lines changed since that save (only their hobby names went back)
#[derive(Debug, Default, PartialEq)]
pub struct Restored {
    pub chat: Vec<String>,
    pub changed_since: Vec<String>,
}

/// Puts back the people.ini before the last save, with what that save changed in the bot chat files
/// (hobbies renamed or taken out, their words): each language's file as it was, unless it changed
/// since (Bot chat saved more lines), then only its hobby names go back.
pub fn restore(f: &Files) -> Result<Restored, String> {
    let Some(newest) = backups(&f.app, "people.ini").into_iter().next() else { return Err(crate::i18n::Msg::new("tools.people.theresNoEarlierPeopleIni", "There's no earlier people.ini kept.").en().into()) };
    let text = crate::sys::read_latin1(&newest).map_err(|e| crate::i18n::Msg::new("tools.people.couldntReadTheKeptCopy", "Couldn't read the kept copy: {{reason}}").arg("reason", &e).en())?;
    let up = undo_path(&f.app, &newest);
    let undo: Option<SaveUndo> = std::fs::read_to_string(&up).ok().and_then(|t| serde_json::from_str(&t).ok());
    put(&f.app, &f.people(), &text, false)?;
    let _ = std::fs::remove_file(&newest);
    let mut r = Restored::default();
    if let Some(u) = undo {
        let chat = f.chat();
        for w in &u.chat {
            if super::botchat::undo_written(&chat, w)? {
                r.chat.push(w.lang.clone());
            } else {
                r.changed_since.push(w.lang.clone());
            }
        }
        if !r.changed_since.is_empty() && !u.renamed.is_empty() {
            let back: Vec<(String, String)> = u.renamed.iter().map(|(a, b)| (b.clone(), a.clone())).collect();
            let plan: Vec<_> = super::botchat::plan_hobby_edits(&chat, &back, &[], &[])?.into_iter().filter(|p| r.changed_since.contains(&p.lang)).collect();
            super::botchat::write_planned(&chat, &plan)?;
        }
        let _ = std::fs::remove_file(&up);
    }
    Ok(r)
}

// ---- routes ----------------------------------------------------------------------------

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

fn target(st: &Shared) -> Result<(std::sync::Arc<crate::game::Game>, Files), String> {
    let g = st.local_game().ok_or(NO_GAME)?;
    if g.remote.is_some() {
        return Err(crate::i18n::Msg::new("tools.people.thisServerIsOnAnother", "This server is on another computer: edit its bots' people there.").en().into());
    }
    let label = if g.dedicated { super::server_label(g.port) } else if g.name == "czero" { "Condition Zero".into() } else { "Counter-Strike 1.6".into() };
    let f = Files { cfg: g.dir.join("addons/amxmodx/configs/gamemodes"), data: g.data.clone(), app: g.app.clone(), label };
    Ok((g, f))
}

/// Asks the running game to read people.ini again; false when it isn't running.
fn reload(g: &crate::game::Game) -> bool {
    g.rcon.send("gm_people_reload").is_ok()
}

async fn api_status(State(st): State<Shared>) -> Response {
    match target(&st) {
        Ok((_, f)) => blocking(move || status(&f)).await,
        Err(e) => answer(Err(e)),
    }
}

#[derive(Deserialize)]
struct CheckReq {
    people: People,
    #[serde(default)]
    names: Vec<String>,
}

/// The problems with a model, and who the given names are with it.
async fn api_check(h: HeaderMap, Json(r): Json<CheckReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    blocking(move || {
        let who: Vec<Value> = r.names.iter().take(400).map(|n| who_json(&r.people, n)).collect();
        Ok(json!({"problems": check(&r.people), "who": who}))
    })
    .await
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
        let wrote = save(&f, &r)?;
        if wrote.is_empty() {
            return Ok(keyed(json!({"ok": true, "message": crate::i18n::Msg::new("tools.people.nothingChanged", "Nothing changed.").en(), "status": status(&f)?}), "message"));
        }
        let live = wrote.contains(&"people") && reload(&g);
        if wrote.contains(&"words") {
            super::botchat::reload(&g);
        }
        // (one message for each mix of what was saved, so it's translated whole)
        use crate::i18n::Msg;
        let people = wrote.contains(&"people");
        let names = wrote.contains(&"names") || wrote.contains(&"regulars");
        let words = wrote.contains(&"words") && !people;
        let msg = match (people, live, names, words) {
            (true, true, false, _) => Msg::new("tools.people.afterSave.live", "Saved. The bots in the game are who you made them now (a regular the game already knows keeps its kind)."),
            (true, true, true, _) => Msg::new("tools.people.afterSave.liveNames", "Saved. The bots in the game are who you made them now (a regular the game already knows keeps its kind). Name changes show from the next map."),
            (true, false, false, _) => Msg::new("tools.people.afterSave.next", "Saved. Used from the next game."),
            (true, false, true, _) => Msg::new("tools.people.afterSave.nextNames", "Saved. Used from the next game. Name changes show from the next map."),
            (false, _, true, true) => Msg::new("tools.people.afterSave.namesWords", "Saved. Name changes show from the next map. Bots call the hobbies what you wrote from their next line."),
            (false, _, true, false) => Msg::new("tools.people.afterSave.names", "Saved. Name changes show from the next map."),
            (false, _, false, true) => Msg::new("tools.people.afterSave.words", "Saved. Bots call the hobbies what you wrote from their next line."),
            (false, _, false, false) => Msg::new("tools.weapons.saved", "Saved."),
        }
        .en();
        Ok(keyed(json!({"ok": true, "message": msg, "live": live, "status": status(&f)?}), "message"))
    })
    .await
}

async fn api_restore(State(st): State<Shared>, h: HeaderMap) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (g, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || {
        let r = restore(&f)?;
        let live = reload(&g);
        if !r.chat.is_empty() || !r.changed_since.is_empty() {
            super::botchat::reload(&g);
        }
        // (one message for each mix, so it's translated whole; the languages by their English names)
        use crate::i18n::Msg;
        let langs: Vec<String> = r.changed_since.iter().map(|l| crate::smartchat::lang::english_name(l)).collect();
        let msg = match (live, !r.chat.is_empty(), !langs.is_empty()) {
            (true, false, false) => Msg::new("tools.people.afterRestore.live", "Your previous people.ini is back, and the game is using it."),
            (false, false, false) => Msg::new("tools.people.afterRestore.plain", "Your previous people.ini is back."),
            (true, true, false) => Msg::new("tools.people.afterRestore.liveChat", "Your previous people.ini is back, and the game is using it. So are your bot chat lines and hobby words from before that save."),
            (false, true, false) => Msg::new("tools.people.afterRestore.chat", "Your previous people.ini is back. So are your bot chat lines and hobby words from before that save."),
            (true, false, true) => Msg::new("tools.people.afterRestore.liveChanged", "Your previous people.ini is back, and the game is using it. Your {{langs}} bot chat lines changed since that save, so only the hobby names in them went back."),
            (false, false, true) => Msg::new("tools.people.afterRestore.changed", "Your previous people.ini is back. Your {{langs}} bot chat lines changed since that save, so only the hobby names in them went back."),
            (true, true, true) => Msg::new("tools.people.afterRestore.liveChatChanged", "Your previous people.ini is back, and the game is using it. So are your bot chat lines and hobby words from before that save. Your {{langs}} bot chat lines changed since that save, so only the hobby names in them went back."),
            (false, true, true) => Msg::new("tools.people.afterRestore.chatChanged", "Your previous people.ini is back. So are your bot chat lines and hobby words from before that save. Your {{langs}} bot chat lines changed since that save, so only the hobby names in them went back."),
        }
        .arg("langs", langs.join(", "))
        .en();
        Ok(keyed(json!({"ok": true, "message": msg, "status": status(&f)?}), "message"))
    })
    .await
}

/// Loner-Strike's own people.ini (to start over from), parsed but not saved.
async fn api_shipped(State(st): State<Shared>, h: HeaderMap) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let res = crate::setup_api::resources_for(&st);
    blocking(move || {
        let p = res?.join("plugins/configs/gamemodes/people.ini");
        let text = read_text(&p)?.ok_or_else(|| crate::i18n::Msg::new("tools.people.couldntFindLonerStrikes", "Couldn't find Loner-Strike's own people.ini.").en())?;
        let people = parse(&text).people;
        Ok(json!({"problems": check(&people), "people": people}))
    })
    .await
}

/// Saves the model as a people.ini file the player picks (for sharing).
async fn api_export(State(st): State<Shared>, h: HeaderMap, Json(r): Json<CheckReq>) -> Response {
    use tauri_plugin_dialog::DialogExt;
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let Some(app) = st.app.get().cloned() else { return answer(Err(INTERNAL.into())) };
    let base = target(&st).ok().and_then(|(_, f)| read_text(&f.people()).ok().flatten()).unwrap_or_default();
    blocking(move || {
        let Some(path) = app.dialog().file().set_title("Save the bots' people").set_file_name("people.ini").add_filter("Settings file", &["ini"]).blocking_save_file() else {
            return Ok(json!({"cancelled": true}));
        };
        let path = path.into_path().map_err(|e| e.to_string())?;
        crate::sys::write_latin1_atomic(&path, &parse(&base).write(&r.people)).map_err(|e| crate::i18n::Msg::new("tools.people.couldntSaveTheFile", "Couldn't save the file: {{reason}}").arg("reason", &e).en())?;
        Ok(json!({"ok": true, "message": crate::i18n::Msg::new("tools.people.saved", "Saved as {{file}}.").arg("file", &(path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default())).en()}))
    })
    .await
}

/// Reads a people.ini the player picks into the editor (not saved until they save).
async fn api_import(State(st): State<Shared>, h: HeaderMap) -> Response {
    use tauri_plugin_dialog::DialogExt;
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let Some(app) = st.app.get().cloned() else { return answer(Err(INTERNAL.into())) };
    blocking(move || {
        let Some(path) = app.dialog().file().set_title("Open a bots' people file").add_filter("Settings file", &["ini", "txt"]).blocking_pick_file() else {
            return Ok(json!({"cancelled": true}));
        };
        let path = path.into_path().map_err(|e| e.to_string())?;
        let text = read_text(&path)?.ok_or_else(|| crate::i18n::Msg::new("tools.people.couldntOpenFile", "Couldn't open that file.").en())?;
        let people = parse(&text).people;
        if people.archetypes.is_empty() {
            return Err(crate::i18n::Msg::new("tools.people.thatFileHasNoKinds", "That file has no kinds of people in it (an [archetypes] section). Is it a people.ini?").en().into());
        }
        Ok(json!({"problems": check(&people), "people": people}))
    })
    .await
}

// ---- a BotProfile.db as named bots ------------------------------------------------------

/// How a BotProfile.db's bot stands against who's here already
fn bp_status(name: &str, people: &People, friends: &crate::botfriends::Store) -> (&'static str, Option<String>) {
    let bare = bare_name(name);
    if bare.is_empty() {
        return ("bad", Some(crate::i18n::Msg::new("tools.people.bp.noName", "It has no name the game can use.").en()));
    }
    if let Some(why) = name_problem(name) {
        return ("bad", Some(why.en()));
    }
    if name.contains('|') && name.matches('|').count() > 1 {
        return ("bad", Some(crate::i18n::Msg::new("tools.people.bp.bars", "{{name}} has more than one | in it, which the game reads as the end of the name.").arg("name", format!("{name:?}")).en()));
    }
    if friends.friends.iter().any(|f| bare_name(&f.card.name).eq_ignore_ascii_case(&bare)) {
        return ("friend", Some(crate::i18n::Msg::new("tools.people.bp.friend", "Your bot friend {{name}} has this name, and a friend stays who they are.").arg("name", &bare).en()));
    }
    if people.fixed.iter().any(|f| bare_name(&f.name).eq_ignore_ascii_case(&bare)) {
        return ("named", None);
    }
    ("new", None)
}

fn attrs_words(a: &super::botprofile_db::Attrs) -> String {
    let mut w = vec![];
    let n = |v: f32| if v.fract() == 0.0 { format!("{v:.0}") } else { format!("{v}") };
    if let Some(v) = a.skill {
        w.push(format!("Skill {}", n(v)));
    }
    if let Some(v) = a.aggression {
        w.push(format!("Aggression {}", n(v)));
    }
    if let Some(v) = a.reaction {
        w.push(format!("ReactionTime {}", n(v)));
    }
    if let Some(v) = a.attack_delay {
        w.push(format!("AttackDelay {}", n(v)));
    }
    if let Some(v) = a.teamwork {
        w.push(format!("Teamwork {}", n(v)));
    }
    if let Some(v) = &a.weapons {
        w.push(if v.is_empty() { "no guns".into() } else { v.join(", ") });
    }
    if let Some(v) = &a.difficulty {
        w.push(v.join("+"));
    }
    w.join(" · ")
}

/// What importing `text` would do: every bot with the game's values, the named bot it becomes
/// and how it stands (new, already a named bot, a friend's name, a name the game can't use).
pub fn bp_preview(text: &str, people: &People, names: &[String], friends: &crate::botfriends::Store) -> Value {
    use super::botprofile_db as bp;
    let f = bp::parse(text);
    let known: std::collections::HashSet<String> = names.iter().map(|n| n.to_ascii_lowercase()).collect();
    let mut counts = std::collections::BTreeMap::from([("new", 0), ("named", 0), ("friend", 0), ("bad", 0)]);
    let bots: Vec<Value> = f
        .bots
        .iter()
        .map(|b| {
            let r = bp::resolve(&f, b);
            let fixed = bp::map_bot(&b.name, &r);
            let (status, why) = bp_status(&b.name, people, friends);
            *counts.entry(status).or_default() += 1;
            let was = (status == "named").then(|| people.fixed.iter().rev().find(|x| bare_name(&x.name).eq_ignore_ascii_case(&bare_name(&b.name))).cloned()).flatten();
            json!({
                "name": b.name, "line": b.line, "templates": b.templates, "game": r,
                "fixed": fixed, "level": bp::level(fixed.aim.unwrap_or(50)),
                "status": status, "why": why, "was": was,
                "inNames": known.contains(&b.name.to_ascii_lowercase()),
            })
        })
        .collect();
    json!({
        "bots": bots,
        "templates": f.templates.iter().map(|t| json!({"name": t.name, "sets": attrs_words(&t.attrs)})).collect::<Vec<_>>(),
        "default": attrs_words(&f.default),
        "notes": problems_json(&f.notes),
        "unused": problems_json(bp::UNUSED.iter().map(|(k, v)| json!({"field": k, "why": v})).collect::<Vec<_>>()),
        "counts": counts,
        "room": MAX_PEOPLE.saturating_sub(people.fixed.len()),
        "named": people.fixed.len(),
        "names": names.len(),
    })
}

/// Which bots to bring in and what to do with the names
#[derive(Debug, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct BpImportReq {
    pub text: String,
    /// the bots to bring in by name (empty: every new one)
    pub only: Vec<String>,
    /// already named bots to replace with the file's (never without being named here)
    pub replace: Vec<String>,
    /// "add" (the default): their names join the regulars' names; "only": the regulars get only
    /// these names (needs replaceNames); "none": named bots only
    pub names: String,
    pub replace_names: bool,
}

/// The import into `people` (the named bots) and the names edits. Returns what was done.
pub fn bp_apply(people: &mut People, names: &[String], req: &BpImportReq, friends: &crate::botfriends::Store) -> Result<(NameEdits, Value), String> {
    use super::botprofile_db as bp;
    let f = bp::parse(&req.text);
    if f.bots.is_empty() {
        return Err(f.notes.last().map(|n| n.text.clone()).unwrap_or_else(|| crate::i18n::Msg::new("tools.people.bp.noBots", "There are no bots in that file.").en()));
    }
    let mode = if req.names.is_empty() { "add" } else { req.names.as_str() };
    if !["add", "only", "none"].contains(&mode) {
        return Err(format!("names is add, only or none, not {mode:?}."));
    }
    if mode == "only" && !req.replace_names {
        return Err("Giving the regulars only these names takes the other names out of the list: send replaceNames: true to say so.".into());
    }
    let wanted = |n: &str| req.only.is_empty() || req.only.iter().any(|o| o.eq_ignore_ascii_case(n));
    let (mut added, mut replaced, mut skipped) = (vec![], vec![], vec![]);
    let mut brought: Vec<String> = vec![];
    for b in &f.bots {
        if !wanted(&b.name) {
            continue;
        }
        let entry = bp::map_bot(&b.name, &bp::resolve(&f, b));
        match bp_status(&b.name, people, friends) {
            ("new", _) => {
                if people.fixed.len() >= MAX_PEOPLE {
                    return Err(crate::i18n::Msg::new("tools.people.theresRoomNamedBots", "There's room for {{max}} named bots and that's reached: bring in fewer, or take some out first.").arg("max", MAX_PEOPLE).en());
                }
                people.fixed.push(entry);
                added.push(b.name.clone());
                brought.push(b.name.clone());
            }
            ("named", _) if req.replace.iter().any(|r| bare_name(r).eq_ignore_ascii_case(&bare_name(&b.name))) => {
                let bare = bare_name(&b.name);
                people.fixed.retain(|x| !bare_name(&x.name).eq_ignore_ascii_case(&bare));
                people.fixed.push(entry);
                replaced.push(b.name.clone());
                brought.push(b.name.clone());
            }
            ("named", _) => skipped.push(json!({"name": b.name, "why": "already a named bot (not replaced)"})),
            (_, why) => skipped.push(json!({"name": b.name, "why": why})),
        }
    }
    let mut edits = NameEdits::default();
    let lower: std::collections::HashSet<String> = names.iter().map(|n| n.to_ascii_lowercase()).collect();
    match mode {
        "add" => edits.added = brought.iter().filter(|n| !lower.contains(&n.to_ascii_lowercase())).cloned().collect(),
        "only" => {
            let keep: std::collections::HashSet<String> = brought.iter().map(|n| n.to_ascii_lowercase()).collect();
            edits.removed = names.iter().filter(|n| !keep.contains(&n.to_ascii_lowercase())).cloned().collect();
            edits.added = brought.iter().filter(|n| !lower.contains(&n.to_ascii_lowercase())).cloned().collect();
        }
        _ => {}
    }
    let summary = json!({"added": added, "replaced": replaced, "skipped": skipped, "namesAdded": edits.added.len(), "namesRemoved": edits.removed.len()});
    Ok((edits, summary))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct BpPreviewReq {
    /// the file's text (agents send it); without it the app asks the person to pick the file
    text: Option<String>,
    /// the editor's unsaved model and names, to compare with (else the saved files)
    people: Option<People>,
    names: Option<Vec<String>>,
}

/// A BotProfile.db, read and compared: nothing is changed.
async fn api_bp_preview(State(st): State<Shared>, h: HeaderMap, Json(r): Json<BpPreviewReq>) -> Response {
    use tauri_plugin_dialog::DialogExt;
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let files = target(&st).map(|(_, f)| f);
    let app = st.app.get().cloned();
    blocking(move || {
        let (text, file) = match r.text {
            Some(t) if t.len() > super::botprofile_db::MAX_TEXT => return Err(crate::i18n::Msg::new("tools.people.thatsOverMbNot", "That's over 1 MB: not a bot profile.").en().into()),
            Some(t) => (t, String::new()),
            None => {
                let Some(app) = app else { return Err(INTERNAL.into()) };
                let Some(path) = app.dialog().file().set_title("Open a BotProfile.db").add_filter("Bot profile", &["db", "txt"]).blocking_pick_file() else {
                    return Ok(json!({"cancelled": true}));
                };
                let path = path.into_path().map_err(|e| e.to_string())?;
                let text = read_text(&path)?.ok_or_else(|| crate::i18n::Msg::new("tools.people.couldntOpenFile", "Couldn't open that file.").en())?;
                (text, path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default())
            }
        };
        let (people, names) = match (r.people, r.names) {
            (Some(p), Some(n)) => (p, n),
            (p, n) => {
                let f = files?;
                let people = p.unwrap_or_else(|| read_text(&f.people()).ok().flatten().map(|t| parse(&t).people).unwrap_or_default());
                let names_v = n.unwrap_or_else(|| names(&read_text(&f.names()).ok().flatten().unwrap_or_default()));
                (people, names_v)
            }
        };
        let friends = crate::botfriends::load(&crate::botfriends::store_path());
        let mut v = bp_preview(&text, &people, &names, &friends);
        v["file"] = json!(file);
        v["text"] = json!(text);
        Ok(v)
    })
    .await
}

/// What bringing in BotProfile bots says (R-061: one bot or more, in words the page translates).
fn bp_message(n: usize, live: bool) -> String {
    if n == 0 {
        crate::i18n::Msg::new("tools.people.bpNothingNew", "Nothing new to bring in.").en()
    } else if live {
        crate::i18n::Msg::plural("tools.people.bpBroughtInLive", "Brought in {{count}} named bot. The game knows it now; its name shows from the next map.", "Brought in {{count}} named bots. The game knows them now; their names show from the next map.").count(n).en()
    } else {
        crate::i18n::Msg::plural("tools.people.bpBroughtIn", "Brought in {{count}} named bot. It's used from the next game.", "Brought in {{count}} named bots. They're used from the next game.").count(n).en()
    }
}

/// Brings a BotProfile.db's bots in as named bots (and their names into the regulars' names),
/// saved like the page's Save (backups first; the game reads them again if it runs).
async fn api_bp_import(State(st): State<Shared>, h: HeaderMap, Json(r): Json<BpImportReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (g, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || {
        let Some(text) = read_text(&f.people())? else { return Err(NOT_SET_UP.into()) };
        let mut people = parse(&text).people;
        let names_now = names(&read_text(&f.names())?.unwrap_or_default());
        let friends = crate::botfriends::load(&crate::botfriends::store_path());
        let (edits, summary) = bp_apply(&mut people, &names_now, &r, &friends)?;
        let wrote = save(&f, &SaveReq { people: Some(people), names: edits, ..Default::default() })?;
        let live = wrote.contains(&"people") && reload(&g);
        let n = summary["added"].as_array().map_or(0, Vec::len) + summary["replaced"].as_array().map_or(0, Vec::len);
        let message = bp_message(n, live);
        Ok(json!({"ok": true, "message": message, "done": summary, "live": live, "status": status(&f)?}))
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct LangQ {
    lang: String,
}

/// What bots call each hobby in a language: Loner-Strike's words and the person's own
pub fn hobby_words_answer(f: &Files, lang: &str) -> Result<Value, String> {
    let lang = if lang.is_empty() { "en" } else { lang };
    let Some(lang) = crate::smartchat::lang::LANGS.iter().find(|l| l.eq_ignore_ascii_case(lang)) else { return Err(crate::i18n::Msg::new("tools.people.botsDontType", "Bots don't type in \"{{lang}}\".").arg("lang", &lang).en()) };
    let chat = f.chat();
    let (shipped, mine) = super::botchat::hobby_words(&chat, lang)?;
    let langs: Vec<Value> = crate::smartchat::lang::LANGS.iter().map(|l| json!({"code": l, "shipped": *l == "en" || chat.lang_dir(l).is_dir()})).collect();
    Ok(json!({"lang": lang, "shipped": shipped, "mine": mine, "langs": langs}))
}

async fn api_hobby_words(State(st): State<Shared>, Query(q): Query<LangQ>) -> Response {
    let f = match target(&st) {
        Ok((_, f)) => f,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || hobby_words_answer(&f, &q.lang)).await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct UsesReq {
    id: String,
    /// the editor's unsaved model (else the saved file)
    people: Option<People>,
}

/// What uses a hobby: kinds, never-together pairs and named bots in the model, and the chat lines
/// (Loner-Strike's counted per language, the person's own listed) and their words for it
pub fn hobby_uses_in(p: &People, id: &str) -> Value {
    let is = |q: &Pair| q.key == "hobby" && q.value.eq_ignore_ascii_case(id);
    json!({
        "kinds": p.archetypes.iter().filter(|a| a.fixed.iter().any(is)).map(|a| a.name.clone()).collect::<Vec<_>>(),
        "pairs": p.conflicts.iter().enumerate().filter(|(_, c)| is(&c.a) || is(&c.b)).map(|(i, c)| json!({"index": i, "a": c.a, "b": c.b})).collect::<Vec<_>>(),
        "named": p.fixed.iter().filter(|f| f.traits.iter().any(is)).map(|f| f.name.clone()).collect::<Vec<_>>(),
    })
}

/// What names a hobby, in the model (`people`: unsaved, else the saved file) and in the chat lines
pub fn hobby_uses_answer(f: &Files, id: &str, people: Option<People>) -> Result<Value, String> {
    let p = match people {
        Some(p) => p,
        None => parse(&read_text(&f.people())?.ok_or(NOT_SET_UP)?).people,
    };
    let mut v = hobby_uses_in(&p, id);
    v["chat"] = super::botchat::hobby_uses(&f.chat(), id)?;
    // (Career and bot friends keep their files in the app's folder, as the game's app does)
    let careers = f.app.join(crate::career::save::root().file_name().unwrap_or_default());
    let friends = f.app.join(crate::botfriends::store_path().file_name().unwrap_or_default());
    let (career, friends) = hobby_uses_elsewhere(id, &careers, &friends);
    v["career"] = json!(career);
    v["friends"] = json!(friends);
    // (Loner-Strike's own stay known to the game when taken out: those people keep it)
    v["builtin"] = json!(HOBBIES.contains(&id));
    Ok(v)
}

/// Who outside people.ini is written into a hobby: Career's people ("Vex (Ascension)": its
/// world's clans, and every saved career's players) and bot friends (their names). `careers`: the
/// careers' folder; `friends`: botfriends.json.
pub fn hobby_uses_elsewhere(id: &str, careers: &Path, friends: &Path) -> (Vec<String>, Vec<String>) {
    let into = |traits: &str| traits.split_whitespace().any(|t| t.split_once('=').is_some_and(|(k, v)| k == "hobby" && v.eq_ignore_ascii_case(id)));
    let mut career: Vec<String> = vec![];
    let mut add = |s: String| {
        if !career.contains(&s) {
            career.push(s);
        }
    };
    let named = |name: &str, clan: &str| if clan.is_empty() { name.to_string() } else { format!("{name} ({clan})") };
    for c in crate::career::save::list_in(careers) {
        for p in c.players.iter().filter(|p| into(&p.traits)) {
            add(named(&p.name, &c.clan_name(&p.clan)));
        }
    }
    // (and the people a new career starts with, when no saved one has them)
    use crate::career::world;
    for c in [&world::HOME, &world::SPARRING].into_iter().chain(world::LEAGUE.iter().copied()) {
        for p in c.players.iter().filter(|p| into(p.traits)) {
            if !career.iter().any(|x| x == p.name || x.starts_with(&format!("{} (", p.name))) {
                career.push(named(p.name, c.name));
            }
        }
    }
    let store = crate::botfriends::load(friends);
    let friends = store.friends.iter().filter(|f| into(&f.card.traits)).map(|f| f.card.name.clone()).collect();
    (career, friends)
}

async fn api_hobby_uses(State(st): State<Shared>, h: HeaderMap, Json(r): Json<UsesReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let f = match target(&st) {
        Ok((_, f)) => f,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || hobby_uses_answer(&f, &r.id, r.people)).await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/people", get(api_status))
        .route("/api/tools/people/hobby-words", get(api_hobby_words))
        .route("/api/tools/people/hobby-uses", post(api_hobby_uses))
        .route("/api/tools/people/check", post(api_check))
        .route("/api/tools/people/save", post(api_save))
        .route("/api/tools/people/restore", post(api_restore))
        .route("/api/tools/people/shipped", post(api_shipped))
        .route("/api/tools/people/export", post(api_export))
        .route("/api/tools/people/import", post(api_import))
        .route("/api/tools/people/botprofile/preview", post(api_bp_preview))
        .route("/api/tools/people/botprofile/import", post(api_bp_import))
        .merge(played::routes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn real(file: &str) -> String {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/configs/gamemodes").join(file)).unwrap()
    }

    #[test]
    fn bp_import_says_one_bot_or_more() {
        assert_eq!(bp_message(0, false), "Nothing new to bring in.");
        assert_eq!(bp_message(1, false), "Brought in 1 named bot. It's used from the next game.");
        assert_eq!(bp_message(3, false), "Brought in 3 named bots. They're used from the next game.");
        assert_eq!(bp_message(1, true), "Brought in 1 named bot. The game knows it now; its name shows from the next map.");
    }

    #[test]
    fn real_people_ini_round_trips() {
        let text = real("people.ini");
        let doc = parse(&text);
        assert!(doc.people.archetypes.len() > 100, "{}", doc.people.archetypes.len());
        assert_eq!(doc.people.weights.len(), 10);
        assert!(doc.people.conflicts.len() >= 10);
        assert_eq!(doc.write(&doc.people), text);
        // CRLF stays CRLF
        let crlf = text.replace('\n', "\r\n");
        assert_eq!(parse(&crlf).write(&parse(&crlf).people), crlf);
        // the shipped file has no errors
        let errors: Vec<_> = check(&doc.people).into_iter().filter(|p| p.error).collect();
        assert!(errors.is_empty(), "{errors:?}");
        let a = &doc.people.archetypes[0];
        assert_eq!((a.name.as_str(), a.weight, a.letter.as_str(), a.style.as_str()), ("just_plays", 60, "q", "-"));
        assert_eq!(a.fixed, vec![Pair { key: "talk".into(), value: "quiet".into() }, Pair { key: "humor".into(), value: "none".into() }]);
        assert!(a.group.contains("everyday majority"));
    }

    #[test]
    fn edits_write_cleanly() {
        let text = real("people.ini");
        let doc = parse(&text);
        let mut p = doc.people.clone();
        // a copy at the end of its group, one removed, a weight changed
        let mut copy = p.archetypes[0].clone();
        copy.name = "just_plays_2".into();
        p.archetypes.insert(1, copy);
        p.archetypes.retain(|a| a.name != "troll");
        p.weights[0].weights = vec![10, 50, 40];
        let out = doc.write(&p);
        assert!(out.starts_with("; Who the bots are"));
        assert!(out.contains("just_plays|60|q|-|talk=quiet humor=none\njust_plays_2|60|q|-|talk=quiet humor=none\n"));
        assert!(!out.contains("\ntroll|"));
        assert!(out.contains("warmth|10 50 40\n"));
        let again = parse(&out);
        assert_eq!(again.people, p);
        // a new kind with no heading goes after a blank line
        let mut q = p.clone();
        q.archetypes.push(Arch { name: "mine".into(), weight: 5, letter: "f".into(), style: "awper".into(), fixed: vec![], group: String::new() });
        let out = doc.write(&q);
        assert!(out.ends_with("temper=tilty\n\nmine|5|f|awper|\n"), "{}", &out[out.len() - 80..]);
        assert_eq!(parse(&out).people, q);
    }

    #[test]
    fn checks_catch_what_the_game_would_trip_on() {
        let mut p = parse(&real("people.ini")).people;
        p.archetypes[0].name = "has space".into();
        p.archetypes[1].name = p.archetypes[2].name.clone();
        p.archetypes[3].letter = "!".into();
        p.archetypes[4].style = "sprinter".into();
        p.archetypes[5].fixed.push(Pair { key: "age".into(), value: "ancient".into() });
        p.weights[0].weights.pop();
        p.conflicts.push(Conflict { a: Pair { key: "talk".into(), value: "silent".into() }, b: Pair { key: "colour".into(), value: "red".into() } });
        let errs: Vec<String> = check(&p).into_iter().filter(|x| x.error).map(|x| x.at).collect();
        for want in ["arch:0", "arch:2", "arch:3", "arch:4", "arch:5", "weight:warmth"] {
            assert!(errs.iter().any(|e| e == want), "{want} in {errs:?}");
        }
        assert!(errs.iter().any(|e| e.starts_with("conflict:")));
        let mut empty = People::default();
        assert!(check(&empty).iter().any(|x| x.error));
        empty.archetypes.push(Arch { name: "a".into(), weight: 0, letter: "f".into(), style: "-".into(), fixed: vec![], group: String::new() });
        assert!(check(&empty).iter().any(|x| x.error && x.text.contains("picked")));
    }

    #[test]
    fn names_edit_in_place() {
        let text = real("regular_names.ini");
        let all = names(&text);
        assert!(all.len() > 1000);
        assert_eq!(edit_names(&text, &NameEdits::default()).unwrap(), text);
        let e = NameEdits { renamed: vec![("Crackle".into(), "Crackle2".into())], removed: vec!["Moose".into()], added: vec!["Newbie Ned".into(), "Crackle2".into()] };
        let out = edit_names(&text, &e).unwrap();
        assert!(out.starts_with("; Names for the bot regulars"));
        assert!(out.contains("\nCrackle2\n") && !out.contains("\nMoose\n") && out.ends_with("\nNewbie Ned\n"));
        assert_eq!(names(&out).iter().filter(|n| *n == "Crackle2").count(), 1);
        assert_eq!(names(&out).len(), all.len());
        assert!(edit_names(&text, &NameEdits { added: vec!["nacho2004".into()], ..Default::default() }).is_err());
        assert!(edit_names(&text, &NameEdits { added: vec!["a\"b".into()], ..Default::default() }).is_err());
        assert!(edit_names(&text, &NameEdits { renamed: vec![("Crackle".into(), "Ember".into())], ..Default::default() }).is_err());
        assert_eq!(name_problem("x".repeat(32).as_str()).map(|m| m.en()), Some(format!("The name {:?} is 32 characters or more.", "x".repeat(32))));
        assert_eq!(name_problem("thunder123"), None);
    }

    #[test]
    fn regulars_forget() {
        let t = "Dash = |=HaZe=| Vapor\nZed = -=WaR=- OldRattle\n";
        assert_eq!(regulars(t), vec![("Dash".into(), "|=HaZe=| Vapor".into()), ("Zed".into(), "-=WaR=- OldRattle".into())]);
        assert_eq!(forget_regulars(t, &["Dash".into()]), "Zed = -=WaR=- OldRattle\n");
        assert_eq!(forget_regulars(t, &["Dash".into(), "Zed".into()]), "");
    }

    #[test]
    fn hacker_kits_follow_who_they_are() {
        // always walls; a rage one spins and a closet one never does
        let mut rage = [0usize; 10];
        rage[1] = 2; // showoff
        rage[4] = 3; // troll
        let (lvl, kit) = hacker_kit("Zed", &rage);
        assert!(lvl >= 1 && kit.contains(&"wallhack"));
        let mut quiet = [0usize; 10];
        quiet[1] = 0; // humble
        quiet[9] = 3; // careful
        let (lvl, kit) = hacker_kit("Zed", &quiet);
        assert!(lvl <= 1 && !kit.contains(&"backtrack"));
        assert_eq!(hacker_kit("[clan] Zed", &quiet), hacker_kit("Zed", &quiet));
    }

    #[test]
    fn who_matches_the_plugin() {
        assert_eq!(bare_name("-=[CoC]=- Bob"), "Bob");
        assert_eq!(bare_name("[FX]Dave"), "Dave");
        assert_eq!(bare_name("Dave |AX|"), "Dave");
        assert_eq!(bare_name("GG | Glacier"), "GG | Glacier");
        assert_eq!(bare_name("[TAG]"), "[TAG]");
        // FNV-1a in 32-bit cells, as Pawn does it
        assert_eq!(name_seed(""), (2166136261u32 & 0x7FFF_FFFF) as i32);
        let p = parse(&real("people.ini")).people;
        // the same name is the same person; a tag doesn't change who it is (but its role)
        let a = who(&p, "Moose").unwrap();
        assert_eq!(who(&p, "Moose").unwrap(), a);
        assert_eq!(who(&p, "[XyZ] Moose").unwrap().0, a.0);
        assert_ne!(who(&p, "(1)Moose").unwrap(), a);
        // fixed traits hold, and many names spread over many kinds
        let mut kinds = std::collections::HashSet::new();
        for n in names(&real("regular_names.ini")).iter().take(400) {
            let (k, t, h) = who(&p, n).unwrap();
            kinds.insert(k);
            for f in &p.archetypes[k].fixed {
                match f.index(&hobby_ids(&p)).unwrap() {
                    (Some(ti), v) => assert_eq!(t[ti], v, "{n} {f:?}"),
                    (None, v) => assert!(h.contains(&v)),
                }
            }
            assert_ne!(h[0], h[1]);
        }
        assert!(kinds.len() > 40, "{}", kinds.len());
    }

    #[test]
    fn save_with_backups() {
        let root = std::env::temp_dir().join(format!("ls-people-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let f = Files { cfg: root.join("cfg"), data: root.join("data"), app: root.join("app"), label: "test".into() };
        assert_eq!(status(&f).unwrap_err(), NOT_SET_UP);
        std::fs::create_dir_all(&f.cfg).unwrap();
        std::fs::create_dir_all(&f.data).unwrap();
        let text = real("people.ini");
        std::fs::write(f.people(), &text).unwrap();
        std::fs::write(f.names(), "; names\nAlpha\nBravo\n").unwrap();
        std::fs::write(f.regulars(), "Bot1 = Alpha\nBot2 = Bravo\n").unwrap();
        let v = status(&f).unwrap();
        assert_eq!(v["names"], json!(["Alpha", "Bravo"]));
        assert_eq!(v["regulars"][1]["name"], "Bravo");
        // nothing changed: nothing written
        let mut p: People = serde_json::from_value(v["people"].clone()).unwrap();
        assert!(save(&f, &SaveReq { people: Some(p.clone()), ..Default::default() }).unwrap().is_empty());
        // an error stops everything
        p.archetypes[0].letter = String::new();
        assert!(save(&f, &SaveReq { people: Some(p.clone()), names: NameEdits { added: vec!["Charlie".into()], ..Default::default() }, ..Default::default() }).is_err());
        assert_eq!(std::fs::read_to_string(f.names()).unwrap(), "; names\nAlpha\nBravo\n");
        p.archetypes[0].letter = "f".into();
        let wrote = save(&f, &SaveReq { people: Some(p), names: NameEdits { added: vec!["Charlie".into()], ..Default::default() }, forget: vec!["Bot1".into()], ..Default::default() }).unwrap();
        assert_eq!(wrote, vec!["people", "names", "regulars"]);
        assert!(std::fs::read_to_string(f.people()).unwrap().contains("just_plays|60|f|"));
        assert_eq!(std::fs::read_to_string(f.regulars()).unwrap(), "Bot2 = Bravo\n");
        assert_eq!(backups(&f.app, "people.ini").len(), 1);
        restore(&f).unwrap();
        assert_eq!(std::fs::read_to_string(f.people()).unwrap(), text);
        assert!(restore(&f).is_err());
        std::fs::remove_dir_all(&root).ok();
    }

    /// "Start from Loner-Strike's" over the people.ini.new an update put beside: saving it writes
    /// that file as it is and takes the .new away, so the note about it goes
    #[test]
    fn taking_the_new_people_ini_takes_it_away() {
        let root = std::env::temp_dir().join(format!("ls-people-new-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let f = Files { cfg: root.join("cfg"), data: root.join("data"), app: root.join("app"), label: "test".into() };
        std::fs::create_dir_all(&f.cfg).unwrap();
        std::fs::create_dir_all(&f.data).unwrap();
        let text = real("people.ini");
        std::fs::write(f.people(), &text).unwrap();
        std::fs::write(f.names(), "; names\nAlpha\n").unwrap();
        std::fs::write(f.regulars(), "Bot1 = Alpha\n").unwrap();
        // the person's own: one kind changed
        let mut mine: People = serde_json::from_value(status(&f).unwrap()["people"].clone()).unwrap();
        mine.archetypes[0].letter = "f".into();
        save(&f, &SaveReq { people: Some(mine), ..Default::default() }).unwrap();
        std::fs::write(f.people_new(), &text).unwrap();
        let v = status(&f).unwrap();
        assert_eq!(v["newBeside"], json!(true));
        let shipped = parse(&text).people;
        // a save without taking it leaves it
        save(&f, &SaveReq { names: NameEdits { added: vec!["Bravo".into()], ..Default::default() }, ..Default::default() }).unwrap();
        assert!(f.people_new().is_file());
        let wrote = save(&f, &SaveReq { people: Some(shipped), take_new: true, ..Default::default() }).unwrap();
        assert_eq!(wrote, vec!["people"]);
        assert_eq!(std::fs::read_to_string(f.people()).unwrap(), text);
        assert!(!f.people_new().exists());
        assert_eq!(status(&f).unwrap()["newBeside"], json!(false));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_named_bots_mic_spam_goes_on_its_line_and_back() {
        let f = parse_fixed("Spammy|-|micspam=music voice=x", &[]).unwrap();
        assert_eq!(f.micspam, "music");
        assert!(fixed_line(&f).contains("micspam=music"));
        let never = parse_fixed("Quiet|-|micspam=never", &[]).unwrap();
        assert_eq!((never.micspam.as_str(), never.other.len()), ("never", 0));
        // (anything else is a word we don't know, kept as it was; by personality writes nothing)
        let odd = parse_fixed("Odd|-|micspam=loud", &[]).unwrap();
        assert_eq!((odd.micspam.as_str(), odd.other.as_slice()), ("", &["micspam=loud".to_string()][..]));
        assert!(!fixed_line(&Fixed { name: "A".into(), arch: "-".into(), ..Default::default() }).contains("micspam"));
        let mut p = People::default();
        p.fixed.push(Fixed { name: "Bad".into(), arch: "-".into(), micspam: "always".into(), ..Default::default() });
        assert!(check(&p).iter().any(|x| x.text.contains("Mic spam is")));
    }

    #[test]
    fn named_bots_round_trip_and_are_who_the_game_says() {
        let text = real("people.ini");
        // no [people] in the shipped file, and none added on a save without named bots
        let doc = parse(&text);
        assert!(doc.people.fixed.is_empty());
        assert!(!doc.write(&doc.people).lines().any(|l| l.trim() == "[people]"));
        let mut p = doc.people.clone();
        p.fixed.push(Fixed { name: "Cliffe".into(), arch: "-".into(), traits: vec![Pair { key: "style".into(), value: "awper".into() }], aim: Some(85), reflexes: Some(75), aggression: Some(100), teamwork: None, sex: String::new(), voice: String::new(), micspam: String::new(), other: vec![] });
        p.fixed.push(Fixed { name: "bH|Vex".into(), arch: "just_plays".into(), traits: vec![Pair { key: "humor".into(), value: "dry".into() }, Pair { key: "hobby".into(), value: "wow".into() }], aim: Some(40), ..Default::default() });
        let out = doc.write(&p);
        assert!(out.contains("[people]\n; Named bots"), "{out}");
        assert!(out.contains("Cliffe|-|style=awper aim=85 reflexes=75 aggression=100\n"));
        assert!(out.contains("bH|Vex|just_plays|humor=dry hobby=wow aim=40\n"));
        let back = parse(&out);
        assert_eq!(back.people.fixed, p.fixed);
        assert_eq!(back.write(&back.people), out);
        assert!(check(&p).iter().all(|x| !x.error), "{:?}", check(&p));
        // who: the kind, the traits and the skill the aim means (a name with a bar is matched whole)
        let (a, t, h) = who(&p, "bH|Vex").unwrap();
        assert_eq!(p.archetypes[a].name, "just_plays");
        assert_eq!((TRAITS[4].1[t[4]], TRAITS[6].1[t[6]]), ("dry", "newbie"));
        assert_eq!(HOBBIES[h[0]], "wow");
        let (_, t, _) = who(&p, "[XyZ] Cliffe").unwrap();
        assert_eq!((TRAITS[9].1[t[9]], TRAITS[6].1[t[6]]), ("awper", "pro"));
        assert_eq!(who_json(&p, "Cliffe")["named"], true);
        assert_eq!(who_json(&p, "Somebody")["named"], false);
        // checks: an unknown kind is a note, a bad trait an error, too many an error
        let mut q = p.clone();
        q.fixed[0].arch = "nobody_kind".into();
        assert!(check(&q).iter().any(|x| !x.error && x.text.contains("nobody_kind")));
        q.fixed[0].traits.push(Pair { key: "humor".into(), value: "loud".into() });
        assert!(check(&q).iter().any(|x| x.error && x.at == "fixed:0"));
        q.fixed = (0..=MAX_PEOPLE).map(|i| Fixed { name: format!("n{i}"), arch: "-".into(), ..Default::default() }).collect();
        assert!(check(&q).iter().any(|x| x.error && x.text.contains("at most")));
    }

    /// Man or woman (Named bots' sex=, Names' [sex]): read, written back as read, an older file
    /// without them unchanged, and who_is goes by the choice ahead of [names] and the share
    #[test]
    fn a_man_or_a_woman_chosen_is_kept_and_wins() {
        let text = real("people.ini");
        let doc = parse(&text);
        assert!(doc.people.sexes.is_empty() && !doc.write(&doc.people).lines().any(|l| l.trim() == "[sex]"), "an older file gets no [sex]");
        assert_eq!(doc.write(&doc.people), text);
        let hints = name_hints(&doc);
        let mut p = doc.people.clone();
        p.fixed.push(Fixed { name: "[bH]Anna".into(), arch: "-".into(), sex: "man".into(), aim: Some(70), ..Default::default() });
        p.fixed.push(Fixed { name: "Zorblax".into(), arch: "-".into(), ..Default::default() });
        p.sexes.push(NameSex { name: "Dave".into(), sex: "woman".into() });
        p.sexes.push(NameSex { name: "GG|Quux".into(), sex: "man".into() });
        let out = doc.write(&p);
        assert!(out.contains("[bH]Anna|-|sex=man aim=70\n") && out.contains("\nZorblax|-|\n"), "{out}");
        assert!(out.contains("\n[sex]\n; A man or a woman") && out.contains("\nDave|woman\nGG|Quux|man\n"), "{out}");
        let back = parse(&out);
        assert_eq!((back.people.fixed.clone(), back.people.sexes.clone()), (p.fixed.clone(), p.sexes.clone()));
        assert_eq!(back.write(&back.people), out);
        assert!(check(&p).iter().all(|x| !x.error), "{:?}", check(&p));
        // the choice, at both ends of the slider and over a name that says otherwise; automatic as before
        for pct in [0, 100] {
            let w = |n: &str| who_is(&p, &hints, pct, n).unwrap().3;
            assert!(!w("[bH]Anna") && w("dave") && w("[x] Dave") && !w("GG|Quux"), "{pct}");
            assert_eq!(w("Zorblax"), pct == 100);
            assert_eq!(w("Maria"), pct > 0, "an unchosen Maria: [names]");
        }
        // older words: m / f read; a later [sex] line replaces, name|- takes it out; sex=maybe kept as it was
        let older = out.replace("Dave|woman\n", "Dave|f\nGone|woman\nGone|-\nDave|M\n").replace("Zorblax|-|", "Zorblax|-|sex=maybe");
        let o = parse(&older);
        assert_eq!(o.people.sexes.iter().map(|x| (x.name.as_str(), x.sex.as_str())).collect::<Vec<_>>(), vec![("Dave", "man"), ("GG|Quux", "man")]);
        let z = o.people.fixed.iter().find(|f| f.name == "Zorblax").unwrap();
        assert!(z.sex.is_empty() && z.other == vec!["sex=maybe".to_string()]);
        // checks: a bad word or name is refused
        let mut q = p.clone();
        q.fixed[0].sex = "robot".into();
        q.sexes.push(NameSex { name: "Bob\"".into(), sex: "man".into() });
        let errs: Vec<_> = check(&q).into_iter().filter(|x| x.error).collect();
        assert!(errs.iter().any(|x| x.at.starts_with("fixed:")) && errs.iter().any(|x| x.at == "names"), "{errs:?}");
    }

    /// F7-03: a named bot's kind and unknown words with a line break, a bar, a space or a quote are
    /// refused on save, and even unchecked (export) they never add a line or a field
    #[test]
    fn hostile_named_bots_never_split_a_line() {
        let doc = parse(&real("people.ini"));
        let mut p = doc.people.clone();
        p.fixed.push(Fixed { name: "Cliffe".into(), arch: "just_plays".into(), other: vec!["mood=sunny".into()], ..Default::default() });
        assert!(check(&p).iter().all(|x| !x.error), "{:?}", check(&p));
        for (arch, other) in [
            ("just_plays\n[archetypes]\nevil|1|f|-", "ok"),
            ("just plays", "ok"),
            ("just|plays", "ok"),
            ("just\"plays", "ok"),
            ("just=plays", "ok"),
            ("just;plays", "ok"),
            ("just_plays", "a\r\n[people]\r\nEvil|-|aim=100"),
            ("just_plays", "two words"),
            ("just_plays", "bar|word"),
            ("just_plays", "quo\"te"),
            ("just_plays", "semi;colon"),
            ("just_plays", "esc\u{1b}"),
            ("just_plays", ""),
        ] {
            let mut q = p.clone();
            q.fixed[0].arch = arch.into();
            q.fixed[0].other = vec![other.into()];
            assert!(check(&q).iter().any(|x| x.error && x.at == "fixed:0"), "{arch:?} {other:?}");
            // (what's written anyway, as an export would: still one line, three fields)
            q.fixed[0].name = "Cl\riffe\"".into();
            let line = fixed_line(&q.fixed[0]);
            assert!(!line.contains(['\r', '\n', '"', ';']) && !line.chars().any(char::is_control), "{line:?}");
            assert_eq!(line.matches('|').count(), 2, "{line:?}");
            let out = doc.write(&q);
            assert_eq!(out.lines().filter(|l| l.trim() == "[people]").count(), 1, "{out}");
            assert_eq!(out.lines().filter(|l| l.trim() == "[archetypes]").count(), doc.write(&doc.people).lines().filter(|l| l.trim() == "[archetypes]").count(), "{out}");
            assert!(!out.lines().any(|l| l.starts_with("Evil|")), "{out}");
        }
    }

    /// who() before 2.0's hobby list: the hobbies straight from the draws (r % 16)
    fn old_who(p: &People, name: &str) -> Option<(usize, [usize; 10], [usize; 2])> {
        let r = Rules::new(p);
        if r.weight.is_empty() {
            return None;
        }
        let mut bare = bare_name(name);
        let nb = name.as_bytes();
        if nb.len() > 1 && nb[0] == b'(' && nb[1].is_ascii_digit() {
            let n: u32 = name[1..].chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0);
            bare = format!("{bare}#{}", n + 1);
        }
        let seed = name_seed(&bare);
        let mut rnd = seed;
        let a = r.roll_arch(&mut rnd);
        let mut rnd = seed ^ 0x2545F491;
        let mut traits = [0usize; 10];
        for t in 0..10 {
            traits[t] = if r.fixed[a][t] >= 0 { r.fixed[a][t] as usize } else { r.roll(t, &mut rnd) };
        }
        let hc = 16;
        let mut hob = [0i32; 2];
        hob[0] = if r.hobby[a] >= 0 { r.hobby[a] } else { next_rand(&mut rnd) % hc };
        hob[1] = next_rand(&mut rnd) % hc;
        if hob[1] == hob[0] {
            hob[1] = (hob[1] + 1 + next_rand(&mut rnd) % (hc - 1)) % hc;
        }
        for tries in 0..12 {
            let has = |traits: &[usize; 10], hob: &[i32; 2], t: usize, v: usize| if t == HOBBY_T { hob[0] == v as i32 || hob[1] == v as i32 } else { traits[t] == v };
            let Some(&(ta, _, tb, _)) = r.conflicts.iter().find(|&&(ta, va, tb, vb)| has(&traits, &hob, ta, va) && has(&traits, &hob, tb, vb)) else { break };
            let mut t = tb;
            if t == HOBBY_T || r.fixed[a][t] >= 0 {
                t = ta;
                if t == HOBBY_T || r.fixed[a][t] >= 0 {
                    let h = if (tries & 1) == 1 && r.hobby[a] < 0 { 0 } else { 1 };
                    hob[h] = (hob[h] + 1) % hc;
                    if hob[h] == hob[1 - h] {
                        hob[h] = (hob[h] + 1) % hc;
                    }
                    continue;
                }
            }
            traits[t] = r.roll(t, &mut rnd);
        }
        // (the clan tag, as who() does)
        if r.fixed[a][7] < 0 {
            let tagged = name != bare && {
                let pos = name.find(bare.as_str());
                name.char_indices().any(|(i, c)| c.is_ascii_alphabetic() && !pos.is_some_and(|p| i >= p && i < p + bare.len()))
            };
            if tagged && (seed / 17) % 100 < 75 {
                traits[7] = 3;
            } else if !tagged && traits[7] == 3 {
                traits[7] = 0;
            }
        }
        Some((a, traits, [hob[0] as usize, hob[1] as usize]))
    }

    /// people.ini without its [hobbies] (every file before 2.0)
    /// The shipped people.ini with the list as it was before 2.0: the 16 at 10, and no pairs naming the new ones
    fn old16(ship: &str) -> String {
        let a = ship.find("[hobbies]\n").unwrap() + "[hobbies]\n".len();
        let b = a + ship[a..].find("\n\n").unwrap() + 1;
        let mut t = format!("{}{}{}", &ship[..a], HOBBIES.iter().map(|h| format!("{h}|10\n")).collect::<String>(), &ship[b..]);
        for (id, _, _) in MORE_HOBBIES {
            t = t.replace(&format!("age=kid hobby={id}\n"), "");
        }
        t
    }

    fn without_hobbies(text: &str) -> String {
        let a = text.find("[hobbies]\n").unwrap();
        let b = a + text[a..].find("\n\n").unwrap() + 2;
        format!("{}{}", &text[..a], &text[b..])
    }

    /// 2.0's hobbies: the shipped people.ini lists the 16 then MORE_HOBBIES, each with chat lines, ids the game
    /// reads (and bots type), at most 64 in all, the kids kept out of the grown-up ones
    #[test]
    fn shipped_hobbies_are_the_files_and_each_has_lines() {
        let text = real("people.ini");
        let p = parse(&text).people;
        assert_eq!(p.hobbies, Some(shipped_hobbies()));
        assert_eq!(game_hobbies(p.hobbies.as_deref()), shipped_hobbies(), "the game reads every one");
        assert!(shipped_hobbies().len() <= MAX_HOBBIES);
        let chat: String = ["botchat-social.ini", "botchat-replies.ini", "botchat-context.ini", "botchat-lobby.ini", "botchat-play.ini"].iter().map(|f| real(f)).collect();
        for (id, w, _) in MORE_HOBBIES {
            assert!(hobby_id_ok(id) && (1..=10).contains(&w), "{id}");
            let n = chat.lines().filter(|l| l.split('|').next().unwrap_or("").split_whitespace().any(|c| c == format!("hobby={id}"))).count();
            assert!(n >= 9, "{id}: {n} lines");
        }
        // every regular has two different hobbies; about half the draws keep their pre-2.0 hobby, the rest go to
        // the new ones, each about as often as its weight says
        let sixteen = parse(&old16(&text)).people;
        let (ids, old_ids) = (known_hobby_ids(&p), known_hobby_ids(&sixteen));
        let (mut kept, mut both, mut count) = (0usize, 0usize, std::collections::BTreeMap::<String, usize>::new());
        for n in &names(&real("regular_names.ini")) {
            let (_, _, h) = who(&p, n).unwrap();
            let (_, _, b) = who(&sixteen, n).unwrap();
            assert_ne!(h[0], h[1], "{n}");
            for k in 0..2 {
                *count.entry(ids[h[k]].clone()).or_default() += 1;
                kept += (ids[h[k]] == old_ids[b[k]]) as usize;
                both += 1;
            }
        }
        assert!(kept * 100 > both * 20 && kept * 100 < both * 60, "kept {kept} of {both}");
        // a host making one more common (gym 6 -> 12) only moves draws to it: every other draw stays
        let mut more = p.clone();
        more.hobbies.as_mut().unwrap().iter_mut().find(|h| h.id == "gym").unwrap().weight = 8;
        let (t0, t1) = (HobbyTable::new(game_hobbies(p.hobbies.as_deref())), HobbyTable::new(game_hobbies(more.hobbies.as_deref())));
        let gym = ids.iter().position(|x| x == "gym").unwrap();
        let (mut moved, mut draws) = (0, 0);
        for n in &names(&real("regular_names.ini")) {
            let seed = name_seed(&bare_name(n));
            for anchor in 0..16 {
                for slot in 0..2 {
                    let (a, b) = (t0.from(seed, anchor, slot), t1.from(seed, anchor, slot));
                    draws += 1;
                    if a != b {
                        moved += 1;
                        assert_eq!(b, gym, "{n} {anchor} {slot}: {} -> {}", ids[a], ids[b]);
                    }
                }
            }
        }
        assert!(moved > 0 && moved * 100 < draws * 5, "moved {moved} of {draws}");
        // (gm_people's selftest checks the same ticket)
        assert_eq!(hobby_ticket(12345, 0, name_seed("skate"), 3), 964448552);
        for (id, _, _) in MORE_HOBBIES {
            assert!(count.get(id).copied().unwrap_or(0) > 0, "{id}: {count:?}");
        }
        // (kids never get the grown-up ones: their own weight 0 for age=kid, not a never-together pair, which
        // would roll the kid's age again)
        let hobbies = p.hobbies.clone().unwrap();
        for id in ["college", "army", "mall", "poker", "djing", "beer", "divorce", "baby", "nightshift", "golf"] {
            let h = hobbies.iter().find(|h| h.id == id).unwrap();
            assert!(hobby_mods(&h.mods).contains(&(5, 0, 0)), "{id}: {}", h.mods);
        }
        // every hobby's own weights are words the game reads (HOBBY_MODS at most, trait=value:weight)
        for h in &hobbies {
            let n = h.mods.split_whitespace().count();
            assert!(n <= HOBBY_MODS && h.mods.split_whitespace().all(|w| w.contains('=') && w.contains(':')), "{}: {}", h.id, h.mods);
        }
        // a kid is never into college, an old-timer is into golf far more than a kid is
        let hints = name_hints(&parse(&text));
        let ids2 = known_hobby_ids(&p);
        let (mut kid_college, mut old_golf, mut olds, mut kid_golf, mut kids) = (0, 0, 0, 0, 0);
        for n in &names(&real("regular_names.ini")) {
            let (_, t, h, _) = who_is(&p, &hints, 10, n).unwrap();
            let into = |id: &str| ids2[h[0]] == id || ids2[h[1]] == id;
            if t[5] == 0 {
                kids += 1;
                kid_college += into("college") as usize;
                kid_golf += into("golf") as usize;
            }
            if t[5] == 3 {
                olds += 1;
                old_golf += into("golf") as usize;
            }
        }
        assert!(kids > 20 && olds > 20 && kid_college == 0 && kid_golf == 0 && old_golf * kids > kid_golf * olds && old_golf > 0, "kids {kids} college {kid_college}, olds {olds} golf {old_golf}");
    }

    /// Setup and a people.ini the person changed: Loner-Strike's new hobbies join their list once, after
    /// their own lines; one they take out isn't put back; a file without a list gets one (the 16 as the
    /// game had them, then the new ones); nothing else in the file changes, line ends included
    #[test]
    fn new_regions_join_an_unchanged_region_line() {
        let ship = real("people.ini");
        let new = ship.lines().find(|l| l.starts_with("region|")).unwrap();
        assert_eq!(new.split('|').nth(1).unwrap().split_whitespace().count(), TRAITS[8].1.len());
        // a file from before 2.0.1 that never changed the region weights (Windows line ends kept)
        let mine = "[weights]\r\nwarmth|25 50 25\r\nregion|25 12 10  6 7 6 6 5 5 5 4 4 5\r\nstyle|1 2\r\n[people]\r\nBob|-|region=uk\r\n";
        let out = add_new_regions(mine, &ship).unwrap();
        assert_eq!(out, mine.replace("region|25 12 10  6 7 6 6 5 5 5 4 4 5", new));
        assert_eq!(add_new_regions(&out, &ship), None);
        // their own mix stays (and still loads: the countries after dk aren't rolled)
        let own = "[weights]\nregion|100 0 0 0 0 0 0 0 0 0 0 0 0\n";
        assert_eq!(add_new_regions(own, &ship), None);
        let model = parse(own).people;
        assert!(check(&model).iter().all(|p| p.at != "weight:region"), "{:?}", check(&model));
    }

    #[test]
    fn new_hobbies_join_a_changed_file_once() {
        let ship = real("people.ini");
        let sixteen: Vec<String> = HOBBIES.iter().map(|s| s.to_string()).collect();
        // a 2.0 list of theirs: wow more common, metal out, their own skate
        let mine = ship.replace("wow|10\n", "wow|30\n").replace("metal|10\n", "skate|20\n").replace(&ship[ship.find("starcraft|").unwrap()..ship.find("\n[conflicts]").unwrap()], "");
        assert!(!mine.contains("starcraft|") && mine.contains("skate|20\n\n[conflicts]"), "{}", &mine[..2400]);
        let out = add_new_hobbies(&mine, &ship, &sixteen).unwrap();
        let p = parse(&out).people;
        let ids: Vec<String> = p.hobbies.clone().unwrap().into_iter().map(|h| h.id).collect();
        assert_eq!(&ids[..16], &["wc3", "wow", "halo", "school", "work", "cars", "music", "lan", "cz", "source", "awp", "sleep", "food", "girlfriend", "footy", "skate"]);
        assert_eq!(ids.len(), 16 + MORE_HOBBIES.len());
        assert!(!ids.contains(&"metal".to_string()), "one they took out stays out");
        assert!(out.contains("wow|30\nhalo|10\n") && out.contains("skate|20\nstarcraft|6|region=kr:16\ndiablo|6\n") && out.contains("birdwatching|1|age=old:3\n\n[conflicts]"));
        assert_eq!(out.replace(&ship[ship.find("starcraft|").unwrap()..ship.find("\n[conflicts]").unwrap()], ""), mine, "nothing else changes");
        // offered once: the next setup adds nothing, and one they took out since stays out
        let offered: Vec<String> = shipped_hobbies().into_iter().map(|h| h.id).collect();
        assert_eq!(add_new_hobbies(&out, &ship, &offered), None);
        assert_eq!(add_new_hobbies(&out.replace("gym|4|age=adult:7 age=kid:1\n", ""), &ship, &offered), None);
        // a file without [hobbies] (1.x, or never changed there): the 16 at 10 after [weights], then the new
        let old = without_hobbies(&ship);
        let out2 = add_new_hobbies(&old, &ship, &sixteen).unwrap();
        assert_eq!(parse(&out2).people.hobbies, Some(shipped_hobbies()));
        assert!(out2.contains("style|14 22 14 18 6 6 3 4 3 6 3\n\n[hobbies]\nwc3|10\n") && out2.contains("birdwatching|1|age=old:3\n\n[conflicts]"), "{}", &out2[..2400]);
        assert_eq!(out2, ship, "the same list as a fresh install");
        // CRLF stays CRLF; a [bH]Vex|-|... person line isn't a heading
        let crlf = mine.replace('\n', "\r\n");
        let out3 = add_new_hobbies(&crlf, &ship, &sixteen).unwrap();
        assert!(!out3.replace("\r\n", "").contains('\n') && out3.contains("skate|20\r\nstarcraft|6|region=kr:16\r\n"));
        let with_person = format!("{mine}\n[people]\n[bH]Vex|-|hobby=wow\n");
        assert!(add_new_hobbies(&with_person, &ship, &sixteen).unwrap().ends_with("[people]\n[bH]Vex|-|hobby=wow\n"));
        // the game's 64 at most
        let full: String = (0..100).map(|i| format!("own{i}|5\n")).collect();
        let crowded = format!("[hobbies]\n{full}[conflicts]\n");
        let out4 = add_new_hobbies(&crowded, &ship, &sixteen).unwrap();
        assert_eq!(parse(&out4).people.hobbies.unwrap().len(), MAX_HOBBIES);
    }

    #[test]
    fn hobbies_round_trip_and_older_files_keep_working() {
        let text = real("people.ini");
        let doc = parse(&text);
        assert_eq!(doc.people.hobbies, Some(shipped_hobbies()));
        assert_eq!(doc.write(&doc.people), text);
        // (a file from before 2.0: no list, and no pairs naming 2.0's hobbies, which it doesn't know)
        let mut old = without_hobbies(&text);
        for (id, _, _) in MORE_HOBBIES {
            old = old.replace(&format!("age=kid hobby={id}\n"), "");
        }
        assert!(!old.contains("\n[hobbies]\n") && old.contains("\n[conflicts]\n"));
        let d = parse(&old);
        assert_eq!(d.people.hobbies, None);
        assert_eq!(d.write(&d.people), old, "an older file stays as it was");
        assert!(check(&d.people).iter().all(|x| !x.error), "{:?}", check(&d.people).into_iter().filter(|x| x.error).collect::<Vec<_>>());
        // a list for a file without one goes after [weights]
        let mut p = d.people.clone();
        p.hobbies = Some(builtin_hobbies());
        let out = d.write(&p);
        assert!(out.contains("style|14 22 14 18 6 6 3 4 3 6 3\n\n[hobbies]\nwc3|10\n"), "{}", &out[..1600]);
        assert!(out.contains("girlfriend|10\nfooty|10\nmetal|10\n\n[conflicts]"));
        assert_eq!(parse(&out).people, p);
        // a file saved before hobbies stopped being for men or women (U-038): its "|man", "|woman" and
        // "|-" are read past, every hobby is kept, and the next save writes them without
        let older = text.replace("wc3|10\n", "wc3|10|-\n").replace("girlfriend|10|age=teen:12 age=old:3\n", "girlfriend|10|man\n").replace("metal|10\n", "metal|10|woman\nknitting|25|woman\n");
        assert!(older.contains("girlfriend|10|man\n") && older.contains("knitting|25|woman\n"));
        let d3 = parse(&older);
        let mut want = shipped_hobbies();
        want.iter_mut().find(|h| h.id == "girlfriend").unwrap().mods.clear();
        want.insert(16, Hobby::new("knitting", 25));
        assert_eq!(d3.people.hobbies, Some(want));
        assert!(check(&d3.people).iter().all(|x| !x.error), "{:?}", check(&d3.people));
        let again = d3.write(&d3.people);
        assert!(again.contains("\ngirlfriend|10\n") && again.contains("\nknitting|25\n") && !again.contains("|man") && !again.contains("|woman"), "{again}");
        // a hobby given by number in an older file reads as its id
        let d2 = parse(&old.replace("hobby=wow\n", "hobby=1\n"));
        assert!(d2.people.archetypes.iter().any(|a| a.fixed.contains(&Pair { key: "hobby".into(), value: "wow".into() })));
    }

    #[test]
    fn everyone_keeps_the_hobbies_their_names_gave_them() {
        // (the list as it was before 2.0's new ones: the 16)
        let text = old16(&real("people.ini"));
        assert_eq!(parse(&text).people.hobbies, Some(builtin_hobbies()));
        let names = names(&real("regular_names.ini"));
        for t in [text.clone(), without_hobbies(&text), text.replace("|10|", "|3|")] {
            let p = parse(&t).people;
            for n in &names {
                assert_eq!(who(&p, n), old_who(&p, n), "{n}");
            }
        }
        assert!(names.len() > 1000);
    }

    #[test]
    fn own_hobbies_change_as_few_bots_as_they_can() {
        let base = parse(&real("people.ini")).people;
        let names = names(&real("regular_names.ini"));
        let ids = |p: &People| known_hobby_ids(p);
        let mut p = base.clone();
        let list = p.hobbies.as_mut().unwrap();
        list.retain(|h| h.id != "metal");
        list.iter_mut().find(|h| h.id == "wow").unwrap().weight = 20;
        list.push(Hobby::new("skate", 20));
        list.push(Hobby::new("knitting", 10));
        list.push(Hobby::new("never", 0));
        // (as the page does when one is taken out: the metalhead kind rolls its hobbies now)
        for a in p.archetypes.iter_mut() {
            a.fixed.retain(|f| !(f.key == "hobby" && f.value == "metal"));
        }
        assert!(check(&p).iter().all(|x| !x.error), "{:?}", check(&p));
        let (pi, bi) = (ids(&p), ids(&base));
        let (mut kept, mut both, mut count) = (0, 0, std::collections::BTreeMap::<String, usize>::new());
        for n in &names {
            let (_, _, h) = who(&p, n).unwrap();
            let (_, _, b) = who(&base, n).unwrap();
            for k in 0..2 {
                *count.entry(pi[h[k]].clone()).or_default() += 1;
                if pi[h[k]] == bi[b[k]] {
                    kept += 1;
                }
                both += 1;
            }
            assert_ne!(h[0], h[1], "{n}");
        }
        assert!(!count.contains_key("metal") && !count.contains_key("never"), "{count:?}");
        assert!(count["skate"] > count["cars"], "{count:?}");
        assert!(kept * 100 > both * 70, "kept {kept} of {both}");
        // making skate more common: every draw that gave skate still does (hobby_from; a second hobby that
        // landed on the first, or a conflict's next one, is picked again from the list as it is)
        let mut more = p.clone();
        more.hobbies.as_mut().unwrap().iter_mut().find(|h| h.id == "skate").unwrap().weight = 40;
        let skate = pi.iter().position(|x| x == "skate").unwrap();
        let (t20, t40) = (HobbyTable::new(game_hobbies(p.hobbies.as_deref())), HobbyTable::new(game_hobbies(more.hobbies.as_deref())));
        let mut had = 0;
        for n in &names {
            let seed = name_seed(&bare_name(n));
            for anchor in 0..16 {
                if t20.from(seed, anchor, 1) == skate {
                    had += 1;
                    assert_eq!(t40.from(seed, anchor, 1), skate, "{n} {anchor}");
                }
            }
        }
        assert!(had > 100, "{had}");
        // hobbies aren't for men or women (U-038): the share of women is the same as with Loner-Strike's
        // own list, bots' hobbies are the same whatever the share, and both men and women are into
        // knitting and girlfriend; at 0% nobody is a woman
        let hints = name_hints(&parse(&real("people.ini")));
        let knit = pi.iter().position(|x| x == "knitting").unwrap();
        let gf = pi.iter().position(|x| x == "girlfriend").unwrap();
        for pct in [10, 0, 100] {
            let (mut women, mut base_women, mut knit_w, mut knit_m, mut gf_w, mut gf_m) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
            for n in &names {
                let (_, _, h, w) = who_is(&p, &hints, pct, n).unwrap();
                assert_eq!(h, who_is(&p, &hints, 50, n).unwrap().2, "{n}: hobbies don't follow the share");
                if h.contains(&knit) {
                    if w { knit_w += 1 } else { knit_m += 1 }
                }
                if h.contains(&gf) {
                    if w { gf_w += 1 } else { gf_m += 1 }
                }
                women += w as usize;
                base_women += who_is(&base, &hints, pct, n).unwrap().3 as usize;
            }
            assert_eq!(women, base_women, "{pct}%: the same women whatever hobbies there are");
            match pct {
                0 => assert!(women == 0 && knit_m > 0 && gf_m > 0, "{women} {knit_m} {gf_m}"),
                10 => assert!(knit_w > 0 && knit_m > 0 && gf_w > 0 && gf_m > 0, "{knit_w} {knit_m} {gf_w} {gf_m}"),
                // (a [names] word that says "man" still makes a man)
                _ => assert!(knit_w > 0 && gf_w > 0, "{women} {knit_w} {gf_w}"),
            }
        }
        // a name that says so wins; else the share
        assert!(!decide_woman(&hints, 100, "[XyZ] Dave"));
        assert!(decide_woman(&hints, 100, "Zorblax") && !decide_woman(&hints, 0, "Zorblax"));
    }

    #[test]
    fn hobby_checks_and_uses() {
        let base = parse(&real("people.ini")).people;
        let mut p = base.clone();
        let list = p.hobbies.as_mut().unwrap();
        list.push(Hobby::new("Bad Id", 5));
        list.push(Hobby::new("wc3", 5));
        list.push(Hobby::new("loud", 101));
        let errs: Vec<String> = check(&p).into_iter().filter(|x| x.error).map(|x| x.at).collect();
        let n = shipped_hobbies().len();
        for want in [format!("hobby:{n}"), format!("hobby:{}", n + 1), format!("hobby:{}", n + 2)] {
            assert!(errs.iter().any(|e| *e == want), "{want} in {errs:?}");
        }
        // fewer than two to roll
        let mut q = base.clone();
        q.hobbies = Some(vec![Hobby::new("one", 5), Hobby::new("two", 0)]);
        assert!(check(&q).iter().any(|x| x.error && x.at == "hobbies"));
        // wow taken out while kinds, a pair and a named bot name it
        let mut r = base.clone();
        r.hobbies.as_mut().unwrap().retain(|h| h.id != "school");
        r.fixed.push(Fixed { name: "Kid".into(), arch: "-".into(), traits: vec![Pair { key: "hobby".into(), value: "school".into() }], ..Default::default() });
        let u = hobby_uses_in(&r, "school");
        assert_eq!(u["kinds"], json!(["school_kid"]));
        assert_eq!(u["pairs"].as_array().unwrap().len(), 1);
        assert_eq!(u["named"], json!(["Kid"]));
        // (one of Loner-Strike's own stays known to the game, so a named bot into it keeps it; one of
        // the host's own taken out is gone)
        let errs: Vec<String> = check(&r).into_iter().filter(|x| x.error).map(|x| x.text).collect();
        assert!(!errs.iter().any(|e| e.contains("school")), "{errs:?}");
        r.fixed.push(Fixed { name: "Sk8".into(), arch: "-".into(), traits: vec![Pair { key: "hobby".into(), value: "skate".into() }], ..Default::default() });
        let errs: Vec<String> = check(&r).into_iter().filter(|x| x.error).map(|x| x.text).collect();
        assert!(errs.iter().any(|e| e.contains("no hobby called \"skate\"")), "{errs:?}");
        let (_, _, h) = who(&r, "Kid").unwrap();
        assert_eq!(known_hobby_ids(&r)[h[0]], "school");
    }

    #[test]
    fn saving_hobby_words_writes_the_chat_file() {
        let root = std::env::temp_dir().join(format!("ls-people-words-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let f = Files { cfg: root.join("cfg"), data: root.join("data"), app: root.join("app"), label: "test".into() };
        std::fs::create_dir_all(&f.cfg).unwrap();
        std::fs::write(f.people(), real("people.ini")).unwrap();
        std::fs::write(f.cfg.join("botchat.ini"), "[greet]\n*|hi\n").unwrap();
        std::fs::write(f.cfg.join("botchat-user.ini"), "[greet]\nhobby=metal|yo\n").unwrap();
        let mut p = parse(&real("people.ini")).people;
        let metal = p.hobbies.as_mut().unwrap().iter_mut().find(|h| h.id == "metal").unwrap();
        metal.id = "heavy_metal".into();
        // (the page moves what names it along: here the metalhead kind)
        for a in p.archetypes.iter_mut() {
            for f in a.fixed.iter_mut().filter(|f| f.key == "hobby" && f.value == "metal") {
                f.value = "heavy_metal".into();
            }
        }
        let req = SaveReq { people: Some(p), words: vec![WordChange { lang: "en".into(), hobby: "heavy_metal".into(), word: "heavy metal".into() }], renamed_hobbies: vec![("metal".into(), "heavy_metal".into())], ..Default::default() };
        let wrote = save(&f, &req).unwrap();
        assert_eq!(wrote, vec!["people", "words"]);
        let chat = std::fs::read_to_string(f.cfg.join("botchat-user.ini")).unwrap();
        assert!(chat.contains("hobby=heavy_metal|yo") && chat.contains("[_hobby]\n*|heavy_metal=heavy metal\n"), "{chat}");
        // taken out: its words go, the line stays
        let mut p2 = parse(&std::fs::read_to_string(f.people()).unwrap()).people;
        p2.hobbies.as_mut().unwrap().retain(|h| h.id != "heavy_metal");
        for a in p2.archetypes.iter_mut() {
            a.fixed.retain(|f| !(f.key == "hobby" && f.value == "heavy_metal"));
        }
        let wrote = save(&f, &SaveReq { people: Some(p2), removed_hobbies: vec!["heavy_metal".into()], ..Default::default() }).unwrap();
        assert_eq!(wrote, vec!["people", "words"]);
        let chat = std::fs::read_to_string(f.cfg.join("botchat-user.ini")).unwrap();
        assert!(!chat.contains("heavy metal") && chat.contains("hobby=heavy_metal|yo"), "{chat}");
        std::fs::remove_dir_all(&root).ok();
    }

    /// U-005, U-007, U-041: a word the game can't use stops the whole save before anything is written
    /// (named by the hobby's English name, with the limit); renames in a chain come out right; Put back
    /// takes the chat files back with people.ini, or only the hobby names when they changed since.
    #[test]
    fn hobby_saves_are_all_or_nothing_and_put_back_covers_the_chat_files() {
        let root = std::env::temp_dir().join(format!("ls-people-allornothing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let f = Files { cfg: root.join("cfg"), data: root.join("data"), app: root.join("app"), label: "test".into() };
        std::fs::create_dir_all(f.cfg.join("botchat/ru")).unwrap();
        let text = real("people.ini").replace("metal|10\n", "metal|10\nskate|10\nbmx|10\n");
        std::fs::write(f.people(), &text).unwrap();
        std::fs::write(f.cfg.join("botchat.ini"), "[greet]\n*|hi\n").unwrap();
        let chat0 = "[greet]\nhobby=skate|yo skaters\nhobby=bmx|bmx crew\n[_hobby]\n*|skate=skateboarding\n";
        std::fs::write(f.cfg.join("botchat-user.ini"), chat0).unwrap();
        let p0 = parse(&text).people;
        // skate -> boarding (the page renamed it twice: one rename from the id on disk), bmx -> skate
        let mut p = p0.clone();
        for h in p.hobbies.as_mut().unwrap().iter_mut() {
            if h.id == "skate" {
                h.id = "boarding".into();
            } else if h.id == "bmx" {
                h.id = "skate".into();
            }
        }
        let renamed = vec![("bmx".to_string(), "skate".to_string()), ("skate".to_string(), "boarding".to_string())];
        // a word the game can't use: nothing written, and the message says whose word and the limit
        for (lang, word, says) in [("ru", "скейтбординг и всякие трюки на рампе", "at most 40 bytes"), ("en", "café", "plain letters"), ("de", "a\u{2}b", "control characters")] {
            let req = SaveReq { people: Some(p.clone()), renamed_hobbies: renamed.clone(), words: vec![WordChange { lang: lang.into(), hobby: "boarding".into(), word: word.into() }], ..Default::default() };
            let e = save(&f, &req).unwrap_err();
            assert!(e.starts_with("Not saved: what bots call boarding in ") && e.contains(says), "{e}");
            assert_eq!(std::fs::read_to_string(f.people()).unwrap(), text, "people.ini untouched");
            assert_eq!(std::fs::read_to_string(f.cfg.join("botchat-user.ini")).unwrap(), chat0, "the chat file untouched");
            assert!(!f.cfg.join("botchat/ru/botchat-user.ini").exists());
            assert!(backups(&f.app, "people.ini").is_empty());
        }
        // (the English word names it when there is one)
        let req = SaveReq { people: Some(p.clone()), words: vec![WordChange { lang: "en".into(), hobby: "boarding".into(), word: "boarding".into() }, WordChange { lang: "ru".into(), hobby: "boarding".into(), word: "{x}".into() }], ..Default::default() };
        assert!(save(&f, &req).unwrap_err().contains("what bots call boarding in Russian"));
        // a good save: people.ini, the chat lines follow both renames at once, Russian's file new
        let req = SaveReq { people: Some(p.clone()), renamed_hobbies: renamed.clone(), words: vec![WordChange { lang: "ru".into(), hobby: "boarding".into(), word: "скейт".into() }], ..Default::default() };
        assert_eq!(save(&f, &req).unwrap(), vec!["people", "words"]);
        let chat1 = std::fs::read_to_string(f.cfg.join("botchat-user.ini")).unwrap();
        assert!(chat1.contains("hobby=boarding|yo skaters") && chat1.contains("hobby=skate|bmx crew") && chat1.contains("*|boarding=skateboarding"), "{chat1}");
        assert!(std::fs::read_to_string(f.cfg.join("botchat/ru/botchat-user.ini")).unwrap().contains("*|boarding=скейт"));
        // Put back: people.ini, English's lines and words as they were, Russian's file gone again
        let r = restore(&f).unwrap();
        assert_eq!(r, Restored { chat: vec!["en".into(), "ru".into()], changed_since: vec![] });
        assert_eq!(std::fs::read_to_string(f.people()).unwrap(), text);
        assert_eq!(std::fs::read_to_string(f.cfg.join("botchat-user.ini")).unwrap(), chat0);
        assert!(!f.cfg.join("botchat/ru/botchat-user.ini").exists());
        // again, then Bot chat saves more lines before Put back: only the hobby names go back
        save(&f, &req).unwrap();
        let mut mine = super::super::botchat::read_user(&f.chat(), "en").unwrap().mine;
        mine.lines.push(super::super::botchat::MyLine { section: "greet".into(), cond: "*".into(), text: "sup".into() });
        super::super::botchat::write_mine(&f.chat(), "en", &mine).unwrap();
        let r = restore(&f).unwrap();
        assert_eq!(r.changed_since, vec!["en".to_string()]);
        let chat2 = std::fs::read_to_string(f.cfg.join("botchat-user.ini")).unwrap();
        assert!(chat2.contains("hobby=skate|yo skaters") && chat2.contains("hobby=bmx|bmx crew") && chat2.contains("*|sup"), "{chat2}");
        std::fs::remove_dir_all(&root).ok();
    }

    /// U-042: Career's people and bot friends written into a hobby are listed before it's taken out
    #[test]
    fn hobby_uses_name_career_players_and_bot_friends() {
        let root = std::env::temp_dir().join(format!("ls-people-elsewhere-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let friends = root.join("botfriends.json");
        std::fs::write(&friends, r#"{"version":1,"friends":[{"id":"f1","card":{"name":"Pip","traits":"talk=chatty hobby=work"}},{"id":"f2","card":{"name":"Zed","traits":"hobby=cars"}}]}"#).unwrap();
        let (career, fr) = hobby_uses_elsewhere("work", &root.join("careers"), &friends);
        for want in ["Mara", "Sable", "Ethan007"] {
            assert!(career.iter().any(|c| c.starts_with(&format!("{want} ("))), "{want} in {career:?}");
        }
        assert_eq!(fr, vec!["Pip".to_string()]);
        let (career, _) = hobby_uses_elsewhere("music", &root.join("careers"), &friends);
        assert!(career.iter().any(|c| c.starts_with("Vex (")), "{career:?}");
        let (career, fr) = hobby_uses_elsewhere("knitting", &root.join("careers"), &friends);
        assert!(career.is_empty() && fr.is_empty());
        std::fs::remove_dir_all(&root).ok();
    }

    const BP: &str = "Default\n\tSkill = 50\n\tAggression = 50\n\tReactionTime = 0.3\n\tTeamwork = 75\nEnd\nTemplate Elite\n\tSkill = 100\n\tAggression = 100\n\tReactionTime = 0.2\nEnd\nTemplate Sniper\n\tWeaponPreference = awp\nEnd\nElite+Sniper Cliffe\nEnd\nElite Minh\nEnd\nElite Dave2004\nEnd\nElite Pal\nEnd\n";

    #[test]
    fn a_botprofile_comes_in_without_overwriting_anyone() {
        let mut p = parse(&real("people.ini")).people;
        p.fixed.push(Fixed { name: "Minh".into(), arch: "-".into(), aim: Some(10), ..Default::default() });
        let mut friends = crate::botfriends::Store::default();
        friends.friends.push(crate::botfriends::Friend { id: "f1".into(), card: crate::career::rosters::PlayerFile { name: "Pal".into(), ..Default::default() }, ..Default::default() });
        let names = vec!["Alpha".to_string(), "Cliffe".to_string()];
        let v = bp_preview(BP, &p, &names, &friends);
        let st = |n: &str| v["bots"].as_array().unwrap().iter().find(|b| b["name"] == n).unwrap().clone();
        assert_eq!(st("Cliffe")["status"], "new");
        assert_eq!(st("Cliffe")["inNames"], true);
        assert_eq!(st("Cliffe")["fixed"]["aim"], 85);
        assert_eq!(st("Cliffe")["level"], "pro");
        assert_eq!(st("Minh")["status"], "named");
        assert_eq!(st("Minh")["was"]["aim"], 10);
        assert_eq!(st("Pal")["status"], "friend");
        assert_eq!(st("Dave2004")["status"], "bad");
        assert_eq!(v["counts"]["new"], 1);
        assert_eq!(v["unused"].as_array().unwrap().len(), 9);
        // everything new, names added: Minh stays as he was, the friend and the bad name are skipped
        let mut q = p.clone();
        let (e, done) = bp_apply(&mut q, &names, &BpImportReq { text: BP.into(), ..Default::default() }, &friends).unwrap();
        assert_eq!(done["added"], json!(["Cliffe"]));
        assert_eq!(done["skipped"].as_array().unwrap().len(), 3);
        assert!(e.added.is_empty(), "Cliffe is in the names already");
        assert_eq!(q.fixed.iter().find(|f| f.name == "Minh").unwrap().aim, Some(10));
        assert_eq!(q.fixed.iter().find(|f| f.name == "Cliffe").unwrap().traits[0].value, "awper");
        // replacing needs the name; only these names needs replaceNames
        let mut q = p.clone();
        let req = BpImportReq { text: BP.into(), replace: vec!["minh".into()], names: "only".into(), ..Default::default() };
        assert!(bp_apply(&mut q.clone(), &names, &req, &friends).is_err());
        let (e, done) = bp_apply(&mut q, &names, &BpImportReq { replace_names: true, ..req }, &friends).unwrap();
        assert_eq!(done["replaced"], json!(["Minh"]));
        assert_eq!(q.fixed.iter().filter(|f| f.name == "Minh").count(), 1);
        assert_eq!(q.fixed.iter().find(|f| f.name == "Minh").unwrap().aim, Some(85));
        assert_eq!((e.removed, e.added), (vec!["Alpha".to_string()], vec!["Minh".to_string()]));
        // only some
        let mut q = p.clone();
        let (_, done) = bp_apply(&mut q, &names, &BpImportReq { text: BP.into(), only: vec!["Minh".into()], names: "none".into(), ..Default::default() }, &friends).unwrap();
        assert_eq!(done["added"], json!([]));
        assert!(bp_apply(&mut q, &names, &BpImportReq { text: "Default\nEnd\n".into(), ..Default::default() }, &friends).is_err());
    }

    /// The UI's fixtures (tests/fixtures/people/botprofile-*.json) are what the app answers for
    /// Loner-Strike's own CS 1.6 BotProfile.db and a shared-looking one (shared-BotProfile.db),
    /// against the shipped people with one named bot, one friend and a few names.
    /// LS_WRITE_FIXTURES=1 writes them again.
    #[test]
    fn the_ui_preview_fixtures_are_what_the_app_answers() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/tests/fixtures/people");
        let mut p = parse(&real("people.ini")).people;
        p.fixed.push(Fixed { name: "Ash".into(), arch: "-".into(), aim: Some(60), reflexes: Some(50), ..Default::default() });
        p.fixed.push(Fixed { name: "Minh".into(), arch: "-".into(), aim: Some(62), ..Default::default() });
        let mut friends = crate::botfriends::Store::default();
        friends.friends.push(crate::botfriends::Friend { id: "f1".into(), card: crate::career::rosters::PlayerFile { name: "Bolt".into(), ..Default::default() }, ..Default::default() });
        let names: Vec<String> = ["Alpha", "Blaze", "Crackle"].iter().map(|s| s.to_string()).collect();
        let shared = std::fs::read_to_string(dir.join("shared-BotProfile.db")).unwrap();
        for (name, text, file) in [("own", crate::setup::botprofile::generate(), "BotProfile.db"), ("shared", shared, "shared-BotProfile.db")] {
            let mut v = bp_preview(&text, &p, &names, &friends);
            v["file"] = json!(file);
            v["text"] = json!("");
            let path = dir.join(format!("botprofile-{name}.json"));
            if std::env::var_os("LS_WRITE_FIXTURES").is_some() {
                std::fs::write(&path, serde_json::to_string_pretty(&v).unwrap() + "\n").unwrap();
            }
            let fx: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(fx, v, "botprofile-{name}.json: run with LS_WRITE_FIXTURES=1 to write it again");
        }
    }

    /// A real BotProfile.db's preview as the page gets it (LS_BOTPROFILE_FILE in, LS_PREVIEW_OUT
    /// out): for screenshots with the stock Condition Zero file, which isn't in the repository.
    #[test]
    #[ignore]
    fn write_a_real_preview() {
        let (Ok(inp), Ok(out)) = (std::env::var("LS_BOTPROFILE_FILE"), std::env::var("LS_PREVIEW_OUT")) else { return };
        let text = crate::sys::read_latin1(Path::new(&inp)).unwrap();
        let p = parse(&real("people.ini")).people;
        let mut v = bp_preview(&text, &p, &names(&real("regular_names.ini")), &crate::botfriends::Store::default());
        v["file"] = json!(Path::new(&inp).file_name().unwrap().to_string_lossy());
        v["text"] = json!("");
        std::fs::write(out, serde_json::to_string_pretty(&v).unwrap()).unwrap();
    }
}
