//! The Locker room (CAREER-PLAN.md 2.4 and 4): what the clan says after a night, the events
//! you answer, and what people remember. Only things that happened: every line and event is
//! picked from the night's real numbers, and every memory comes from a choice you made or a
//! fact of the match. The words live in the panel's "career" namespace (irc.*, events.*,
//! memories.*): the save keeps keys and values, so a career reads in any language.

use super::save::{Career, Event, Line, Memory, Message, Night, Outcome};
use serde_json::{json, Map, Value};

/// How many memories a player keeps (the strongest stay: plan 4)
pub const MAX_MEMORIES: usize = 12;

/// What a choice does: how the one who asked feels about you, their morale, the memory's
/// weight (-3..3, 0: none), the same for someone else in the event, money, and a lineup change
pub struct Choice {
    pub feel: i8,
    pub morale: i8,
    pub weight: i8,
    pub other: Option<(&'static str, i8, i8)>,
    pub fund: i32,
    /// the asker sits out the next match and the bench plays
    pub sit_out: bool,
    /// the asker starts the next match (the starter in the coldest form sits)
    pub start: bool,
}

const fn c(feel: i8, morale: i8, weight: i8) -> Choice {
    Choice { feel, morale, weight, other: None, fund: 0, sit_out: false, start: false }
}

const SCRIM_STAR: &[Choice] = &[c(1, 1, 1), c(-1, 0, -1)];
const SCRIM_WORST: &[Choice] = &[c(2, 1, 2), c(-1, -1, -2), Choice { other: Some(("star", 1, 1)), ..c(-1, -1, -1) }];
const MOVE: &[Choice] = &[Choice { other: Some(("celery", -1, -1)), ..c(2, 1, 2) }, Choice { sit_out: true, ..c(-2, -1, -2) }];
const POACH: &[Choice] = &[Choice { fund: -20, ..c(2, 1, 2) }, c(-3, -2, -3)];
const AFTER_WIN: &[Choice] = &[c(3, 1, 3), c(1, 0, 1)];
const AFTER_LOSS: &[Choice] = &[Choice { other: Some(("blamed", -3, -2)), ..c(2, 0, 2) }, Choice { other: Some(("blamed", 2, 2)), ..c(-2, -1, -2) }, Choice { other: Some(("blamed", 1, 1)), ..c(1, 0, 1) }];
const RIVAL_TAUNT: &[Choice] = &[c(1, 0, 1), c(-1, 0, -1)];
// the deck (Slice 4): picked after a match night by what's true in the clan now
const BENCH: &[Choice] = &[Choice { start: true, ..c(2, 2, 2) }, c(-1, -1, -1), c(-2, -1, -2)];
const LATE: &[Choice] = &[c(2, 1, 2), Choice { sit_out: true, ..c(-2, -1, -2) }];
const CHEAT: &[Choice] = &[c(3, 1, 3), c(-3, -2, -3)];
const DUES: &[Choice] = &[Choice { fund: -40, ..c(2, 1, 2) }, Choice { fund: -10, ..c(0, 0, 0) }, c(-2, -1, -2)];
const KID: &[Choice] = &[c(3, 2, 3), c(1, 0, 1)];
const STRAT: &[Choice] = &[c(2, 1, 2), c(-1, 0, -1)];
const MUSIC: &[Choice] = &[c(2, 1, 2), c(-1, 0, -1)];
const TIRED: &[Choice] = &[c(2, 1, 2), c(0, 0, 0)];
// the Career additions' questions (more.rs; texts under more.events.<id>)
const PC_BROKE: &[Choice] = &[c(2, 1, 2), c(0, 0, 0), Choice { sit_out: true, ..c(-1, 0, -1) }];
const LIFE_AWAY: &[Choice] = &[c(2, 1, 2), c(0, -1, -1)];
const CLAIM_DEMO: &[Choice] = &[c(2, 1, 2), c(-1, 0, -1)];
const SPONSOR_OFFER: &[Choice] = &[c(0, 1, 0), c(0, 0, 0)];
const POACH_OFFER: &[Choice] = &[c(1, 1, 1), c(2, 2, 2), c(-2, -1, -2)];
const PICKUP_FIND: &[Choice] = &[c(1, 0, 1), c(0, 0, 0)];


/// The events of the first slice and their choices (texts: career.json events.<id>)
pub fn choices(id: &str) -> &'static [Choice] {
    match id {
        "scrimStar" => SCRIM_STAR,
        "scrimWorst" => SCRIM_WORST,
        "move" => MOVE,
        "poach" => POACH,
        "afterWin" => AFTER_WIN,
        "afterLoss" => AFTER_LOSS,
        "rivalTaunt" => RIVAL_TAUNT,
        "bench" => BENCH,
        "late" => LATE,
        "cheat" => CHEAT,
        "dues" => DUES,
        "kid" => KID,
        "strat" => STRAT,
        "music" => MUSIC,
        "tired" => TIRED,
        "pcBroke" => PC_BROKE,
        "lifeAway" => LIFE_AWAY,
        "claimDemo" => CLAIM_DEMO,
        "sponsorOffer" => SPONSOR_OFFER,
        "poachOffer" => POACH_OFFER,
        "pickupFind" => PICKUP_FIND,
        _ => &[],
    }
}

/// How many lines the one asking says before the choices (events.<id>.say.0..)
pub fn lines(id: &str) -> usize {
    match id {
        "move" | "afterWin" | "afterLoss" | "late" | "cheat" | "dues" | "kid" | "strat" | "music" | "tired" => 3,
        _ => 2,
    }
}

fn args(v: Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}

/// A line's worth: kills and opening kills count, deaths and opening deaths cost
fn rating(l: &Line) -> i64 {
    l.k as i64 * 2 + l.ok as i64 - l.d as i64 * 2 - l.od as i64 + l.clutch as i64 * 2
}

/// Your clan's bots from a night (not you), best first
fn our_bots(o: &Outcome) -> Vec<&Line> {
    let mut v: Vec<&Line> = o.teams[0].iter().filter(|l| l.id != "you" && !l.id.is_empty()).collect();
    v.sort_by(|a, b| rating(b).cmp(&rating(a)).then(b.k.cmp(&a.k)));
    v
}

pub fn say(c: &mut Career, chan: &str, who: &str, key: &str, a: Value, night: &str) {
    let n = c.next_n();
    c.messages.push(Message { n, chan: chan.into(), who: who.into(), key: key.into(), args: args(a), night: night.into() });
}

/// Where an event's texts are: events.<id>, or more.events.<id> for the Career additions'
pub fn ekey(id: &str) -> String {
    if super::more::ours(id) {
        format!("more.events.{id}")
    } else {
        format!("events.{id}")
    }
}

pub(crate) fn ask(c: &mut Career, id: &str, who: &str, chan: &str, a: Value, night: &str) {
    let k = ekey(id);
    for i in 0..lines(id) {
        say(c, chan, who, &format!("{k}.say.{i}"), a.clone(), night);
    }
    c.events.push(Event { id: id.into(), who: who.into(), chan: chan.into(), night: night.into(), args: args(a), answer: None });
}

/// After a night's form, morale and growth (people.rs): a line in the channel for each of your
/// players who grew, slipped or is sulking about the bench
pub fn grew(c: &mut Career, changes: &[(String, &'static str, i32)], night: &str) {
    let me = c.clan.id.clone();
    for (id, what, _) in changes {
        let Some(p) = c.player(id) else { continue };
        if p.clan != me {
            continue;
        }
        let name = p.name.clone();
        // (the page words it as he or she: "g" picks the _f text when there's one)
        let g = super::people::gender(p).to_string();
        match *what {
            "satOut" => say(c, "#clan", id, "irc.satOut", json!({}), night),
            "slower" => say(c, "#clan", "*", "irc.grew.slower", json!({"name": name, "g": g}), night),
            "aim" | "reflexes" | "nerve" | "teamwork" | "utility" => say(c, "#clan", "*", &format!("irc.grew.{what}"), json!({"name": name, "g": g}), night),
            _ => {}
        }
    }
}

/// Adds a memory (the same key again counts up instead), keeping the strongest MAX_MEMORIES
pub fn remember(c: &mut Career, who: &str, key: &str, a: Value, weight: i8, night: &str) {
    if weight == 0 {
        return;
    }
    let week = c.week;
    let Some(p) = c.player_mut(who) else { return };
    let a = args(a);
    if let Some(m) = p.memories.iter_mut().find(|m| m.key == key && m.args == a) {
        m.count += 1;
        m.week = week;
        m.night = night.into();
        return;
    }
    p.memories.push(Memory { week, night: night.into(), key: key.into(), args: a, weight: weight.clamp(-3, 3), count: 1 });
    if p.memories.len() > MAX_MEMORIES {
        // the weakest, oldest first, goes
        let i = p.memories.iter().enumerate().min_by_key(|(i, m)| (m.weight.unsigned_abs(), *i)).map(|(i, _)| i).unwrap_or(0);
        p.memories.remove(i);
    }
}

fn nudge(c: &mut Career, who: &str, feel: i8, morale: i8) {
    if let Some(p) = c.player_mut(who) {
        p.feel = (p.feel + feel).clamp(-5, 5);
        p.morale = (p.morale + morale).clamp(-5, 5);
    }
}

/// What the clan says and asks after a night, from what really happened in it
pub fn after_night(c: &mut Career, night: &Night, o: &Outcome) {
    let nid = night.id.clone();
    let us = o.score[0];
    let them = o.score[1];
    let vs = c.clan_name(&night.vs);
    let bots = our_bots(o);
    let won = us > them;
    let you = o.teams[0].iter().find(|l| l.id == "you").cloned();
    // the night in the channel
    let lead = if night.kind == "scrim" { voice(c, "nap", "joker") } else { voice(c, "celery", "lead") };
    let lead = lead.as_str();
    let key = match (night.kind.as_str(), us.cmp(&them)) {
        ("scrim", std::cmp::Ordering::Greater) => "irc.scrimWon",
        ("scrim", std::cmp::Ordering::Less) => "irc.scrimLost",
        ("scrim", _) => "irc.scrimTied",
        (_, std::cmp::Ordering::Greater) => "irc.matchWon",
        (_, std::cmp::Ordering::Less) => "irc.matchLost",
        _ => "irc.matchTied",
    };
    say(c, "#clan", lead, key, json!({"us": us, "them": them, "vs": vs, "map": o.map}), &nid);
    // your night, as the clan saw it
    if let Some(y) = &you {
        let k = if y.k >= 20 || (night.kind == "scrim" && y.k >= 10) { "irc.youCarried" } else if y.d > y.k + 5 { "irc.youRough" } else { "irc.youFine" };
        let who = bots.first().map(|l| l.id.clone()).unwrap_or_else(|| voice(c, "leek", "joker"));
        say(c, "#clan", &who, k, json!({"k": y.k, "d": y.d}), &nid);
    }
    // a clutch someone saw: the clutcher remembers it
    for l in o.teams[0].iter().filter(|l| l.clutch > 0) {
        let r = o.log.iter().filter(|r| r.w == 0 && r.clutch == l.name).map(|r| r.vs).max().unwrap_or(1);
        if l.id == "you" {
            let w = bots.last().map(|b| b.id.clone()).unwrap_or_else(|| voice(c, "squishy", "joker"));
            say(c, "#clan", &w, "irc.youClutched", json!({"vs": r}), &nid);
            remember(c, &w, "memories.sawYouClutch", json!({"vs": r, "vsName": vs}), 2, &nid);
        } else {
            let lead = voice(c, "celery", "lead");
            say(c, "#clan", &lead, "irc.clutched", json!({"name": l.name, "vs": r}), &nid);
            let id = l.id.clone();
            remember(c, &id, "memories.clutched", json!({"vs": r, "vsName": vs}), 2, &nid);
            nudge(c, &id, 0, 1);
        }
    }
    // everyone of yours who played remembers the night: the score and their own numbers; and the
    // night you carried (so the first thing they remember is tonight, not nothing)
    let kind = if night.kind == "scrim" { "Scrim" } else { "Match" };
    let carried = you.as_ref().is_some_and(|y| y.k >= 20 || (night.kind == "scrim" && y.k >= 10));
    let mine: Vec<(String, u32, u32)> = bots.iter().map(|l| (l.id.clone(), l.k, l.d)).collect();
    for (id, k, d) in mine {
        let key = format!("memories.night{kind}{}", if us > them { "Won" } else if us < them { "Lost" } else { "Tied" });
        remember(c, &id, &key, json!({"vsName": vs, "us": us, "them": them, "k": k, "d": d}), if us >= them { 1 } else { -1 }, &nid);
        if let Some(y) = you.as_ref().filter(|_| carried) {
            remember(c, &id, "memories.youCarried", json!({"k": y.k, "vsName": vs}), 1, &nid);
        }
    }
    // the best of yours that night feels it
    if let Some(best) = bots.first() {
        let id = best.id.clone();
        nudge(c, &id, 0, 1);
    }
    if night.kind == "scrim" {
        // the star and the one who had a bad night; then the week before the match
        if let Some(star) = bots.first() {
            ask(c, "scrimStar", &star.id, "#clan", json!({"k": star.k, "d": star.d, "vs": vs}), &nid);
        }
        if let (Some(star), Some(worst)) = (bots.first(), bots.last().filter(|w| bots.len() > 1 && rating(w) < rating(bots[0]))) {
            ask(c, "scrimWorst", &worst.id, worst.id.as_str(), json!({"k": worst.k, "d": worst.d, "star": star.name, "starId": star.id}), &nid);
        }
        // (next up: the first match night still to play)
        let rival = c.nights.iter().find(|x| x.kind == "match" && x.state != "done").map(|x| c.clan_name(&x.vs)).unwrap_or_default();
        // (once a season: the phone call and the jerseys)
        let week = c.week;
        for (id, who) in [("move", "squishy"), ("poach", "leek")] {
            if c.player(who).is_some_and(|p| p.clan == c.clan.id) && last_asked(c, id).is_none() {
                ask(c, id, who, who, json!({"vs": rival}), &nid);
                c.extra.entry("asked").or_insert_with(|| json!({}))[id] = json!(week);
            }
        }
    } else {
        if won {
            let lead = voice(c, "celery", "lead");
            ask(c, "afterWin", &lead, "#clan", json!({"us": us, "them": them, "vs": vs}), &nid);
        } else if let Some(best) = bots.first() {
            // the one who died first most often takes the blame from the night's best
            let blamed = bots.iter().filter(|b| b.id != best.id).max_by_key(|b| (b.od, b.d)).copied();
            if let Some(b) = blamed {
                let g = c.player(&b.id).map(|p| super::people::gender(p).to_string()).unwrap_or_default();
                ask(c, "afterLoss", &best.id, "#clan", json!({"blamed": b.name, "blamedId": b.id, "od": b.od, "us": us, "them": them, "g": g}), &nid);
            }
        }
        // their best in #find-a-scrim
        if let Some(theirs) = o.teams[1].iter().find(|l| !l.id.is_empty()) {
            let k = if won { "lost" } else { "won" };
            ask(c, "rivalTaunt", &theirs.id, "#find-a-scrim", json!({"us": us, "them": them, "result": k, "k": theirs.k}), &nid);
            let id = theirs.id.clone();
            remember(c, &id, if won { "memories.lostTo" } else { "memories.beat" }, json!({"us": us, "them": them}), if won { -1 } else { 1 }, &nid);
        }
    }
}

/// Who says it: the pre-made clan's person when they're in your clan, else whoever of yours fits
/// the part ("lead" the most teamwork, "joker" the youngest, "vet" the oldest), else the server
pub fn voice(c: &Career, prefer: &str, role: &str) -> String {
    let me = &c.clan.id;
    if c.player(prefer).is_some_and(|p| &p.clan == me) {
        return prefer.into();
    }
    let ours = c.players.iter().filter(|p| &p.clan == me);
    let pick = match role {
        "joker" => ours.min_by_key(|p| p.age),
        "vet" => ours.max_by_key(|p| p.age),
        _ => ours.max_by_key(|p| p.stats.teamwork),
    };
    pick.map(|p| p.id.clone()).unwrap_or_else(|| "*".into())
}

/// A seeded number for this career, week and key (the deck's dice: the same save gives the same
/// week)
fn roll(c: &Career, key: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in c.id.bytes().chain(c.week.to_le_bytes()).chain(key.bytes()) {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    h ^ (h >> 13)
}

/// When an event was last asked (its week), from the save
fn last_asked(c: &Career, id: &str) -> Option<u32> {
    c.extra.get("asked").and_then(|a| a.get(id)).and_then(|v| v.as_u64()).map(|v| v as u32)
}

/// The deck (plan 2.4, Slice 4): after a match night, at most two events whose condition is true in
/// the clan now (form, morale, the bench, the fund, what happened tonight), none asked again within
/// four weeks, the once-a-season ones once. Called after people.rs has moved form and morale.
pub fn deck(c: &mut Career, night: &Night, o: &Outcome) {
    if night.kind != "match" {
        return;
    }
    let nid = night.id.clone();
    let me = c.clan.id.clone();
    let week = c.week;
    let won = o.score[0] > o.score[1];
    let ours: Vec<super::save::Player> = c.players.iter().filter(|p| p.clan == me).cloned().collect();
    let has = |id: &str| ours.iter().any(|p| p.id == id);
    let mut picks: Vec<(&'static str, String, Value)> = Vec::new();
    let fresh = |c: &Career, id: &str, gap: u32| last_asked(c, id).is_none_or(|w| week >= w + gap);
    // someone at the bottom of their morale is late (or no-shows next time)
    if let Some(p) = ours.iter().filter(|p| !p.bench && p.morale <= -2).min_by_key(|p| p.morale) {
        if fresh(c, "late", 4) {
            picks.push(("late", p.id.clone(), json!({"name": p.name})));
        }
    }
    // the bench wants a start
    if let Some(p) = ours.iter().find(|p| p.bench && p.morale <= 0) {
        if fresh(c, "bench", 4) {
            picks.push(("bench", p.id.clone(), json!({"name": p.name})));
        }
    }
    // (a huge night in a win: cheating claims are accuse.rs now, with their own rules)
    // the server bill, every few weeks
    let vet = voice(c, "ethan", "vet");
    if week >= 3 && fresh(c, "dues", 4) && vet != "*" {
        picks.push(("dues", vet, json!({"fund": c.fund})));
    }
    // once a season: Celery's kid after a win, Leek's warmup CD, Squishy's spot
    if won && has("celery") && last_asked(c, "kid").is_none() && o.teams[0].iter().any(|l| l.id == "celery") {
        picks.push(("kid", "celery".into(), json!({})));
    }
    if has("leek") && last_asked(c, "music").is_none() && week >= 2 && roll(c, "music") % 3 == 0 {
        picks.push(("music", "leek".into(), json!({})));
    }
    if has("squishy") && last_asked(c, "strat").is_none() && week >= 3 && roll(c, "strat") % 3 == 0 {
        picks.push(("strat", "squishy".into(), json!({})));
    }
    // cold form: tired
    if let Some(p) = ours.iter().filter(|p| !p.bench && super::people::form_word(p) == "cold").min_by(|a, b| super::people::form(a).total_cmp(&super::people::form(b))) {
        if fresh(c, "tired", 4) && roll(c, &format!("tired{}", p.id)) % 2 == 0 {
            picks.push(("tired", p.id.clone(), json!({"name": p.name})));
        }
    }
    // two at most: the ones that matter for the next match first (as listed)
    for (id, who, a) in picks.into_iter().take(2) {
        let chan = if matches!(id, "dues" | "kid" | "music") { "#clan".to_string() } else { who.clone() };
        ask(c, id, &who, &chan, a, &nid);
        let asked = c.extra.entry("asked").or_insert_with(|| json!({}));
        asked[id] = json!(week);
    }
}

/// Answers an event: the reply, the feelings, the memories and anything it changes
pub fn answer(c: &mut Career, index: usize, choice: usize) -> Result<(), String> {
    let e = c.events.get(index).cloned().ok_or_else(|| crate::i18n::Msg::new("career.noSuchEvent", "That message isn't there anymore.").en())?;
    if e.answer.is_some() {
        return Err(crate::i18n::Msg::new("career.alreadyAnswered", "You already answered that.").en());
    }
    let ch = choices(&e.id).get(choice).ok_or_else(|| crate::i18n::Msg::new("career.noSuchChoice", "That isn't one of the answers.").en())?;
    let nid = e.night.clone();
    c.events[index].answer = Some(choice);
    // your answer and theirs, in the channel or the private message
    let k = ekey(&e.id);
    let mk = if super::more::ours(&e.id) { format!("more.memories.{}", e.id) } else { format!("memories.{}", e.id) };
    say(c, &e.chan, "you", &format!("{k}.choices.{choice}.label"), Value::Object(e.args.clone()), &nid);
    say(c, &e.chan, &e.who, &format!("{k}.choices.{choice}.reply"), Value::Object(e.args.clone()), &nid);
    nudge(c, &e.who, ch.feel, ch.morale);
    remember(c, &e.who, &format!("{mk}.{choice}"), Value::Object(e.args.clone()), ch.weight, &nid);
    if let Some((role, feel, weight)) = ch.other {
        // someone else in it: a named player, or one the event's values point at
        let other = match role {
            "star" => e.args.get("starId").and_then(|v| v.as_str()).map(String::from),
            "blamed" => e.args.get("blamedId").and_then(|v| v.as_str()).map(String::from),
            id => Some(id.to_string()),
        };
        if let Some(o) = other.filter(|o| *o != e.who) {
            nudge(c, &o, feel, if feel < 0 { -1 } else { 0 });
            remember(c, &o, &format!("{mk}.other{choice}"), Value::Object(e.args.clone()), weight, &nid);
        }
    }
    c.fund += ch.fund;
    if ch.start {
        // the asker starts; the starter in the coldest form sits
        let me = c.clan.id.clone();
        let out = c.players.iter().filter(|p| p.clan == me && !p.bench && p.id != e.who).min_by(|a, b| super::people::form(a).total_cmp(&super::people::form(b))).map(|p| p.id.clone());
        if let Some(o) = out {
            if let Some(p) = c.player_mut(&e.who) {
                p.bench = false;
            }
            if let Some(p) = c.player_mut(&o) {
                p.bench = true;
            }
            say(c, "#clan", &e.who, "irc.benchIn", json!({}), &nid);
        }
    }
    if ch.sit_out {
        // the asker sits the match out and the bench plays
        let bench: Vec<String> = c.players.iter().filter(|p| p.clan == c.clan.id && p.bench).map(|p| p.id.clone()).collect();
        if let Some(b) = bench.first() {
            if let Some(p) = c.player_mut(b) {
                p.bench = false;
            }
            if let Some(p) = c.player_mut(&e.who) {
                p.bench = true;
                // (asked for it: sitting out doesn't cost morale)
                p.extra.insert("askedToSit".into(), json!(true));
            }
            say(c, "#clan", b, "irc.benchIn", json!({}), &nid);
        }
    }
    if super::more::ours(&e.id) {
        super::more::answered(c, &e, choice);
    }
    // (a promise, a plan, an ask, an argument...: the bots remember it in the game, lockermem.rs)
    super::lockermem::from_choice(c, &e, choice);
    Ok(())
}

/// Events still waiting for an answer
pub fn waiting(c: &Career) -> usize {
    c.events.iter().filter(|e| e.answer.is_none()).count()
}

/// The channel as the clan starts (keys irc.start.0..), before anything has happened
pub fn opening(c: &mut Career) {
    for (who, i) in [("*", 0), ("*", 1), ("leek", 2), ("squishy", 3), ("leek", 4), ("squishy", 5), ("celery", 6), ("ethan", 7), ("*", 8), ("nap", 9), ("celery", 10), ("nap", 11), ("nap", 12), ("leek", 13)] {
        say(c, "#clan", who, &format!("irc.start.{i}"), json!({}), "");
    }
    for (who, i) in [("mustard", 0), ("sofa", 1), ("sofa", 2)] {
        say(c, "#find-a-scrim", who, &format!("irc.scrimChan.{i}"), json!({}), "");
    }
}

#[cfg(test)]
mod tests {
    use super::super::{new_career, save::Line};
    use super::*;

    fn line(id: &str, name: &str, k: u32, d: u32, ok: u32, od: u32, clutch: u32) -> Line {
        Line { id: id.into(), name: name.into(), bot: (id != "you") as u8, k, d, ok, od, clutch, ..Default::default() }
    }

    fn outcome(us: u32, them: u32) -> Outcome {
        Outcome {
            score: [us, them],
            rounds: us + them,
            map: "de_dust2".into(),
            teams: [
                vec![line("you", "Player", 9, 7, 1, 1, 0), line("leek", "Leek", 12, 6, 4, 1, 0), line("nap", "Nap", 8, 8, 1, 2, 1), line("celery", "Celery", 5, 9, 0, 1, 0), line("squishy", "Squishy", 3, 10, 0, 4, 0)],
                vec![line("kiuas", "kiuas", 10, 8, 2, 1, 0)],
            ],
            log: vec![super::super::save::Round { w: 0, side: "CT".into(), why: "elim".into(), clutch: "Nap".into(), vs: 2, ..Default::default() }],
            ..Default::default()
        }
    }

    #[test]
    fn a_scrim_brings_the_star_the_worst_and_the_week() {
        let mut c = new_career("c-s", "cstrike", 1);
        let n = c.night("scrim1").unwrap().clone();
        after_night(&mut c, &n, &outcome(7, 5));
        let ev: Vec<(&str, &str)> = c.events.iter().map(|e| (e.id.as_str(), e.who.as_str())).collect();
        assert_eq!(ev, [("scrimStar", "leek"), ("scrimWorst", "squishy"), ("move", "squishy"), ("poach", "leek")]);
        // the worst's line has his own deaths (Squishy 10), not someone else's
        let worst = c.events.iter().find(|e| e.id == "scrimWorst").unwrap();
        assert_eq!(worst.args["d"], 10);
        // everyone who played remembers the scrim with their own numbers
        let m = &c.player("celery").unwrap().memories;
        assert!(m.iter().any(|x| x.key == "memories.nightScrimWon" && x.args["d"] == 9), "{m:?}");
        assert_eq!(c.events[0].args["k"], 12);
        assert_eq!(c.events[1].args["star"], "Leek");
        // the score in the channel, and Nap's 1v2 remembered by Nap
        assert!(c.messages.iter().any(|m| m.key == "irc.scrimWon" && m.args["us"] == 7 && m.args["vs"] == "Sauna Rush"));
        assert!(c.messages.iter().any(|m| m.key == "irc.clutched" && m.args["name"] == "Nap" && m.args["vs"] == 2));
        assert_eq!(c.player("nap").unwrap().memories[0].key, "memories.clutched");
        assert_eq!(waiting(&c), 4);
    }

    #[test]
    fn answers_change_feelings_memories_money_and_the_lineup() {
        let mut c = new_career("c-a", "cstrike", 1);
        let n = c.night("scrim1").unwrap().clone();
        after_night(&mut c, &n, &outcome(5, 7));
        let squishy = c.player("squishy").unwrap().feel;
        let move_at = c.events.iter().position(|e| e.id == "move").unwrap();
        answer(&mut c, move_at, 1).unwrap();
        assert!(c.player("squishy").unwrap().bench && !c.player("ethan").unwrap().bench, "the sub plays");
        assert_eq!(c.player("squishy").unwrap().feel, squishy - 2);
        assert_eq!(c.player("squishy").unwrap().memories.last().unwrap().key, "memories.move.1");
        assert!(answer(&mut c, move_at, 0).is_err(), "answered once");
        let poach = c.events.iter().position(|e| e.id == "poach").unwrap();
        let fund = c.fund;
        answer(&mut c, poach, 0).unwrap();
        assert_eq!(c.fund, fund - 20);
        // the star gets a word when you point at him
        let worst = c.events.iter().position(|e| e.id == "scrimWorst").unwrap();
        answer(&mut c, worst, 2).unwrap();
        assert_eq!(c.player("leek").unwrap().memories.last().unwrap().key, "memories.scrimWorst.other2");
        assert!(answer(&mut c, worst + 100, 0).is_err());
        let star = c.events.iter().position(|e| e.id == "scrimStar").unwrap();
        assert!(answer(&mut c, star, 9).is_err());
        // what they asked, your answer and theirs are in the log, in that order
        let at = |k: &str| c.messages.iter().position(|m| m.key == k).unwrap();
        assert!(at("events.poach.say.0") < at("events.poach.say.1") && at("events.poach.say.1") < at("events.poach.choices.0.label"));
        assert_eq!(c.messages[at("events.poach.say.0")].chan, "leek", "a private message");
        assert!(c.messages.iter().any(|m| m.who == "you" && m.key == "events.poach.choices.0.label"));
        assert!(c.messages.iter().any(|m| m.who == "leek" && m.key == "events.poach.choices.0.reply"));
    }

    #[test]
    fn after_a_loss_the_one_who_died_first_is_blamed_and_the_rival_remembers() {
        let mut c = new_career("c-l", "cstrike", 1);
        let n = c.night("w1").unwrap().clone();
        let mut o = outcome(12, 16);
        o.teams[1] = vec![line("lawnchair", "lawnchair", 25, 12, 5, 1, 1)];
        after_night(&mut c, &n, &o);
        let e = c.events.iter().find(|e| e.id == "afterLoss").unwrap();
        assert_eq!((e.who.as_str(), e.args["blamed"].as_str(), e.args["od"].as_u64()), ("leek", Some("Squishy"), Some(4)));
        let t = c.events.iter().find(|e| e.id == "rivalTaunt").unwrap();
        assert_eq!((t.who.as_str(), t.chan.as_str(), t.args["result"].as_str()), ("lawnchair", "#find-a-scrim", Some("won")));
        assert_eq!(c.player("lawnchair").unwrap().memories[0].key, "memories.beat");
        // a win asks something else
        let mut c = new_career("c-w", "cstrike", 1);
        after_night(&mut c, &n, &outcome(16, 9));
        assert!(c.events.iter().any(|e| e.id == "afterWin" && e.who == "celery"));
    }

    #[test]
    fn every_event_has_its_words_and_as_many_choices_as_the_page_shows() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/src");
        let words: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("locales/en/career.json")).unwrap()).unwrap();
        let page = std::fs::read_to_string(dir.join("views/career/types.ts")).unwrap();
        for id in ["scrimStar", "scrimWorst", "move", "poach", "afterWin", "afterLoss", "rivalTaunt", "bench", "late", "cheat", "dues", "kid", "strat", "music", "tired"] {
            let n = choices(id).len();
            assert!(n > 0, "{id}");
            assert_eq!(words["events"][id]["choices"].as_object().map(|o| o.len()), Some(n), "{id} choices");
            // (a line's "_f" text for a woman isn't another line)
            assert_eq!(words["events"][id]["say"].as_object().map(|o| o.keys().filter(|k| !k.ends_with("_f")).count()), Some(lines(id)), "{id} lines");
            for i in 0..n {
                assert!(words["memories"][id][i.to_string()].is_string(), "{id} memory {i}");
            }
            assert!(page.contains(&format!("{id}: {n}")), "{id} in CHOICES");
        }
    }

    #[test]
    fn the_career_additions_questions_have_their_words() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/src");
        let words: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("locales/en/career.json")).unwrap()).unwrap();
        for id in super::super::more::OURS {
            let n = choices(id).len();
            assert!(n > 0, "{id}");
            let w = &words["more"]["events"][id];
            assert_eq!(w["choices"].as_object().map(|o| o.len()), Some(n), "{id} choices");
            assert_eq!(w["say"].as_object().map(|o| o.len()), Some(lines(id)), "{id} lines");
            for i in 0..n {
                assert!(words["more"]["memories"][id][i.to_string()].is_string(), "{id} memory {i}");
            }
        }
    }

    #[test]
    fn the_deck_picks_from_whats_true_in_the_clan() {
        let mut c = new_career("c-deck", "cstrike", 1);
        c.week = 4;
        let n = Night { id: "w3".into(), kind: "match".into(), vs: "ns".into(), ..Default::default() };
        let mut o = Outcome { score: [16, 8], ..Default::default() };
        o.teams[0] = vec![line("leek", "Leek", 28, 8, 4, 0, 0), line("celery", "Celery", 15, 12, 1, 1, 0)];
        for l in &mut o.teams[0] {
            l.rounds = 24;
        }
        // Nap is at the bottom of his morale; Ethan on the bench is fed up
        c.player_mut("nap").unwrap().morale = -3;
        c.player_mut("ethan").unwrap().morale = -1;
        deck(&mut c, &n, &o);
        let ids: Vec<&str> = c.events.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ["late", "bench"], "the two that matter for the next match first");
        assert_eq!((c.events[0].who.as_str(), c.events[1].who.as_str()), ("nap", "ethan"));
        // not again within four weeks
        c.events.clear();
        c.week = 5;
        deck(&mut c, &n, &o);
        assert!(!c.events.iter().any(|e| e.id == "late" || e.id == "bench"));
        // Leek's 28 kills in a win: no "cheat" question here anymore (accuse.rs has its own rules)
        assert!(!c.events.iter().any(|e| e.id == "cheat"));
        // the bench: a promised start puts Ethan in and the coldest starter out
        c.events.clear();
        c.week = 9;
        c.player_mut("squishy").unwrap().extra.insert("form".into(), json!([0.3]));
        deck(&mut c, &n, &o);
        let i = c.events.iter().position(|e| e.id == "bench").expect("bench again after four weeks");
        answer(&mut c, i, 0).unwrap();
        assert!(!c.player("ethan").unwrap().bench);
        assert!(c.player("squishy").unwrap().bench);
        // a scrim brings no deck
        c.events.clear();
        deck(&mut c, &Night { kind: "scrim".into(), ..n.clone() }, &o);
        assert!(c.events.is_empty());
    }

    #[test]
    fn memories_merge_and_keep_the_strongest() {
        let mut c = new_career("c-m", "cstrike", 1);
        remember(&mut c, "nap", "memories.x", json!({"a": 1}), 2, "n");
        remember(&mut c, "nap", "memories.x", json!({"a": 1}), 2, "n");
        assert_eq!(c.player("nap").unwrap().memories.len(), 1);
        assert_eq!(c.player("nap").unwrap().memories[0].count, 2);
        for i in 0..20 {
            remember(&mut c, "nap", &format!("memories.y{i}"), json!({}), if i == 3 { 3 } else { 1 }, "n");
        }
        let m = &c.player("nap").unwrap().memories;
        assert_eq!(m.len(), MAX_MEMORIES);
        assert!(m.iter().any(|m| m.key == "memories.x") && m.iter().any(|m| m.key == "memories.y3"), "the strong ones stay");
        remember(&mut c, "nap", "memories.z", json!({}), 0, "n");
        assert!(!c.player("nap").unwrap().memories.iter().any(|m| m.key == "memories.z"), "weight 0 is no memory");
    }
}
