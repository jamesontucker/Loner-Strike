//! The Locker room deck (CAREER-PLAN.md 2.4, part 4; COMPLETENESS.md row 12): the questions the
//! clan asks between nights and the chatter around them, as data (deck.json), so the deck can be
//! big (about 150 decision events plus the era's own) without a match arm per event.
//!
//! **An event** (deck.json "events"):
//! - `id`; `text` "new" (words in the panel's "lockerroom" namespace: ev.<id>.*) or "old" (the
//!   first slice's words in career.json events.<id>.*);
//! - `kind`: team, scene, money (always on), or a Living world kind that can be off (drama, life,
//!   accuse, gear, transfer: events.rs);
//! - `after`: the nights it may follow (match, scrim, cup, lan); `years` [from, to];
//! - `who`: whose question it is (a SELECTOR below), `with`: someone else it's about (optional);
//! - `chan`: "#clan", "dm" (a private message from `who`), "#find-a-scrim" or "#league";
//! - `when`: conditions, all true (CONDITIONS below); `chance`: the Normal chance in percent once
//!   they're true (events.rs scales it: Few/Lots, Relaxed, short seasons);
//! - `gap`: weeks before it may come again; `once`: "season" or "career"; `urgent`: it changes the
//!   next match (asked first); `bad`: bad luck (never within events.rs' cooldown of another);
//!   `group`: events about the same thing share their gap;
//! - `say`: how many lines `who` says; `uses`: the values its words use (ARGS below);
//! - `default`: the answer it takes when the next night starts unanswered (it never blocks a night);
//! - `choices`: 2-4, each with the consequences (all optional): `feel` and `morale` (-5..5 scale,
//!   for `who`), `mem` (the memory's weight -3..3), `other` [role, feel, weight] (someone else:
//!   with, star, lead, vet, joker), `fund` (dollars), `team` (morale for the whole clan), `heat`
//!   (the rivalry with tonight's clan or the rival), `rep` (reputation), `sitOut`/`start` (the
//!   lineup), `talk` {kind, act, w, note} (a Locker room moment the bots remember in the game:
//!   lockermem.rs), `hint` (the choice has a written line of what it does: ev.<id>.choices.N.hint).
//!
//! **Chatter** (deck.json "chatter"): short channel conversations after a night, picked the same
//! way (after, years, when, chance, gap), each line by one of `speakers` (selectors).
//!
//! Everything a choice does is shown under it before you pick (`view`), from these numbers: the
//! page never promises what the code doesn't do.

use super::events;
use super::save::{Career, Event, Line, Night, Outcome, Player};
use super::story::{self, Choice};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The night kinds the deck follows
pub const AFTER: &[&str] = &["match", "scrim", "cup", "lan"];
pub const KINDS: &[&str] = &["team", "scene", "money", "drama", "life", "accuse", "gear", "transfer"];
pub const CHANS: &[&str] = &["#clan", "dm", "#find-a-scrim", "#league"];
/// Whose question it is (or who says a chatter line)
pub const SELECTORS: &[&str] = &[
    // from tonight's numbers (your clan's bots who played)
    "star", "worst", "clutcher", "tker", "opener", "firstDead",
    // from how they are
    "lowMorale", "highMorale", "cold", "hot", "unhappy", "fan", "bench", "starter",
    // from who they are
    "vet", "joker", "lead", "caller", "awper", "entry", "any", "chatty", "quiet",
    // other people
    "theirStar", "rival", "kicked", "server",
];
/// Who else a choice can touch (`other`)
pub const ROLES: &[&str] = &["with", "star", "blamed", "lead", "vet", "joker"];
/// Values a text may use ({{name}} ...): `who`'s and `with`'s are always there
pub const ARGS: &[&str] = &[
    "name", "g", "withName", "wg", "clan", "tag", "vs", "us", "them", "map", "year", "week", "fund", "league", "k", "d", "ok", "od", "tk", "clutch",
    "rival", "nextVs", "nextMap", "streak", "place", "clans", "newClan", "cost", "pay", "lock", "division",
];
/// Talk kinds a choice can leave (lockermem.rs KINDS)
const TALK: &[&str] = &["promise", "plan", "argument", "praise", "joke", "nickname", "ask"];

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct TalkSpec {
    pub kind: String,
    pub act: String,
    pub what: String,
    pub w: i8,
    /// a few English words for the game's prompt ("promised he'd start the next match")
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct ChoiceSpec {
    pub feel: i8,
    pub morale: i8,
    pub mem: i8,
    pub other: Option<(String, i8, i8)>,
    pub fund: i32,
    pub team: i8,
    pub heat: i8,
    pub rep: i8,
    pub sit_out: bool,
    pub start: bool,
    pub talk: Option<TalkSpec>,
    pub hint: bool,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct EvSpec {
    pub id: String,
    pub text: String,
    pub kind: String,
    pub after: Vec<String>,
    pub years: Option<(u32, u32)>,
    pub who: String,
    pub with: Option<String>,
    pub chan: String,
    pub when: Vec<String>,
    pub chance: u32,
    pub gap: u32,
    pub once: String,
    /// events about the same thing share their gap ("benchStart": the bench asking for a start)
    pub group: String,
    pub urgent: bool,
    pub bad: bool,
    pub say: usize,
    pub uses: Vec<String>,
    pub args: Map<String, Value>,
    pub default: usize,
    pub choices: Vec<ChoiceSpec>,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct ChatSpec {
    pub id: String,
    pub after: Vec<String>,
    pub years: Option<(u32, u32)>,
    pub when: Vec<String>,
    pub chance: u32,
    pub gap: u32,
    pub chan: String,
    pub speakers: Vec<String>,
    pub uses: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct File {
    events: Vec<EvSpec>,
    chatter: Vec<ChatSpec>,
}

/// One event of the deck, ready to ask
pub struct Ev {
    pub spec: EvSpec,
    pub when: Vec<Cond>,
    pub choices: Vec<Choice>,
}

pub struct Chat {
    pub spec: ChatSpec,
    pub when: Vec<Cond>,
}

pub struct Deck {
    pub events: Vec<Ev>,
    pub chatter: Vec<Chat>,
}

/// The deck, read once (a broken deck.json is a test failure, never a crash: it reads as empty
/// here and `check` says why)
pub fn deck() -> &'static Deck {
    static D: OnceLock<Deck> = OnceLock::new();
    D.get_or_init(|| build(include_str!("deck.json")).unwrap_or(Deck { events: vec![], chatter: vec![] }))
}

/// Whether a deck question is an urgent one (it changes the clan: story.rs trim_asks keeps it
/// before small talk)
pub fn urgent(id: &str) -> bool {
    deck().events.iter().any(|e| e.spec.id == id && e.spec.urgent)
}

fn role(r: &str) -> Option<&'static str> {
    ROLES.iter().find(|x| **x == r).copied()
}

fn build(text: &str) -> Result<Deck, String> {
    let f: File = serde_json::from_str(text).map_err(|e| format!("deck.json: {e}"))?;
    let mut events = Vec::new();
    for e in f.events {
        let when = e.when.iter().map(|w| Cond::parse(w)).collect::<Result<Vec<_>, _>>().map_err(|x| format!("{}: {x}", e.id))?;
        let choices = e
            .choices
            .iter()
            .map(|ch| Choice {
                feel: ch.feel,
                morale: ch.morale,
                weight: ch.mem,
                other: ch.other.as_ref().and_then(|(r, f, w)| role(r).map(|r| (r, *f, *w))),
                fund: ch.fund,
                sit_out: ch.sit_out,
                start: ch.start,
                team: ch.team,
                heat: ch.heat,
                rep: ch.rep,
            })
            .collect();
        events.push(Ev { spec: e, when, choices });
    }
    let mut chatter = Vec::new();
    for ch in f.chatter {
        let when = ch.when.iter().map(|w| Cond::parse(w)).collect::<Result<Vec<_>, _>>().map_err(|x| format!("{}: {x}", ch.id))?;
        chatter.push(Chat { spec: ch, when });
    }
    Ok(Deck { events, chatter })
}

pub fn get(id: &str) -> Option<&'static Ev> {
    deck().events.iter().find(|e| e.spec.id == id)
}

/// A deck event's words: the first slice's (career.json events.<id>) or the deck's own
/// (lockerroom:ev.<id>)
pub fn text_key(id: &str) -> Option<String> {
    let e = get(id)?;
    Some(if e.spec.text == "old" { format!("events.{id}") } else { format!("lockerroom:ev.{id}") })
}

pub fn memory_key(id: &str) -> Option<String> {
    let e = get(id)?;
    Some(if e.spec.text == "old" { format!("memories.{id}") } else { format!("lockerroom:mem.{id}") })
}

// ---- conditions --------------------------------------------------------------------------------

/// Facts a condition can test. Night: match scrim cup lan won lost tied us them margin close
/// blowout ot comeback pistols tks aces theirAce clutches theirClutches youK youD youPlayed
/// rivalNight heat h2hW h2hL; cups: regionalCup cupFinal cupThird. Career: year week fall tier top
/// bottom place clans lastPlace streak fund rep roster benchCount low happy rivals grudges lock mr
/// coop nextMatch. Who: who.* (morale feel form age k d
/// ok od clutch tk hs bench benchRun mems aim reflexes nerve teamwork aggression utility, and
/// who.trait.<word> / who.pos.<pos> / who.gun.<gun> as 1 or 0).
pub const FACTS: &[&str] = &[
    "match", "scrim", "cup", "lan", "won", "lost", "tied", "us", "them", "margin", "close", "blowout", "ot", "comeback", "pistols", "tks", "aces", "theirAce", "clutches",
    "theirClutches", "youK", "youD", "youPlayed", "rivalNight", "heat", "h2hW", "h2hL", "year", "week", "fall", "tier", "place", "clans", "lastPlace", "streak", "fund", "rep",
    "roster", "benchCount", "low", "happy", "rivals", "grudges", "lock", "mr", "coop",
    // (U-012, U-013, U-057: a match of yours still to play; your ladder's top and bottom tier,
    // a custom league's too; a regional cup, a cup's final and its third-place game)
    "nextMatch", "top", "bottom", "regionalCup", "cupFinal", "cupThird",
];
pub const WHO_FACTS: &[&str] = &["morale", "feel", "form", "age", "k", "d", "ok", "od", "clutch", "tk", "hs", "bench", "benchRun", "mems", "aim", "reflexes", "nerve", "teamwork", "aggression", "utility"];

#[derive(Clone, Debug, PartialEq)]
pub struct Cond {
    pub fact: String,
    pub op: &'static str,
    pub value: i64,
}

impl Cond {
    /// "won", "!won", "fund<60", "who.morale<=-2", "who.trait.chatty", "year>=2005"
    pub fn parse(s: &str) -> Result<Cond, String> {
        let s = s.trim();
        if let Some(f) = s.strip_prefix('!') {
            let f = f.trim();
            known(f)?;
            return Ok(Cond { fact: f.into(), op: "==", value: 0 });
        }
        for op in [">=", "<=", "!=", "==", ">", "<"] {
            if let Some(i) = s.find(op) {
                let (f, v) = (s[..i].trim(), s[i + op.len()..].trim());
                known(f)?;
                let value: i64 = v.parse().map_err(|_| format!("\"{s}\": {v} isn't a number"))?;
                return Ok(Cond { fact: f.into(), op, value });
            }
        }
        known(s)?;
        Ok(Cond { fact: s.into(), op: "!=", value: 0 })
    }

    pub fn holds(&self, v: i64) -> bool {
        match self.op {
            ">=" => v >= self.value,
            "<=" => v <= self.value,
            ">" => v > self.value,
            "<" => v < self.value,
            "==" => v == self.value,
            _ => v != self.value,
        }
    }

    pub fn about_who(&self) -> bool {
        self.fact.starts_with("who.")
    }
}

fn known(f: &str) -> Result<(), String> {
    if let Some(w) = f.strip_prefix("who.") {
        let ok = WHO_FACTS.contains(&w)
            || w.strip_prefix("trait.").is_some_and(|x| !x.is_empty() && x.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
            || w.strip_prefix("pos.").is_some_and(|x| super::role::POSITIONS.contains(&x))
            || w.strip_prefix("gun.").is_some_and(|x| !x.is_empty());
        return if ok { Ok(()) } else { Err(format!("unknown fact {f}")) };
    }
    if FACTS.contains(&f) {
        Ok(())
    } else {
        Err(format!("unknown fact {f}"))
    }
}

/// The night-and-career facts for the deck after a night
pub fn facts(c: &Career, n: &Night, o: &Outcome) -> BTreeMap<&'static str, i64> {
    let mut f: BTreeMap<&'static str, i64> = BTreeMap::new();
    let b = |x: bool| x as i64;
    for k in AFTER {
        f.insert(k, b(n.kind == *k));
    }
    let (us, them) = (o.score[0] as i64, o.score[1] as i64);
    f.insert("won", b(us > them));
    f.insert("lost", b(us < them));
    f.insert("tied", b(us == them));
    f.insert("us", us);
    f.insert("them", them);
    f.insert("margin", us - them);
    f.insert("close", b((us - them).abs() <= 3 && us + them >= 10));
    f.insert("blowout", b((us - them).abs() >= 10));
    f.insert("ot", b(o.overtime));
    f.insert("comeback", b(comeback(o)));
    f.insert("pistols", pistols(o));
    let ours: Vec<&Line> = o.teams[0].iter().collect();
    f.insert("tks", ours.iter().map(|l| l.tk as i64).sum());
    f.insert("aces", ours.iter().map(|l| l.k5 as i64).sum());
    f.insert("theirAce", b(o.teams[1].iter().any(|l| l.k5 > 0)));
    f.insert("clutches", ours.iter().map(|l| l.clutch as i64).sum());
    f.insert("theirClutches", o.teams[1].iter().map(|l| l.clutch as i64).sum());
    let you = ours.iter().find(|l| l.id == "you");
    f.insert("youK", you.map_or(0, |l| l.k as i64));
    f.insert("youD", you.map_or(0, |l| l.d as i64));
    f.insert("youPlayed", b(you.is_some()));
    let heat = super::rivalry::heat(c, &n.vs);
    f.insert("heat", heat);
    f.insert("rivalNight", b(heat >= super::rivalry::ACTIVE_AT));
    let (w, l) = h2h(c, &n.vs);
    f.insert("h2hW", w);
    f.insert("h2hL", l);
    // (a cup night: a regional cup's (regions.rs: its stage), or a weekend cup's (cups.rs: round 3
    // is the final))
    let stage = n.extra.get("stage").and_then(|v| v.as_str()).unwrap_or("");
    let round = n.extra.get("round").and_then(|v| v.as_u64()).unwrap_or(1);
    f.insert("regionalCup", b(n.extra.contains_key("rcup")));
    f.insert("cupFinal", b(n.kind == super::cups::KIND && (stage == "final" || (stage.is_empty() && round >= 3))));
    f.insert("cupThird", b(n.kind == super::cups::KIND && stage == "third"));
    career_facts(c, &mut f);
    // (tonight is done by now, but never counts as the next one)
    f.insert("nextMatch", b(next_match(c, Some(&n.id)).is_some()));
    f
}

/// Your next league match night still to play (not `not`, tonight)
fn next_match<'a>(c: &'a Career, not: Option<&str>) -> Option<&'a Night> {
    c.nights.iter().find(|x| x.kind == "match" && x.state != "done" && Some(x.id.as_str()) != not)
}

/// Whether the words an event or chatter uses about the next match (nextVs, nextMap) have
/// something to say: a match still to play, with its clan and map known
fn next_known(c: &Career, n: &Night, uses: &[String]) -> bool {
    let vs = uses.iter().any(|u| u == "nextVs");
    let map = uses.iter().any(|u| u == "nextMap");
    if !vs && !map {
        return true;
    }
    next_match(c, Some(&n.id)).is_some_and(|x| (!vs || !c.clan_name(&x.vs).is_empty()) && (!map || !x.map.is_empty()))
}

fn career_facts(c: &Career, f: &mut BTreeMap<&'static str, i64>) {
    let b = |x: bool| x as i64;
    f.insert("year", c.year as i64);
    f.insert("week", c.week as i64);
    f.insert("fall", b(c.season.eq_ignore_ascii_case("fall")));
    let div = c.league.as_ref().map(|s| s.division.clone()).unwrap_or_default();
    let tier = super::ladder::DIVISIONS.iter().position(|d| *d == div).unwrap_or(0);
    f.insert("tier", tier as i64);
    // (the top of your ladder, a custom league's top tier too: regions.rs; the bottom is Open's place)
    let top = super::ladder::DIVISIONS.iter().position(|d| *d == super::regions::top_division(c)).unwrap_or(0);
    f.insert("top", b(tier >= top));
    f.insert("bottom", b(tier == 0));
    f.insert("nextMatch", b(next_match(c, None).is_some()));
    let (place, clans) = place(c);
    f.insert("place", place as i64);
    f.insert("clans", clans as i64);
    f.insert("lastPlace", b(clans > 0 && place == clans));
    f.insert("streak", streak(c));
    f.insert("fund", c.fund as i64);
    f.insert("rep", super::rep::rep(c));
    let me = &c.clan.id;
    let ours: Vec<&Player> = c.players.iter().filter(|p| &p.clan == me).collect();
    f.insert("roster", ours.len() as i64);
    f.insert("benchCount", ours.iter().filter(|p| p.bench).count() as i64);
    f.insert("low", ours.iter().filter(|p| p.morale <= -2).count() as i64);
    f.insert("happy", ours.iter().filter(|p| p.morale >= 3).count() as i64);
    f.insert("rivals", super::rivalry::active(c).len() as i64);
    f.insert("grudges", c.players.iter().filter(|p| p.clan != *me && p.extra.get("grudge").and_then(|g| g.get("clan")).and_then(|v| v.as_str()) == Some(me.as_str())).count() as i64);
    f.insert("lock", super::length::lock_week(c) as i64 - c.week as i64);
    f.insert("mr", super::era::maxrounds_now(c) as i64 / 2);
    f.insert("coop", b(super::coop::is_on(c)));
}

/// Your place in the table now (1 the top) and how many clans (0, 0 without a league)
fn place(c: &Career) -> (usize, usize) {
    let Some(s) = c.league.as_ref() else { return (0, 0) };
    let table = super::league::standings(&s.clans, &s.fixtures);
    (table.iter().position(|r| r.clan == c.clan.id).map_or(0, |p| p + 1), table.len())
}

/// Wins (+) or losses (-) in a row, your league, cup and LAN nights, the newest last
pub fn streak(c: &Career) -> i64 {
    let mut s = 0i64;
    for n in c.nights.iter().filter(|n| n.state == "done" && matches!(n.kind.as_str(), "match" | "cup" | "lan")) {
        let Some(o) = n.result.as_ref() else { continue };
        let w = o.score[0].cmp(&o.score[1]);
        s = match (w, s.signum()) {
            (std::cmp::Ordering::Greater, 1) => s + 1,
            (std::cmp::Ordering::Greater, _) => 1,
            (std::cmp::Ordering::Less, -1) => s - 1,
            (std::cmp::Ordering::Less, _) => -1,
            _ => 0,
        };
    }
    s
}

/// The head-to-head with a clan (rivalry.rs keeps it)
fn h2h(c: &Career, clan: &str) -> (i64, i64) {
    let r = c.extra.get("rivals").and_then(|v| v.get(clan));
    (r.and_then(|e| e["w"].as_i64()).unwrap_or(0), r.and_then(|e| e["l"].as_i64()).unwrap_or(0))
}

/// Down by five or more at some point, and won
fn comeback(o: &Outcome) -> bool {
    if o.score[0] <= o.score[1] {
        return false;
    }
    let (mut a, mut b, mut worst) = (0i64, 0i64, 0i64);
    for r in &o.log {
        match r.w {
            0 => a += 1,
            1 => b += 1,
            _ => {}
        }
        worst = worst.min(a - b);
    }
    worst <= -5
}

/// Pistol rounds won (each half's first)
fn pistols(o: &Outcome) -> i64 {
    let half = (o.log.len().max(o.rounds as usize) / 2).max(1);
    let mut n = 0;
    for i in [0, half] {
        if o.log.get(i).is_some_and(|r| r.w == 0) && (i == 0 || o.log.len() > half) {
            n += 1;
        }
    }
    n
}

/// A player's facts (who.*): their line tonight (none: zeros) and who they are
pub fn who_fact(p: &Player, line: Option<&Line>, name: &str, bench_run: i64) -> i64 {
    let l = line.cloned().unwrap_or_default();
    if let Some(t) = name.strip_prefix("trait.") {
        return p.traits.split_whitespace().any(|kv| kv.split('=').nth(1) == Some(t) || kv == t) as i64;
    }
    if let Some(x) = name.strip_prefix("pos.") {
        return (p.pos == x) as i64;
    }
    if let Some(x) = name.strip_prefix("gun.") {
        return (p.gun == x) as i64;
    }
    match name {
        "morale" => p.morale as i64,
        "feel" => p.feel as i64,
        "form" => (super::people::form(p) * 100.0).round() as i64,
        "age" => p.age as i64,
        "k" => l.k as i64,
        "d" => l.d as i64,
        "ok" => l.ok as i64,
        "od" => l.od as i64,
        "clutch" => l.clutch as i64,
        "tk" => l.tk as i64,
        "hs" => l.hs as i64,
        "bench" => p.bench as i64,
        "benchRun" => bench_run,
        "mems" => p.memories.len() as i64,
        "aim" => p.stats.aim as i64,
        "reflexes" => p.stats.reflexes as i64,
        "nerve" => p.stats.nerve as i64,
        "teamwork" => p.stats.teamwork as i64,
        "aggression" => p.stats.aggression as i64,
        "utility" => p.stats.utility as i64,
        _ => 0,
    }
}

// ---- who ---------------------------------------------------------------------------------------

/// Someone a question or a line can come from
#[derive(Clone, Debug, PartialEq)]
pub struct Pick {
    pub id: String,
    pub name: String,
    pub g: String,
    /// their clan (for someone from another clan: the rival, a kicked player's new clan)
    pub clan: String,
}

fn line_of<'a>(o: &'a Outcome, id: &str) -> Option<&'a Line> {
    o.teams.iter().flatten().find(|l| !id.is_empty() && l.id == id)
}

fn bench_run(p: &Player) -> i64 {
    p.extra.get("benchRun").and_then(|v| v.as_i64()).unwrap_or(0)
}

/// Picks who a selector names, among those the `who.*` conditions allow (seeded where it's a
/// pick among equals, so the same save gives the same week). None: nobody fits (the event can't
/// fire tonight).
pub fn select(c: &Career, o: &Outcome, sel: &str, conds: &[Cond], salt: &str, not: &[String]) -> Option<Pick> {
    let me = c.clan.id.clone();
    let fits = |p: &Player| !not.contains(&p.id) && conds.iter().filter(|x| x.about_who()).all(|x| x.holds(who_fact(p, line_of(o, &p.id), &x.fact[4..], bench_run(p))));
    let pick = |p: &Player| Pick { id: p.id.clone(), name: p.name.clone(), g: super::people::gender(p).to_string(), clan: p.clan.clone() };
    // your clan's bots (never a co-op friend: they answer for themselves)
    let ours: Vec<&Player> = c.players.iter().filter(|p| p.clan == me && !super::coop::is_human(p)).filter(|p| fits(p)).collect();
    let played: Vec<(&Player, &Line)> = ours.iter().filter_map(|p| line_of(o, &p.id).filter(|l| o.teams[0].contains(l)).map(|l| (*p, l))).collect();
    let rate = |l: &Line| super::people::rating(l);
    let seeded = |v: &[&Player]| -> Option<Pick> {
        if v.is_empty() {
            return None;
        }
        let i = events::roll(c, &format!("who:{sel}:{salt}")) as usize % v.len();
        Some(pick(v[i]))
    };
    let by = |key: &dyn Fn(&Player) -> i64, most: bool| -> Option<Pick> {
        let best = if most { ours.iter().max_by_key(|p| (key(p), std::cmp::Reverse(p.id.clone()))) } else { ours.iter().min_by_key(|p| (key(p), p.id.clone())) };
        best.map(|p| pick(p))
    };
    match sel {
        "star" => played.iter().max_by(|a, b| rate(a.1).total_cmp(&rate(b.1)).then(a.1.k.cmp(&b.1.k))).map(|(p, _)| pick(p)),
        "worst" => played.iter().filter(|_| played.len() > 1).min_by(|a, b| rate(a.1).total_cmp(&rate(b.1))).map(|(p, _)| pick(p)),
        "clutcher" => played.iter().filter(|(_, l)| l.clutch > 0).max_by_key(|(_, l)| l.clutch).map(|(p, _)| pick(p)),
        "tker" => played.iter().filter(|(_, l)| l.tk > 0).max_by_key(|(_, l)| l.tk).map(|(p, _)| pick(p)),
        "opener" => played.iter().filter(|(_, l)| l.ok > 0).max_by_key(|(_, l)| (l.ok as i64 - l.od as i64, l.ok)).map(|(p, _)| pick(p)),
        "firstDead" => played.iter().filter(|(_, l)| l.od > 0).max_by_key(|(_, l)| (l.od, l.d)).map(|(p, _)| pick(p)),
        "lowMorale" => by(&|p| p.morale as i64, false),
        "highMorale" => by(&|p| p.morale as i64, true),
        "cold" => ours.iter().min_by(|a, b| super::people::form(a).total_cmp(&super::people::form(b))).map(|p| pick(p)),
        "hot" => ours.iter().max_by(|a, b| super::people::form(a).total_cmp(&super::people::form(b))).map(|p| pick(p)),
        "unhappy" => by(&|p| p.feel as i64, false),
        "fan" => by(&|p| p.feel as i64, true),
        // (a bench player who played tonight, in your place when you watch or coach, sat out
        // nothing: never the one asking to play; N-07)
        "bench" => ours.iter().filter(|p| p.bench && !played.iter().any(|(q, _)| q.id == p.id)).max_by_key(|p| (bench_run(p), std::cmp::Reverse(p.morale))).map(|p| pick(p)),
        "starter" => seeded(&ours.iter().filter(|p| !p.bench).copied().collect::<Vec<_>>()),
        "vet" => by(&|p| p.age as i64, true),
        "joker" => by(&|p| p.age as i64, false),
        "lead" => by(&|p| p.stats.teamwork as i64, true),
        "caller" => {
            let id = super::role::caller(c);
            ours.iter().find(|p| p.id == id).map(|p| pick(p))
        }
        "awper" => ours.iter().find(|p| p.pos == "awp" || p.gun == "awp").map(|p| pick(p)),
        "entry" => ours.iter().filter(|p| p.pos == "entry").max_by_key(|p| p.stats.aggression).map(|p| pick(p)),
        "any" => seeded(&ours),
        // (by their traits; a clan of made players without traits: the boldest, the calmest)
        "chatty" => seeded(&ours.iter().filter(|p| p.traits.contains("talk=chatty") || p.traits.contains("humor=goofy")).copied().collect::<Vec<_>>()).or_else(|| by(&|p| p.stats.aggression as i64, true)),
        "quiet" => seeded(&ours.iter().filter(|p| p.traits.contains("talk=quiet") || p.traits.contains("talk=silent")).copied().collect::<Vec<_>>()).or_else(|| by(&|p| p.stats.aggression as i64, false)),
        // tonight's other clan: their best who's someone in the save
        "theirStar" => {
            let best = o.teams[1].iter().filter(|l| !l.id.is_empty()).max_by(|a, b| rate(a).total_cmp(&rate(b)))?;
            c.player(&best.id).filter(|p| fits(p)).map(pick)
        }
        // someone from the hottest rivalry (the season's rival when nothing's hot)
        "rival" => {
            let clan = super::rivalry::active(c).into_iter().max_by_key(|(_, h)| *h).map(|(id, _)| id).or_else(|| c.league.as_ref().map(|s| s.rival.clone()).filter(|r| !r.is_empty()))?;
            let theirs: Vec<&Player> = c.players.iter().filter(|p| p.clan == clan && fits(p)).collect();
            let i = events::roll(c, &format!("rival:{salt}")) as usize % theirs.len().max(1);
            theirs.get(i).map(|p| pick(p))
        }
        // a former member who left with a grudge (kick.rs)
        "kicked" => c.players.iter().filter(|p| p.clan != me && p.extra.get("grudge").and_then(|g| g.get("clan")).and_then(|v| v.as_str()) == Some(me.as_str()) && fits(p)).last().map(pick),
        // the server's own notices, the league's admins: nobody in the save
        "server" => Some(Pick { id: "*".into(), name: String::new(), g: "m".into(), clan: String::new() }),
        // someone in a channel who isn't in the save ("npc:pheonixx": a nick in #find-a-scrim)
        s if npc(s).is_some() => npc(s).map(|n| Pick { id: n.into(), name: n.into(), g: "m".into(), clan: String::new() }),
        _ => None,
    }
}

/// "npc:<nick>": a nick that isn't anyone in the save (2-20 letters, digits, _ [ ] | ^ -)
pub fn npc(sel: &str) -> Option<&str> {
    let n = sel.strip_prefix("npc:")?;
    (n.len() >= 2 && n.len() <= 20 && n.chars().all(|c| c.is_ascii_alphanumeric() || "_[]|^-".contains(c))).then_some(n)
}

// ---- asking ------------------------------------------------------------------------------------

fn st(c: &Career) -> Value {
    c.extra.get("deck").cloned().unwrap_or_else(|| json!({}))
}

fn st_mut(c: &mut Career) -> &mut Map<String, Value> {
    let v = c.extra.entry("deck").or_insert_with(|| json!({}));
    if !v.is_object() {
        *v = json!({});
    }
    v.as_object_mut().unwrap()
}

/// This season's name in the save ("2004-spring")
fn season_id(c: &Career) -> String {
    format!("{}-{}", c.year, c.season.to_lowercase())
}

/// Whether an event (or chatter, "chat:<id>") may come now: its gap since it last came, once a
/// season or a career
pub fn fresh(c: &Career, id: &str, gap: u32, once: &str) -> bool {
    let s = st(c);
    let Some(last) = s.get(id) else { return true };
    match once {
        "career" => false,
        "season" if last["season"].as_str() == Some(&season_id(c)) => false,
        _ => last["week"].as_u64().is_none_or(|w| events::abs_week(c) >= w as u32 + gap.max(1)),
    }
}

fn mark(c: &mut Career, id: &str) {
    let (w, s) = (events::abs_week(c), season_id(c));
    st_mut(c).insert(id.into(), json!({"week": w, "season": s}));
}

/// The values an event's words use, from the night, the career and who it's about
fn args_for(c: &Career, n: &Night, o: &Outcome, e: &EvSpec, who: &Pick, with: Option<&Pick>) -> Map<String, Value> {
    let mut all = Map::new();
    let line = line_of(o, &who.id);
    let next = next_match(c, Some(&n.id));
    let (place, clans) = place(c);
    let rival = super::rivalry::active(c).into_iter().max_by_key(|(_, h)| *h).map(|(id, _)| id).or_else(|| c.league.as_ref().map(|s| s.rival.clone())).unwrap_or_default();
    let v: Vec<(&str, Value)> = vec![
        ("name", json!(who.name)),
        ("g", json!(who.g)),
        ("withName", json!(with.map(|w| w.name.clone()).unwrap_or_default())),
        ("wg", json!(with.map(|w| w.g.clone()).unwrap_or_default())),
        ("clan", json!(c.clan.name)),
        ("tag", json!(c.clan.tag)),
        ("vs", json!(c.clan_name(&n.vs))),
        ("us", json!(o.score[0])),
        ("them", json!(o.score[1])),
        ("map", json!(if o.map.is_empty() { n.map.clone() } else { o.map.clone() })),
        ("year", json!(c.year)),
        ("week", json!(c.week)),
        ("fund", json!(c.fund)),
        ("league", json!(c.league.as_ref().map(|s| s.name.clone()).unwrap_or_default())),
        ("k", json!(line.map_or(0, |l| l.k))),
        ("d", json!(line.map_or(0, |l| l.d))),
        ("ok", json!(line.map_or(0, |l| l.ok))),
        ("od", json!(line.map_or(0, |l| l.od))),
        ("tk", json!(line.map_or(0, |l| l.tk))),
        ("clutch", json!(line.map_or(0, |l| l.clutch))),
        ("rival", json!(c.clan_name(&rival))),
        ("nextVs", json!(next.map(|x| c.clan_name(&x.vs)).unwrap_or_default())),
        ("nextMap", json!(next.map(|x| x.map.clone()).unwrap_or_default())),
        ("streak", json!(streak(c).abs())),
        ("place", json!(place)),
        ("clans", json!(clans)),
        ("newClan", json!(c.clan_name(&who.clan))),
        ("lock", json!((super::length::lock_week(c) as i64 - c.week as i64).max(0))),
        ("division", json!(c.league.as_ref().map(|s| if s.division.is_empty() { "open".to_string() } else { s.division.clone() }).unwrap_or_else(|| "open".into()))),
    ];
    for (k, val) in v {
        if k == "name" || k == "g" || (with.is_some() && (k == "withName" || k == "wg")) || e.uses.iter().any(|u| u == k) {
            all.insert(k.into(), val);
        }
    }
    for (k, val) in &e.args {
        all.insert(k.clone(), val.clone());
    }
    if let Some(w) = with {
        all.insert("withId".into(), json!(w.id));
    }
    // (the clan it's about, for the rivalry a choice heats)
    if !n.vs.is_empty() {
        all.insert("vsId".into(), json!(n.vs));
    }
    all
}

/// The deck after one of your nights (story.rs calls it after people.rs has moved form and
/// morale): at most two questions after a match (one on Few; at most one that isn't urgent), one
/// after a scrim, cup or LAN game, and only the room the night has left (story.rs room); then a
/// little chatter. Returns the events asked.
pub fn run(c: &mut Career, n: &Night, o: &Outcome) -> Vec<String> {
    // (a no-show or a forfeit isn't a night played: nothing to ask about it, story::given)
    if !AFTER.contains(&n.kind.as_str()) || story::given(o) {
        return vec![];
    }
    let f = facts(c, n, o);
    let few = events::freq(c) == "few";
    // (and never past the night's cap with what the clan already asked: story.rs ASKS_PER_NIGHT)
    let slots = (if n.kind == "match" && !few { 2 } else { 1 }).min(story::room(c, &n.id));
    let mut asked: Vec<String> = Vec::new();
    let mut whos: Vec<String> = Vec::new();
    let mut flavor = 0;
    let mut order: Vec<(&Ev, u32)> = deck().events.iter().map(|e| (e, events::roll(c, &format!("deck:{}:{}", e.spec.id, n.id)))).collect();
    // (the urgent ones first, then a seeded order: the same save gives the same week)
    order.sort_by_key(|(e, r)| (!e.spec.urgent, *r));
    for (e, r) in order {
        if asked.len() >= slots {
            break;
        }
        if !e.spec.urgent && flavor >= 1 {
            continue;
        }
        let Some((who, with)) = eligible(c, n, o, e, &f, &whos) else { continue };
        // (100: always, when it's true; else the Normal chance scaled by the Living world settings)
        if e.spec.chance < 100 && r % 100 >= events::scale(c, e.spec.chance) {
            continue;
        }
        ask(c, n, o, e, &who, with.as_ref());
        whos.push(who.id.clone());
        if !e.spec.urgent {
            flavor += 1;
        }
        asked.push(e.spec.id.clone());
    }
    chatter(c, n, o, &f);
    asked
}

/// Whether a kind of event is on: the clan's own (team, scene, money) always; small real-life
/// moments unless the Living world is Focused or "life" is switched off; drama, cheating claims,
/// gear and transfers as their Living world switches say (events.rs)
pub fn kind_on(c: &Career, kind: &str) -> bool {
    match kind {
        "team" | "scene" | "money" => true,
        "life" => events::preset(c) != "focused" && !events::switched_off(c, "life"),
        k => events::on(c, k),
    }
}

/// Whether an event can be asked after this night, and who it's from (and about)
pub fn eligible(c: &Career, n: &Night, o: &Outcome, e: &Ev, f: &BTreeMap<&'static str, i64>, not: &[String]) -> Option<(Pick, Option<Pick>)> {
    let s = &e.spec;
    if !s.after.iter().any(|a| *a == n.kind) {
        return None;
    }
    if s.years.is_some_and(|(a, b)| c.year < a || c.year > b) {
        return None;
    }
    if !kind_on(c, &s.kind) {
        return None;
    }
    if s.bad && !events::bad_ok(c) {
        return None;
    }
    if !fresh(c, &s.id, s.gap, &s.once) || (!s.group.is_empty() && !fresh(c, &format!("group:{}", s.group), s.gap, "")) {
        return None;
    }
    if !e.when.iter().filter(|x| !x.about_who()).all(|x| x.holds(*f.get(x.fact.as_str()).unwrap_or(&0))) {
        return None;
    }
    // (an unanswered one of the same is never asked twice)
    if c.events.iter().any(|x| x.id == s.id && x.answer.is_none()) {
        return None;
    }
    // (words about the next match only when there is one: never "against ," U-012)
    if !next_known(c, n, &s.uses) {
        return None;
    }
    let who = select(c, o, &s.who, &e.when, &n.id, not)?;
    let with = match &s.with {
        Some(w) => Some(select(c, o, w, &[], &format!("{}w", n.id), &[who.id.clone()])?),
        None => None,
    };
    Some((who, with))
}

fn ask(c: &mut Career, n: &Night, o: &Outcome, e: &Ev, who: &Pick, with: Option<&Pick>) {
    let a = args_for(c, n, o, &e.spec, who, with);
    let chan = match e.spec.chan.as_str() {
        "dm" if who.id != "*" => who.id.clone(),
        "#league" => "#league".to_string(),
        "#find-a-scrim" => "#find-a-scrim".to_string(),
        _ => "#clan".to_string(),
    };
    story::ask(c, &e.spec.id, &who.id, &chan, Value::Object(a), &n.id);
    mark(c, &e.spec.id);
    if !e.spec.group.is_empty() {
        mark(c, &format!("group:{}", e.spec.group));
    }
    if e.spec.bad {
        events::bad(c);
    }
}

/// A little talk in the channels after a night: at most one conversation (two on Lots), from
/// the chatter whose conditions are true
pub fn chatter(c: &mut Career, n: &Night, o: &Outcome, f: &BTreeMap<&'static str, i64>) -> Vec<String> {
    let max = if events::freq(c) == "lots" { 2 } else { 1 };
    let mut said = Vec::new();
    let mut order: Vec<(&Chat, u32)> = deck().chatter.iter().map(|x| (x, events::roll(c, &format!("chat:{}:{}", x.spec.id, n.id)))).collect();
    order.sort_by_key(|(_, r)| *r);
    for (ch, r) in order {
        if said.len() >= max {
            break;
        }
        let Some(lines) = chat_ok(c, n, o, ch, f) else { continue };
        if r % 100 >= events::scale(c, ch.spec.chance) {
            continue;
        }
        let a = args_for(c, n, o, &EvSpec { uses: ch.spec.uses.clone(), ..Default::default() }, &lines[0], None);
        let chan = if ch.spec.chan.is_empty() { "#clan".to_string() } else { ch.spec.chan.clone() };
        for (i, p) in lines.iter().enumerate() {
            let mut a = a.clone();
            a.insert("name".into(), json!(p.name));
            a.insert("g".into(), json!(p.g));
            story::say(c, &chan, &p.id, &format!("lockerroom:chat.{}.{i}", ch.spec.id), Value::Object(a), &n.id);
        }
        mark(c, &format!("chat:{}", ch.spec.id));
        said.push(ch.spec.id.clone());
    }
    said
}

/// Whether a chatter can be said now, and who says each line
pub fn chat_ok(c: &Career, n: &Night, o: &Outcome, ch: &Chat, f: &BTreeMap<&'static str, i64>) -> Option<Vec<Pick>> {
    let s = &ch.spec;
    if !s.after.iter().any(|a| *a == n.kind) || s.years.is_some_and(|(a, b)| c.year < a || c.year > b) || !fresh(c, &format!("chat:{}", s.id), s.gap, "") {
        return None;
    }
    if !ch.when.iter().filter(|x| !x.about_who()).all(|x| x.holds(*f.get(x.fact.as_str()).unwrap_or(&0))) || !next_known(c, n, &s.uses) {
        return None;
    }
    let mut out: Vec<Pick> = Vec::new();
    for (i, sp) in s.speakers.iter().enumerate() {
        // (the same selector again is the same person; a different one is someone else when it can be)
        if let Some(j) = s.speakers[..i].iter().position(|x| x == sp) {
            out.push(out[j].clone());
            continue;
        }
        let taken: Vec<String> = out.iter().map(|p| p.id.clone()).filter(|id| id != "*").collect();
        let conds: Vec<Cond> = if i == 0 { ch.when.clone() } else { vec![] };
        let p = select(c, o, sp, &conds, &format!("{}:{i}", n.id), &taken).or_else(|| select(c, o, sp, &conds, &format!("{}:{i}", n.id), &[]))?;
        out.push(p);
    }
    (!out.is_empty()).then_some(out)
}

// ---- answers -----------------------------------------------------------------------------------

/// A deck event's unanswered question takes its default when the next night starts (it never
/// blocks a night): a line from the server first, then as if you'd picked it
pub fn default_answers(c: &mut Career) {
    for i in 0..c.events.len() {
        let e = c.events[i].clone();
        let Some(ev) = get(&e.id) else { continue };
        if e.answer.is_some() {
            continue;
        }
        // ("Leek waited for your answer..."; a server's or a stranger's question: nobody's name)
        match c.player(&e.who).map(|p| p.name.clone()) {
            Some(name) => story::say(c, &e.chan, "*", "lockerroom:noAnswer", json!({"name": name}), &e.night),
            None => story::say(c, &e.chan, "*", "lockerroom:noAnswerAll", json!({}), &e.night),
        }
        let _ = story::answer(c, i, default_choice(c, ev));
    }
}

/// The answer a deck question takes when you don't give one: its own default, unless the fund
/// can't pay it (then the first one that costs nothing; U-014: a default never spends money the
/// clan doesn't have)
pub fn default_choice(c: &Career, ev: &Ev) -> usize {
    let d = ev.spec.default.min(ev.choices.len().saturating_sub(1));
    if ev.choices.get(d).is_none_or(|ch| affordable(c, ch)) {
        return d;
    }
    ev.choices.iter().position(|ch| ch.fund >= 0).unwrap_or(d)
}

/// Whether the clan fund can pay what a choice costs
pub fn affordable(c: &Career, ch: &Choice) -> bool {
    ch.fund >= 0 || c.fund + ch.fund >= 0
}

/// What a deck answer changes beyond story::answer's own (feelings, memories, money, lineup):
/// the whole clan's morale, the rivalry, the reputation
pub fn answered(c: &mut Career, e: &Event, ch: &Choice) {
    // (the fund it moved, in the fund's ledger with the answer that did it: C-024)
    if ch.fund != 0 {
        let k = story::choices(&e.id).iter().position(|x| std::ptr::eq(x, ch)).unwrap_or(0);
        let label = format!("{}.choices.{k}.label", story::ekey(&e.id));
        super::money::ledger(c, json!({"key": "more.money.locker", "label": label, "args": e.args, "amount": ch.fund}));
    }
    if ch.team != 0 {
        let me = c.clan.id.clone();
        for p in c.players.iter_mut().filter(|p| p.clan == me && p.id != e.who) {
            p.morale = (p.morale + ch.team).clamp(-5, 5);
        }
    }
    if ch.heat != 0 {
        // (the rivalry it's about: tonight's clan, else the hottest one, else the season's rival)
        let night_vs = e.args.get("vsId").and_then(|v| v.as_str()).map(String::from).or_else(|| c.night(&e.night).map(|n| n.vs.clone())).unwrap_or_default();
        let who_clan = c.player(&e.who).map(|p| p.clan.clone()).filter(|x| *x != c.clan.id).unwrap_or_default();
        let clan = [who_clan, night_vs].into_iter().find(|x| !x.is_empty() && *x != c.clan.id).or_else(|| super::rivalry::active(c).into_iter().max_by_key(|(_, h)| *h).map(|(id, _)| id));
        if let Some(clan) = clan {
            super::rivalry::add(c, &clan, ch.heat as i64 * 5, "locker");
        }
    }
    if ch.rep != 0 {
        super::rep::add(c, ch.rep as i64 * 2);
    }
}

/// A deck choice's Locker room moment (lockermem.rs), when it has one
pub fn talk_of(id: &str, choice: usize) -> Option<&'static TalkSpec> {
    get(id)?.spec.choices.get(choice)?.talk.as_ref()
}

// ---- the page ----------------------------------------------------------------------------------

/// What a choice does, in pieces the page words (lockerroom:fx.*): never more than the code does
pub fn effects(ch: &Choice, has_hint: bool) -> Vec<Value> {
    let mut v = Vec::new();
    let sign = |x: i8| if x > 0 { "Up" } else { "Down" };
    if ch.start {
        v.push(json!({"k": "start"}));
    }
    if ch.sit_out {
        v.push(json!({"k": "sitOut"}));
    }
    if ch.feel != 0 {
        v.push(json!({"k": format!("feel{}", sign(ch.feel)), "n": ch.feel.abs()}));
    }
    if ch.morale != 0 {
        v.push(json!({"k": format!("morale{}", sign(ch.morale)), "n": ch.morale.abs()}));
    }
    if let Some((r, f, _)) = ch.other {
        if f != 0 {
            v.push(json!({"k": format!("other{}", sign(f)), "role": r, "n": f.abs()}));
        }
    }
    if ch.team != 0 {
        v.push(json!({"k": format!("team{}", sign(ch.team))}));
    }
    if ch.fund != 0 {
        v.push(json!({"k": if ch.fund < 0 { "fundOut" } else { "fundIn" }, "n": ch.fund.abs()}));
    }
    if ch.heat != 0 {
        v.push(json!({"k": format!("heat{}", sign(ch.heat))}));
    }
    if ch.rep != 0 {
        v.push(json!({"k": format!("rep{}", sign(ch.rep))}));
    }
    if ch.weight != 0 {
        v.push(json!({"k": if ch.weight > 0 { "remembersGood" } else { "remembersBad" }}));
    }
    if has_hint {
        v.push(json!({"k": "hint"}));
    }
    v
}

/// Whether a league match night of yours is still to come this season: one waiting, a table
/// that's still being decided with you in the top places, or a playoff you're still in (C-020)
pub fn season_left(c: &Career) -> bool {
    if c.nights.iter().any(|x| x.kind == "match" && x.state != "done") {
        return true;
    }
    let Some(s) = c.league.as_ref() else { return false };
    if !s.ended.is_empty() {
        return false;
    }
    let me = c.clan.id.as_str();
    let playoffs: Vec<&super::league::Fixture> = s.fixtures.iter().filter(|f| f.stage != "league").collect();
    if playoffs.is_empty() {
        // (the positional week not drawn yet, or the table still open: you may go on)
        if !s.fixtures.iter().any(|f| f.stage == "league" && f.week > super::season::rr(s)) {
            return true;
        }
        let table = super::league::standings(&s.clans, &s.fixtures);
        let place = table.iter().position(|r| r.clan == me).unwrap_or(usize::MAX);
        let through = if table.len() < 4 { 2 } else { 4 };
        return place < through || s.fixtures.iter().any(|f| f.stage == "league" && f.score.is_none());
    }
    let Some(last) = playoffs.iter().filter(|f| f.a == me || f.b == me).max_by_key(|f| (f.week, f.stage == "final")) else { return false };
    last.score.is_none() || (last.stage == "semi" && super::league::winner(last) == me)
}

/// After a night that ended your season: its questions still waiting are marked `off`, so their
/// answers say "next season" where they'd say "sunday" (the page's `_off` texts, parts.tsx gk)
pub fn season_over_words(c: &mut Career, night: &str) {
    if season_left(c) {
        return;
    }
    for e in c.events.iter_mut().filter(|e| e.night == night && e.answer.is_none()) {
        e.args.insert("off".into(), json!(true));
    }
}

/// The Locker room's waiting questions for the page: where their words are, what each choice
/// does, the context line, and the answer each takes if you don't (deck events and the Career
/// additions' questions; the first slice's own reactions wait for you)
pub fn view(c: &Career) -> Value {
    let mut out = Vec::new();
    // (nobody on the bench: a "sits out" answer can't bench anyone, so it says so; C-019)
    let bench = c.players.iter().any(|p| p.clan == c.clan.id && p.bench);
    for (i, e) in c.events.iter().enumerate().filter(|(_, e)| e.answer.is_none()) {
        let ev = get(&e.id);
        let key = story::ekey(&e.id);
        let chs = story::choices(&e.id);
        let default = match ev {
            Some(ev) => Some(ev.spec.default),
            None if super::more::ours(&e.id) => Some(super::more::default_choice(c, e)),
            None => None,
        };
        // (who `other` points at, by name, for the page's "Leek likes you less")
        let role_name = |r: &str| -> String {
            let id = match r {
                "with" => e.args.get("withId").and_then(|v| v.as_str()).map(String::from),
                "star" => e.args.get("starId").and_then(|v| v.as_str()).map(String::from),
                "blamed" => e.args.get("blamedId").and_then(|v| v.as_str()).map(String::from),
                "lead" => Some(story::voice(c, "celery", "lead")),
                "vet" => Some(story::voice(c, "ethan", "vet")),
                "joker" => Some(story::voice(c, "nap", "joker")),
                id => Some(id.to_string()),
            };
            id.and_then(|id| c.player(&id).map(|p| p.name.clone())).unwrap_or_default()
        };
        let fx: Vec<Value> = chs
            .iter()
            .enumerate()
            .map(|(k, ch)| {
                let hint = ev.is_some_and(|ev| ev.spec.choices.get(k).is_some_and(|x| x.hint));
                let mut list = effects(ch, hint);
                for x in list.iter_mut() {
                    if !bench && x["k"] == "sitOut" {
                        x["k"] = json!("sitOutNoBench");
                    }
                    if let Some(r) = x.get("role").and_then(|v| v.as_str()).map(String::from) {
                        x["who"] = json!(role_name(&r));
                    }
                }
                Value::Array(list)
            })
            .collect();
        let ctx = match ev {
            Some(ev) if ev.spec.text != "old" => format!("lockerroom:ev.{}.context", e.id),
            _ => format!("lockerroom:ctx.{}", e.id),
        };
        // (what the fund can't pay is greyed out on the page, and refused: story::answer)
        let affordable: Vec<bool> = chs.iter().map(|ch| affordable(c, ch)).collect();
        let default = match ev {
            Some(ev) => Some(default_choice(c, ev)),
            None => default,
        };
        out.push(json!({"i": i, "id": e.id, "key": key, "ctx": ctx, "choices": chs.len(), "fx": fx, "default": default, "deck": ev.is_some(), "affordable": affordable}));
    }
    json!({"pending": out})
}

#[cfg(test)]
#[path = "deck_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "deck_locker_tests.rs"]
mod locker_tests;
