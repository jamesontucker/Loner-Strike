//! What was said in the Locker room, remembered in real matches (the user, 2026-12-11: "any convo
//! had in the locker room would still be relevant to the bot in the game, like they can recall
//! conversations had there"). Career's own memory, in the career save (separate from Play's
//! botmemory.rs), small and structured: never a transcript, one short line per moment.
//!
//! - **Kinds**: a promise ("I'll hold B", "I'll drop you an AWP"), a plan agreed for a map ("rush B
//!   on inferno"), an argument or insult (bad: it fades faster), praise, a joke, a nickname given,
//!   and an ask ("stop rushing").
//! - **Where they come from**: written choices map to moments directly (`from_choice`, the same
//!   with or without AI). With AI Conversation on, what you type is read for them: precise rules
//!   first (`found_in`), the local model only for a line with a cue the rules don't place
//!   (`model_prompt` / `from_model`, checked against the line: short and conservative).
//! - **Match nights**: career_talk.ini (`ini`) carries, per bot and person tonight, the 3 most
//!   relevant (this map, these players, open promises first). gm_botchat puts them in the AI
//!   Conversation [memory] line and its written lines (botchat-locker.ini: {spot}, {gun}, {plan},
//!   {said}, {nick}); bots remind you of the plan, call out a broken promise ("thought u had b??"),
//!   and bring up an argument. It judges "hold <spot>" (where you are 20 s into CT rounds) and
//!   "drop <gun>" (your dropped gun reaching him), and writes career_talk_result.txt.
//! - **After the night** (`after_night`): the outcome is written back (kept or broken, worked or
//!   flopped, listened or ignored), he says so in #clan, and the Locker room quotes it next time.
//! - **Asks change the night**: one he agreed to nudges how he plays (people_fixed.ini's
//!   aggression or teamwork, `nudge`); one he refused doesn't.
//! - **Privacy**: shown beside the Career memories; delete one, forget one bot's, or clear all
//!   (`forget`). Nothing leaves the computer. Co-op: per person (the host is "you", a friend is
//!   their player's id); each friend sees and clears only their own.
//!
//! State: the career's extra "talked" (a list of `Talked`).

use super::save::{Career, Event, Night, Outcome};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

pub const KEY: &str = "talked";
/// The night file gm_botchat reads (data/gamemodes), and the one it writes back
pub const INI: &str = "career_talk.ini";
pub const RESULT: &str = "career_talk_result.txt";
pub const KINDS: &[&str] = &["promise", "plan", "argument", "praise", "joke", "nickname", "ask"];
/// Per bot and person, and in all
pub const PER_PAIR: usize = 6;
pub const MAX_ALL: usize = 80;
/// How many go into the game per bot and person (the model gets these)
pub const PER_NIGHT: usize = 3;
/// Weeks a moment is remembered: good ones, bad ones (bad memories fade faster: the user's rule)
pub const WEEKS_GOOD: u32 = 6;
pub const WEEKS_BAD: u32 = 3;
/// Nights an agreed ask keeps changing how he plays
const ASK_NIGHTS: u32 = 2;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Talked {
    pub id: u32,
    /// the bot who remembers it (a player's id)
    pub who: String,
    /// who said it: "you" (the host), or a co-op friend's player id
    pub person: String,
    pub kind: String,
    /// what exactly. promise: hold (what: a spot), drop (what: a gun), start, win, carry, entry,
    /// jerseys, other. ask: calm, push, team, better, other. nickname: him (you named him), you
    /// (he named you). plan: plan (what: the call)
    pub act: String,
    pub what: String,
    /// the map it's about ("" any: the next night)
    pub map: String,
    /// the short line (typed or the model's summary, plain, at most 60 characters); empty when `key` says it
    pub note: String,
    /// a written choice's text key (career.json lockermem.choice.*), with its values
    pub key: String,
    pub args: Map<String, Value>,
    pub week: u32,
    /// -3..3
    pub weight: i8,
    /// "" open; asks: agreed / refused, then listened / ignored; promises: kept / broken; plans:
    /// worked / flopped; "done" (its night came and went with nothing to judge)
    pub state: String,
    /// what decided it: the night, and the game's numbers ({night, held, of, dropped, ...})
    pub outcome: Map<String, Value>,
    /// the last week it's remembered
    pub until: u32,
    /// "choice", "typed" (the rules), "model" (the local model)
    pub src: String,
    /// match nights it was in the game for
    pub nights: u32,
}

pub fn list(c: &Career) -> Vec<Talked> {
    c.extra.get(KEY).and_then(|v| serde_json::from_value::<Vec<Talked>>(v.clone()).ok()).unwrap_or_default()
}

fn put(c: &mut Career, v: &[Talked]) {
    c.extra.insert(KEY.into(), json!(v));
}

fn bad(t: &Talked) -> bool {
    t.weight < 0 || t.kind == "argument" || t.state == "broken" || t.state == "ignored" || t.state == "refused"
}

fn fade_week(t: &Talked, week: u32) -> u32 {
    week + if bad(t) { WEEKS_BAD } else { WEEKS_GOOD }
}

/// Forgets what's faded (by the career's week)
pub fn fade(c: &mut Career) {
    let week = c.week;
    let mut v = list(c);
    let n = v.len();
    v.retain(|t| t.until >= week);
    if v.len() != n {
        put(c, &v);
    }
}

/// Adds a moment (the same promise, plan or ask again updates the one there), keeping the
/// strongest PER_PAIR per bot and person. Returns its id.
pub fn add(c: &mut Career, mut t: Talked) -> Option<u32> {
    if !KINDS.contains(&t.kind.as_str()) || t.who.is_empty() || c.player(&t.who).is_none() {
        return None;
    }
    if t.person.is_empty() {
        t.person = "you".into();
    }
    t.weight = t.weight.clamp(-3, 3);
    t.week = c.week;
    t.note = crate::smartchat::reply::plain(&t.note, 60);
    t.what = crate::smartchat::reply::plain(&t.what, 24).to_lowercase();
    t.until = fade_week(&t, c.week);
    let mut v = list(c);
    v.retain(|x| x.until >= c.week);
    // (the same thing again: the newer one wins, its state open again)
    if let Some(x) = v.iter_mut().find(|x| x.who == t.who && x.person == t.person && x.kind == t.kind && x.act == t.act && x.what == t.what && x.map == t.map && (x.state.is_empty() || x.kind != "promise" || t.src == "choice")) {
        let id = x.id;
        t.id = id;
        *x = t;
        put(c, &v);
        return Some(id);
    }
    let id = v.iter().map(|x| x.id).max().unwrap_or(0) + 1;
    t.id = id;
    v.push(t.clone());
    // (too many for this pair: the weakest, oldest goes; settled ones before open ones)
    let pair: Vec<usize> = v.iter().enumerate().filter(|(_, x)| x.who == t.who && x.person == t.person).map(|(i, _)| i).collect();
    if pair.len() > PER_PAIR {
        if let Some(&i) = pair.iter().filter(|&&i| v[i].id != id).min_by_key(|&&i| (v[i].state.is_empty() as u8, v[i].weight.unsigned_abs(), v[i].id)) {
            v.remove(i);
        }
    }
    while v.len() > MAX_ALL {
        let i = v.iter().enumerate().min_by_key(|(_, x)| (x.weight.unsigned_abs(), x.id)).map(|(i, _)| i).unwrap_or(0);
        v.remove(i);
    }
    put(c, &v);
    Some(id)
}

/// Forgets: one moment (`id`), one bot's (`who`), one person's (`person`), or (none) everything.
/// Returns how many went.
pub fn forget(c: &mut Career, id: Option<u32>, who: Option<&str>, person: Option<&str>) -> usize {
    let mut v = list(c);
    let n = v.len();
    v.retain(|t| !(id.map_or(true, |i| t.id == i) && who.map_or(true, |w| t.who == w) && person.map_or(true, |p| t.person == p)));
    let gone = n - v.len();
    put(c, &v);
    gone
}

/// One person's moments (a co-op friend's view: only their own)
pub fn of_person(c: &Career, person: &str) -> Vec<Talked> {
    list(c).into_iter().filter(|t| t.person == person && t.until >= c.week).collect()
}

// ---- from written choices ----------------------------------------------------------------------

fn new(who: &str, kind: &str, act: &str, what: &str, weight: i8, key: &str, args: &Map<String, Value>) -> Talked {
    Talked { who: who.into(), person: "you".into(), kind: kind.into(), act: act.into(), what: what.into(), weight, key: key.into(), args: args.clone(), src: "choice".into(), ..Default::default() }
}

/// An answered event's moments (story::answer calls this for every answer, typed or picked):
/// the choices that promise, agree a plan, argue, praise, joke or ask something
pub fn from_choice(c: &mut Career, e: &Event, choice: usize) {
    let k = format!("lockermem.choice.{}.{choice}", e.id);
    let blamed = e.args.get("blamedId").and_then(|v| v.as_str()).map(String::from);
    let mut out: Vec<Talked> = vec![];
    match (e.id.as_str(), choice) {
        // "you start next match, promise"
        ("bench", 0) => out.push(new(&e.who, "promise", "start", "", 2, &k, &e.args)),
        ("bench", 1) => out.push(new(&e.who, "argument", "", "", -1, &k, &e.args)),
        // "we will get jerseys"
        ("poach", 0) => out.push(new(&e.who, "promise", "jerseys", "", 1, &k, &e.args)),
        // "{blamed}, slow down sunday": an ask to the one blamed
        ("afterLoss", 0) => {
            if let Some(b) = blamed {
                out.push(new(&b, "ask", "calm", "", -1, &k, &e.args));
            }
        }
        // "you trade him then. thats your job"
        ("afterLoss", 1) => out.push(new(&e.who, "ask", "team", "", -1, &k, &e.args)),
        // "fix it before sunday"
        ("scrimWorst", 1) => out.push(new(&e.who, "ask", "better", "", -1, &k, &e.args)),
        ("scrimStar", 0) => out.push(new(&e.who, "praise", "", "", 2, &k, &e.args)),
        // "your whole team is bots" (a rival remembers it when you play them)
        ("rivalTaunt", 1) => out.push(new(&e.who, "argument", "", "", -2, &k, &e.args)),
        // "lag. sure." (after they lost: he remembers you rubbed it in)
        ("rivalSalty", 1) => out.push(new(&e.who, "argument", "", "", -2, &k, &e.args)),
        ("cheat", 0) => out.push(new(&e.who, "praise", "", "", 2, &k, &e.args)),
        ("cheat", 1) => out.push(new(&e.who, "argument", "", "", -2, &k, &e.args)),
        // "show me": his secret spot is the plan for the next night
        ("strat", 0) => out.push(new(&e.who, "plan", "plan", "use the secret spot", 1, &k, &e.args)),
        ("music", 0) => out.push(new(&e.who, "joke", "", "", 1, &k, &e.args)),
        ("afterWin", 0) | ("kid", 0) => out.push(new(&e.who, "joke", "", "", 2, &k, &e.args)),
        // "rest. we got this"
        ("tired", 0) => out.push(new(&e.who, "promise", "win", "", 1, &k, &e.args)),
        // the deck's (deck.json `talk`): its own words are the memory's
        _ => {
            if let Some(t) = super::deck::talk_of(&e.id, choice).filter(|t| KINDS.contains(&t.kind.as_str())) {
                let key = super::deck::memory_key(&e.id).map(|m| format!("{m}.{choice}")).unwrap_or(k.clone());
                let mut m = new(&e.who, &t.kind, &t.act, &t.what, t.w, &key, &e.args);
                m.note = t.note.chars().take(60).collect();
                out.push(m);
            }
        }
    }
    for mut t in out {
        // (an ask: agreed unless he's fed up with you)
        if t.kind == "ask" {
            let feel = c.player(&t.who).map_or(0, |p| p.feel);
            t.state = if feel >= -1 { "agreed".into() } else { "refused".into() };
        }
        if t.note.is_empty() {
            t.note = choice_note(&t);
        }
        add(c, t);
    }
}

/// A written choice's moment in a few English words, for the game's prompt (the page words it
/// from the key in the reader's language)
fn choice_note(t: &Talked) -> String {
    let name = |k: &str| t.args.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let k = t.key.strip_prefix("lockermem.choice.").unwrap_or("");
    match k {
        "bench.0" => "promised he'd start the next match".into(),
        "bench.1" => "told him to earn his spot".into(),
        "poach.0" => "promised the clan jerseys".into(),
        "afterLoss.0" => "told him to slow down after a loss".into(),
        "afterLoss.1" => format!("told him to trade {}", name("blamed")),
        "scrimWorst.1" => "told him to fix it before sunday".into(),
        "scrimStar.0" => "said his scrim was disgusting, the good way".into(),
        "rivalTaunt.1" => "called your whole team bots".into(),
        "rivalSalty.1" => "laughed at your lag excuse after beating you".into(),
        "cheat.0" => "stood by him when he got called a cheater".into(),
        "cheat.1" => "asked him if he cheated".into(),
        "strat.0" => "learned his secret spot".into(),
        "music.0" => "played his warmup cd on vent".into(),
        "afterWin.0" | "kid.0" => "made his kid an honorary member".into(),
        "tired.0" => "said we got this while he rests".into(),
        _ => String::new(),
    }
}

// ---- from what you type ------------------------------------------------------------------------

/// One moment found in a typed line
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Found {
    pub kind: &'static str,
    pub act: String,
    pub what: String,
    pub map: String,
    /// a short summary (never the whole line)
    pub note: String,
    pub weight: i8,
}

/// The line as the rules read it: lowercase words, apostrophes gone ("i'll" is "ill")
pub fn words(text: &str) -> Vec<String> {
    let t: String = text.to_lowercase().chars().filter(|c| *c != '\'' && *c != '\u{2019}').map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    t.split_whitespace().map(String::from).collect()
}

const MAPS: &[(&str, &str)] = &[
    ("dust2", "de_dust2"), ("d2", "de_dust2"), ("dust", "de_dust"), ("inferno", "de_inferno"), ("nuke", "de_nuke"), ("train", "de_train"),
    ("aztec", "de_aztec"), ("cbble", "de_cbble"), ("cobble", "de_cbble"), ("tuscan", "de_tuscan"), ("prodigy", "de_prodigy"),
    ("vertigo", "de_vertigo"), ("piranesi", "de_piranesi"), ("chateau", "de_chateau"), ("mirage", "de_mirage"), ("italy", "cs_italy"),
    ("office", "cs_office"), ("assault", "cs_assault"), ("militia", "cs_militia"), ("survivor", "de_survivor"), ("storm", "de_storm"),
];
/// Spots people hold and call ("a" and "b" are the sites)
const SPOTS: &[&str] = &["a", "b", "mid", "long", "short", "banana", "ramp", "apps", "apartments", "tunnels", "tuns", "connector", "cat", "catwalk", "pit", "palace", "heaven", "outside", "upper", "lower", "vents", "window", "doors", "ct"];
/// Guns you can promise someone (the game checks the dropped gun's model)
const GUNS: &[(&str, &str)] = &[("awp", "awp"), ("ak", "ak47"), ("ak47", "ak47"), ("m4", "m4a1"), ("m4a1", "m4a1"), ("colt", "m4a1"), ("deagle", "deagle"), ("scout", "scout"), ("mp5", "mp5"), ("famas", "famas"), ("galil", "galil")];
const INSULTS: &[&str] = &["noob", "n00b", "nub", "newb", "trash", "garbage", "useless", "terrible", "awful", "worst", "idiot", "moron", "clown", "braindead", "bot", "bad", "baiter", "camper", "retard"];
const PRAISE: &[&str] = &["legend", "beast", "god", "insane", "sick", "goat", "best", "mvp", "hero", "carry", "monster", "machine", "boss"];
const LAUGHS: &[&str] = &["lol", "lmao", "lolol", "haha", "hahaha", "rofl", "xd", "hehe", "kek", "lul"];

fn spot_of(w: &[String], from: usize) -> Option<String> {
    // "b", "b site", "site b", "bombsite b", "long a" (the first spot word within three)
    for x in w.iter().skip(from).take(3) {
        let x = x.as_str();
        if x == "bombsite" || x == "site" {
            continue;
        }
        if SPOTS.contains(&x) {
            return Some(match x {
                "apartments" => "apps".into(),
                "tuns" => "tunnels".into(),
                "catwalk" => "cat".into(),
                s => s.into(),
            });
        }
        if !["the", "down", "it", "on", "at", "for", "u", "you", "ya"].contains(&x) {
            return None;
        }
    }
    None
}

fn map_in(w: &[String]) -> String {
    w.iter().find_map(|x| MAPS.iter().find(|(k, _)| k == x).map(|(_, m)| m.to_string())).unwrap_or_default()
}

/// Where a first-person commitment starts ("i will", "ill", "im gonna", "i promise", "i swear",
/// "i got"), the index after it
fn commitment(w: &[String]) -> Option<usize> {
    let s = |i: usize| w.get(i).map(String::as_str).unwrap_or("");
    for i in 0..w.len() {
        let mut a = match (s(i), s(i + 1), s(i + 2)) {
            ("i", "will" | "promise" | "swear" | "got", _) => i + 2,
            ("ill" | "imma" | "ima", _, _) => i + 1,
            ("im", "gonna" | "gon", _) => i + 2,
            ("im", "going", "to") => i + 3,
            ("i", "am", "gonna") => i + 3,
            ("i", "am", "going") if s(i + 3) == "to" => i + 4,
            _ => continue,
        };
        // "i promise to", "ill promise", "i promise i will", "i swear ill"
        loop {
            match (s(a), s(a + 1)) {
                ("to" | "promise" | "will", _) | ("ill", _) => a += 1,
                ("i", "will") => a += 2,
                _ => break,
            }
        }
        return Some(a);
    }
    None
}

/// The moments in a typed line, by precise rules (nothing when unsure). `to` is the bot's name.
pub fn found_in(text: &str, to: &str) -> Vec<Found> {
    let w = words(text);
    let s = |i: usize| w.get(i).map(String::as_str).unwrap_or("");
    let has = |x: &str| w.iter().any(|y| y == x);
    let phrase = |p: &str| format!(" {} ", w.join(" ")).contains(&format!(" {p} "));
    let mut out: Vec<Found> = vec![];
    let map = map_in(&w);
    // ---- a promise
    if let Some(a) = commitment(&w) {
        let verb = s(a);
        if ["hold", "anchor", "watch", "guard", "take", "play", "defend", "stay", "lock", "have", "got", "cover"].contains(&verb) || SPOTS.contains(&verb) {
            let from = if SPOTS.contains(&verb) { a } else { a + 1 };
            if let Some(spot) = spot_of(&w, from) {
                out.push(Found { kind: "promise", act: "hold".into(), what: spot.clone(), map: map.clone(), note: format!("hold {spot}"), weight: 1 });
            }
        } else if ["drop", "buy", "get", "give"].contains(&verb) {
            // "ill drop u an awp", "ill buy you a m4"
            let gun = w.iter().skip(a + 1).take(4).find_map(|x| GUNS.iter().find(|(k, _)| k == x).map(|(_, g)| g.to_string()));
            if let Some(g) = gun {
                out.push(Found { kind: "promise", act: "drop".into(), what: g.clone(), map: map.clone(), note: format!("drop {g}"), weight: 1 });
            }
        } else if verb == "carry" || (verb == "top" && s(a + 1) == "frag") || (verb == "frag" && s(a + 1) == "out") {
            out.push(Found { kind: "promise", act: "carry".into(), map: map.clone(), note: "carry tonight".into(), weight: 1, ..Default::default() });
        } else if verb == "entry" || (verb == "go" && s(a + 1) == "first") || (verb == "open" && s(a + 1) == "up") {
            out.push(Found { kind: "promise", act: "entry".into(), map: map.clone(), note: "entry tonight".into(), weight: 1, ..Default::default() });
        } else if (has("promise") || has("swear")) && w.len() > 2 {
            let note: String = w.iter().skip(a).take(6).cloned().collect::<Vec<_>>().join(" ");
            if !note.is_empty() {
                out.push(Found { kind: "promise", act: "other".into(), map: map.clone(), note, weight: 1, ..Default::default() });
            }
        }
    }
    // "we got this", "we will win", "well win" (a promise for the night)
    if out.is_empty() && (phrase("we got this") || phrase("we will win") || phrase("well win") || phrase("were gonna win") || phrase("we gonna win") || phrase("we will beat them") || phrase("well beat them")) {
        out.push(Found { kind: "promise", act: "win".into(), map: map.clone(), note: "we win this one".into(), weight: 1, ..Default::default() });
    }
    // "you start next match", "u play sunday"
    if out.is_empty() && (s(0) == "you" || s(0) == "u") && w.iter().take(4).any(|x| x == "start" || x == "starting") && (has("next") || has("sunday") || has("tonight")) {
        out.push(Found { kind: "promise", act: "start".into(), note: "you start next match".into(), weight: 2, ..Default::default() });
    }
    // ---- a plan ("lets rush b", "we go a on inferno", "plan is b split")
    let plan_verbs = ["go", "rush", "stack", "split", "fake", "hit", "take", "push", "do", "play", "execute", "exec"];
    let lead = w.iter().position(|x| x == "lets" || x == "we" || x == "plan" || x == "strat" || x == "tonight");
    if let Some(l) = lead {
        let rest: Vec<&String> = w.iter().skip(l + 1).take(5).collect();
        let v = rest.iter().position(|x| plan_verbs.contains(&x.as_str()));
        if let Some(v) = v {
            let after: Vec<String> = rest.iter().skip(v).map(|x| x.to_string()).collect();
            let spot = spot_of(&after, 1).or_else(|| (v > 0).then(|| spot_of(&rest.iter().map(|x| x.to_string()).collect::<Vec<_>>(), v.saturating_sub(1))).flatten());
            if let Some(spot) = spot {
                let verb = after[0].as_str();
                let call = match verb {
                    "go" | "take" | "hit" | "play" | "do" | "execute" | "exec" => format!("go {spot}"),
                    v => format!("{v} {spot}"),
                };
                if !out.iter().any(|f| f.kind == "promise") {
                    out.push(Found { kind: "plan", act: "plan".into(), what: call.clone(), map: map.clone(), note: call, weight: 1 });
                }
            }
        }
    }
    // "b rush", "a split" with a map or "tonight"
    if !out.iter().any(|f| f.kind == "plan" || f.kind == "promise") && (!map.is_empty() || has("tonight") || has("sunday")) {
        for i in 0..w.len().saturating_sub(1) {
            if (w[i] == "a" || w[i] == "b") && ["rush", "split", "stack", "exec", "execute", "fake"].contains(&w[i + 1].as_str()) {
                let call = format!("{} {}", w[i + 1], w[i]);
                out.push(Found { kind: "plan", act: "plan".into(), what: call.clone(), map: map.clone(), note: call, weight: 1 });
                break;
            }
        }
    }
    // ---- an ask ("stop rushing", "slow down", "play with the team")
    let stop = w.iter().position(|x| ["stop", "dont", "quit", "no"].contains(&x.as_str()));
    if let Some(i) = stop {
        let next = s(i + 1);
        let next = if next == "more" { s(i + 2) } else { next };
        let calm = ["rushing", "rush", "peeking", "peek", "pushing", "push", "dying", "running", "going", "wide", "swinging", "ego"];
        let push = ["camping", "camp", "lurking", "lurk", "baiting", "bait", "hiding", "waiting"];
        if calm.contains(&next) {
            out.push(Found { kind: "ask", act: "calm".into(), note: format!("stop {}", if next.ends_with("ing") { next.to_string() } else { format!("{next}ing").replace("eing", "ing") }), weight: -1, ..Default::default() });
        } else if push.contains(&next) {
            out.push(Found { kind: "ask", act: "push".into(), note: format!("stop {next}"), weight: -1, ..Default::default() });
        }
    }
    if !out.iter().any(|f| f.kind == "ask") {
        if phrase("slow down") || phrase("play slower") || phrase("be patient") || phrase("play safe") || phrase("play it safe") {
            out.push(Found { kind: "ask", act: "calm".into(), note: "slow down".into(), weight: -1, ..Default::default() });
        } else if phrase("play aggressive") || phrase("be aggressive") || phrase("more aggressive") || phrase("push more") || phrase("be more aggressive") || phrase("entry more") {
            out.push(Found { kind: "ask", act: "push".into(), note: "play more aggressive".into(), weight: -1, ..Default::default() });
        } else if phrase("play with the team") || phrase("stick with the team") || phrase("stick together") || phrase("stay with the team") || phrase("trade me") || phrase("play for the team") || phrase("stick with me") {
            out.push(Found { kind: "ask", act: "team".into(), note: "play with the team".into(), weight: -1, ..Default::default() });
        }
    }
    // ---- a nickname ("ill call you X", "ur name is X now", "from now on ur X")
    let nick_at = (0..w.len()).find_map(|i| {
        if s(i) == "call" && (s(i + 1) == "you" || s(i + 1) == "u") && commitment(&w[..i.min(w.len())]).is_some() {
            Some(i + 2)
        } else if (s(i) == "ur" || s(i) == "your") && ["name", "nickname", "nick"].contains(&s(i + 1)) && s(i + 2) == "is" {
            Some(i + 3)
        } else if (s(i) == "ur" || s(i) == "your") && s(i + 1) == "new" && ["name", "nickname", "nick"].contains(&s(i + 2)) && s(i + 3) == "is" {
            Some(i + 4)
        } else if s(i) == "from" && s(i + 1) == "now" && s(i + 2) == "on" && ["ur", "youre", "you"].contains(&s(i + 3)) {
            Some(if s(i + 3) == "you" && s(i + 4) == "are" { i + 5 } else { i + 4 })
        } else {
            None
        }
    });
    if let Some(i) = nick_at {
        let nick: Vec<&str> = w.iter().skip(i).take(2).map(String::as_str).filter(|x| !["now", "ok", "lol", "then", "from"].contains(x)).collect();
        let nick = nick.join(" ");
        if !nick.is_empty() && nick.len() <= 16 && nick != to.to_lowercase() {
            out.push(Found { kind: "nickname", act: "him".into(), what: nick.clone(), note: format!("calls him {nick}"), weight: 1, ..Default::default() });
        }
    }
    // ---- an argument (an insult at him) or praise
    let at_him = |i: usize| (i.saturating_sub(3)..i).any(|j| ["you", "u", "ur", "youre", "your", "hes", "ya"].contains(&s(j)) || s(j) == to.to_lowercase());
    if phrase("stfu") || phrase("shut up") || phrase("your fault") || phrase("ur fault") || phrase("you suck") || phrase("u suck") || phrase("l2p") || phrase("learn to play") || phrase("uninstall") {
        let what = if phrase("your fault") || phrase("ur fault") { "blamed him" } else if phrase("stfu") || phrase("shut up") { "told him to shut up" } else { "said he sucks" };
        out.push(Found { kind: "argument", note: what.into(), weight: -2, ..Default::default() });
    } else if let Some(i) = w.iter().enumerate().position(|(i, x)| INSULTS.contains(&x.as_str()) && at_him(i)) {
        let word = w[i].clone();
        // ("ur not bad", "not a noob")
        if !(i >= 1 && (s(i - 1) == "not" || s(i.saturating_sub(2)) == "not")) {
            out.push(Found { kind: "argument", note: format!("called him {}{word}", if ["bot", "clown", "idiot", "moron", "noob", "n00b", "nub", "newb", "baiter", "camper"].contains(&word.as_str()) { "a " } else { "" }), weight: -2, ..Default::default() });
        }
    }
    if !out.iter().any(|f| f.kind == "argument") {
        let praised = w.iter().enumerate().find(|(i, x)| PRAISE.contains(&x.as_str()) && at_him(*i)).map(|(_, x)| x.clone());
        if let Some(p) = praised {
            out.push(Found { kind: "praise", note: format!("called him a {p}"), weight: 2, ..Default::default() });
        } else if phrase("well played") || phrase("good job") || phrase("nice job") || phrase("great game") || phrase("proud of you") || phrase("you carried") || phrase("u carried") || phrase("thank you") || phrase("thanks man") {
            out.push(Found { kind: "praise", note: "said he played well".into(), weight: 1, ..Default::default() });
        }
    }
    out
}

/// A joke: you weren't arguing and he laughed at it (his reply, with AI Conversation)
pub fn joke_in(text: &str, reply: &str) -> Option<Found> {
    let r = words(reply);
    let w = words(text);
    if w.len() < 3 || !r.iter().any(|x| LAUGHS.contains(&x.as_str())) {
        return None;
    }
    let note: String = w.iter().take(6).cloned().collect::<Vec<_>>().join(" ");
    Some(Found { kind: "joke", note, weight: 1, ..Default::default() })
}

/// Whether his reply turns an ask down ("nah", "no", "make me")
pub fn refuses(reply: &str) -> bool {
    let w = words(reply);
    let p = format!(" {} ", w.join(" "));
    ["nah", "no", "nope", "never", "lol no"].iter().any(|x| p.starts_with(&format!(" {x} "))) || [" make me ", " no way ", " not happening ", " dont tell me ", " cry about it "].iter().any(|x| p.contains(x))
}

/// A line the rules didn't place but that has a cue worth asking the model about
pub fn worth_asking(text: &str) -> bool {
    let w = words(text);
    let cues = ["promise", "swear", "ill", "imma", "gonna", "lets", "plan", "strat", "stop", "dont", "please", "pls", "plz", "call", "name"];
    w.len() >= 3 && w.iter().any(|x| cues.contains(&x.as_str()))
}

/// The few-shot prompt for the local model: one line back, "kind: summary" or "none"
pub fn model_prompt(text: &str) -> String {
    let line = crate::smartchat::reply::plain(text, 160);
    format!(
        "What does this clan chat line commit to? Answer with one line: kind: short summary. Kinds: promise, plan, argument, praise, nickname, ask, none.\n\
Line: ill hold b all night\nOut: promise: hold b\n\
Line: ur so bad at this game\nOut: argument: called him bad\n\
Line: on inferno we rush b\nOut: plan: rush b on inferno\n\
Line: stop running in alone pls\nOut: ask: stop rushing\n\
Line: lol ok see u later\nOut: none\n\
Line: {line}\nOut:"
    )
}

/// The model's answer to model_prompt, checked against the line (conservative: a known kind,
/// short, its words from the line), as a moment; the rules read its summary for the details
pub fn from_model(answer: &str, text: &str, to: &str) -> Option<Found> {
    let a = answer.lines().next().unwrap_or("").trim().to_lowercase();
    let (kind, summary) = a.split_once(':')?;
    let kind = KINDS.iter().find(|k| **k == kind.trim())?;
    let summary = crate::smartchat::reply::plain(summary.trim(), 60);
    if summary.is_empty() || summary.split_whitespace().count() > 8 || *kind == "joke" {
        return None;
    }
    // (what it's about has to come from the line: a spot, a gun, a map, a name; the verbs and
    // "called him" / "told him" are the model's own words)
    let line = words(text);
    let filler = ["called", "him", "her", "told", "to", "a", "an", "the", "on", "at", "said", "he", "his", "is", "you", "u", "we", "it", "and", "then", "in", "for"];
    let verbs = ["hold", "drop", "buy", "give", "get", "rush", "go", "push", "play", "take", "split", "stack", "fake", "carry", "entry", "stop", "slow", "down", "rushing", "camping", "peeking", "calls", "name"];
    let sw: Vec<String> = words(&summary).into_iter().filter(|x| !filler.contains(&x.as_str())).collect();
    let things: Vec<&String> = sw.iter().filter(|x| !verbs.contains(&x.as_str())).collect();
    if sw.is_empty() || things.iter().any(|x| !line.contains(x)) || (things.is_empty() && !sw.iter().any(|x| line.contains(x))) {
        return None;
    }
    // (the rules on the summary give the details; else a plain one of that kind)
    let lead = match *kind {
        "promise" => "i will ",
        "plan" => "lets ",
        "nickname" => "ur name is ",
        _ => "",
    };
    if let Some(f) = found_in(&format!("{lead}{summary}"), to).into_iter().find(|f| f.kind == *kind) {
        return Some(Found { map: if f.map.is_empty() { map_in(&line) } else { f.map }, ..f });
    }
    match *kind {
        "promise" => Some(Found { kind: "promise", act: "other".into(), map: map_in(&line), note: summary, weight: 1, ..Default::default() }),
        "plan" => Some(Found { kind: "plan", act: "plan".into(), what: summary.clone(), map: map_in(&line), note: summary, weight: 1 }),
        "ask" => Some(Found { kind: "ask", act: "other".into(), note: summary, weight: -1, ..Default::default() }),
        "argument" => Some(Found { kind: "argument", note: summary, weight: -2, ..Default::default() }),
        "praise" => Some(Found { kind: "praise", note: summary, weight: 1, ..Default::default() }),
        _ => None,
    }
}

/// What you typed to `who` (and his reply, with AI Conversation) as moments. `model`: asks the
/// local model about a line with a cue the rules didn't place (None: it isn't up). Returns the
/// moments' ids.
pub fn from_typed(c: &mut Career, who: &str, person: &str, text: &str, reply: Option<&str>, model: Option<&dyn Fn(&str) -> Option<String>>) -> Vec<u32> {
    let Some(name) = c.player(who).map(|p| p.name.clone()) else { return vec![] };
    let (found, src) = read_typed(&name, text, reply, model);
    keep_found(c, who, person, found, src, reply)
}

/// The moments in a typed line to `name` (the bot), and where they came from ("typed": the rules,
/// "model"); the model is asked only when the rules found nothing and the line has a cue
pub fn read_typed(name: &str, text: &str, reply: Option<&str>, model: Option<&dyn Fn(&str) -> Option<String>>) -> (Vec<Found>, &'static str) {
    let mut found = found_in(text, name);
    let mut src = "typed";
    if found.is_empty() && worth_asking(text) {
        if let Some(ask) = model {
            if let Some(f) = ask(&model_prompt(text)).and_then(|a| from_model(&a, text, name)) {
                found.push(f);
                src = "model";
            }
        }
    }
    if found.is_empty() {
        if let Some(j) = reply.and_then(|r| joke_in(text, r)) {
            found.push(j);
        }
    }
    (found, src)
}

/// His reply to a line you typed (careerfix's /reply comes after /say, which already kept the
/// line's moments with no reply): an ask in that line he turns down is refused, not agreed, and a
/// joke he laughed at is kept when the line held nothing else. Returns how many changed or came.
pub fn after_reply(c: &mut Career, who: &str, person: &str, text: &str, reply: &str) -> usize {
    let Some(name) = c.player(who).map(|p| p.name.clone()) else { return 0 };
    let found = found_in(text, &name);
    let mut n = 0;
    if found.iter().any(|f| f.kind == "ask") && refuses(reply) {
        let mut v = list(c);
        let week = c.week;
        if let Some(t) = v.iter_mut().filter(|t| t.who == who && t.person == person && t.kind == "ask" && t.state == "agreed" && t.week == week && t.nights == 0).max_by_key(|t| t.id) {
            t.state = "refused".into();
            t.until = fade_week(t, week);
            n += 1;
        }
        if n > 0 {
            put(c, &v);
        }
    } else if found.is_empty() {
        // (a line the model placed at /say isn't a joke as well)
        let newest = list(c).into_iter().max_by_key(|t| t.id);
        let placed = newest.is_some_and(|t| t.who == who && t.person == person && t.src == "model" && t.week == c.week);
        if !placed {
            if let Some(j) = joke_in(text, reply) {
                n += keep_found(c, who, person, vec![j], "typed", Some(reply)).len();
            }
        }
    }
    n
}

/// read_typed's moments into the career, as what `person` said to `who`
pub fn keep_found(c: &mut Career, who: &str, person: &str, found: Vec<Found>, src: &str, reply: Option<&str>) -> Vec<u32> {
    let feel = c.player(who).map_or(0, |p| p.feel);
    let mut ids = vec![];
    for f in found {
        let mut t = Talked { who: who.into(), person: person.into(), kind: f.kind.into(), act: f.act, what: f.what, map: f.map, note: f.note, weight: f.weight, src: src.into(), ..Default::default() };
        if t.kind == "ask" {
            let no = reply.is_some_and(refuses) || feel <= -2;
            t.state = if no { "refused".into() } else { "agreed".into() };
        }
        if let Some(id) = add(c, t) {
            ids.push(id);
        }
    }
    ids
}

// ---- the night ---------------------------------------------------------------------------------

/// Whether an open moment is for this night: the map it names (or any), and not settled yet
fn for_night(t: &Talked, n: &Night) -> bool {
    // ("you start next match" is about a match night: a scrim or a dry run never keeps it; N-09)
    if t.kind == "promise" && t.act == "start" && !matches!(n.kind.as_str(), "match" | "cup" | "lan") {
        return false;
    }
    (t.map.is_empty() || t.map == n.map) && (t.state.is_empty() || t.state == "agreed" || (t.kind == "ask" && t.state == "listened" && t.nights < ASK_NIGHTS))
}

/// How much a moment matters tonight: open promises, plans and asks for this night first, then
/// this map, then the strongest and newest
fn score(t: &Talked, n: &Night, week: u32) -> i32 {
    let mut s = t.weight.unsigned_abs() as i32;
    if matches!(t.kind.as_str(), "promise" | "plan" | "ask") && for_night(t, n) {
        s += if t.kind == "promise" { 12 } else { 10 };
    }
    if !t.map.is_empty() && t.map == n.map {
        s += 3;
    }
    if t.week + 1 >= week {
        s += 1;
    }
    if t.kind == "nickname" {
        s += 1;
    }
    s
}

/// Tonight's people: ("you" or a friend's player id, the name the game knows them by: "you" for
/// the host, a friend's game name)
pub fn people_tonight(c: &Career, n: &Night) -> Vec<(String, String)> {
    let mut out = vec![];
    if super::night::you_play(n) {
        out.push(("you".to_string(), "you".to_string()));
    }
    for (id, name, _, _) in super::coop::people(c, n) {
        out.push((id, name));
    }
    out
}

/// The moments tonight for one bot and person, most relevant first (PER_NIGHT at most)
pub fn relevant(c: &Career, n: &Night, who: &str, person: &str) -> Vec<Talked> {
    let mut v: Vec<Talked> = list(c).into_iter().filter(|t| t.who == who && t.person == person && t.until >= c.week).collect();
    v.retain(|t| !(t.kind == "plan" && !t.map.is_empty() && t.map != n.map));
    v.sort_by_key(|t| (std::cmp::Reverse(score(t, n, c.week)), std::cmp::Reverse(t.id)));
    v.truncate(PER_NIGHT);
    v
}

fn short_map(m: &str) -> &str {
    m.split_once('_').map(|(_, x)| x).unwrap_or(m)
}

/// A moment as the bot remembers it, in a few English words for the game ({p}: the person, filled
/// in by the plugin with their name)
pub fn game_text(t: &Talked) -> String {
    let on = if t.map.is_empty() { String::new() } else { format!(" on {}", short_map(&t.map)) };
    let base = match (t.kind.as_str(), t.act.as_str()) {
        ("promise", "hold") => format!("{{p}} promised in irc to hold {}{on}", t.what),
        ("promise", "drop") => format!("{{p}} promised in irc to drop you an {}", t.what),
        ("promise", "start") => "{p} promised in irc you'd start this match".to_string(),
        ("promise", "win") => "{p} said in irc we win this one".to_string(),
        ("promise", "carry") => "{p} promised in irc to carry tonight".to_string(),
        ("promise", "entry") => "{p} promised in irc to entry tonight".to_string(),
        ("promise", "jerseys") => "{p} promised the clan jerseys".to_string(),
        ("promise", _) => format!("{{p}} promised in irc: {}", t.note),
        ("plan", _) => format!("agreed with {{p}} in irc: {}{on}", t.what),
        ("ask", _) => format!("{{p}} asked you in irc to {}{}", ask_words(t), match t.state.as_str() {
            "refused" => " (you said no)",
            "ignored" => " (you didnt)",
            _ => " (you said ok)",
        }),
        ("nickname", "you") => format!("you call {{p}} \"{}\"", t.what),
        ("nickname", _) => format!("{{p}} calls you \"{}\" since irc", t.what),
        ("argument", _) => as_you(&format!("{{p}} {} in irc", if t.note.is_empty() { "argued with him" } else { &t.note })),
        ("praise", _) => as_you(&format!("{{p}} {} in irc", if t.note.is_empty() { "praised him" } else { &t.note })),
        ("joke", _) if t.src == "choice" => as_you(&format!("{{p}} {} in irc", t.note)),
        ("joke", _) => format!("joked with {{p}} in irc: {}", t.note),
        _ => format!("{{p}}: {}", t.note),
    };
    let state = match t.state.as_str() {
        "kept" => " (kept it)",
        "broken" => " (broke it)",
        "worked" => " (it worked)",
        "flopped" => " (it flopped)",
        _ => "",
    };
    crate::smartchat::reply::plain(&format!("{base}{state}"), 100)
}

/// A note about him ("called him trash") as he hears it ("called you trash")
fn as_you(s: &str) -> String {
    format!("{s} ").replace(" him ", " you ").replace(" him,", " you,").replace(" his ", " your ").replace(" he ", " you ").replace(" he'd ", " you'd ").trim_end().to_string()
}

fn ask_words(t: &Talked) -> String {
    if !t.note.is_empty() && t.src != "choice" {
        return t.note.clone();
    }
    match t.act.as_str() {
        "calm" => "slow down".into(),
        "push" => "play more aggressive".into(),
        "team" => "trade the team".into(),
        "better" => "fix his game".into(),
        _ => t.note.clone(),
    }
}

/// A moment as the Locker room's prompt reads it (the person is "you"; what you said about him
/// stays about him)
pub fn talk_text(t: &Talked, person_name: &str) -> String {
    let state = match t.state.as_str() {
        "kept" => " (kept it)",
        "broken" => " (broke it)",
        "worked" => " (it worked)",
        "flopped" => " (it flopped)",
        _ => "",
    };
    // (game_text is as he remembers it, "you" being him: here he's "him")
    let text = match (t.kind.as_str(), t.act.as_str()) {
        ("argument" | "praise" | "joke", _) if !t.note.is_empty() => format!("{{p}} {} in irc{state}", format!("{} ", t.note).replace(" your ", " his ").trim_end()),
        ("nickname", "you") => format!("he calls {{p}} \"{}\"", t.what),
        ("nickname", _) => format!("{{p}} call him \"{}\" since irc", t.what),
        _ => format!("{} ", game_text(t)).replace(" you'd ", " he'd ").replace(" you ", " him ").replace("(you said", "(he said").replace("(you didnt", "(he didnt").trim_end().to_string(),
    };
    crate::smartchat::reply::plain(&text.replace("{p}", person_name), 100)
}

/// career_talk.ini: tonight's moments for gm_botchat, or None when there are none. Tab-separated:
/// id, the bot's game name, the person ("you" or a friend's game name), kind, act, what, state,
/// the line for the prompt.
pub fn ini(c: &Career, n: &Night, match_id: &str) -> Option<String> {
    ini_with(c, n, match_id, &people_tonight(c, n), None)
}

/// ini for these people; `bench` (bench tests only): a bot's game name that stands in for "you"
pub fn ini_with(c: &Career, n: &Night, match_id: &str, people: &[(String, String)], bench: Option<&str>) -> Option<String> {
    let [home, away] = super::night::lineup(c, n);
    // (every field one field on one line, the career file's ids and kinds too: F7-03)
    let clean = |s: &str| s.chars().map(|ch| if crate::datafile::forbidden(ch) { ' ' } else { ch }).collect::<String>();
    let mut rows = vec![];
    for p in home.iter().chain(away.iter()) {
        for (pid, pname) in people {
            if *pid == p.id {
                continue;
            }
            for t in relevant(c, n, &p.id, pid) {
                let state = if t.state.is_empty() { "open" } else { t.state.as_str() };
                rows.push(format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", t.id, clean(&super::clan::game_name(c, p)), clean(pname), crate::datafile::word(&t.kind), if t.act.is_empty() { "-".into() } else { crate::datafile::word(&t.act) }, if t.what.is_empty() { "-".into() } else { clean(&t.what) }, crate::datafile::word(state), clean(&game_text(&t))));
            }
        }
    }
    if rows.is_empty() {
        return None;
    }
    let mut out = vec![
        "; Written by Loner-Strike for a Career night: what was said in the Locker room (gm_botchat reads it on this night only).".to_string(),
        crate::datafile::line("id", match_id, ""),
        crate::datafile::line("map", &n.map, crate::datafile::WORD),
    ];
    // (tonight's friends by their game names: everyone else who's a person is "you")
    let friends: Vec<String> = people.iter().filter(|(id, _)| id != "you").map(|(_, name)| clean(name)).collect();
    if !friends.is_empty() {
        out.push(format!("friends={}", friends.join("\t")));
    }
    if let Some(b) = bench {
        out.push(format!("bench={}", clean(b)));
    }
    out.extend([
        "[talk]".to_string(),
        "; id\tbot\tperson\tkind\tact\twhat\tstate\ttext".into(),
    ]);
    out.extend(rows);
    Some(out.join("\r\n") + "\r\n")
}

/// How an agreed ask changes how he plays tonight: (aggression, teamwork) added to his numbers
pub fn nudge(c: &Career, n: &Night, who: &str) -> (i32, i32) {
    let mut a = 0;
    let mut tw = 0;
    for t in list(c).iter().filter(|t| t.who == who && t.kind == "ask" && (t.state == "agreed" || (t.state == "listened" && t.nights < ASK_NIGHTS)) && t.until >= c.week) {
        if !t.map.is_empty() && t.map != n.map {
            continue;
        }
        match t.act.as_str() {
            "calm" => a -= 15,
            "push" => a += 12,
            "team" => tw += 10,
            _ => {}
        }
    }
    (a.clamp(-25, 25), tw.clamp(0, 15))
}

/// career_talk_result.txt: per moment the game judged, its numbers
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Judged {
    pub id: u32,
    pub held: u32,
    pub of: u32,
    pub dropped: u32,
    pub said: u32,
}

pub fn parse_result(text: &str, match_id: &str) -> Vec<Judged> {
    let mut ok = false;
    let mut out = vec![];
    for l in text.lines() {
        let l = l.trim();
        if let Some(id) = l.strip_prefix("id=") {
            ok = id == match_id;
            continue;
        }
        if !ok || l.is_empty() || l.starts_with(';') {
            continue;
        }
        let mut j = Judged::default();
        for (i, part) in l.split_whitespace().enumerate() {
            if i == 0 {
                j.id = part.parse().unwrap_or(0);
                continue;
            }
            let Some((k, v)) = part.split_once('=') else { continue };
            let v: u32 = v.parse().unwrap_or(0);
            match k {
                "held" => j.held = v,
                "of" => j.of = v,
                "dropped" => j.dropped = v,
                "said" => j.said = v,
                _ => {}
            }
        }
        if j.id > 0 {
            out.push(j);
        }
    }
    out
}

/// The night's line for a person: the host's ("you") or a friend's (their player id)
fn line_of<'a>(o: &'a Outcome, person: &str) -> Option<&'a super::save::Line> {
    o.teams[0].iter().find(|l| l.id == person)
}

/// After a match night: the open moments that were for it are settled from what the game saw
/// (`judged`, career_talk_result.txt) and the night's numbers; each one he says something about in
/// #clan, how he feels about you moves a step, and the moment keeps the outcome for next time.
pub fn after_night(c: &mut Career, n: &Night, o: &Outcome, judged: &[Judged]) {
    // (a no-show or a forfeit wasn't played out either: its moments wait too, story::given)
    if !matches!(n.kind.as_str(), "match" | "scrim" | "lan" | "cup") || matches!(o.how.as_str(), "skip" | "watch" | "quick") || super::story::given(o) {
        // (nights without you: an agreed ask still played out, the rest waits for a night you play)
        let mut v = list(c);
        for t in v.iter_mut().filter(|t| t.kind == "ask" && for_night(t, n) && o.teams[0].iter().any(|l| l.id == t.who)) {
            t.nights += 1;
        }
        put(c, &v);
        fade(c);
        return;
    }
    let won = o.score[0] > o.score[1];
    let mut v = list(c);
    let mut said: Vec<(String, String, Value, i8)> = vec![];
    for t in v.iter_mut() {
        if !for_night(t, n) {
            continue;
        }
        let bot_played = o.teams.iter().flatten().any(|l| l.id == t.who);
        let person_line = line_of(o, &t.person).cloned();
        let j = judged.iter().find(|j| j.id == t.id);
        let mut out = Map::new();
        out.insert("night".into(), json!(n.id));
        out.insert("map".into(), json!(o.map));
        let before = t.state.clone();
        match (t.kind.as_str(), t.act.as_str()) {
            ("promise", "hold") => {
                let (held, of) = j.map_or((0, 0), |j| (j.held, j.of));
                if of == 0 || person_line.is_none() {
                    continue;
                }
                out.insert("held".into(), json!(held));
                out.insert("of".into(), json!(of));
                t.state = if held * 5 >= of * 3 { "kept" } else { "broken" }.into();
            }
            ("promise", "drop") => {
                if person_line.is_none() || !bot_played {
                    continue;
                }
                let d = j.map_or(0, |j| j.dropped);
                out.insert("dropped".into(), json!(d));
                t.state = if d > 0 { "kept" } else { "broken" }.into();
            }
            ("promise", "start") => {
                let played = o.teams[0].iter().any(|l| l.id == t.who);
                t.state = if played { "kept" } else { "broken" }.into();
            }
            ("promise", "win") => {
                out.insert("score".into(), json!(o.score));
                t.state = if won { "kept" } else { "broken" }.into();
            }
            ("promise", "carry") | ("promise", "entry") => {
                let Some(l) = person_line else { continue };
                let r = super::people::rating(&l);
                out.insert("k".into(), json!(l.k));
                out.insert("d".into(), json!(l.d));
                let ok = if t.act == "carry" { r >= 1.15 || o.teams[0].iter().all(|x| x.k <= l.k) } else { l.ok + l.od >= 3 && l.ok >= l.od };
                t.state = if ok { "kept" } else { "broken" }.into();
            }
            ("promise", _) => {
                // (nothing the game can check: it stays a promise until it fades)
                continue;
            }
            ("plan", _) => {
                if person_line.is_none() && !bot_played {
                    continue;
                }
                out.insert("score".into(), json!(o.score));
                t.state = if won { "worked" } else { "flopped" }.into();
            }
            ("ask", _) => {
                if t.state == "refused" || !bot_played {
                    continue;
                }
                let Some(l) = o.teams[0].iter().find(|l| l.id == t.who).cloned() else { continue };
                out.insert("ok".into(), json!(l.ok));
                out.insert("od".into(), json!(l.od));
                let listened = match t.act.as_str() {
                    "calm" => l.od <= 2 || l.od * 4 <= o.rounds.max(1),
                    "push" => l.ok + l.od >= 3,
                    "better" => super::people::rating(&l) >= 1.0,
                    _ => true,
                };
                t.nights += 1;
                t.state = if listened { "listened" } else { "ignored" }.into();
            }
            _ => continue,
        }
        if t.state == before {
            continue;
        }
        t.outcome = out;
        t.until = fade_week(t, c.week);
        let good = matches!(t.state.as_str(), "kept" | "worked" | "listened");
        // (what he says about it in #clan: the outcome quoted next time)
        let key = format!("lockermem.irc.{}.{}", t.state, if t.kind == "promise" { t.act.as_str() } else { t.kind.as_str() });
        let mut a = json!({"what": t.what, "map": short_map(&o.map)});
        if let (Some(h), Some(of)) = (t.outcome.get("held"), t.outcome.get("of")) {
            a["held"] = h.clone();
            a["of"] = of.clone();
        }
        // (a promise kept or broken moves how he feels about you; how a plan went or whether he listened doesn't)
        let feel = if t.kind == "promise" { if good { 1 } else { -1 } } else { 0 };
        if t.person == "you" || c.player(&t.person).is_some() {
            said.push((t.who.clone(), key, a, feel));
        }
    }
    put(c, &v);
    for (who, key, a, feel) in said {
        super::story::say(c, "#clan", &who, &key, a, &n.id);
        if let Some(p) = c.player_mut(&who) {
            p.feel = (p.feel + feel).clamp(-5, 5);
        }
    }
    fade(c);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn career() -> Career {
        super::super::new_career("c-lockermem", "cstrike", 1)
    }

    fn f(text: &str) -> Vec<String> {
        found_in(text, "Sable").into_iter().map(|f| format!("{}/{}/{}/{}", f.kind, f.act, f.what, f.map)).collect()
    }

    #[test]
    fn the_rules_read_promises_plans_asks_and_the_rest() {
        assert_eq!(f("ill hold b tonight"), ["promise/hold/b/"]);
        assert_eq!(f("I'll hold B on inferno, promise"), ["promise/hold/b/de_inferno"]);
        assert_eq!(f("dont worry i got b site"), ["promise/hold/b/"]);
        assert_eq!(f("im gonna anchor long a"), ["promise/hold/long/"]);
        assert_eq!(f("i will buy you an awp next round"), ["promise/drop/awp/"]);
        assert_eq!(f("ill drop u a m4"), ["promise/drop/m4a1/"]);
        assert_eq!(f("relax ill carry"), ["promise/carry//"]);
        assert_eq!(f("lets rush b on inferno"), ["plan/plan/rush b/de_inferno"]);
        assert_eq!(f("we go a tonight"), ["plan/plan/go a/"]);
        assert_eq!(f("dust2: b split, ok?"), ["plan/plan/split b/de_dust2"]);
        assert_eq!(f("nap stop rushing pls"), ["ask/calm//"]);
        assert_eq!(f("stop camping in the corner"), ["ask/push//"]);
        assert_eq!(f("can you slow down a bit"), ["ask/calm//"]);
        assert_eq!(f("ur trash"), ["argument///"]);
        assert_eq!(f("stfu nap"), ["argument///"]);
        assert_eq!(f("youre a legend"), ["praise///"]);
        assert_eq!(f("from now on ur bigfoot"), ["nickname/him/bigfoot/"]);
        assert_eq!(f("ill call you tiny"), ["nickname/him/tiny/"]);
        // nothing when unsure
        assert!(f("ill be on at 9").is_empty(), "{:?}", f("ill be on at 9"));
        assert!(f("how was the scrim").is_empty());
        assert!(f("not bad at all").is_empty());
        assert!(f("ur not bad").is_empty());
        assert!(f("we should practice more").is_empty());
        assert!(f("the bot on b was dumb").is_empty(), "an insult at someone else isn't at him");
    }

    #[test]
    fn the_model_is_checked_against_the_line() {
        // a valid answer, its words from the line
        let m = from_model("promise: hold b", "trust me bro b is mine all night, promise", "Sable");
        assert_eq!(m.map(|f| (f.kind, f.act, f.what)), Some(("promise", "hold".into(), "b".into())));
        // words that aren't in the line, an unknown kind, too long: nothing
        assert!(from_model("promise: drop you an awp", "trust me bro b is mine", "Sable").is_none());
        assert!(from_model("secret: hold b", "hold b", "Sable").is_none());
        assert!(from_model("plan: we go b and then we go a and then mid and long", "we go b and then we go a and then mid and long", "Sable").is_none());
        assert!(from_model("none", "lol", "Sable").is_none());
        let p = from_model("plan: b rush on inferno", "inferno tonight, everyone b rush ok", "Sable").unwrap();
        assert_eq!((p.kind, p.map.as_str()), ("plan", "de_inferno"));
        assert!(model_prompt("hi \n there").ends_with("Line: hi there\nOut:"));
        assert!(worth_asking("i swear b is mine") && !worth_asking("gg"));
    }

    #[test]
    fn typed_lines_become_moments_per_person_and_asks_can_be_refused() {
        let mut c = career();
        let ids = from_typed(&mut c, "nap", "you", "ill hold b on inferno", Some("ok we will see"), None);
        assert_eq!(ids.len(), 1);
        let t = &list(&c)[0];
        assert_eq!((t.kind.as_str(), t.act.as_str(), t.what.as_str(), t.map.as_str(), t.person.as_str(), t.src.as_str()), ("promise", "hold", "b", "de_inferno", "you", "typed"));
        // the same again: still one
        from_typed(&mut c, "nap", "you", "i will hold b on inferno", None, None);
        assert_eq!(list(&c).len(), 1);
        // an ask he turns down
        from_typed(&mut c, "leek", "you", "stop rushing", Some("nah make me"), None);
        assert_eq!(list(&c).iter().find(|t| t.who == "leek").unwrap().state, "refused");
        from_typed(&mut c, "celery", "you", "stop rushing", Some("ok fine"), None);
        assert_eq!(list(&c).iter().find(|t| t.who == "celery").unwrap().state, "agreed");
        // a joke: he laughed
        from_typed(&mut c, "squishy", "you", "grandma says rush b again", Some("lol"), None);
        assert!(list(&c).iter().any(|t| t.who == "squishy" && t.kind == "joke"));
        // the model, only for a line with a cue the rules didn't place, checked
        let ask: &dyn Fn(&str) -> Option<String> = &|_| Some("promise: hold mid".into());
        let ids = from_typed(&mut c, "nap", "kev", "mid is mine all night i promise", None, Some(ask));
        let t = list(&c).into_iter().find(|t| ids.contains(&t.id)).unwrap();
        assert_eq!((t.src.as_str(), t.what.as_str(), t.person.as_str()), ("model", "mid", "kev"));
        // nobody: nothing
        assert!(from_typed(&mut c, "nobody", "you", "ill hold b", None, None).is_empty());
        // forget: one, one bot's, one person's, all
        let n = list(&c).len();
        assert_eq!(forget(&mut c, Some(t.id), None, None), 1);
        assert_eq!(list(&c).len(), n - 1);
        assert_eq!(forget(&mut c, None, Some("leek"), None), 1);
        assert!(of_person(&c, "kev").is_empty());
        assert!(forget(&mut c, None, None, None) >= 3);
        assert!(list(&c).is_empty());
    }

    #[test]
    fn the_reply_after_say_settles_an_ask_and_a_joke() {
        // /say keeps the line with no reply yet; /reply's answer settles it (after_reply)
        let mut c = career();
        from_typed(&mut c, "leek", "you", "stop rushing", None, None);
        assert_eq!(list(&c).iter().find(|t| t.who == "leek").unwrap().state, "agreed");
        assert_eq!(after_reply(&mut c, "leek", "you", "stop rushing", "nah make me"), 1);
        assert_eq!(list(&c).iter().find(|t| t.who == "leek").unwrap().state, "refused");
        // an ask he agrees to stays agreed
        from_typed(&mut c, "nap", "you", "can you slow down a bit", None, None);
        assert_eq!(after_reply(&mut c, "nap", "you", "can you slow down a bit", "ok ok"), 0);
        assert_eq!(list(&c).iter().find(|t| t.who == "nap" && t.kind == "ask").unwrap().state, "agreed");
        // a joke he laughs at, from a line with nothing else in it
        let n = list(&c).len();
        from_typed(&mut c, "nap", "you", "my mouse is older than you", None, None);
        assert_eq!(list(&c).len(), n);
        assert_eq!(after_reply(&mut c, "nap", "you", "my mouse is older than you", "lol true"), 1);
        assert!(list(&c).iter().any(|t| t.who == "nap" && t.kind == "joke"));
    }

    #[test]
    fn written_choices_map_to_moments() {
        let mut c = career();
        let e = Event { id: "bench".into(), who: "ethan".into(), chan: "ethan".into(), ..Default::default() };
        from_choice(&mut c, &e, 0);
        let t = &list(&c)[0];
        assert_eq!((t.kind.as_str(), t.act.as_str(), t.src.as_str(), t.key.as_str()), ("promise", "start", "choice", "lockermem.choice.bench.0"));
        assert!(!t.note.is_empty());
        let e = Event { id: "afterLoss".into(), who: "nap".into(), chan: "#clan".into(), args: json!({"blamedId": "squishy", "blamed": "Jace"}).as_object().cloned().unwrap(), ..Default::default() };
        from_choice(&mut c, &e, 0);
        let ask = list(&c).into_iter().find(|t| t.kind == "ask").unwrap();
        assert_eq!((ask.who.as_str(), ask.act.as_str(), ask.state.as_str()), ("squishy", "calm", "agreed"));
        // (a choice that says nothing to remember: nothing)
        let e = Event { id: "late".into(), who: "nap".into(), ..Default::default() };
        let n = list(&c).len();
        from_choice(&mut c, &e, 0);
        assert_eq!(list(&c).len(), n);
    }

    #[test]
    fn bad_ones_fade_faster_and_a_pair_keeps_six() {
        let mut c = career();
        from_typed(&mut c, "nap", "you", "ur trash", None, None);
        from_typed(&mut c, "nap", "you", "youre a legend", None, None);
        let v = list(&c);
        let (arg, praise) = (v.iter().find(|t| t.kind == "argument").unwrap(), v.iter().find(|t| t.kind == "praise").unwrap());
        assert!(arg.until < praise.until, "bad memories fade faster");
        c.week += WEEKS_BAD + 1;
        fade(&mut c);
        assert!(list(&c).iter().all(|t| t.kind != "argument"));
        assert!(list(&c).iter().any(|t| t.kind == "praise"));
        for spot in ["a", "b", "mid", "long", "short", "ramp", "banana"] {
            from_typed(&mut c, "nap", "you", &format!("ill hold {spot}"), None, None);
        }
        assert_eq!(list(&c).iter().filter(|t| t.who == "nap").count(), PER_PAIR);
    }

    fn night_on(c: &mut Career, map: &str) -> Night {
        let id = c.nights.iter().find(|n| n.kind == "match").unwrap().id.clone();
        let n = c.night_mut(&id).unwrap();
        n.map = map.into();
        n.starts = 1;
        n.how = "play".into();
        n.clone()
    }

    #[test]
    fn the_night_file_has_the_relevant_ones_for_tonight() {
        let mut c = career();
        let n = night_on(&mut c, "de_inferno");
        from_typed(&mut c, "nap", "you", "ill hold b on inferno", None, None);
        from_typed(&mut c, "nap", "you", "lets rush a on dust2", None, None);
        from_typed(&mut c, "nap", "you", "lets rush b on inferno", None, None);
        from_typed(&mut c, "nap", "you", "ur trash", None, None);
        from_typed(&mut c, "nap", "you", "youre a legend", None, None);
        from_typed(&mut c, "leek", "you", "stop rushing", Some("ok"), None);
        let text = ini(&c, &n, "m1").unwrap();
        println!("{text}");
        assert!(text.contains("id=m1\r\n") && text.contains("map=de_inferno"));
        let rows: Vec<Vec<&str>> = text.lines().filter(|l| !l.starts_with(';') && l.contains('\t')).map(|l| l.split('\t').collect()).collect();
        let nap: Vec<&Vec<&str>> = rows.iter().filter(|r| r[1].ends_with("Sable")).collect();
        assert_eq!(nap.len(), PER_NIGHT, "three for Sable at most");
        // the open promise and the plan for this map first; the dust2 plan isn't tonight's
        assert_eq!((nap[0][3], nap[0][4], nap[0][5], nap[0][6]), ("promise", "hold", "b", "open"));
        assert!(nap.iter().any(|r| r[3] == "plan" && r[5] == "rush b"));
        assert!(!rows.iter().any(|r| r[5] == "rush a"));
        assert!(nap[0][7].starts_with("{p} promised in irc to hold b on inferno"), "{}", nap[0][7]);
        assert!(rows.iter().any(|r| r[1].ends_with("Vex") && r[3] == "ask" && r[6] == "agreed"));
        // an agreed ask changes how he plays tonight
        assert_eq!(nudge(&c, &n, "leek"), (-15, 0));
        let people = crate::career::night::people_ini_for(&c, Some(&n), &crate::career::night::lineup(&c, &n)[0]);
        let leek = people.lines().find(|l| l.contains("Vex|")).unwrap();
        let aggr = crate::career::people::tonight(c.player("leek").unwrap()).stats.aggression as i32;
        assert!(!crate::career::night::people_ini(&c, &crate::career::night::lineup(&c, &n)[0]).contains(&format!("aggression={}", aggr - 15)), "only on your nights");
        assert!(leek.contains(&format!("aggression={}", (aggr - 15).clamp(0, 100))), "{leek}");
        // nobody playing tonight (you watch): no file
        let mut w = n.clone();
        w.how = "watch".into();
        assert!(ini(&c, &w, "m1").is_none());
    }

    /// F7-03: a memory's fields and the night's map from a career file never add a line or a field to
    /// career_talk.ini
    #[test]
    fn hostile_memories_stay_one_row_each() {
        let mut c = career();
        let mut n = night_on(&mut c, "de_inferno");
        from_typed(&mut c, "nap", "you", "ill hold b on inferno", None, None);
        from_typed(&mut c, "leek", "you", "stop rushing", Some("ok"), None);
        let mut v = list(&c);
        assert!(!v.is_empty());
        for t in v.iter_mut() {
            t.kind = format!("{}\r\nbench=evil", t.kind);
            t.act = format!("{}\tx\ty", t.act);
            t.state = "open\n[talk]".into();
            t.what = "b\r\nfriends=evil\u{2028}".into();
        }
        put(&mut c, &v);
        n.map = "de_inferno\r\nbench=evil".into();
        let text = ini(&c, &n, "m1").unwrap();
        assert!(!text.replace("\r\n", "").contains(['\r', '\n']), "{text:?}");
        let lines: Vec<&str> = text.split("\r\n").filter(|l| !l.is_empty()).collect();
        assert_eq!(lines.iter().filter(|l| **l == "[talk]").count(), 1, "{text}");
        assert!(!lines.iter().any(|l| l.starts_with("bench=") || l.starts_with("friends=")), "{text}");
        assert!(lines.contains(&"map=de_infernobenchevil"), "{text}");
        let rows: Vec<&&str> = lines.iter().filter(|l| l.contains('\t') && !l.starts_with(';')).collect();
        assert!(!rows.is_empty() && rows.iter().all(|r| r.split('\t').count() == 8), "{rows:?}");
    }

    fn outcome(map: &str, us: u32, them: u32) -> Outcome {
        use super::super::save::Line;
        Outcome {
            score: [us, them],
            rounds: us + them,
            map: map.into(),
            how: "play".into(),
            teams: [
                vec![Line { id: "you".into(), name: "Player".into(), k: 20, d: 10, rounds: us + them, ..Default::default() }, Line { id: "nap".into(), name: "Sable".into(), bot: 1, k: 10, d: 12, rounds: us + them, ..Default::default() }, Line { id: "leek".into(), name: "Vex".into(), bot: 1, k: 12, d: 12, od: 1, rounds: us + them, ..Default::default() }],
                vec![],
            ],
            ..Default::default()
        }
    }

    #[test]
    fn after_the_night_the_outcome_is_written_back() {
        let mut c = career();
        let n = night_on(&mut c, "de_inferno");
        from_typed(&mut c, "nap", "you", "ill hold b on inferno", None, None);
        from_typed(&mut c, "nap", "you", "ill drop you an awp", None, None);
        from_typed(&mut c, "nap", "you", "lets rush b on inferno", None, None);
        from_typed(&mut c, "leek", "you", "stop rushing", Some("ok"), None);
        from_typed(&mut c, "nap", "you", "lets go a on dust2", None, None);
        let feel = c.player("nap").unwrap().feel;
        let v = list(&c);
        let id = |act: &str| v.iter().find(|t| t.act == act).unwrap().id;
        let judged = parse_result(&format!("id=m1\r\n; id held of dropped said\r\n{} held=1 of=4 said=2\r\n{} dropped=1\r\n", id("hold"), id("drop")), "m1");
        assert_eq!(judged.len(), 2);
        assert!(parse_result("id=other\n1 held=3 of=3\n", "m1").is_empty(), "another night's file");
        after_night(&mut c, &n, &outcome("de_inferno", 16, 10), &judged);
        let v = list(&c);
        let get = |act: &str| v.iter().find(|t| t.act == act).unwrap().clone();
        let hold = get("hold");
        assert_eq!((hold.state.as_str(), hold.outcome["held"].as_u64(), hold.outcome["of"].as_u64()), ("broken", Some(1), Some(4)));
        assert!(hold.until <= c.week + WEEKS_BAD, "a broken promise fades faster");
        assert_eq!(get("drop").state, "kept");
        assert_eq!(get("calm").state, "listened");
        let plans: Vec<&Talked> = v.iter().filter(|t| t.kind == "plan").collect();
        assert_eq!(plans.iter().find(|t| t.map == "de_inferno").unwrap().state, "worked");
        assert_eq!(plans.iter().find(|t| t.map == "de_dust2").unwrap().state, "", "not tonight's map: still open");
        // he says so in #clan, and the Locker room's prompt quotes it
        assert!(c.messages.iter().any(|m| m.who == "nap" && m.key == "lockermem.irc.broken.hold" && m.args["held"] == 1));
        assert!(c.messages.iter().any(|m| m.who == "nap" && m.key == "lockermem.irc.kept.drop"));
        assert_eq!(c.player("nap").unwrap().feel, feel, "one kept, one broken");
        assert_eq!(talk_text(&hold, "you"), "you promised in irc to hold b on inferno (broke it)");
        assert_eq!(talk_text(&get("drop"), "you"), "you promised in irc to drop him an awp (kept it)");
        assert_eq!(talk_text(&get("calm"), "you"), "you asked him in irc to stop rushing (he said ok)");
        // the next night: a settled one isn't open anymore
        let text = ini(&c, &n, "m2").unwrap_or_default();
        assert!(!text.lines().any(|l| l.contains("\thold\tb\topen")));
    }

    /// The bench night's career and night: a match night on de_inferno, skipped (bots alone), with
    /// Locker room moments planted as the Locker room would keep them: Sable promised "hold b" and an
    /// AWP, Vex agreed "rush b on inferno", Mara agreed to stop rushing (she plays it calmer) and
    /// got a nickname, Jace was called trash, and the rival's taunt got answered. Ethan, who
    /// takes your place on a skipped night, stands in for you (bench=).
    fn bench_career() -> (Career, Night) {
        let mut c = super::super::new_career("c-lockermem-bench", "cstrike", 1);
        let id = c.nights.iter().find(|n| n.kind == "match").unwrap().id.clone();
        {
            let n = c.night_mut(&id).unwrap();
            n.map = "de_inferno".into();
            n.how = "skip".into();
            n.starts = 1;
            n.maxrounds = 12;
        }
        from_typed(&mut c, "nap", "you", "ill hold b on inferno, promise", Some("u better"), None);
        from_typed(&mut c, "nap", "you", "and ill drop u an awp", None, None);
        from_typed(&mut c, "leek", "you", "lets rush b on inferno", Some("ok sure"), None);
        from_typed(&mut c, "celery", "you", "celery stop rushing pls", Some("ok fine"), None);
        from_typed(&mut c, "celery", "you", "from now on ur bigfoot", Some("lol ok"), None);
        from_typed(&mut c, "squishy", "you", "ur trash", Some("wow"), None);
        let vs = c.night(&id).unwrap().vs.clone();
        let rival = c.players.iter().find(|p| p.clan == vs).unwrap().id.clone();
        let e = Event { id: "rivalTaunt".into(), who: rival, chan: "#find-a-scrim".into(), ..Default::default() };
        from_choice(&mut c, &e, 1);
        let n = c.night(&id).unwrap().clone();
        (c, n)
    }

    /// The bench night's files (ignored; by hand): `LS_CAREER_OUT=<dir> cargo test
    /// lockermem_bench_files -- --ignored --nocapture` writes <dir>/night as the app writes a
    /// skipped night (career_match.ini, people_fixed.ini, BotProfile_Career.db) and career_talk.ini
    /// with Ethan standing in for you; prints the match id
    #[test]
    #[ignore]
    fn lockermem_bench_files() {
        let out = std::path::PathBuf::from(std::env::var("LS_CAREER_OUT").expect("LS_CAREER_OUT"));
        let (c, n) = bench_career();
        let d = out.join("night");
        let _ = std::fs::remove_dir_all(&d);
        let id = super::super::night::write_files(None, &d, &d.join("data"), &c, &n).unwrap();
        let ethan = super::super::clan::game_name(&c, c.player("ethan").unwrap());
        let text = ini_with(&c, &n, &id, &[("you".into(), "you".into())], Some(&ethan)).unwrap();
        std::fs::write(d.join("data").join(INI), &text).unwrap();
        println!("MATCH {id}\n{text}");
        println!("{}", std::fs::read_to_string(d.join("data").join(super::super::night::PEOPLE_FILE)).unwrap());
    }

    /// The bench night's result back (ignored; by hand): `LS_CAREER_RESULTS=<dir with
    /// career_result.json and career_talk_result.txt> cargo test lockermem_bench_result --
    /// --ignored --nocapture`: brought in as the app does (finish_night), Ethan's line as yours;
    /// prints each moment's outcome and what the bots said in #clan
    #[test]
    #[ignore]
    fn lockermem_bench_result() {
        let dir = std::path::PathBuf::from(std::env::var("LS_CAREER_RESULTS").expect("LS_CAREER_RESULTS"));
        let (mut c, n) = bench_career();
        let id = super::super::night::match_id(&c, &n);
        let result = std::fs::read_to_string(dir.join(super::super::night::RESULT_FILE)).unwrap();
        let talk = std::fs::read_to_string(dir.join(RESULT)).unwrap();
        let mut o = super::super::night::parse_result(&result, &id, &c, &n).expect("the night's result");
        // (the stand-in's night as yours)
        for l in o.teams[0].iter_mut().filter(|l| l.id == "ethan") {
            l.id = "you".into();
        }
        o.how = "play".into();
        println!("score {:?} on {}\ncareer_talk_result.txt:\n{talk}", o.score, o.map);
        c.night_mut(&n.id).unwrap().extra.insert("talkResult".into(), json!(talk));
        let before = c.messages.len();
        super::super::finish_night(&mut c, &n, o);
        for t in list(&c) {
            println!("moment {} {} -> {}: {} {} {} state={:?} outcome={}", t.id, t.who, t.person, t.kind, t.act, t.what, t.state, Value::Object(t.outcome.clone()));
            println!("   for the next Locker room prompt: {}", talk_text(&t, "you"));
        }
        for m in c.messages[before..].iter().filter(|m| m.key.starts_with("lockermem.")) {
            println!("#clan <{}> {} {}", m.who, m.key, Value::Object(m.args.clone()));
        }
        assert!(c.night(&n.id).unwrap().extra.get("talkResult").is_none());
    }
}
