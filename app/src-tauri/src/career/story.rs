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
    /// the whole clan's morale (deck.rs)
    pub team: i8,
    /// the rivalry it's about heats or cools (deck.rs; x5 heat)
    pub heat: i8,
    /// the clan's reputation (deck.rs; x2)
    pub rep: i8,
}

const fn c(feel: i8, morale: i8, weight: i8) -> Choice {
    Choice { feel, morale, weight, other: None, fund: 0, sit_out: false, start: false, team: 0, heat: 0, rep: 0 }
}

const SCRIM_STAR: &[Choice] = &[c(1, 1, 1), c(-1, 0, -1)];
const SCRIM_WORST: &[Choice] = &[c(2, 1, 2), c(-1, -1, -2), Choice { other: Some(("star", 1, 1)), ..c(-1, -1, -1) }];
const MOVE: &[Choice] = &[Choice { other: Some(("celery", -1, -1)), ..c(2, 1, 2) }, Choice { sit_out: true, ..c(-2, -1, -2) }];
const POACH: &[Choice] = &[Choice { fund: -20, ..c(2, 1, 2) }, c(-3, -2, -3)];
const AFTER_WIN: &[Choice] = &[c(3, 1, 3), c(1, 0, 1)];
const AFTER_LOSS: &[Choice] = &[Choice { other: Some(("blamed", -3, -2)), ..c(2, 0, 2) }, Choice { other: Some(("blamed", 2, 2)), ..c(-2, -1, -2) }, Choice { other: Some(("blamed", 1, 1)), ..c(1, 0, 1) }];
const RIVAL_TAUNT: &[Choice] = &[c(1, 0, 1), c(-1, 0, -1)];
// (their best after they lost: "lucky. rematch?"; U-021)
const RIVAL_SALTY: &[Choice] = &[c(1, 0, 1), c(-1, 0, -1)];
// the deck (Slice 4): picked after a match night by what's true in the clan now
// (the rest of the first deck is in deck.json now: late, bench, dues, kid, music, strat, tired)
const CHEAT: &[Choice] = &[c(3, 1, 3), c(-3, -2, -3)];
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
        "rivalSalty" => RIVAL_SALTY,
        "cheat" => CHEAT,
        "pcBroke" => PC_BROKE,
        "lifeAway" => LIFE_AWAY,
        "claimDemo" => CLAIM_DEMO,
        "sponsorOffer" => SPONSOR_OFFER,
        "poachOffer" => POACH_OFFER,
        "pickupFind" => PICKUP_FIND,
        // the deck (deck.json)
        id => super::deck::get(id).map(|e| e.choices.as_slice()).unwrap_or(&[]),
    }
}

/// How many lines the one asking says before the choices (events.<id>.say.0..)
pub fn lines(id: &str) -> usize {
    if let Some(e) = super::deck::get(id) {
        return e.spec.say;
    }
    match id {
        "move" | "afterWin" | "afterLoss" | "cheat" => 3,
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
    if let Some(k) = super::deck::text_key(id) {
        return k;
    }
    if super::more::ours(id) {
        format!("more.events.{id}")
    } else {
        format!("events.{id}")
    }
}

pub(crate) fn ask(c: &mut Career, id: &str, who: &str, chan: &str, a: Value, night: &str) {
    let (id, a) = rival_word(c, id, a);
    let k = ekey(id);
    for i in 0..lines(id) {
        say(c, chan, who, &format!("{k}.say.{i}"), a.clone(), night);
    }
    c.events.push(Event { id: id.into(), who: who.into(), chan: chan.into(), night: night.into(), args: args(a), answer: None });
}

/// The other clan's best after a match (after_night asks "rivalTaunt" with how it went for them):
/// a taunt when they won, salt when they lost ("rivalSalty": "lucky. rematch?", never "bring a
/// pillow" from the losers; U-021); both call your clan by its name
fn rival_word<'a>(c: &Career, id: &'a str, mut a: Value) -> (&'a str, Value) {
    if id != "rivalTaunt" {
        return (id, a);
    }
    let they_lost = a.get("result").and_then(|v| v.as_str()) == Some("lost");
    if let Some(m) = a.as_object_mut() {
        m.insert("clan".into(), json!(c.clan.name.to_lowercase()));
    }
    (if they_lost { "rivalSalty" } else { id }, a)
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
            // (a long run on the bench: people.rs bench_after_match)
            "benchRestless" => say(c, "#clan", id, "more.irc.benchRestless", json!({}), night),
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

/// A night given to the other clan, not played out: a no-show (nobody on the server at its time,
/// pace.rs) or a forfeit (left twice on Hardcore, consequences.rs). Its score is the league's, so
/// nothing is judged from it: no star, no worst, no memories of a 0:13, no deck question.
pub fn given(o: &Outcome) -> bool {
    matches!(o.how.as_str(), "noshow" | "forfeit")
}

/// What a night given away costs the clan (the owner's call, 2026-12-18): a small knock, felt but
/// back in a week or two of normal play. Nothing else moves: skill, form, growth, the crowd and
/// the rivalry stay as they are (mod.rs, more.rs).
/// - Morale: -1 for the clan's starters (the ones who'd have played it). That's what a lost match
///   costs the five who play it (people.rs: -1), and one win (+1) puts them back. Not the bench:
///   a win doesn't lift the bench, so a knock there would stay.
/// - Reputation: -2 (rep.rs, 0-100). The smallest step the Locker room moves it by (deck.rs: a
///   choice's rep 1 is 2 points); two wins (+1 each) or one big crowd (+3) earn it back. It's
///   a tenth of a word's band or less (shady, unknown, respected, famous: 20 points or more each).
pub const GIVEN_MORALE: i8 = 1;
pub const GIVEN_REP: i64 = 2;

/// A night given away: the small knock (GIVEN_MORALE, GIVEN_REP) and a plain line saying so
fn knock(c: &mut Career, nid: &str) {
    let me = c.clan.id.clone();
    for p in c.players.iter_mut().filter(|p| p.clan == me && !p.bench) {
        p.morale = (p.morale - GIVEN_MORALE).clamp(-5, 5);
    }
    super::rep::add(c, -GIVEN_REP);
    say(c, "#clan", "*", "irc.smallKnock", json!({}), nid);
}

/// What the clan says and asks after a night, from what really happened in it
pub fn after_night(c: &mut Career, night: &Night, o: &Outcome) {
    let nid = night.id.clone();
    let us = o.score[0];
    let them = o.score[1];
    let vs = c.clan_name(&night.vs);
    // (a no-show or a forfeit: the channel says that, and that the team took a small knock)
    if given(o) {
        if o.how == "noshow" {
            say(c, "#clan", "*", "irc.noShow", json!({"vs": vs}), &nid);
        } else {
            let lead = voice(c, "celery", "lead");
            say(c, "#clan", &lead, "irc.forfeited", json!({"vs": vs, "us": us, "them": them}), &nid);
        }
        knock(c, &nid);
        return;
    }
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
        // ("close enough to hurt" only when it was: a few rounds in it)
        (_, std::cmp::Ordering::Less) if them - us <= 3 => "irc.matchLost",
        (_, std::cmp::Ordering::Less) => "irc.matchLostBig",
        _ => "irc.matchTied",
    };
    say(c, "#clan", lead, key, json!({"us": us, "them": them, "vs": vs, "map": o.map}), &nid);
    // your night, as the clan saw it
    if let Some(y) = &you {
        let k = if y.k >= 20 || (night.kind == "scrim" && y.k >= 10) { "irc.youCarried" } else if y.d > y.k + 5 { "irc.youRough" } else { "irc.youFine" };
        let who = bots.first().map(|l| l.id.clone()).unwrap_or_else(|| voice(c, "leek", "joker"));
        say(c, "#clan", &who, k, json!({"k": y.k, "d": y.d}), &nid);
    }
    // a clutch someone saw: the clutcher remembers it. The channel cheers one of your clanmates' clutches a night
    // (the biggest), said by someone else: winfix r65b had Mara say the same line twice, once about herself
    let mut cheered = false;
    let mut clutches: Vec<(Line, u32)> = o.teams[0].iter().filter(|l| l.clutch > 0).map(|l| (l.clone(), o.log.iter().filter(|r| r.w == 0 && r.clutch == l.name).map(|r| r.vs).max().unwrap_or(1))).collect();
    clutches.sort_by(|a, b| b.1.cmp(&a.1));
    for (l, r) in clutches {
        if l.id == "you" {
            let w = bots.last().map(|b| b.id.clone()).unwrap_or_else(|| voice(c, "squishy", "joker"));
            say(c, "#clan", &w, "irc.youClutched", json!({"vs": r}), &nid);
            remember(c, &w, "memories.sawYouClutch", json!({"vs": r, "vsName": vs}), 2, &nid);
        } else {
            if !cheered {
                let lead = voice(c, "celery", "lead");
                let by = if lead == l.id { bots.iter().map(|b| b.id.clone()).find(|b| *b != l.id).unwrap_or_else(|| voice(c, "leek", "joker")) } else { lead };
                if by != l.id {
                    say(c, "#clan", &by, "irc.clutched", json!({"name": l.name, "vs": r}), &nid);
                    cheered = true;
                }
            }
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
        // one question from the scrim: the star or the one who had a bad night, turn about (not
        // the one asked after the last scrim: two nights back, a match between), from someone who
        // hasn't just asked
        let star = bots.first().filter(|s| !spoke_lately(c, &s.id, &nid));
        // (the worst only when it really was a bad night: more deaths than kills, a few of them; the
        // clan's lowest line on a 10-2 win, "10 kills, 7 deaths", is no "sorry about tonight")
        let worst = bots.last().filter(|w| bots.len() > 1 && rating(w) < rating(bots[0]) && bad_night(w) && !spoke_lately(c, &w.id, &nid));
        let worst_turn = asked_lately(c, "scrimStar", &nid, 2) || star.is_none();
        match (star, worst) {
            (_, Some(w)) if worst_turn || star.is_none() => {
                let s = bots[0];
                ask(c, "scrimWorst", &w.id, w.id.as_str(), json!({"k": w.k, "d": w.d, "star": s.name, "starId": s.id}), &nid);
            }
            (Some(s), _) if !asked_lately(c, "scrimStar", &nid, 2) => ask(c, "scrimStar", &s.id, "#clan", json!({"k": s.k, "d": s.d, "vs": vs}), &nid),
            _ => {}
        }
        // (next up: the first match night still to play)
        let rival = c.nights.iter().find(|x| x.kind == "match" && x.state != "done").map(|x| c.clan_name(&x.vs)).unwrap_or_default();
        // (once a season: the phone call and the jerseys; one a night, the other on a later scrim)
        let week = c.week;
        for (id, who) in [("move", "squishy"), ("poach", "leek")] {
            if room(c, &nid) > 0 && c.player(who).is_some_and(|p| p.clan == c.clan.id) && last_asked(c, id).is_none() {
                ask(c, id, who, who, json!({"vs": rival}), &nid);
                c.extra.entry("asked").or_insert_with(|| json!({}))[id] = json!(week);
                break;
            }
        }
    } else {
        // one question from the match, turn about: the result (a win's story from one who played
        // and hasn't told one lately; a loss's blame only on a true count), else their best's taunt
        let result_q: Option<(&'static str, String, Value)> = if won {
            win_teller(c, &bots, &nid).map(|who| ("afterWin", who, json!({"us": us, "them": them, "vs": vs})))
        } else if let Some(best) = bots.first() {
            // the one who died first most often takes the blame from the night's best: only when
            // it really happened (the quick model counts no first deaths: 0 is no story) and
            // clearly more than anyone else
            let others: Vec<&&Line> = bots.iter().filter(|b| b.id != best.id).collect();
            let blamed = others.iter().max_by_key(|b| (b.od, b.d)).copied().copied();
            let next_od = blamed.map(|b| others.iter().filter(|x| x.id != b.id).map(|x| x.od).max().unwrap_or(0));
            match (blamed, next_od) {
                (Some(b), Some(n)) if b.od >= 2 && b.od > n => {
                    let g = c.player(&b.id).map(|p| super::people::gender(p).to_string()).unwrap_or_default();
                    Some(("afterLoss", best.id.clone(), json!({"blamed": b.name, "blamedId": b.id, "od": b.od, "us": us, "them": them, "g": g})))
                }
                _ => None,
            }
        } else {
            None
        };
        let theirs = o.teams[1].iter().find(|l| !l.id.is_empty()).cloned();
        let taunt_turn = asked_lately(c, "afterWin", &nid, 2) || asked_lately(c, "afterLoss", &nid, 2) || result_q.is_none();
        match (result_q, &theirs) {
            // (the taunt after a loss and the salt after a win are one turn: rival_word, U-021)
            (_, Some(t)) if taunt_turn && !asked_lately(c, "rivalTaunt", &nid, 2) && !asked_lately(c, "rivalSalty", &nid, 2) => {
                let k = if won { "lost" } else { "won" };
                ask(c, "rivalTaunt", &t.id, "#find-a-scrim", json!({"us": us, "them": them, "result": k, "k": t.k}), &nid);
            }
            (Some((id, who, a)), _) => ask(c, id, &who, "#clan", a, &nid),
            _ => {}
        }
        // their best remembers the night either way
        if let Some(t) = theirs {
            remember(c, &t.id, if won { "memories.lostTo" } else { "memories.beat" }, json!({"us": us, "them": them}), if won { -1 } else { 1 }, &nid);
        }
    }
}

/// A night someone of yours would say sorry for: more deaths than kills, and at least four deaths
fn bad_night(l: &Line) -> bool {
    l.d > l.k && l.d >= 4
}

/// The Locker room's questions a night at most: the clan's (story.rs), the deck's (deck.rs) and
/// the Career additions' (more.rs) together, so a night ends with a word or two, not a queue
pub const ASKS_PER_NIGHT: usize = 2;

/// How many more questions tonight may bring (`ASKS_PER_NIGHT` less those asked after it so far;
/// tonight's are the newest): the deck asks only into it
pub fn room(c: &Career, night: &str) -> usize {
    ASKS_PER_NIGHT.saturating_sub(c.events.iter().rev().take_while(|e| e.night == night).count())
}

/// Tonight's questions down to `ASKS_PER_NIGHT`, the least pressing let go (finish_night calls it
/// last): the Career additions' (more.rs: an offer, a claim, someone away; each waits on its
/// answer) are never let go, then the once-a-season calls and the deck's urgent ones, and the
/// small talk of the night (the star, the blame, a taunt, the deck's flavor) goes first, newest
/// first. A question let go takes its lines with it, as if it was never asked.
pub fn trim_asks(c: &mut Career, night: &str) {
    let tonight: Vec<usize> = (0..c.events.len()).rev().take_while(|&i| c.events[i].night == night).collect();
    let open: Vec<usize> = tonight.iter().copied().filter(|&i| c.events[i].answer.is_none()).collect();
    if open.len() <= ASKS_PER_NIGHT {
        return;
    }
    let rank = |e: &Event| -> u8 {
        if super::more::ours(&e.id) {
            3
        } else if matches!(e.id.as_str(), "move" | "poach") || super::deck::urgent(&e.id) {
            2
        } else {
            1
        }
    };
    // (the least pressing, newest first: `open` is newest first)
    let mut order = open.clone();
    order.sort_by_key(|&i| rank(&c.events[i]));
    let mut gone: Vec<usize> = order.into_iter().filter(|&i| rank(&c.events[i]) < 3).take(open.len() - ASKS_PER_NIGHT).collect();
    gone.sort_unstable_by(|a, b| b.cmp(a));
    for i in gone {
        let e = c.events.remove(i);
        let says = format!("{}.say.", ekey(&e.id));
        c.messages.retain(|m| !(m.night == night && m.who == e.who && m.key.starts_with(&says)));
    }
}

/// The questions of the last `nights` nights before tonight that had any (newest first)
fn lately<'a>(c: &'a Career, night: &str, nights: usize) -> Vec<&'a Event> {
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for e in c.events.iter().rev().skip_while(|e| e.night == night) {
        if !seen.contains(&e.night.as_str()) {
            if seen.len() == nights {
                break;
            }
            seen.push(&e.night);
        }
        out.push(e);
    }
    out
}

/// Whether that question was asked after one of the last `nights` nights
fn asked_lately(c: &Career, id: &str, night: &str, nights: usize) -> bool {
    lately(c, night, nights).iter().any(|e| e.id == id)
}

/// Whether someone asked something after one of the last two nights (a face that just spoke
/// waits a night or two)
fn spoke_lately(c: &Career, who: &str, night: &str) -> bool {
    lately(c, night, 2).iter().any(|e| e.who == who)
}

/// Who tells a win's story ("my kid watched the last round"): the pre-made clan's dad (Mara)
/// when he played, else one of yours who played tonight old enough to have a kid, the best of
/// them first; never the one who told it last, and nobody when it was told after the last four
/// nights, two weeks (a story told every win is no story)
fn win_teller(c: &Career, bots: &[&Line], night: &str) -> Option<String> {
    if asked_lately(c, "afterWin", night, 4) {
        return None;
    }
    let last = c.events.iter().rev().find(|e| e.id == "afterWin").map(|e| e.who.clone());
    let fits = |id: &str| Some(id) != last.as_deref() && !spoke_lately(c, id, night);
    if bots.iter().any(|b| b.id == "celery") && c.player("celery").is_some_and(|p| p.clan == c.clan.id) && fits("celery") {
        return Some("celery".into());
    }
    bots.iter().filter(|b| c.player(&b.id).is_some_and(|p| p.age >= 21)).map(|b| b.id.clone()).find(|id| fits(id))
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

/// When an event was last asked (its week), from the save (the first slice's once-a-season ones)
fn last_asked(c: &Career, id: &str) -> Option<u32> {
    c.extra.get("asked").and_then(|a| a.get(id)).and_then(|v| v.as_u64()).map(|v| v as u32)
}

/// The deck (plan 2.4; deck.rs, deck.json): after a match, cup, LAN or scrim night, the questions
/// whose conditions are true in the clan now (form, morale, the bench, the fund, the era, what
/// happened tonight), none asked again within its gap; then a little chatter. Called after
/// people.rs has moved form and morale.
pub fn deck(c: &mut Career, night: &Night, o: &Outcome) {
    super::deck::run(c, night, o);
}

/// Answers an event: the reply, the feelings, the memories and anything it changes
pub fn answer(c: &mut Career, index: usize, choice: usize) -> Result<(), String> {
    let e = c.events.get(index).cloned().ok_or_else(|| crate::i18n::Msg::new("career.noSuchEvent", "That message isn't there anymore.").en())?;
    if e.answer.is_some() {
        return Err(crate::i18n::Msg::new("career.alreadyAnswered", "You already answered that.").en());
    }
    let ch = choices(&e.id).get(choice).ok_or_else(|| crate::i18n::Msg::new("career.noSuchChoice", "That isn't one of the answers.").en())?;
    // (money the clan doesn't have isn't spent: the page greys it out, deck.rs view)
    if !super::deck::affordable(c, ch) {
        return Err(crate::i18n::Msg::new("career.fundShort", "The clan fund doesn't have that much.").en());
    }
    let nid = e.night.clone();
    c.events[index].answer = Some(choice);
    // your answer and theirs, in the channel or the private message
    let k = ekey(&e.id);
    let mk = super::deck::memory_key(&e.id).unwrap_or_else(|| if super::more::ours(&e.id) { format!("more.memories.{}", e.id) } else { format!("memories.{}", e.id) });
    say(c, &e.chan, "you", &format!("{k}.choices.{choice}.label"), Value::Object(e.args.clone()), &nid);
    say(c, &e.chan, &e.who, &format!("{k}.choices.{choice}.reply"), Value::Object(e.args.clone()), &nid);
    nudge(c, &e.who, ch.feel, ch.morale);
    remember(c, &e.who, &format!("{mk}.{choice}"), Value::Object(e.args.clone()), ch.weight, &nid);
    if let Some((role, feel, weight)) = ch.other {
        // someone else in it: a named player, or one the event's values point at
        let other = match role {
            "star" => e.args.get("starId").and_then(|v| v.as_str()).map(String::from),
            "blamed" => e.args.get("blamedId").and_then(|v| v.as_str()).map(String::from),
            // (the deck's: the one an event is about, or a part of the clan: deck.rs)
            "with" => e.args.get("withId").and_then(|v| v.as_str()).map(String::from),
            "lead" => Some(voice(c, "celery", "lead")),
            "vet" => Some(voice(c, "ethan", "vet")),
            "joker" => Some(voice(c, "nap", "joker")),
            id => Some(id.to_string()),
        };
        if let Some(o) = other.filter(|o| *o != e.who) {
            nudge(c, &o, feel, if feel < 0 { -1 } else { 0 });
            remember(c, &o, &format!("{mk}.other{choice}"), Value::Object(e.args.clone()), weight, &nid);
        }
    }
    c.fund += ch.fund;
    if ch.start && !c.player(&e.who).is_some_and(super::accuse::banned) {
        // the asker starts; the starter in the coldest form sits (not a banned asker: accuse.rs)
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
        let bench: Vec<String> = c.players.iter().filter(|p| p.clan == c.clan.id && p.bench && !super::accuse::banned(p)).map(|p| p.id.clone()).collect();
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
    // (the deck's: the whole clan's morale, the rivalry, the reputation)
    super::deck::answered(c, &e, ch);
    // (a promise, a plan, an ask, an argument...: the bots remember it in the game, lockermem.rs)
    super::lockermem::from_choice(c, &e, choice);
    Ok(())
}

/// Events still waiting for an answer
pub fn waiting(c: &Career) -> usize {
    c.events.iter().filter(|e| e.answer.is_none()).count()
}

/// The questions still waiting that hold the next night (their index in `c.events`): the story's
/// own. The Locker room deck's (deck.rs) and the Career additions' (more.rs) take their default
/// when the next night starts, so they never hold one.
pub fn holding(c: &Career) -> Vec<usize> {
    c.events.iter().enumerate().filter(|(_, e)| e.answer.is_none() && super::deck::get(&e.id).is_none() && !super::more::ours(&e.id)).map(|(i, _)| i).collect()
}

/// The opening lines that name clans or a player (irc.start.N: {{scrim}}, {{match}}, {{late}}, {{name}})
const OPENING_NAMED: [usize; 3] = [1, 8, 12];

/// The names the opening lines say, from the save: the scrim and match opponents (chat lowercase),
/// and Sable (nap), who's always late. Neither night known: the pre-made scrim partner and rival.
fn opening_names(c: &Career, scrim: Option<String>, first_match: Option<String>) -> Value {
    let or = |n: Option<String>, id: &str| n.or_else(|| Some(c.clan_name(id)).filter(|s| !s.is_empty())).unwrap_or_default();
    let scrim = or(scrim, super::world::SPARRING.id);
    let m = or(first_match, super::world::RIVAL.id);
    let late = c.player("nap").map(|p| p.name.clone()).unwrap_or_else(|| "nap".into());
    json!({"scrim": scrim.to_lowercase(), "match": m.to_lowercase(), "late": late.to_lowercase(), "name": late})
}

/// A save whose opening lines were written before they carried names (the topic's clans were
/// written into the words): the names it has, so the channel names its own clans (save.rs load)
pub fn mend_opening(c: &mut Career) {
    let named: Vec<String> = OPENING_NAMED.iter().map(|i| format!("irc.start.{i}")).collect();
    if !c.messages.iter().any(|m| m.chan == "#clan" && named.contains(&m.key) && m.args.is_empty()) {
        return;
    }
    // (the clans that were this week's scrim and Sunday's match when it started)
    let names = args(opening_names(c, None, None));
    for m in c.messages.iter_mut().filter(|m| m.chan == "#clan" && named.contains(&m.key) && m.args.is_empty()) {
        m.args = names.clone();
    }
}

/// The channel as the clan starts (keys irc.start.0..), before anything has happened
pub fn opening(c: &mut Career) {
    // (the topic names this week's scrim and the first match as the calendar has them, never a
    // written-in clan: winfix r65 saw "vs sauna rush ... vs night shift" against Hiisi / Rampage Gaming)
    let first = |kind: &str| c.nights.iter().find(|n| n.kind == kind).map(|n| c.clan_name(&n.vs)).filter(|s| !s.is_empty());
    let names = opening_names(c, first("scrim"), first("match"));
    for (who, i) in [("*", 0), ("*", 1), ("leek", 2), ("squishy", 3), ("leek", 4), ("squishy", 5), ("celery", 6), ("ethan", 7), ("*", 8), ("nap", 9), ("celery", 10), ("nap", 11), ("nap", 12), ("leek", 13)] {
        let a = if OPENING_NAMED.contains(&i) { names.clone() } else { json!({}) };
        say(c, "#clan", who, &format!("irc.start.{i}"), a, "");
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
                vec![line("you", "Player", 9, 7, 1, 1, 0), line("leek", "Vex", 12, 6, 4, 1, 0), line("nap", "Sable", 8, 8, 1, 2, 1), line("celery", "Mara", 5, 9, 0, 1, 0), line("squishy", "Jace", 3, 10, 0, 4, 0)],
                vec![line("kiuas", "kiuas", 10, 8, 2, 1, 0)],
            ],
            log: vec![super::super::save::Round { w: 0, side: "CT".into(), why: "elim".into(), clutch: "Sable".into(), vs: 2, ..Default::default() }],
            ..Default::default()
        }
    }

    #[test]
    fn a_scrim_brings_the_star_the_worst_and_the_week() {
        let mut c = new_career("c-s", "cstrike", 1);
        let n = c.night("scrim1").unwrap().clone();
        after_night(&mut c, &n, &outcome(7, 5));
        let ev: Vec<(&str, &str)> = c.events.iter().map(|e| (e.id.as_str(), e.who.as_str())).collect();
        // (one about the scrim and one of the season's calls: two questions, not four)
        assert_eq!(ev, [("scrimStar", "leek"), ("move", "squishy")]);
        // the next scrim (a match between): the other one turns up: the worst, with his own deaths
        // (Jace 10)... once Jace hasn't just been asked something; and the other call
        let mut n2 = n.clone();
        n2.id = "w1".into();
        n2.kind = "match".into();
        after_night(&mut c, &n2, &outcome(16, 4));
        let mut n3 = n.clone();
        n3.id = "s2".into();
        after_night(&mut c, &n3, &outcome(7, 5));
        let ev: Vec<(&str, &str)> = c.events.iter().filter(|e| e.night == "s2").map(|e| (e.id.as_str(), e.who.as_str())).collect();
        assert_eq!(ev, [("poach", "leek")], "Jace spoke two nights ago, Vex was the star last time: no small talk tonight");
        let mut n4 = n.clone();
        n4.id = "s3".into();
        after_night(&mut c, &n4, &outcome(7, 5));
        let worst = c.events.iter().find(|e| e.id == "scrimWorst").expect("the worst's turn");
        assert_eq!((worst.who.as_str(), worst.night.as_str()), ("squishy", "s3"));
        assert_eq!(worst.args["d"], 10);
        assert_eq!(worst.args["star"], "Vex");
        // everyone who played remembers the scrim with their own numbers
        let m = &c.player("celery").unwrap().memories;
        assert!(m.iter().any(|x| x.key == "memories.nightScrimWon" && x.args["d"] == 9), "{m:?}");
        assert_eq!(c.events[0].args["k"], 12);
        // the score in the channel, and Sable's 1v2 remembered by Sable
        assert!(c.messages.iter().any(|m| m.key == "irc.scrimWon" && m.args["us"] == 7 && m.args["vs"] == "Hiisi"));
        assert!(c.messages.iter().any(|m| m.key == "irc.clutched" && m.args["name"] == "Sable" && m.args["vs"] == 2));
        assert!(c.player("nap").unwrap().memories.iter().any(|m| m.key == "memories.clutched"));
        assert_eq!(waiting(&c), c.events.len());
    }

    #[test]
    fn the_match_line_names_the_clan_you_played_and_how_close_it_was() {
        // (K-04: "WE BEAT NIGHT SHIFT" after every win, "close enough to hurt" after a 2-13)
        let mut c = new_career("c-ml", "cstrike", 1);
        let mut n = c.night("scrim1").unwrap().clone();
        n.kind = "match".into();
        let line = |c: &Career, id: &str| c.messages.iter().find(|m| m.night == id && m.key.starts_with("irc.match")).map(|m| (m.key.clone(), m.args["vs"].as_str().unwrap_or("").to_string()));
        for (id, us, them, key) in [("m1", 13, 9, "irc.matchWon"), ("m2", 13, 15, "irc.matchLost"), ("m3", 2, 13, "irc.matchLostBig")] {
            n.id = id.into();
            after_night(&mut c, &n, &outcome(us, them));
            assert_eq!(line(&c, id), Some((key.to_string(), c.clan_name(&n.vs))), "{us}-{them}");
        }
    }

    #[test]
    fn answers_change_feelings_memories_money_and_the_lineup() {
        let mut c = new_career("c-a", "cstrike", 1);
        let n = c.night("scrim1").unwrap().clone();
        after_night(&mut c, &n, &outcome(5, 7));
        // (the season's other call and the worst, as later scrims ask them)
        ask(&mut c, "poach", "leek", "leek", json!({"vs": "Night Shift"}), "scrim1");
        ask(&mut c, "scrimWorst", "squishy", "squishy", json!({"k": 3, "d": 10, "star": "Vex", "starId": "leek"}), "scrim1");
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
        assert_eq!((e.who.as_str(), e.args["blamed"].as_str(), e.args["od"].as_u64()), ("leek", Some("Jace"), Some(4)));
        // one question a match: the rival's taunt waits for the next one; he remembers tonight anyway
        assert!(!c.events.iter().any(|e| e.id == "rivalTaunt"));
        assert_eq!(c.player("lawnchair").unwrap().memories[0].key, "memories.beat");
        let mut n2 = n.clone();
        n2.id = "w2".into();
        after_night(&mut c, &n2, &o);
        let t = c.events.iter().find(|e| e.id == "rivalTaunt").unwrap();
        assert_eq!((t.who.as_str(), t.chan.as_str(), t.args["result"].as_str(), t.night.as_str()), ("lawnchair", "#find-a-scrim", Some("won"), "w2"));
        // the quick model counts no first deaths: nobody "died first 0 times"; the taunt instead
        let mut c = new_career("c-q", "cstrike", 1);
        let mut q = o.clone();
        for l in q.teams[0].iter_mut() {
            l.od = 0;
        }
        after_night(&mut c, &n, &q);
        assert!(!c.events.iter().any(|e| e.id == "afterLoss"));
        assert!(c.events.iter().any(|e| e.id == "rivalTaunt"));
        // one first death more than the next isn't a story either
        let mut c = new_career("c-q2", "cstrike", 1);
        let mut q = o.clone();
        for l in q.teams[0].iter_mut() {
            l.od = if l.id == "squishy" { 2 } else if l.id == "nap" { 2 } else { 0 };
        }
        after_night(&mut c, &n, &q);
        assert!(!c.events.iter().any(|e| e.id == "afterLoss"));
        // a win asks something else: Mara's kid, once in a while, never by the same one twice running
        let mut c = new_career("c-w", "cstrike", 1);
        after_night(&mut c, &n, &outcome(16, 9));
        assert!(c.events.iter().any(|e| e.id == "afterWin" && e.who == "celery"));
        for (k, id) in ["s2", "w2", "s3", "w3", "s4", "w4"].iter().enumerate() {
            let mut nn = n.clone();
            nn.id = id.to_string();
            nn.kind = if k % 2 == 0 { "scrim".into() } else { "match".into() };
            after_night(&mut c, &nn, &outcome(16, 9));
        }
        let tellers: Vec<(&str, &str)> = c.events.iter().filter(|e| e.id == "afterWin").map(|e| (e.who.as_str(), e.night.as_str())).collect();
        assert!(tellers.len() >= 2 && tellers[1].0 != "celery", "{tellers:?}");
        assert!(!tellers.iter().any(|t| t.1 == "w2"), "not two wins running: {tellers:?}");
    }

    /// careerflow3: "b4ndaid had the roughest scrim of the clan (10 kills, 7 deaths)" after a 10-2 win:
    /// the worst's question only for a night that really was bad
    #[test]
    fn the_worst_is_asked_only_after_a_really_bad_scrim() {
        let n = new_career("c-bad0", "cstrike", 1).night("scrim1").unwrap().clone();
        let scrim = |id: &str, lines: Vec<Line>| {
            let mut c = new_career(id, "cstrike", 1);
            // (the star was asked last scrim: the worst's turn tonight)
            ask(&mut c, "scrimStar", "nap", "#clan", json!({"k": 20, "d": 3, "vs": "x"}), "s0");
            c.events[0].answer = Some(0);
            let o = Outcome { score: [10, 2], rounds: 12, map: "de_dust2".into(), teams: [lines, vec![line("kiuas", "kiuas", 4, 10, 0, 0, 0)]], ..Default::default() };
            after_night(&mut c, &n, &o);
            c.events.iter().filter(|e| e.night == "scrim1").map(|e| e.id.clone()).collect::<Vec<_>>()
        };
        // a 10-2 win: everyone's line is good, the lowest went 10-7: no "sorry about tonight"
        let good = vec![line("leek", "Vex", 22, 4, 4, 0, 0), line("celery", "Mara", 14, 6, 1, 0, 0), line("squishy", "Jace", 10, 7, 0, 1, 0)];
        let asked = scrim("c-bad1", good);
        assert!(!asked.contains(&"scrimWorst".to_string()), "{asked:?}");
        // even, a 5-5 night: not a bad one either
        let even = vec![line("leek", "Vex", 22, 4, 4, 0, 0), line("squishy", "Jace", 5, 5, 0, 1, 0)];
        assert!(!scrim("c-bad2", even).contains(&"scrimWorst".to_string()));
        // 3-10: that one says sorry
        let bad = vec![line("leek", "Vex", 22, 4, 4, 0, 0), line("squishy", "Jace", 3, 10, 0, 4, 0)];
        assert!(scrim("c-bad3", bad).contains(&"scrimWorst".to_string()));
    }

    /// A night's questions past the cap: the small talk goes, with its lines; an offer stays
    #[test]
    fn a_nights_questions_are_trimmed_to_the_cap_small_talk_first() {
        let mut c = new_career("c-trim", "cstrike", 1);
        c.events.clear();
        ask(&mut c, "scrimStar", "leek", "#clan", json!({"k": 20, "d": 3, "vs": "x"}), "w1");
        ask(&mut c, "rivalTaunt", "lawnchair", "#find-a-scrim", json!({"us": 1, "them": 2, "result": "won", "k": 3}), "w1");
        ask(&mut c, "sponsorOffer", "ethan", "#clan", json!({"pays": 5}), "w1");
        assert_eq!(room(&c, "w1"), 0);
        trim_asks(&mut c, "w1");
        let ids: Vec<&str> = c.events.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ["scrimStar", "sponsorOffer"], "the newest small talk goes first");
        assert!(!c.messages.iter().any(|m| m.key.starts_with("events.rivalTaunt.say.")), "its lines with it");
        assert!(c.messages.iter().any(|m| m.key.starts_with("events.scrimStar.say.")));
    }

    #[test]
    fn every_event_has_its_words_and_as_many_choices_as_the_page_shows() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/src");
        let words: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("locales/en/career.json")).unwrap()).unwrap();
        let page = std::fs::read_to_string(dir.join("views/career/types.ts")).unwrap();
        for id in ["scrimStar", "scrimWorst", "move", "poach", "afterWin", "afterLoss", "rivalTaunt", "rivalSalty", "bench", "late", "cheat", "dues", "kid", "strat", "music", "tired"] {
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

    /// winfix r65b: Mara said "Sable 1v1. i stood up. my chair is gone" and then the same line about herself. One
    /// cheer a night for the biggest clutch, never by the one who made it; every clutcher still remembers theirs
    #[test]
    fn one_clutch_cheer_a_night_never_about_the_speaker() {
        let mut c = new_career("c-clutch", "cstrike", 1);
        let n = c.nights[0].clone();
        let mut o = outcome(7, 5);
        o.teams[0] = vec![line("you", "Player", 9, 7, 1, 1, 0), line("leek", "Vex", 12, 6, 4, 1, 0), line("nap", "Sable", 8, 8, 1, 2, 1), line("celery", "Mara", 5, 9, 0, 1, 1), line("squishy", "Jace", 3, 10, 0, 4, 0)];
        o.log = vec![
            super::super::save::Round { w: 0, side: "CT".into(), why: "elim".into(), clutch: "Sable".into(), vs: 1, ..Default::default() },
            super::super::save::Round { w: 0, side: "CT".into(), why: "elim".into(), clutch: "Mara".into(), vs: 2, ..Default::default() },
        ];
        after_night(&mut c, &n, &o);
        let cheers: Vec<&Message> = c.messages.iter().filter(|m| m.key == "irc.clutched").collect();
        assert_eq!(cheers.len(), 1, "{cheers:?}");
        assert_eq!(cheers[0].args["name"], "Mara", "the biggest clutch: her 1v2");
        assert_ne!(cheers[0].who, "celery", "not said by Mara about herself");
        for id in ["nap", "celery"] {
            assert!(c.player(id).unwrap().memories.iter().any(|m| m.key == "memories.clutched"), "{id} remembers");
        }
    }

    /// #clan's words as the page shows them: the key's English text with its args filled in
    fn shown(words: &Value, m: &Message) -> String {
        let mut v = words;
        for part in m.key.split('.') {
            v = &v[part];
        }
        let mut s = v.as_str().unwrap_or_else(|| panic!("no words for {}", m.key)).to_string();
        for (k, a) in &m.args {
            s = s.replace(&format!("{{{{{k}}}}}"), a.as_str().unwrap_or_default());
        }
        // (the page puts in the channel's own name, LockerTab.tsx)
        s.replace("{{chan}}", "ascension")
    }

    /// winfix r65: the topic said "scrim this week vs sauna rush. match sunday vs night shift"
    /// against Hiisi and Rampage Gaming. It names the calendar's clans now, and an old save's
    /// opening is mended with its own names when it loads.
    #[test]
    fn the_opening_topic_names_the_clans_on_the_calendar() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/src");
        let words: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("locales/en/career.json")).unwrap()).unwrap();
        let mut c = new_career("c-topic", "cstrike", 1);
        let scrim = c.nights.iter().find(|n| n.kind == "scrim").map(|n| c.clan_name(&n.vs)).unwrap();
        let first = c.nights.iter().find(|n| n.kind == "match").map(|n| c.clan_name(&n.vs)).unwrap();
        assert_eq!(scrim, "Hiisi");
        assert!(!first.is_empty());
        let late = c.player("nap").unwrap().name.clone();
        let opening: Vec<String> = c.messages.iter().filter(|m| m.chan == "#clan" && m.key.starts_with("irc.start.")).map(|m| shown(&words, m)).collect();
        assert_eq!(opening.len(), 14);
        let text = opening.join("\n");
        assert!(!text.contains("{{"), "every name filled: {text}");
        assert!(opening[1].contains(&format!("vs {}.", scrim.to_lowercase())) && opening[1].contains(&format!("vs {}.", first.to_lowercase())), "{}", opening[1]);
        assert!(opening[1].contains(&format!("({})", late.to_lowercase())), "{}", opening[1]);
        assert_eq!(opening[8], format!("{late} has joined"));
        assert!(opening[12].ends_with(&first.to_lowercase()), "{}", opening[12]);
        for old in ["sauna rush", "night shift", "basement heroes", "nap)"] {
            assert!(!text.to_lowercase().contains(old), "{old} in: {text}");
        }
        // (a save from before: its opening lines have no names; loading fills in its own clans)
        for m in c.messages.iter_mut().filter(|m| m.key.starts_with("irc.start.")) {
            m.args.clear();
        }
        mend_opening(&mut c);
        let mended: Vec<String> = c.messages.iter().filter(|m| m.chan == "#clan" && m.key.starts_with("irc.start.")).map(|m| shown(&words, m)).collect();
        assert!(!mended.join("\n").contains("{{"), "{mended:?}");
        assert!(mended[1].contains("vs hiisi.") && mended[1].contains("vs rampage gaming."), "{}", mended[1]);
        // (an old save's clans keep their own names)
        if let Some(o) = c.others.iter_mut().find(|o| o.id == "sr") {
            o.name = "Sauna Rush".into();
        }
        for m in c.messages.iter_mut().filter(|m| m.key.starts_with("irc.start.")) {
            m.args.clear();
        }
        mend_opening(&mut c);
        assert!(shown(&words, c.messages.iter().find(|m| m.key == "irc.start.1").unwrap()).contains("vs sauna rush."));
    }

    /// No Career words name a clan, league or LAN from before 2.0's names (an old save's LAN name
    /// comes from terms.worldLanOld via {{worldLan}}; its clans from the save)
    #[test]
    fn careers_words_name_no_clan_from_before_the_rename() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/src");
        let mut words: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("locales/en/career.json")).unwrap()).unwrap();
        words["terms"].as_object_mut().unwrap().remove("worldLanOld");
        let text = words.to_string().to_lowercase();
        for old in ["basement heroes", "night shift", "sauna rush", "dial-up heroes", "no scope needed", "56k warriors", "last bullet", "ctrl alt defeat", "pixel reapers", "dial tone", "world finals"] {
            assert!(!text.contains(old), "career.json still says \"{old}\"");
        }
    }

    // (the deck's own tests: deck_tests.rs)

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
