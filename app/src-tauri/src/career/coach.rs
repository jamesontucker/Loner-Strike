//! The coach, v1 (CAREER-PLAN.md 2.7): three notes after a night, only from what happened in
//! it (the plugin's kills, with where the two stood and when in the round, and each round's
//! winner, side and buys): one "keep doing this", one "this cost you", one "try this next
//! time". Each note names its rounds; a recorded night (a skipped one: the hidden server records
//! it) also gets a moment to watch in Replay. The words live in the panel's "career" namespace
//! (coach.*): the save keeps keys and values.

use super::save::{Kill, Note, Outcome, Round};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

/// A place's name for a point on the map ("" when there's none)
pub type Places<'a> = &'a dyn Fn([i32; 3]) -> String;

/// "BombsiteA" -> "Bombsite A", "CTSpawn" -> "CT Spawn", "LongA" -> "Long A"
pub fn place_words(name: &str) -> String {
    let c: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (i, &ch) in c.iter().enumerate() {
        let prev = i.checked_sub(1).map(|j| c[j]);
        let next = c.get(i + 1).copied();
        let split = match prev {
            Some(p) if ch.is_uppercase() && p.is_lowercase() => true,
            Some(p) if ch.is_uppercase() && p.is_uppercase() && next.is_some_and(|n| n.is_lowercase()) => true,
            Some(p) if ch.is_ascii_digit() && p.is_alphabetic() => true,
            _ => false,
        };
        if split && !out.ends_with(' ') {
            out.push(' ');
        }
        out.push(if ch == '_' { ' ' } else { ch });
    }
    out.trim().to_string()
}

/// "0:55": seconds into a round, the way people say it
pub fn clock(secs: f32) -> String {
    let s = secs.max(0.0).round() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

fn args(v: Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}

/// Your side in a round (from who won it, on which side)
fn our_side(r: &Round) -> Option<&'static str> {
    match (r.w, r.side.as_str()) {
        (0, "T") | (1, "CT") => Some("T"),
        (0, "CT") | (1, "T") => Some("CT"),
        _ => None,
    }
}

/// Where each round starts: (the recording it's in, its game time there), when it was recorded. A
/// night that stopped and went on has its rounds in more than one recording (N-03).
pub type RoundStarts<'a> = Option<&'a [Option<(String, f32)>]>;

/// One recording's rounds: every round in it at its start
pub fn one_recording(name: &str, starts: &[f32]) -> Vec<Option<(String, f32)>> {
    starts.iter().map(|s| Some((name.to_string(), *s))).collect()
}

fn replay_at(rec: RoundStarts, round: u32, t: f32) -> Option<(String, f32)> {
    rec?.get(round as usize)?.as_ref().map(|(id, s)| (id.clone(), (s + t - 3.0).max(0.0)))
}

/// Why a round went the way it did (CAREER-PLAN.md 4: "why did we lose round 14?"): only what
/// happened, in order of weight: the opening duel and whether it was traded, being a player down
/// early, the buys, the plans each side ran and how yours went (meetings missed, grenades), how it
/// ended, a clutch, and whether you went where your caller sent you. Each reason: {key, args}
/// for the page, and a plain English line for AI Conversation's coach to phrase (never shown).
pub fn why(o: &Outcome, round: usize, ours: &[String]) -> Vec<(String, Value, String)> {
    let mine = |id: &str| ours.iter().any(|x| x == id);
    let mut out: Vec<(String, Value, String)> = Vec::new();
    let Some(r) = o.log.get(round) else { return out };
    let won = r.w == 0;
    let side = our_side(r).unwrap_or("T");
    let name = |id: &str| -> String { o.teams.iter().flatten().find(|l| l.id == id || l.name == id).map(|l| if l.id == "you" { "you".to_string() } else { l.name.clone() }).unwrap_or_else(|| id.to_string()) };
    let mut ks: Vec<&Kill> = o.kills.iter().filter(|k| k.round as usize == round).collect();
    ks.sort_by(|a, b| a.t.total_cmp(&b.t));
    // the opening duel, and the trade
    if let Some(first) = ks.first() {
        let ours_opened = mine(&first.by);
        let traded = ks.iter().skip(1).any(|k| k.t - first.t <= 3.0 && k.of == first.by);
        let a = json!({"by": name(&first.by), "of": name(&first.of), "t": (first.t * 10.0).round() / 10.0, "traded": traded});
        let key = match (ours_opened, traded) {
            (true, false) => "why.openedWon",
            (true, true) => "why.openedTraded",
            (false, true) => "why.openedLostTraded",
            (false, false) => "why.openedLost",
        };
        let en = format!("{} killed {} first at {:.0} seconds{}", name(&first.by), name(&first.of), first.t, if traded { ", and was traded" } else { ", not traded" });
        out.push((key.into(), a, en));
        // a man down early: deaths of ours before their second death, in the first 30 s
        let (mut us_dead, mut them_dead) = (0, 0);
        for k in ks.iter().filter(|k| k.t <= 30.0) {
            if mine(&k.of) {
                us_dead += 1;
            } else {
                them_dead += 1;
            }
        }
        if us_dead >= them_dead + 2 {
            out.push(("why.downEarly".into(), json!({"us": us_dead, "them": them_dead}), format!("by 30 seconds we had lost {us_dead} players to their {them_dead}")));
        }
    }
    // the buys: [T, CT], 0 full, 1 save, 2 force
    let (ours_buy, theirs_buy) = if side == "T" { (r.buy[0], r.buy[1]) } else { (r.buy[1], r.buy[0]) };
    if ours_buy != theirs_buy {
        let word = |b: u8| ["full", "save", "force"][b.min(2) as usize];
        out.push(("why.buys".into(), json!({"ours": word(ours_buy), "theirs": word(theirs_buy)}), format!("we were on a {} buy, they were on a {} buy", word(ours_buy), word(theirs_buy))));
    }
    // the plans and how ours went
    let (ours_plan, theirs_plan) = if side == "T" { (r.plans.first(), r.plans.get(1)) } else { (r.plans.get(1), r.plans.first()) };
    if let Some(p) = ours_plan.filter(|p| !p.is_empty()) {
        let missed = r.rec.get(1).copied().unwrap_or(0);
        let bad = r.rec.get(3).copied().unwrap_or(0);
        let a = json!({"plan": p, "theirs": theirs_plan.cloned().unwrap_or_default(), "missed": missed, "bad": bad});
        // (no practice record that round, as in a Play game: only the plans, never "0 missed")
        let key = match (r.rec.is_empty(), theirs_plan.is_some_and(|x| !x.is_empty())) {
            (false, _) => "why.plans",
            (true, true) => "why.plansPicked",
            (true, false) => "why.planOurs",
        };
        out.push((key.into(), a, format!("we ran {p} against their {}{}{}", theirs_plan.map(String::as_str).filter(|x| !x.is_empty()).unwrap_or("default"), if missed > 0 { format!(", missed {missed} meetup(s)") } else { String::new() }, if bad > 0 { format!(", {bad} grenade(s) went wrong") } else { String::new() })));
    }
    // a clutch
    if !r.clutch.is_empty() {
        let theirs = !mine(&r.clutch);
        out.push((if theirs { "why.clutchTheirs" } else { "why.clutchOurs" }.into(), json!({"who": name(&r.clutch), "vs": r.vs}), format!("{} won a 1v{} clutch", name(&r.clutch), r.vs)));
    }
    // how it ended
    out.push(("why.ended".into(), json!({"why": r.why, "won": won}), format!("the round ended by {}", if r.why.is_empty() || r.why == "elim" { "elimination" } else { &r.why })));
    // where the caller sent you
    if let Some((went, at)) = &r.you {
        if *went == 0 {
            out.push(("why.notThere".into(), json!({"place": place_words(at)}), format!("you were not where the caller sent you ({})", place_words(at))));
        }
    }
    out
}

/// Who the coach talks to. Career: the clan's manager or captain, about the clan. Play
/// (playcoach.rs): one player on a pub team of random bots, so the team is "your team", the
/// notes take the coach.play.* keys, and "keep doing this" is about the person (playcoach.rs
/// writes it; a bot is never praised as advice)
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Voice {
    Career,
    Play,
}

/// A note's key in this voice: Play's own words (coach.play.*) where Career's speak to a clan
fn voiced(v: Voice, key: &str) -> String {
    match v {
        Voice::Career => key.to_string(),
        Voice::Play => key.replacen("coach.", "coach.play.", 1),
    }
}

/// The other side's name in Play ("CTs" when your team was on T most rounds)
fn them_word(o: &Outcome) -> &'static str {
    let t = o.log.iter().filter(|r| our_side(r) == Some("T")).count();
    if t * 2 >= o.log.len() { "CTs" } else { "Ts" }
}

/// The notes for a night. `ours`: your clan's players' ids ("you" among them when you played).
pub fn notes(o: &Outcome, ours: &[String], places: Places, rec: RoundStarts) -> Vec<Note> {
    notes_in(o, ours, places, rec, Voice::Career)
}

/// Half-time (CAREER-PLAN.md 2.10, the overlay's "their banana push comes at 0:55"): the same
/// reading of the night, on the half that was just played (`half`: its rounds), for the overlay,
/// the phone page and the match page
pub fn half_notes(o: &Outcome, half: usize, ours: &[String], places: Places, rec: RoundStarts) -> Vec<Note> {
    let mut first = o.clone();
    first.log.truncate(half);
    first.kills.retain(|k| (k.round as usize) < half);
    first.rounds = first.log.len() as u32;
    let mine = |id: &str| ours.iter().any(|x| x == id);
    let all = candidates(&first, &mine, places, rec);
    let mut out = pick(&first, &all, Voice::Career, true);
    // (a "try" about the side you just left can't be used in the next half: sides swap. It's
    // kept, under "when you're <side> again", only when nothing for the coming half was found)
    let left = first.log.iter().rev().find_map(our_side);
    for n in out.iter_mut().filter(|n| n.kind == "try") {
        if let (Some(side), true) = (left, SIDE_BOUND.contains(&topic_of(&all, &n.key))) {
            n.kind = "later".into();
            n.args.insert("again".into(), json!(side));
        }
    }
    out
}

/// The "try" topics about one side of the map: their T side's sites and timings, your plans on
/// the side you played (at half-time they wait for that side to come back)
const SIDE_BOUND: &[&str] = &["sites", "plans"];

fn topic_of(all: &[Cand], key: &str) -> &'static str {
    all.iter().find(|c| c.note.key == key).map(|c| c.topic).unwrap_or("")
}

/// The notes in a voice: Career's three, or Play's "this cost your team" and "try next time"
pub fn notes_in(o: &Outcome, ours: &[String], places: Places, rec: RoundStarts, v: Voice) -> Vec<Note> {
    let mine = |id: &str| ours.iter().any(|x| x == id);
    let all = candidates(o, &mine, places, rec);
    pick(o, &all, v, false)
}

/// The notes picked from what the night could say. `half`: half-time, where a "try" for the
/// coming half (any side) beats a heavier one about the side being left
fn pick(o: &Outcome, all: &[Cand], v: Voice, half: bool) -> Vec<Note> {
    // (the heaviest of a kind on something not said yet; a "try" never repeats what was said: no
    // try note is better than the same point twice)
    let best = |kind: &str, not: &[&str]| -> Option<&Cand> {
        let of_kind = all.iter().filter(|c| c.note.kind == kind);
        let heaviest = |a: &&Cand, b: &&Cand| (half && kind == "try" && !SIDE_BOUND.contains(&a.topic)).cmp(&(half && kind == "try" && !SIDE_BOUND.contains(&b.topic))).then(a.weight.total_cmp(&b.weight));
        let fresh = of_kind.clone().filter(|c| !not.contains(&c.topic)).max_by(heaviest);
        if kind == "try" {
            return fresh;
        }
        fresh.or_else(|| of_kind.max_by(|a, b| a.weight.total_cmp(&b.weight)))
    };
    let mut out = Vec::new();
    let mut topics: Vec<&str> = Vec::new();
    if v == Voice::Career {
        if let Some(k) = best("keep", &[]) {
            topics.push(k.topic);
            out.push(k.note.clone());
        }
    }
    for kind in ["cost", "try"] {
        if let Some(c) = best(kind, &topics) {
            topics.push(c.topic);
            out.push(match v {
                Voice::Career => c.note.clone(),
                Voice::Play => {
                    let mut n = c.note.clone();
                    n.key = voiced(v, &n.key);
                    n.args.insert("them".into(), json!(them_word(o)));
                    n
                }
            });
        }
    }
    out
}

/// A note the night could give, what it's about and how much it weighs (about one per round it
/// explains: the coach says the heaviest of each kind)
struct Cand {
    note: Note,
    topic: &'static str,
    weight: f32,
}

fn cand(kind: &str, topic: &'static str, weight: f32, key: &str, a: Value, rounds: Vec<u32>, replay: Option<(String, f32)>, at: Option<[i32; 3]>, plain: String) -> Cand {
    Cand { note: Note { kind: kind.into(), key: key.into(), args: args(a), rounds, replay, at, plain, said: None, said_lang: String::new() }, topic, weight }
}

/// The middle of some points (a pin on the coach's map)
fn middle(ps: &[[i32; 3]]) -> Option<[i32; 3]> {
    if ps.is_empty() {
        return None;
    }
    let n = ps.len() as i64;
    let s = ps.iter().fold([0i64; 3], |a, p| [a[0] + p[0] as i64, a[1] + p[1] as i64, a[2] + p[2] as i64]);
    Some([(s[0] / n) as i32, (s[1] / n) as i32, (s[2] / n) as i32])
}

/// Each round's facts the notes read: kills in order, the opening one, deaths of yours not traded,
/// whether you lost it with more players alive
struct RoundRead<'a> {
    kills: Vec<&'a Kill>,
    untraded: Vec<&'a Kill>,
    traded: u32,
    ahead_by: i32,
}

fn read_rounds<'a>(o: &'a Outcome, mine: &dyn Fn(&str) -> bool) -> Vec<RoundRead<'a>> {
    let size = |t: usize| o.teams[t].len().clamp(1, 5) as i32;
    (0..o.log.len())
        .map(|r| {
            let mut kills: Vec<&Kill> = o.kills.iter().filter(|k| k.round as usize == r).collect();
            kills.sort_by(|a, b| a.t.total_cmp(&b.t));
            let (mut us, mut them, mut ahead) = (size(0).max(5), size(1).max(5), 0);
            let (mut untraded, mut traded) = (Vec::new(), 0);
            for (i, k) in kills.iter().enumerate() {
                if mine(&k.of) {
                    us -= 1;
                    // (traded: one of yours killed the killer within 3 seconds)
                    if kills[i + 1..].iter().take_while(|x| x.t - k.t <= 3.0).any(|x| x.of == k.by && mine(&x.by)) {
                        traded += 1;
                    } else if !mine(&k.by) {
                        untraded.push(*k);
                    }
                } else {
                    them -= 1;
                }
                ahead = ahead.max(us - them);
            }
            RoundRead { kills, untraded, traded, ahead_by: ahead }
        })
        .collect()
}

/// The rounds each half starts at (the pistol rounds): the first, and where your side changes
fn pistol_rounds(o: &Outcome) -> Vec<usize> {
    let mut out = vec![0];
    let first = o.log.iter().find_map(our_side);
    if let Some(i) = o.log.iter().position(|r| our_side(r).is_some_and(|s| Some(s) != first)) {
        // (the first round on the other side: the second pistol, unless a draw hid the swap)
        out.push(i);
    }
    out.into_iter().filter(|i| *i < o.log.len()).collect()
}

/// Your buy and theirs in a round: 0 full, 1 save, 2 force
fn buys(r: &Round) -> Option<(u8, u8)> {
    match our_side(r)? {
        "T" => Some((r.buy[0], r.buy[1])),
        _ => Some((r.buy[1], r.buy[0])),
    }
}

fn word(b: u8) -> &'static str {
    ["full", "save", "force"][b.min(2) as usize]
}

fn round_list(v: &[u32]) -> String {
    v.iter().map(|r| r.to_string()).collect::<Vec<_>>().join(", ")
}

/// Everything the night could say, from what happened: openings, deaths and where, trades, the
/// money, pistol rounds, sites, plans and how they went, clutches, rounds thrown from ahead, your
/// caller's calls
fn candidates(o: &Outcome, mine: &dyn Fn(&str) -> bool, places: Places, rec: RoundStarts) -> Vec<Cand> {
    let mut out: Vec<Cand> = Vec::new();
    let reads = read_rounds(o, mine);
    let name = |id: &str| -> String { o.teams.iter().flatten().find(|l| l.id == id || (l.id.is_empty() && l.name == id)).map(|l| l.name.clone()).unwrap_or_else(|| id.to_string()) };
    let firsts = first_kills(o);
    let us = o.teams[0].iter().filter(|l| mine(&l.id));
    // ---- openings
    if let Some(l) = us.clone().filter(|l| l.ok >= 3 && l.ok > l.od).max_by_key(|l| (l.ok as i64 - l.od as i64, l.ok)) {
        let won: Vec<&(u32, &Kill)> = firsts.iter().filter(|(_, k)| k.by == l.id).collect();
        let rounds = won.iter().map(|(r, _)| r + 1).collect();
        let at = middle(&won.iter().map(|(_, k)| k.at).filter(|p| *p != [0, 0, 0]).collect::<Vec<_>>());
        out.push(cand("keep", "openings", (l.ok as f32 - l.od as f32) + l.ok as f32 * 0.2, "coach.keepOpenings", json!({"id": l.id, "name": l.name, "won": l.ok, "lost": l.od}), rounds, None, at, format!("{} won {} opening duels and lost {}", l.name, l.ok, l.od)));
    }
    let lost: Vec<&(u32, &Kill)> = firsts.iter().filter(|(_, k)| mine(&k.of)).collect();
    if lost.len() >= 3 && lost.len() * 2 > firsts.len() {
        let mut who: BTreeMap<&str, u32> = BTreeMap::new();
        for (_, k) in &lost {
            *who.entry(k.of.as_str()).or_default() += 1;
        }
        if let Some((id, n)) = who.iter().max_by_key(|(_, n)| **n).map(|(id, n)| (id.to_string(), *n)) {
            let nm = name(&id);
            out.push(cand("cost", "openings", lost.len() as f32 * 0.9, "coach.costOpenings", json!({"lost": lost.len(), "of": firsts.len(), "id": id, "name": nm, "count": n}), lost.iter().map(|(r, _)| r + 1).collect(), lost.first().and_then(|(r, k)| replay_at(rec, *r, k.t)), None, format!("we lost {} of {} opening duels, {n} of them {nm}'s", lost.len(), firsts.len())));
        }
    }
    // ---- deaths, where, and whether anyone traded them
    let deaths: Vec<&Kill> = o.kills.iter().filter(|k| mine(&k.of) && !mine(&k.by)).collect();
    let untraded: Vec<&Kill> = reads.iter().flat_map(|r| r.untraded.iter().copied()).collect();
    let traded: u32 = reads.iter().map(|r| r.traded).sum();
    let mut at: BTreeMap<String, Vec<&Kill>> = BTreeMap::new();
    for k in &deaths {
        let p = places(k.fell);
        if !p.is_empty() {
            at.entry(p).or_default().push(k);
        }
    }
    if let Some((place, ks)) = at.iter().max_by_key(|(_, v)| v.len()) {
        if ks.len() >= 3 && ks.len() * 4 >= deaths.len() {
            let mut rounds: Vec<u32> = ks.iter().map(|k| k.round + 1).collect();
            rounds.dedup();
            let alone = ks.iter().filter(|k| untraded.iter().any(|u| std::ptr::eq(*u, **k as *const Kill))).count();
            let key = if alone * 2 >= ks.len() && alone >= 2 { "coach.costPlaceAlone" } else { "coach.costPlace" };
            let pw = place_words(place);
            // (dying there alone is the trades' story: the try note then says something else)
            let topic = if key == "coach.costPlaceAlone" { "trades" } else { "deaths" };
            out.push(cand("cost", topic, ks.len() as f32, key, json!({"place": pw, "count": ks.len(), "deaths": deaths.len(), "alone": alone}), rounds, replay_at(rec, ks[0].round, ks[0].t), middle(&ks.iter().map(|k| k.fell).collect::<Vec<_>>()), format!("{} of our {} deaths were at {pw}, {alone} of them with nobody there to trade", ks.len(), deaths.len())));
        }
    }
    if untraded.len() >= 4 && untraded.len() * 2 >= deaths.len() {
        let rounds: Vec<u32> = untraded.iter().map(|k| k.round + 1).collect::<BTreeSet<_>>().into_iter().collect();
        out.push(cand("try", "trades", untraded.len() as f32 * 0.6, "coach.tryTrades", json!({"count": untraded.len(), "deaths": deaths.len()}), rounds, untraded.first().and_then(|k| replay_at(rec, k.round, k.t)), middle(&untraded.iter().map(|k| k.fell).collect::<Vec<_>>()), format!("{} of our {} deaths were never traded: nobody was close enough", untraded.len(), deaths.len())));
    }
    if deaths.len() >= 5 && traded as usize * 5 >= deaths.len() * 3 {
        out.push(cand("keep", "trades", traded as f32 * 0.8, "coach.keepTrades", json!({"count": traded, "deaths": deaths.len()}), vec![], None, None, format!("we traded {traded} of our {} deaths", deaths.len())));
    }
    // ---- rounds thrown from ahead (more of you alive, and lost)
    let thrown: Vec<u32> = reads.iter().enumerate().filter(|(i, r)| r.ahead_by >= 2 && o.log[*i].w == 1).map(|(i, _)| i as u32 + 1).collect();
    if thrown.len() >= 2 {
        out.push(cand("cost", "advantage", thrown.len() as f32 * 2.0, "coach.costAhead", json!({"count": thrown.len(), "rounds": round_list(&thrown)}), thrown.clone(), replay_at(rec, thrown[0] - 1, 0.0), None, format!("we lost {} rounds where we had two or more players more alive (rounds {})", thrown.len(), round_list(&thrown))));
    }
    // ---- the money
    let mut forced: Vec<u32> = Vec::new();
    let mut eco_won: Vec<(u32, u8)> = Vec::new();
    let mut lost_to_eco: Vec<u32> = Vec::new();
    for (i, r) in o.log.iter().enumerate() {
        let Some((ours_b, theirs_b)) = buys(r) else { continue };
        let n = i as u32 + 1;
        if ours_b == 2 && r.w == 1 {
            forced.push(n);
        }
        if ours_b != 0 && r.w == 0 && theirs_b == 0 {
            eco_won.push((n, ours_b));
        }
        if ours_b == 0 && theirs_b != 0 && r.w == 1 {
            lost_to_eco.push(n);
        }
    }
    if forced.len() >= 2 && !o.log.iter().any(|r| buys(r).is_some_and(|(b, _)| b == 2) && r.w == 0) {
        out.push(cand("try", "economy", forced.len() as f32, "coach.tryForce", json!({"count": forced.len()}), forced.clone(), None, None, format!("we forced {} times and lost every one", forced.len())));
    }
    if lost_to_eco.len() >= 2 {
        out.push(cand("cost", "economy", lost_to_eco.len() as f32 * 1.8, "coach.costEcoLoss", json!({"count": lost_to_eco.len(), "rounds": round_list(&lost_to_eco)}), lost_to_eco.clone(), None, None, format!("we lost {} rounds on a full buy against their save or force buy (rounds {})", lost_to_eco.len(), round_list(&lost_to_eco))));
    }
    if let Some((n, b)) = eco_won.first() {
        out.push(cand("keep", "economy", 1.5 * eco_won.len() as f32, "coach.keepEco", json!({"round": n, "buy": word(*b), "count": eco_won.len()}), eco_won.iter().map(|x| x.0).collect(), None, None, format!("we won round {n} on a {} buy against their full buy", word(*b))));
    }
    // ---- pistol rounds and the rounds after
    for (half, p) in pistol_rounds(o).into_iter().enumerate() {
        let stretch: Vec<&Round> = o.log[p..].iter().take(3).collect();
        if stretch.len() < 3 {
            continue;
        }
        if stretch.iter().all(|r| r.w == 1) {
            out.push(cand("cost", "pistols", 3.6, "coach.costPistol", json!({"round": p + 1, "half": half + 1}), (p as u32 + 1..=p as u32 + 3).collect(), replay_at(rec, p as u32, 0.0), None, format!("we lost the pistol round {} and the two rounds after it", p + 1)));
        } else if stretch.iter().all(|r| r.w == 0) {
            out.push(cand("keep", "pistols", 3.0, "coach.keepPistol", json!({"round": p + 1, "half": half + 1}), (p as u32 + 1..=p as u32 + 3).collect(), None, None, format!("we won the pistol round {} and the two rounds after it", p + 1)));
        }
    }
    // ---- sides: their T rounds (yours on CT): where and when their first kill came, the site they hit
    let ct_rounds: Vec<u32> = o.log.iter().enumerate().filter(|(_, r)| our_side(r) == Some("CT")).map(|(i, _)| i as u32).collect();
    let ct_firsts: Vec<(u32, &Kill)> = firsts.iter().filter(|(r, k)| ct_rounds.contains(r) && mine(&k.of) && !mine(&k.by)).map(|(r, k)| (*r, *k)).collect();
    if ct_rounds.len() >= 5 && ct_firsts.len() >= 3 {
        let mut by_place: BTreeMap<String, Vec<&(u32, &Kill)>> = BTreeMap::new();
        for f in &ct_firsts {
            let p = places(f.1.fell);
            if !p.is_empty() {
                by_place.entry(p).or_default().push(f);
            }
        }
        if let Some((place, fs)) = by_place.iter().max_by_key(|(_, v)| v.len()).filter(|(_, v)| v.len() >= 3) {
            let mut ts: Vec<f32> = fs.iter().map(|f| f.1.t).collect();
            ts.sort_by(|a, b| a.total_cmp(b));
            // the middle of them (a stray early or late one doesn't stretch the window)
            let (lo, hi) = if ts.len() >= 5 { (ts[1], ts[ts.len() - 2]) } else { (ts[0], ts[ts.len() - 1]) };
            let first = fs[0];
            let pw = place_words(place);
            out.push(cand("try", "sites", fs.len() as f32 * 1.2, "coach.tryTiming", json!({"place": pw, "from": clock(lo), "to": clock(hi), "count": fs.len(), "of": ct_rounds.len()}), fs.iter().map(|f| f.0 + 1).collect(), replay_at(rec, first.0, first.1.t), middle(&fs.iter().map(|f| f.1.fell).collect::<Vec<_>>()), format!("on their T side their first kill came at {pw} between {} and {}, in {} of {} rounds", clock(lo), clock(hi), fs.len(), ct_rounds.len())));
        }
    }
    let mut their_sites: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
    for i in &ct_rounds {
        let r = &o.log[*i as usize];
        if let Some(site) = r.plans.first().map(|p| super::scouting::site_of(p)).filter(|s| !s.is_empty()) {
            their_sites.entry(site).or_default().push(i + 1);
        }
    }
    let planned: usize = their_sites.values().map(|v| v.len()).sum();
    if let Some((site, rs)) = their_sites.iter().max_by_key(|(_, v)| v.len()).filter(|(_, v)| v.len() >= 4 && v.len() * 5 >= planned * 3) {
        let won = rs.iter().filter(|r| o.log[**r as usize - 1].w == 0).count();
        out.push(cand("try", "sites", rs.len() as f32 * (1.0 - won as f32 / rs.len() as f32).max(0.3), "coach.trySite", json!({"site": site, "count": rs.len(), "of": planned, "held": won}), rs.clone(), None, None, format!("on their T side they went {site} in {} of {planned} rounds; we held it {won} times", rs.len())));
    }
    // ---- your plans and how they went
    let mut plans: BTreeMap<String, (u32, u32, Vec<u32>)> = BTreeMap::new();
    let (mut missed, mut bad) = (0u32, 0u32);
    let mut missed_rounds: Vec<u32> = Vec::new();
    for (i, r) in o.log.iter().enumerate() {
        let side = our_side(r);
        let p = match side {
            Some("T") => r.plans.first(),
            Some(_) => r.plans.get(1),
            None => None,
        };
        if let Some(p) = p.filter(|p| !p.is_empty()) {
            let e = plans.entry(p.trim_start_matches('!').to_string()).or_default();
            e.0 += 1;
            if r.w == 0 {
                e.1 += 1;
            }
            e.2.push(i as u32 + 1);
        }
        let m = r.rec.get(1).copied().unwrap_or(0) as u32;
        missed += m;
        bad += r.rec.get(3).copied().unwrap_or(0) as u32;
        if m > 0 {
            missed_rounds.push(i as u32 + 1);
        }
    }
    if let Some((p, (runs, won, rs))) = plans.iter().filter(|(_, (n, w, _))| *n >= 3 && w * 3 >= n * 2).max_by_key(|(_, (n, w, _))| (*w, *n)) {
        out.push(cand("keep", "plans", *won as f32, "coach.keepPlan", json!({"plan": p, "won": won, "of": runs}), rs.clone(), None, None, format!("our plan {p} won {won} of {runs} rounds")));
    }
    let worst = plans.iter().filter(|(_, (n, w, _))| *n >= 3 && w * 3 <= *n).max_by_key(|(_, (n, w, _))| n - w);
    if let Some((p, (runs, won, rs))) = worst {
        let alt = plans.iter().filter(|(q, (n, w, _))| *q != p && *n >= 2 && w * 2 > *n).max_by_key(|(_, (n, w, _))| (*w, *n)).map(|(q, (n, w, _))| (q.clone(), *w, *n));
        let (key, a, en) = match &alt {
            Some((q, w, n)) => ("coach.tryPlanSwap", json!({"plan": p, "won": won, "of": runs, "other": q, "otherWon": w, "otherOf": n}), format!("our plan {p} won only {won} of {runs}; {q} won {w} of {n}: call it more")),
            None => ("coach.tryPlanDrop", json!({"plan": p, "won": won, "of": runs}), format!("our plan {p} won only {won} of {runs}: change it or practice it")),
        };
        out.push(cand("try", "plans", (runs - won) as f32 * 1.3, key, a, rs.clone(), None, None, en));
    }
    if missed >= 3 {
        out.push(cand("try", "practice", missed as f32 * 0.8, "coach.tryMeetups", json!({"count": missed}), missed_rounds, None, None, format!("we missed {missed} meetups in our plans: the timings aren't known yet")));
    }
    if bad >= 3 {
        out.push(cand("try", "practice", bad as f32 * 0.7, "coach.tryNades", json!({"count": bad}), vec![], None, None, format!("{bad} of our planned grenades went wrong")));
    }
    // ---- clutches
    let theirs: Vec<(u32, String, u32)> = o.log.iter().enumerate().filter(|(_, r)| !r.clutch.is_empty() && r.w == 1 && !mine(&r.clutch) && r.vs >= 2).map(|(i, r)| (i as u32 + 1, r.clutch.clone(), r.vs)).collect();
    if theirs.len() >= 2 {
        let rs: Vec<u32> = theirs.iter().map(|x| x.0).collect();
        out.push(cand("cost", "clutch", theirs.len() as f32 * 1.6, "coach.costClutches", json!({"count": theirs.len(), "name": name(&theirs[0].1), "rounds": round_list(&rs)}), rs.clone(), replay_at(rec, rs[0] - 1, 0.0), None, format!("they won {} clutches against two or more of us (rounds {})", theirs.len(), round_list(&rs))));
    }
    let ours_c: Vec<(u32, String, u32)> = o.log.iter().enumerate().filter(|(_, r)| !r.clutch.is_empty() && r.w == 0 && mine(&r.clutch) && r.vs >= 2).map(|(i, r)| (i as u32 + 1, r.clutch.clone(), r.vs)).collect();
    if let Some((n, who, vs)) = ours_c.iter().max_by_key(|x| x.2) {
        let nm = if who == "you" { "you".to_string() } else { name(who) };
        out.push(cand("keep", "clutch", *vs as f32 * 1.2, "coach.keepClutch", json!({"name": nm, "vs": vs, "round": n}), vec![*n], replay_at(rec, n - 1, 0.0), None, format!("{nm} won a 1v{vs} in round {n}")));
    }
    // ---- the caller's calls you didn't take
    let ignored: Vec<(u32, String)> = o.log.iter().enumerate().filter_map(|(i, r)| r.you.as_ref().filter(|(w, _)| *w == 0).map(|(_, at)| (i as u32 + 1, place_words(at)))).collect();
    if ignored.len() >= 2 {
        let rs: Vec<u32> = ignored.iter().map(|x| x.0).collect();
        let lost_them = rs.iter().filter(|r| o.log[**r as usize - 1].w == 1).count();
        out.push(cand("cost", "calls", ignored.len() as f32 * 1.2 + lost_them as f32 * 0.5, "coach.costCalls", json!({"count": ignored.len(), "lost": lost_them, "place": ignored[0].1}), rs, None, None, format!("you weren't where the caller sent you {} times, and we lost {lost_them} of those rounds", ignored.len())));
    }
    // ---- a side that works, the night's best (when nothing else says something good)
    for side in ["CT", "T"] {
        let on: Vec<(usize, &Round)> = o.log.iter().enumerate().filter(|(_, r)| our_side(r) == Some(side)).collect();
        let won: Vec<u32> = on.iter().filter(|(_, r)| r.w == 0).map(|(i, _)| *i as u32 + 1).collect();
        if on.len() >= 5 && won.len() * 3 >= on.len() * 2 {
            out.push(cand("keep", "side", won.len() as f32 * 0.6, "coach.keepSide", json!({"side": side, "won": won.len(), "of": on.len()}), won, None, None, format!("we won {} of {} rounds on {side}", on.iter().filter(|(_, r)| r.w == 0).count(), on.len())));
            break;
        }
    }
    // (only a night worth building around: more kills than deaths, and enough of them; "went 2-6"
    // or "5-5" on a lost night is no praise)
    if let Some(best) = us.max_by_key(|l| (l.k as i64 * 2 - l.d as i64, l.k)).filter(|l| l.k >= 5 && l.k > l.d) {
        out.push(cand("keep", "player", 0.5, "coach.keepBest", json!({"id": best.id, "name": best.name, "k": best.k, "d": best.d}), vec![], None, None, format!("{} went {}-{}", best.name, best.k, best.d)));
    }
    out
}

/// Each round's first kill
fn first_kills(o: &Outcome) -> Vec<(u32, &Kill)> {
    let mut first: BTreeMap<u32, &Kill> = BTreeMap::new();
    for k in &o.kills {
        let e = first.entry(k.round).or_insert(k);
        if k.t < e.t {
            *e = k;
        }
    }
    first.into_iter().collect()
}

/// The coach's map for a night (the result page, the v5 mockup's "Coach's notes" map): where
/// each of yours died and who killed whom, and a pin for each note about a place, as world
/// points (the page turns them into the map picture's)
pub fn map_points(o: &Outcome, ours: &[String]) -> (Vec<Value>, Vec<Value>) {
    let mine = |id: &str| ours.iter().any(|x| x == id);
    let dots = o
        .kills
        .iter()
        .filter(|k| k.fell != [0, 0, 0])
        .map(|k| json!({"round": k.round + 1, "t": (k.t * 10.0).round() / 10.0, "fell": k.fell, "at": k.at, "ours": mine(&k.of), "of": k.of, "by": k.by}))
        .collect();
    let pins = o.coach.iter().enumerate().filter_map(|(i, n)| n.at.map(|p| json!({"n": i, "kind": n.kind, "at": p}))).collect();
    (dots, pins)
}

#[cfg(test)]
mod tests {
    use super::super::save::Line;
    use super::*;

    fn line(id: &str, ok: u32, od: u32, k: u32, d: u32) -> Line {
        Line { id: id.into(), name: id.to_uppercase(), ok, od, k, d, ..Default::default() }
    }
    fn kill(round: u32, t: f32, by: &str, of: &str, x: i32) -> Kill {
        Kill { round, t, by: by.into(), of: of.into(), fell: [x, 0, 0], ..Default::default() }
    }
    fn places(p: [i32; 3]) -> String {
        match p[0] {
            0..=99 => "LongA".into(),
            100..=199 => "BombsiteB".into(),
            _ => String::new(),
        }
    }

    #[test]
    fn words_and_clock() {
        assert_eq!(place_words("BombsiteA"), "Bombsite A");
        assert_eq!(place_words("CTSpawn"), "CT Spawn");
        assert_eq!(place_words("LongA"), "Long A");
        assert_eq!(place_words("UpperTunnel"), "Upper Tunnel");
        assert_eq!(place_words("Middle"), "Middle");
        assert_eq!(clock(55.4), "0:55");
        assert_eq!(clock(71.0), "1:11");
    }

    #[test]
    fn three_notes_from_a_night() {
        let ours = vec!["you".to_string(), "leek".to_string(), "nap".to_string()];
        // twelve rounds: you on CT for six (lost four), then T
        let mut log: Vec<Round> = (0..6).map(|i| Round { w: if i < 4 { 1 } else { 0 }, side: if i < 4 { "T".into() } else { "CT".into() }, ..Default::default() }).collect();
        log.extend((0..6).map(|_| Round { w: 0, side: "T".into(), ..Default::default() }));
        let mut kills = vec![];
        // their T rounds (0-5): the first kill at B between 0:50 and 0:58, Sable dying
        for (r, t) in [(0, 50.0), (1, 55.0), (2, 58.0), (3, 52.0)] {
            kills.push(kill(r, t, "kevin", "nap", 150));
        }
        kills.push(kill(4, 30.0, "leek", "kevin", 300));
        // then Vex opens your T rounds
        for r in 6..12 {
            kills.push(kill(r, 20.0, "leek", "clamp", 300));
        }
        let o = Outcome { log, kills, teams: [vec![line("leek", 7, 0, 20, 8), line("nap", 0, 4, 5, 12), line("you", 0, 0, 8, 8)], vec![]], ..Default::default() };
        let starts = [10.0, 100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0, 800.0, 900.0, 1000.0, 1100.0];
        let marks = one_recording("rec-1", &starts);
        let n = notes(&o, &ours, &places, Some(&marks));
        assert_eq!(n.iter().map(|x| (x.kind.as_str(), x.key.as_str())).collect::<Vec<_>>(), [("keep", "coach.keepOpenings"), ("cost", "coach.costPlaceAlone"), ("try", "coach.tryTiming")]);
        // (Sable's four deaths at B: nobody traded one; so "go in pairs" isn't said twice)
        assert_eq!(n[1].args["alone"], 4);
        assert!(n.iter().all(|x| x.key != "coach.tryTrades"), "{n:?}");
        // (a pin on the coach's map where it happened, and plain words for the coach's own)
        assert_eq!(n[1].at, Some([150, 0, 0]));
        assert!(n[1].plain.contains("Bombsite B"), "{}", n[1].plain);
        assert_eq!(n[0].args["name"], "LEEK");
        assert_eq!(n[1].args["place"], "Bombsite B");
        assert_eq!(n[1].rounds, [1, 2, 3, 4]);
        assert_eq!(n[1].replay, Some(("rec-1".to_string(), 57.0)), "round 1's start + 50 s, from a little before");
        assert_eq!((n[2].args["from"].as_str(), n[2].args["to"].as_str(), n[2].args["count"].as_u64(), n[2].args["of"].as_u64()), (Some("0:50"), Some("0:58"), Some(4), Some(6)));
        // without places or a recording: the opening duels, no Replay moment
        let none = |_: [i32; 3]| String::new();
        let n = notes(&o, &ours, &none, None);
        assert!(n.iter().all(|x| x.replay.is_none()));
        assert!(!n.iter().any(|x| x.key == "coach.costPlace" || x.key == "coach.tryTiming"), "{n:?}");
    }

    #[test]
    fn plays_voice_leaves_careers_words_alone() {
        let ours = vec!["nap".to_string()];
        let kills: Vec<Kill> = (0..5).map(|r| kill(r, 10.0, "kevin", "nap", 999)).chain([kill(5, 10.0, "nap", "kevin", 999)]).collect();
        let o = Outcome { kills, teams: [vec![line("nap", 1, 5, 6, 5)], vec![]], ..Default::default() };
        let none = |_: [i32; 3]| String::new();
        let career = notes(&o, &ours, &none, None);
        assert_eq!(career, notes_in(&o, &ours, &none, None, Voice::Career));
        assert!(career.iter().any(|n| n.kind == "keep") && career.iter().all(|n| !n.key.contains(".play.")));
        // Play: no keep (playcoach.rs writes the person's own), your team's words, the other side named
        let play = notes_in(&o, &ours, &none, None, Voice::Play);
        assert!(play.iter().all(|n| n.kind != "keep" && n.key.starts_with("coach.play.") && n.args.contains_key("them")), "{play:?}");
        assert_eq!(play.len(), career.len() - 1);
    }

    /// careerflow: "Working: lazer went 2-6. Build around that." after a 0:6, "5-5" on a 1-7
    #[test]
    fn the_nights_best_is_praised_only_for_a_night_worth_it() {
        let ours = vec!["nap".to_string(), "leek".to_string()];
        let none = |_: [i32; 3]| String::new();
        let best = |k: u32, d: u32| {
            let o = Outcome { teams: [vec![line("nap", 0, 0, k, d), line("leek", 0, 0, 1, 7)], vec![]], ..Default::default() };
            candidates(&o, &|id: &str| ours.iter().any(|x| x == id), &none, None).into_iter().any(|c| c.note.key == "coach.keepBest")
        };
        assert!(!best(2, 6), "2-6 is no night to build around");
        assert!(!best(5, 5));
        assert!(!best(4, 1), "too few to say");
        assert!(best(8, 5));
    }

    #[test]
    fn opening_duels_lost_without_places() {
        let ours = vec!["nap".to_string()];
        let kills: Vec<Kill> = (0..5).map(|r| kill(r, 10.0, "kevin", "nap", 999)).chain([kill(5, 10.0, "nap", "kevin", 999)]).collect();
        let o = Outcome { kills, teams: [vec![line("nap", 1, 5, 1, 5)], vec![]], ..Default::default() };
        let none = |_: [i32; 3]| String::new();
        let n = notes(&o, &ours, &none, None);
        let c = n.iter().find(|x| x.kind == "cost").unwrap();
        assert_eq!((c.key.as_str(), c.args["lost"].as_u64(), c.args["of"].as_u64(), c.args["name"].as_str()), ("coach.costOpenings", Some(5), Some(6), Some("NAP")));
        assert_eq!(c.rounds, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn force_buys_that_lost() {
        let log = vec![
            Round { w: 1, side: "CT".into(), buy: [0, 0], ..Default::default() },
            Round { w: 1, side: "CT".into(), buy: [2, 0], ..Default::default() },
            Round { w: 1, side: "CT".into(), buy: [2, 0], ..Default::default() },
        ];
        let o = Outcome { log, ..Default::default() };
        let none = |_: [i32; 3]| String::new();
        let n = notes(&o, &["you".to_string()], &none, None);
        // (the pistol round and the two after it lost, and the force buys)
        assert_eq!(n.iter().map(|x| x.key.as_str()).collect::<Vec<_>>(), ["coach.costPistol", "coach.tryForce"]);
        assert_eq!(n[1].rounds, [2, 3]);
    }

    #[test]
    fn why_a_round_was_lost() {
        let mut o = Outcome::default();
        o.teams[0].push(super::super::save::Line { id: "leek".into(), name: "Vex".into(), ..Default::default() });
        o.teams[1].push(super::super::save::Line { id: "".into(), name: "clamp".into(), ..Default::default() });
        o.log.push(Round { w: 1, side: "CT".into(), why: "defuse".into(), buy: [2, 0], plans: vec!["Rush B".into(), "2-2-1 B".into()], rec: vec![0, 1, 2, 1], clutch: "clamp".into(), vs: 2, you: Some((0, "BombsiteB".into())), ..Default::default() });
        o.kills = vec![
            Kill { round: 0, t: 12.0, by: "clamp".into(), of: "leek".into(), ..Default::default() },
            Kill { round: 0, t: 20.0, by: "clamp".into(), of: "you".into(), ..Default::default() },
        ];
        let w = why(&o, 0, &["leek".into(), "you".into()]);
        let keys: Vec<&str> = w.iter().map(|x| x.0.as_str()).collect();
        assert_eq!(keys, ["why.openedLost", "why.downEarly", "why.buys", "why.plans", "why.clutchTheirs", "why.ended", "why.notThere"]);
        assert_eq!(w[2].1["ours"], "force");
        assert!(w[3].2.contains("missed 1 meetup"));
        assert!(why(&o, 5, &[]).is_empty());
    }

    fn kill_t(round: u32, t: f32, by: &str, of: &str) -> Kill {
        Kill { round, t, by: by.into(), of: of.into(), fell: [round as i32 * 10, 5, 0], at: [1, 1, 0], ..Default::default() }
    }

    /// Notes from the half's real facts: rounds thrown from ahead, the money, trades, plans, sites
    #[test]
    fn notes_from_what_happened_in_the_half() {
        let ours: Vec<String> = ["leek", "nap", "celery", "squishy", "you"].iter().map(|s| s.to_string()).collect();
        let none = |_: [i32; 3]| String::new();
        let lines = vec![line("leek", 1, 1, 10, 10), line("nap", 1, 1, 8, 9), line("celery", 0, 1, 5, 9), line("squishy", 0, 1, 4, 9), line("you", 0, 0, 6, 8)];
        // twelve rounds on CT: they ran "Rush B" eight times; we lost three rounds 4v2 or better; we
        // lost two full buys to their saves; our "Stack B" won 1 of 5, "Mid control" 3 of 4
        let mut log = Vec::new();
        let mut kills = Vec::new();
        for r in 0..12u32 {
            let won = [1, 5, 6, 8, 9].contains(&r);
            let their = if r < 8 { "Rush B" } else { "Split A" };
            let ours_plan = if r < 5 { "Stack B" } else if r < 9 { "Mid control" } else { "" };
            let buy = if [2, 3].contains(&r) { [1, 0] } else { [0, 0] };
            log.push(Round { w: if won { 0 } else { 1 }, side: if won { "CT".into() } else { "T".into() }, buy, plans: vec![their.into(), ours_plan.into()], ..Default::default() });
            if [0, 4, 7].contains(&r) {
                // ahead 5v3, then lost
                kills.push(kill_t(r, 10.0, "leek", "kevin"));
                kills.push(kill_t(r, 12.0, "nap", "clamp"));
                for (t, of) in [(30.0, "leek"), (40.0, "nap"), (50.0, "celery"), (60.0, "squishy"), (70.0, "you")] {
                    kills.push(kill_t(r, t, "lawnchair", of));
                }
            }
        }
        let o = Outcome { log, kills, teams: [lines, vec![line("lawnchair", 0, 0, 15, 2)]], ..Default::default() };
        let all = candidates(&o, &|id: &str| ours.iter().any(|x| x == id), &none, None);
        let keys: Vec<&str> = all.iter().map(|c| c.note.key.as_str()).collect();
        for k in ["coach.costAhead", "coach.costEcoLoss", "coach.tryTrades", "coach.trySite", "coach.keepPlan", "coach.tryPlanSwap"] {
            assert!(keys.contains(&k), "{k} in {keys:?}");
        }
        let ahead = all.iter().find(|c| c.note.key == "coach.costAhead").unwrap();
        assert_eq!(ahead.note.rounds, [1, 5, 8]);
        let swap = all.iter().find(|c| c.note.key == "coach.tryPlanSwap").unwrap();
        assert_eq!((swap.note.args["plan"].as_str(), swap.note.args["won"].as_u64(), swap.note.args["other"].as_str()), (Some("Stack B"), Some(1), Some("Mid control")));
        let site = all.iter().find(|c| c.note.key == "coach.trySite").unwrap();
        assert_eq!((site.note.args["site"].as_str(), site.note.args["count"].as_u64(), site.note.args["of"].as_u64(), site.note.args["held"].as_u64()), (Some("B"), Some(8), Some(12), Some(3)));
        // the three picked: the heaviest of each kind, on three different things
        let n = notes(&o, &ours, &none, None);
        assert_eq!(n.iter().map(|x| x.kind.as_str()).collect::<Vec<_>>(), ["keep", "cost", "try"]);
        assert_eq!(n[1].key, "coach.costAhead", "{n:?}");
        assert!(n.iter().all(|x| !x.plain.is_empty()));
        // half-time: only the half's rounds count
        let h = half_notes(&o, 4, &ours, &none, None);
        assert!(h.iter().all(|x| x.rounds.iter().all(|r| *r <= 4)), "{h:?}");
    }

    /// C-007: at half-time the "try" is for the coming half; one about the side just left waits,
    /// labelled for when that side comes back
    #[test]
    fn half_time_try_is_for_the_coming_half() {
        let ours: Vec<String> = ["leek", "nap", "you"].iter().map(|s| s.to_string()).collect();
        let none = |_: [i32; 3]| String::new();
        let lines = vec![line("leek", 0, 2, 2, 6), line("nap", 0, 2, 2, 6), line("you", 0, 2, 1, 6)];
        // six rounds on CT, they went B every time and won five
        let log: Vec<Round> = (0..6u32).map(|r| Round { w: if r == 2 { 0 } else { 1 }, side: if r == 2 { "CT".into() } else { "T".into() }, plans: vec!["Rush B".into(), String::new()], ..Default::default() }).collect();
        let o = Outcome { log: log.clone(), teams: [lines.clone(), vec![]], ..Default::default() };
        let h = half_notes(&o, 6, &ours, &none, None);
        let site = h.iter().find(|n| n.key == "coach.trySite").expect("the site note is kept");
        assert_eq!((site.kind.as_str(), site.args["again"].as_str()), ("later", Some("CT")), "{h:?}");
        assert!(!h.iter().any(|n| n.kind == "try"), "{h:?}");
        // after the night it's an ordinary "try" (next time)
        assert!(notes(&o, &ours, &none, None).iter().any(|n| n.key == "coach.trySite" && n.kind == "try"));
        // deaths nobody traded: a note for any side, so that one is the half's "try"
        let mut kills = Vec::new();
        for r in 0..6u32 {
            kills.push(kill_t(r, 10.0 + r as f32, "kevin", if r % 2 == 0 { "leek" } else { "nap" }));
        }
        let o2 = Outcome { log, kills, teams: [lines, vec![line("kevin", 0, 0, 6, 0)]], ..Default::default() };
        let h2 = half_notes(&o2, 6, &ours, &none, None);
        let tr: Vec<_> = h2.iter().filter(|n| n.kind == "try").collect();
        assert_eq!(tr.len(), 1, "{h2:?}");
        assert_eq!(tr[0].key, "coach.tryTrades");
        assert!(!h2.iter().any(|n| n.kind == "later"), "{h2:?}");
    }

    #[test]
    fn the_coach_map_has_the_deaths_and_the_notes_pins() {
        let ours = vec!["nap".to_string()];
        let mut o = Outcome { kills: vec![kill_t(0, 5.0, "kevin", "nap"), kill_t(1, 9.0, "nap", "kevin")], ..Default::default() };
        o.coach = vec![Note { kind: "cost".into(), at: Some([100, 200, 0]), ..Default::default() }, Note { kind: "keep".into(), ..Default::default() }];
        let (dots, pins) = map_points(&o, &ours);
        assert_eq!(dots.len(), 2);
        assert_eq!((dots[0]["ours"].as_bool(), dots[1]["ours"].as_bool()), (Some(true), Some(false)));
        assert_eq!(pins, vec![json!({"n": 0, "kind": "cost", "at": [100, 200, 0]})]);
    }
}
