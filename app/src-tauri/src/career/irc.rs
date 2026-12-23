//! The Locker room as the IRC client it looks like (owner review, 2026-12-22): who a line is said
//! to, who answers it, and the private message windows (queries).
//!
//! - **Addressing is in the line, never a hidden pick** (the nick picked in the list only shows who
//!   they are): `@nick` anywhere, `nick:` / `nick,` at the start (`a, b: ...` and `@a @b ...` too),
//!   or a plain name anywhere in the sentence: any case, without the clan tag, leetspeak, the part
//!   before an underscore or the digits ("jay" for jay_z, "ethan" for Ethan007), a prefix of most of
//!   it ("squish"), a close typo ("sabel"). A query (the channel is a person's id) is theirs alone.
//! - **Who answers** (`repliers`): the ones addressed, in the order named (at most `MAX_REPLIES`);
//!   someone only talked about in that line may chime in. A line to nobody goes to whoever fits it
//!   (`fitting`): the topic against each member's position, gun, hobbies, humor, warmth and age, the
//!   caller for plans, who's been talking here, how chatty they are (talk=chatty..silent), a sulk;
//!   a seeded pick per line, so it varies; a greeting or a question to everyone gets two or three.
//!   An @nick nobody goes by, or someone who isn't in the channel, gets nobody else's answer: the
//!   page says so the IRC way ("No such nick/channel", "isn't on #...").
//! - **Your lines keep who they name** (args `to`: the ids, `at`: [first char, chars, id] for each
//!   name in the text as kept), so the log highlights them after a restart; their reply to a line
//!   that named them carries `to: ["you"]` (the nick highlight).
//! - **Commands** (`command`): /me, /msg nick text, /query nick [text], /close. The page handles
//!   its own (/help, /whois) and says "Unknown command" for the rest; the route refuses them too.
//! - **Queries** stay in the career (extra "queries": open [ids], closed {id: the last message n
//!   when it was closed}): there after a restart, closed with /close or ×, and back with a new line
//!   from them or when you open one again.

use super::save::{Career, Player};
use serde_json::{json, Map, Value};

/// The most people answering one line
pub const MAX_REPLIES: usize = 3;

/// Whether `chan` is a private message window (a query: a person's id, not a "#channel")
pub fn is_query(chan: &str) -> bool {
    !chan.starts_with('#')
}

/// A bot (a co-op friend's player answers for himself)
fn bot(p: &Player) -> bool {
    !super::coop::is_human(p)
}

/// Who's in a channel: your clan's players in #clan; in another channel your clan's players and
/// anyone who has spoken there; in a query, that person
pub fn members<'a>(c: &'a Career, chan: &str) -> Vec<&'a Player> {
    if is_query(chan) {
        return c.player(chan).into_iter().collect();
    }
    let mut v: Vec<&Player> = c.players.iter().filter(|p| p.clan == c.clan.id).collect();
    if chan != "#clan" {
        for m in c.messages.iter().filter(|m| m.chan == chan) {
            if let Some(p) = c.player(&m.who) {
                if !v.iter().any(|q| q.id == p.id) {
                    v.push(p);
                }
            }
        }
    }
    v
}

// ---------------------------------------------------------------------------------------------
// names

/// Lowercase letters and digits only
fn plain(s: &str) -> String {
    s.chars().flat_map(|c| c.to_lowercase()).filter(|c| c.is_alphanumeric()).collect()
}

/// Leetspeak read as letters ("n00b" "noob", "$able" "sable")
fn unleet(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            '0' => 'o',
            '1' => 'i',
            '3' => 'e',
            '4' => 'a',
            '5' | '$' => 's',
            '7' => 't',
            '8' => 'b',
            c => c,
        })
        .collect()
}

/// The runs of letters in a lowercase name ("xx_sniper_xx" xx, sniper, xx; "ethan007" ethan)
fn letter_runs(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// A name without what's in brackets ("[aSc]Vex" "Vex", "Jace (lurk)" "Jace")
fn untagged(s: &str) -> String {
    let mut out = String::new();
    let mut depth = 0i32;
    for c in s.chars() {
        match c {
            '[' | '(' | '{' | '<' => depth += 1,
            ']' | ')' | '}' | '>' => depth = (depth - 1).max(0),
            c if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// Common chat words a part of a name, a prefix or a typo never stands for (a whole name still does)
const STOP: &[&str] = &[
    "about", "after", "again", "all", "and", "any", "anyone", "are", "back", "bad", "been", "best", "big", "but", "can", "cant", "clan", "come", "could", "day", "did", "dont", "down", "even", "fine", "for", "from", "game", "games", "get", "gg", "going", "gonna", "good", "got", "guys", "had", "has", "have", "hey", "him", "his", "how", "into", "its", "just", "know", "last", "lets", "like", "lol", "long", "look", "lose", "lost", "love", "made", "make", "man", "map", "match", "maybe", "more", "much", "need", "never", "new", "next", "nice", "night", "not", "now", "off", "okay", "one", "only", "our", "out", "over", "play", "played", "plays", "really", "right", "round", "said", "same", "say", "scrim", "see", "she", "should", "some", "sure", "take", "team", "than", "thanks", "that", "the", "their", "them", "then", "there", "they", "think", "this", "time", "today", "tonight", "too", "two", "very", "want", "was", "way", "week", "well", "were", "what", "when", "where", "who", "why", "will", "win", "with", "won", "would", "yeah", "yes", "you", "your", "yours",
];

/// Words that are never a name here (you are "you" on this network)
const NEVER: &[&str] = &["you", "u", "me", "i", "we", "us", "ya", "yo"];

/// The ways a name is written, each with how sure a match on it is (100 the whole name)
fn forms(c: &Career, p: &Player) -> Vec<(String, u8)> {
    let mut out: Vec<(String, u8)> = Vec::new();
    fn push(out: &mut Vec<(String, u8)>, s: String, score: u8) {
        if s.chars().count() >= 2 && !out.iter().any(|(f, _)| *f == s) {
            out.push((s, score));
        }
    }
    let tag = plain(if p.clan == c.clan.id { &c.clan.tag } else { c.others.iter().find(|o| o.id == p.clan).map_or("", |o| o.tag.as_str()) });
    push(&mut out, plain(&p.name), 100);
    push(&mut out, plain(&unleet(&p.name)), 98);
    let bare = untagged(&p.name);
    push(&mut out, plain(&bare), 95);
    for (low, base) in [(bare.to_lowercase(), 0u8), (unleet(&bare), 2u8)] {
        let runs: Vec<String> = letter_runs(&low).into_iter().filter(|r| *r != tag).collect();
        if runs.len() > 1 {
            push(&mut out, runs.concat(), 92 - base);
        }
        for (i, r) in runs.iter().enumerate() {
            if r.chars().count() >= 3 && !STOP.contains(&r.as_str()) {
                push(&mut out, r.clone(), (if i == 0 { 88 } else { 82 }) - base);
            }
        }
    }
    out
}

/// Optimal string alignment distance (a swap of two letters is one), on characters
fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for j in 0..=b.len() {
        d[0][j] = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = v;
        }
    }
    d[a.len()][b.len()]
}

/// How well one written word stands for a form of a name (0: not at all)
fn word_score(w: &str, form: &str, score: u8) -> u8 {
    if w == form {
        return score;
    }
    let (wl, fl) = (w.chars().count(), form.chars().count());
    if wl < 4 || STOP.contains(&w) || score < 82 {
        return 0;
    }
    // most of it ("squish" for squishy)
    if form.starts_with(w) && wl * 10 >= fl * 6 {
        return 70;
    }
    // a close typo, never one that changes the first letter ("than" isn't "ethan")
    if fl >= 5 && w.chars().next() == form.chars().next() && distance(w, form) <= if fl >= 8 { 2 } else { 1 } {
        return 60;
    }
    0
}

/// The ways one written token reads (whole, leetspeak, without a tag, its parts)
fn readings(tok: &str) -> Vec<String> {
    let mut v = vec![plain(tok), plain(&unleet(tok)), plain(&untagged(tok))];
    for part in tok.split(|c: char| !c.is_alphanumeric() && c != '$') {
        if !part.is_empty() {
            v.push(plain(part));
            v.push(plain(&unleet(part)));
        }
    }
    v.retain(|s| !s.is_empty());
    v.dedup();
    v
}

/// The one of `among` a written token stands for, at least `min` sure; a tie that isn't a whole
/// name is nobody (two people it could be)
fn who_is<'a>(c: &Career, among: &[&'a Player], tok: &str, min: u8) -> Option<&'a Player> {
    let low = tok.to_lowercase();
    if NEVER.contains(&low.as_str()) {
        return None;
    }
    let reads = readings(tok);
    let mut best: Vec<(u8, &Player)> = among
        .iter()
        .map(|p| {
            let s = forms(c, p).iter().flat_map(|(f, s)| reads.iter().map(move |w| word_score(w, f, *s))).max().unwrap_or(0);
            (s, *p)
        })
        .filter(|(s, _)| *s >= min)
        .collect();
    best.sort_by(|a, b| b.0.cmp(&a.0));
    match best.as_slice() {
        [] => None,
        [(_, p)] => Some(*p),
        [(a, p), (b, _), ..] if a > b || *a >= 100 => Some(*p),
        _ => None,
    }
}

/// The player a typed nick is (/msg, /query): anyone in the career but you, by name (or a sure
/// short form of it: the tag, leetspeak, the part before the digits), never a guess
pub fn nick_of(c: &Career, nick: &str) -> Option<String> {
    let all: Vec<&Player> = c.players.iter().filter(|p| bot(p)).collect();
    who_is(c, &all, nick.trim_start_matches('@'), 82).map(|p| p.id.clone())
}

// ---------------------------------------------------------------------------------------------
// reading a line

/// The characters of an IRC nick (letters, digits and []\`^{}|_-), plus $ for leetspeak
fn nick_char(ch: char) -> bool {
    ch.is_alphanumeric() || "_-[]\\`^{}|$".contains(ch)
}

struct Tok {
    /// where it starts in the line (characters; an @ in front is part of it)
    start: usize,
    len: usize,
    word: String,
    at_sign: bool,
}

fn tokens(chars: &[char]) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let at_sign = chars[i] == '@' && chars.get(i + 1).is_some_and(|c| nick_char(*c));
        let from = if at_sign { i + 1 } else { i };
        if !nick_char(chars[from]) {
            i += 1;
            continue;
        }
        let mut j = from;
        while j < chars.len() && nick_char(chars[j]) {
            j += 1;
        }
        out.push(Tok { start: i, len: j - i, word: chars[from..j].iter().collect(), at_sign });
        i = j;
    }
    out
}

/// Who a line names, as the channel reads it
#[derive(Default, Debug, Clone, PartialEq)]
pub struct Said {
    /// addressed: @nick anywhere, nick: / nick, at the start (in the line's order)
    pub to: Vec<String>,
    /// named somewhere else in the line (in its order; never one of `to`)
    pub named: Vec<String>,
    /// an @nick (or nick:) nobody here goes by, as typed
    pub unknown: Vec<String>,
    /// addressed but not in this channel (someone in the career elsewhere)
    pub absent: Vec<String>,
    /// where each name is in the line: (first character, characters, id)
    pub at: Vec<(usize, usize, String)>,
}

impl Said {
    /// Everyone the line is said to: addressed first, then named
    pub fn all(&self) -> Vec<String> {
        self.to.iter().chain(self.named.iter()).cloned().collect()
    }
}

/// Who `text` (as the channel keeps it: talk::line_text) names in `chan`
pub fn read(c: &Career, chan: &str, text: &str) -> Said {
    let chars: Vec<char> = text.chars().collect();
    let toks = tokens(&chars);
    let here = members(c, chan);
    let everyone: Vec<&Player> = c.players.iter().collect();
    // the address at the start: "jay: ...", "jay, mara: ...", "@jay @mara ..."
    let mut start: Vec<usize> = Vec::new();
    let mut expect = chars.iter().position(|c| !c.is_whitespace()).unwrap_or(0);
    for (k, t) in toks.iter().enumerate() {
        if t.start != expect {
            break;
        }
        let sep = chars.get(t.start + t.len).copied();
        let mark = matches!(sep, Some(':') | Some(','));
        if !(mark || (t.at_sign && sep.is_none_or(|c| c.is_whitespace()))) {
            break;
        }
        // ("ok, lets go": a word that's nobody ends it)
        if !t.at_sign && sep == Some(',') && who_is(c, &everyone, &t.word, 60).is_none() {
            break;
        }
        start.push(k);
        let mut e = t.start + t.len + usize::from(mark);
        while chars.get(e).is_some_and(|c| c.is_whitespace()) {
            e += 1;
        }
        expect = e;
        if sep == Some(':') {
            break;
        }
    }
    let mut s = Said::default();
    for (k, t) in toks.iter().enumerate() {
        let addressed = t.at_sign || start.contains(&k);
        match who_is(c, &here, &t.word, 60) {
            Some(p) => {
                s.at.push((t.start, t.len, p.id.clone()));
                if addressed {
                    if !s.to.contains(&p.id) {
                        s.to.push(p.id.clone());
                    }
                } else if !s.named.contains(&p.id) {
                    s.named.push(p.id.clone());
                }
            }
            None if addressed => match who_is(c, &everyone, &t.word, 82) {
                Some(p) => {
                    if !s.absent.contains(&p.id) {
                        s.absent.push(p.id.clone());
                    }
                }
                None if t.at_sign || chars.get(t.start + t.len) == Some(&':') => {
                    if !s.unknown.contains(&t.word) {
                        s.unknown.push(t.word.clone());
                    }
                }
                None => {}
            },
            None => {}
        }
    }
    let to = s.to.clone();
    s.named.retain(|id| !to.contains(id));
    s
}

/// The args a line keeps for who it names (`to`, `at`), none when it names nobody
pub fn args_of(s: &Said) -> Map<String, Value> {
    let mut m = Map::new();
    let all = s.all();
    if !all.is_empty() {
        m.insert("to".into(), json!(all));
        m.insert("at".into(), json!(s.at.iter().map(|(a, n, id)| json!([a, n, id])).collect::<Vec<_>>()));
    }
    m
}

// ---------------------------------------------------------------------------------------------
// who answers

/// Who answers your line in `chan`, in order (at most MAX_REPLIES): in a query its person; else the
/// ones addressed, and one only talked about may chime in; else the ones named; else whoever fits
/// (`fitting`). Nobody when the line was said to someone who isn't here (the page says so)
pub fn repliers(c: &Career, chan: &str, text: &str, s: &Said) -> Vec<String> {
    if is_query(chan) {
        return c.player(chan).filter(|p| bot(p)).map(|p| vec![p.id.clone()]).unwrap_or_default();
    }
    let ok = |id: &&String| c.player(id).is_some_and(bot);
    let mut v: Vec<String> = s.to.iter().filter(ok).take(MAX_REPLIES).cloned().collect();
    if !v.is_empty() {
        if v.len() < MAX_REPLIES {
            if let Some(n) = s.named.iter().filter(ok).find(|id| !v.contains(*id)) {
                if roll(c, &format!("irc-chime:{text}")) % 2 == 0 {
                    v.push(n.clone());
                }
            }
        }
        return v;
    }
    let named: Vec<String> = s.named.iter().filter(ok).take(MAX_REPLIES).cloned().collect();
    if !named.is_empty() {
        return named;
    }
    if !s.unknown.is_empty() || !s.absent.is_empty() {
        return Vec::new();
    }
    fitting(c, chan, text)
}

/// A seeded number for this line (the messages so far and the key): the same save gives the same
/// pick, the next line another
fn roll(c: &Career, key: &str) -> u32 {
    super::events::roll(c, &format!("{}:{key}", c.next_n()))
}

/// The first value of a trait ("talk" in "talk=chatty humor=goofy"), "" none
fn trait_of<'a>(p: &'a Player, k: &'a str) -> &'a str {
    traits_of(p, k).next().unwrap_or("")
}

fn traits_of<'a>(p: &'a Player, k: &'a str) -> impl Iterator<Item = &'a str> + 'a {
    p.traits.split_whitespace().filter_map(move |kv| kv.split_once('=').filter(|(a, _)| *a == k).map(|(_, v)| v))
}

/// What each position is about, in chat words
const POS_WORDS: &[(&str, &[&str])] = &[
    ("awp", &["awp", "awper", "awping", "sniper", "snipe", "scout", "scope", "noscope", "pick", "picks", "deagle"]),
    ("entry", &["entry", "rush", "rushing", "push", "opener", "opening", "frag", "fragger", "dive", "aggro", "fast"]),
    ("lurk", &["lurk", "lurker", "lurking", "flank", "flanking", "rotate", "rotation", "backstab", "sneak", "late"]),
    ("support", &["flash", "flashes", "smoke", "smokes", "nade", "nades", "util", "utility", "support", "pop", "trade"]),
    ("anchor", &["anchor", "hold", "holding", "site", "retake", "defend", "defuse", "stack", "ct"]),
];
const PLAN: &[&str] = &["strat", "strats", "plan", "plans", "call", "calls", "tactic", "tactics", "setup", "execute", "veto", "lineup", "prac", "practice", "pcw", "cw", "demo", "demos", "eco", "buy", "dust2", "inferno", "nuke", "train", "aztec", "cbble", "mirage", "tuscan", "dust"];
const JOKE: &[&str] = &["lol", "lmao", "rofl", "haha", "hahaha", "xd", "joke", "funny", "meme", "kek", "lulz", "pwned", "owned", "noob", "n00b"];
const SAD: &[&str] = &["sad", "sorry", "tilt", "tilted", "lost", "losing", "rough", "sucks", "upset", "ugh", "sigh", "rip", "worst", "quit", "help"];
const SCHOOL: &[&str] = &["school", "homework", "class", "teacher", "exam", "exams", "test", "mom", "parents", "grounded", "summer", "detention"];
const LIFE: &[&str] = &["work", "job", "boss", "kids", "kid", "wife", "husband", "shift", "office", "bills", "family", "baby", "mortgage"];
const GROUP: &[&str] = &["guys", "everyone", "every1", "yall", "anyone", "any1", "anybody", "ppl", "people", "boys", "lads", "fellas", "all"];
const GREET: &[&str] = &["hi", "hey", "hello", "yo", "sup", "wassup", "morning", "gm", "evening", "heya", "hiya", "howdy", "wb", "gg", "ggs", "cya", "gn", "bye", "re"];
/// A hobby's chat words (a hobby not here: its own word)
const HOBBY: &[(&str, &[&str])] = &[
    ("music", &["music", "song", "songs", "band", "album", "mp3", "winamp", "guitar", "concert", "metal", "rap", "napster", "kazaa", "cd"]),
    ("sleep", &["sleep", "tired", "nap", "zzz", "bed", "sleepy", "late"]),
    ("work", &["work", "job", "boss", "shift", "office", "overtime"]),
    ("hockey", &["hockey", "nhl", "puck", "rink"]),
    ("wrestling", &["wrestling", "wwe", "wwf", "smackdown", "raw"]),
    ("skatepark", &["skate", "skating", "skatepark", "skateboard", "kickflip", "board"]),
    ("snowboarding", &["snow", "snowboard", "snowboarding", "slope", "slopes"]),
];

fn words_of(text: &str) -> Vec<String> {
    text.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// How much `p` would answer `text` in `chan` now, and how much of it is the topic
fn fit(p: &Player, words: &[String], text: &str, recent: &[&str], last: Option<&str>, caller: &str) -> (f64, f64) {
    let has = |list: &[&str]| words.iter().any(|w| list.contains(&w.as_str()));
    let mut s = match trait_of(p, "talk") {
        "chatty" => 3.0,
        "quiet" => 0.8,
        "silent" => 0.35,
        _ => 1.6,
    };
    let mut topic = 0.0;
    for (pos, kw) in POS_WORDS {
        if p.pos == *pos && has(*kw) {
            topic += 2.5;
        }
    }
    if p.gun == "awp" && p.pos != "awp" && has(POS_WORDS[0].1) {
        topic += 1.0;
    }
    if p.id == caller && has(PLAN) {
        topic += 2.5;
    }
    for h in traits_of(p, "hobby") {
        let kw = HOBBY.iter().find(|(k, _)| *k == h).map(|(_, w)| *w);
        if kw.map_or_else(|| words.iter().any(|w| w == h), |kw| has(kw)) {
            topic += 3.0;
        }
    }
    if matches!(trait_of(p, "humor"), "goofy" | "troll") && has(JOKE) {
        topic += 1.5;
    }
    match trait_of(p, "warmth") {
        "warm" if has(SAD) || super::talk::tone(text) < 0 => topic += 2.0,
        "cold" => s *= 0.8,
        _ => {}
    }
    match trait_of(p, "age") {
        "teen" if has(SCHOOL) => topic += 2.0,
        "adult" | "old" if has(LIFE) => topic += 1.5,
        _ => {}
    }
    s += topic;
    // (in the conversation: more likely, the one who just spoke a bit less, so it isn't him every time)
    if recent.contains(&p.id.as_str()) {
        s += if last == Some(p.id.as_str()) { 0.3 } else { 1.0 };
    }
    if p.morale <= -2 {
        s *= 0.35;
    }
    if p.feel <= -3 {
        s *= 0.6;
    } else if p.feel >= 3 {
        s *= 1.15;
    }
    (s, topic)
}

/// Who answers a line said to nobody in particular: drawn by how well each member fits it (`fit`),
/// one, or two or three for a greeting or a question to everyone; a second who fits the topic may
/// join in. Never the same fixed one: the draw is seeded by the line
pub fn fitting(c: &Career, chan: &str, text: &str) -> Vec<String> {
    let words = words_of(text);
    let has = |list: &[&str]| words.iter().any(|w| list.contains(&w.as_str()));
    // the lines here before yours, newest first
    let recent: Vec<&str> = c.messages.iter().rev().filter(|m| m.chan == chan).skip(1).take(8).map(|m| m.who.as_str()).collect();
    let last = recent.iter().find(|w| **w != "you" && **w != "*").copied();
    let caller = super::role::caller(c);
    let mut pool: Vec<(f64, f64, String)> = members(c, chan).into_iter().filter(|p| bot(p)).map(|p| {
        let (s, t) = fit(p, &words, text, &recent, last, &caller);
        (s, t, p.id.clone())
    }).collect();
    let first = words.first().map(String::as_str).unwrap_or("");
    let group = has(GROUP) || GREET.contains(&first) || (matches!(first, "who" | "whos" | "anyone" | "any1") && text.contains('?'));
    let want = if group { 2 + usize::from(roll(c, &format!("irc-many:{text}")) % 3 == 0) } else { 1 };
    let mut out: Vec<(f64, String)> = Vec::new();
    let mut k = 0;
    while out.len() < want && !pool.is_empty() {
        let total: f64 = pool.iter().map(|x| x.0).sum();
        let mut r = f64::from(roll(c, &format!("irc-pick:{k}:{text}")) % 100_000) / 100_000.0 * total;
        let mut i = pool.len() - 1;
        for (j, x) in pool.iter().enumerate() {
            if r < x.0 {
                i = j;
                break;
            }
            r -= x.0;
        }
        let (_, t, id) = pool.remove(i);
        out.push((t, id));
        k += 1;
    }
    if !group && out.len() == 1 {
        if let Some((_, _, id)) = pool.iter().filter(|x| x.1 >= 2.5).max_by(|a, b| a.1.total_cmp(&b.1)) {
            if roll(c, &format!("irc-join:{text}")) % 5 < 2 {
                out.push((0.0, id.clone()));
            }
        }
    }
    out.into_iter().map(|(_, id)| id).take(MAX_REPLIES).collect()
}

/// Whether your last line in `chan` named `who` (their reply then carries `to: ["you"]`)
pub fn named_by_you(c: &Career, chan: &str, who: &str) -> bool {
    c.messages.iter().rev().find(|m| m.chan == chan && m.who == "you").is_some_and(|m| m.args.get("to").and_then(Value::as_array).is_some_and(|a| a.iter().any(|x| x.as_str() == Some(who))))
}

// ---------------------------------------------------------------------------------------------
// commands

/// A typed line as IRC reads it
#[derive(Debug, PartialEq)]
pub enum Cmd {
    Say(String),
    /// /me waves
    Me(String),
    /// /msg nick text
    Msg(String, String),
    /// /query nick [text]
    Query(String, String),
    /// /close: this query window
    Close,
    /// any other /command (its name)
    Unknown(String),
}

pub fn command(text: &str) -> Cmd {
    let t = text.trim();
    let Some(rest) = t.strip_prefix('/') else { return Cmd::Say(t.to_string()) };
    // ("//" says the line as typed, without the first slash; "/ " isn't a command)
    if rest.starts_with('/') || rest.starts_with(char::is_whitespace) || rest.is_empty() {
        return Cmd::Say(if rest.starts_with('/') { rest.to_string() } else { t.to_string() });
    }
    let (cmd, args) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    let args = args.trim();
    let (nick, body) = args.split_once(char::is_whitespace).map(|(a, b)| (a.to_string(), b.trim().to_string())).unwrap_or((args.to_string(), String::new()));
    match cmd.to_lowercase().as_str() {
        "describe" => Cmd::Msg(nick, format!("/me {body}")),
        "me" | "action" => Cmd::Me(args.to_string()),
        "msg" | "m" | "privmsg" => Cmd::Msg(nick, body),
        "query" | "q" => Cmd::Query(nick, body),
        "close" | "part" | "leave" | "wc" => Cmd::Close,
        other => Cmd::Unknown(other.to_string()),
    }
}

/// A line as the other person reads it: "/me waves" is "*waves*"
pub fn spoken(text: &str) -> String {
    match text.trim().strip_prefix("/me ") {
        Some(a) => format!("*{}*", a.trim()),
        None => text.to_string(),
    }
}

// ---------------------------------------------------------------------------------------------
// queries

const QUERIES: &str = "queries";

fn queries_mut(c: &mut Career) -> &mut Map<String, Value> {
    let v = c.extra.entry(QUERIES).or_insert_with(|| json!({}));
    if !v.is_object() {
        *v = json!({});
    }
    v.as_object_mut().expect("an object")
}

/// Opens a query window with `who` (again, when it was closed)
pub fn open_query(c: &mut Career, who: &str) {
    let q = queries_mut(c);
    {
        let open = q.entry("open").or_insert_with(|| json!([]));
        if !open.is_array() {
            *open = json!([]);
        }
        let a = open.as_array_mut().expect("an array");
        if !a.iter().any(|x| x.as_str() == Some(who)) {
            a.push(json!(who));
        }
    }
    if let Some(cl) = q.get_mut("closed").and_then(Value::as_object_mut) {
        cl.remove(who);
    }
}

/// Closes the query window with `who` (a new line from them opens it again)
pub fn close_query(c: &mut Career, who: &str) {
    let n = c.next_n().saturating_sub(1);
    let q = queries_mut(c);
    if let Some(a) = q.get_mut("open").and_then(Value::as_array_mut) {
        a.retain(|x| x.as_str() != Some(who));
    }
    let cl = q.entry("closed").or_insert_with(|| json!({}));
    if !cl.is_object() {
        *cl = json!({});
    }
    cl.as_object_mut().expect("an object").insert(who.to_string(), json!(n));
}

/// The query windows open now: opened ones, and anyone who has a line in theirs, but not one
/// closed since its last line (the page lists them the same way: LockerTab.tsx queriesOf)
pub fn queries(c: &Career) -> Vec<String> {
    let q = c.extra.get(QUERIES);
    let closed = |id: &str| q.and_then(|q| q["closed"].get(id)).and_then(Value::as_u64);
    let mut v: Vec<String> = q.and_then(|q| q["open"].as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    for m in c.messages.iter().filter(|m| is_query(&m.chan)) {
        if !v.contains(&m.chan) && closed(&m.chan).is_none_or(|n| u64::from(m.n) > n) {
            v.push(m.chan.clone());
        }
    }
    v.retain(|id| c.player(id).is_some());
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn career() -> Career {
        super::super::new_career("c-irc", "cstrike", 1)
    }

    fn named(c: &Career, text: &str) -> Vec<String> {
        read(c, "#clan", text).all()
    }

    /// The owner's "I said one of the bots' names and they didn't respond": a plain name anywhere,
    /// any case, a short form, leetspeak, a close typo, the address forms; never a common word
    #[test]
    fn a_name_anywhere_is_who_its_said_to() {
        let mut c = career();
        assert_eq!(named(&c, "@Vex you on tonight?"), ["leek"]);
        assert_eq!(named(&c, "vex: you on tonight?"), ["leek"]);
        assert_eq!(named(&c, "Vex, you on tonight?"), ["leek"]);
        assert_eq!(named(&c, "is VEX on tonight"), ["leek"]);
        assert_eq!(named(&c, "where is sabel"), ["nap"], "a close typo");
        assert_eq!(named(&c, "$able wake up"), ["nap"], "leetspeak");
        assert_eq!(named(&c, "ethan u there"), ["ethan"], "without the digits");
        assert_eq!(named(&c, "mara and jace hold b"), ["celery", "squishy"]);
        assert!(named(&c, "than that, nice game").is_empty(), "never a common word");
        assert!(named(&c, "ok lets go").is_empty());
        // a nick with a tag and an underscore: its first part, its tag left out
        c.player_mut("squishy").unwrap().name = "[aSc]jay_z".into();
        assert_eq!(named(&c, "jay you lurking tonight?"), ["squishy"]);
        assert_eq!(named(&c, "jayz?"), ["squishy"]);
        // where each name is, for the highlight
        let s = read(&c, "#clan", "@Vex hi");
        assert_eq!(s.at, [(0, 4, "leek".to_string())]);
        assert_eq!(s.to, ["leek"]);
    }

    #[test]
    fn the_start_of_the_line_addresses_and_the_rest_names() {
        let c = career();
        let s = read(&c, "#clan", "vex, mara: jace is late again");
        assert_eq!((s.to.clone(), s.named.clone()), (vec!["leek".to_string(), "celery".to_string()], vec!["squishy".to_string()]));
        // an @nick nobody goes by, someone not in the channel
        let s = read(&c, "#clan", "@zorg you up");
        assert_eq!(s.unknown, ["zorg"]);
        assert!(repliers(&c, "#clan", "@zorg you up", &s).is_empty(), "nobody else takes it");
        let other = c.players.iter().find(|p| p.clan != c.clan.id).unwrap();
        let s = read(&c, "#clan", &format!("@{} gg", other.name));
        assert_eq!(s.absent, [other.id.clone()]);
        // a word before a comma that's nobody isn't an address
        assert!(read(&c, "#clan", "ok, lets go").unknown.is_empty());
    }

    /// The owner's "only the same bot keeps responding": no hidden target, the addressed answer, a
    /// line to nobody gets a varied, fitting one
    #[test]
    fn who_answers_is_who_its_said_to_or_whoever_fits() {
        let mut c = career();
        let s = read(&c, "#clan", "@Sable u awake?");
        assert_eq!(repliers(&c, "#clan", "@Sable u awake?", &s), ["nap"]);
        let s = read(&c, "#clan", "vex mara jace ethan sable all on?");
        assert_eq!(repliers(&c, "#clan", "x", &s).len(), MAX_REPLIES, "the relevant ones, not everyone");
        // a query is its person's alone, whoever is named
        assert_eq!(repliers(&c, "nap", "tell vex he sucks", &read(&c, "nap", "tell vex he sucks")), ["nap"]);
        // lines to nobody: different people answer over a few lines
        let mut who = std::collections::BTreeSet::new();
        for i in 0..24 {
            let text = format!("line number {i}");
            super::super::talk::say_raw(&mut c, "#clan", "you", &text, "");
            let r = fitting(&c, "#clan", &text);
            assert_eq!(r.len(), 1, "{text}");
            who.insert(r[0].clone());
        }
        assert!(who.len() >= 3, "{who:?}");
        // the topic: the AWPer for AWP talk, more often than not
        let mut awp = 0;
        for i in 0..20 {
            let text = format!("who should awp tonight {i}");
            super::super::talk::say_raw(&mut c, "#clan", "you", &text, "");
            if fitting(&c, "#clan", &text).contains(&"nap".to_string()) {
                awp += 1;
            }
        }
        assert!(awp >= 6, "{awp}");
        // a greeting gets more than one
        super::super::talk::say_raw(&mut c, "#clan", "you", "hey guys", "");
        assert!(fitting(&c, "#clan", "hey guys").len() >= 2);
    }

    #[test]
    fn commands_and_queries() {
        assert_eq!(command("/me waves"), Cmd::Me("waves".into()));
        assert_eq!(command("/msg Vex yo there"), Cmd::Msg("Vex".into(), "yo there".into()));
        assert_eq!(command("/query Vex"), Cmd::Query("Vex".into(), String::new()));
        assert_eq!(command("/close"), Cmd::Close);
        assert_eq!(command("/dance"), Cmd::Unknown("dance".into()));
        assert_eq!(command("//me is a path"), Cmd::Say("/me is a path".into()));
        assert_eq!(command("hi"), Cmd::Say("hi".into()));
        assert_eq!(spoken("/me waves"), "*waves*");
        let mut c = career();
        assert_eq!(nick_of(&c, "vex").as_deref(), Some("leek"));
        assert_eq!(nick_of(&c, "nobodyatall"), None);
        assert!(queries(&c).iter().all(|q| c.player(q).is_some()));
        let before = queries(&c).len();
        open_query(&mut c, "nap");
        assert!(queries(&c).contains(&"nap".to_string()));
        super::super::talk::say_raw(&mut c, "nap", "you", "hey", "");
        close_query(&mut c, "nap");
        assert!(!queries(&c).contains(&"nap".to_string()));
        assert_eq!(queries(&c).len(), before);
        // a new line from them opens it again
        super::super::talk::say_raw(&mut c, "nap", "nap", "u there?", "");
        assert!(queries(&c).contains(&"nap".to_string()));
        // kept in the save
        let back: Career = serde_json::from_value(serde_json::to_value(&c).unwrap()).unwrap();
        assert_eq!(queries(&back), queries(&c));
    }
}
