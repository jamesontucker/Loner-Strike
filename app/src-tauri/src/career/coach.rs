//! The coach, v1 (CAREER-PLAN.md 2.7): three notes after a night, only from what happened in
//! it (the plugin's kills, with where the two stood and when in the round, and each round's
//! winner, side and buys): one "keep doing this", one "this cost you", one "try this next
//! time". Each note names its rounds; a recorded night (a skipped one: the hidden server records
//! it) also gets a moment to watch in Replay. The words live in the panel's "career" namespace
//! (coach.*): the save keeps keys and values.

use super::save::{Kill, Note, Outcome, Round};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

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

/// Where in the recording a round starts (game time), when there's a recording
pub type RoundStarts<'a> = Option<(&'a str, &'a [f32])>;

fn replay_at(rec: RoundStarts, round: u32, t: f32) -> Option<(String, f32)> {
    let (id, starts) = rec?;
    starts.get(round as usize).map(|s| (id.to_string(), (s + t - 3.0).max(0.0)))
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

/// The notes in a voice: Career's three, or Play's "this cost your team" and "try next time"
pub fn notes_in(o: &Outcome, ours: &[String], places: Places, rec: RoundStarts, v: Voice) -> Vec<Note> {
    let mine = |id: &str| ours.iter().any(|x| x == id);
    let mut out = Vec::new();
    if v == Voice::Career {
        if let Some(n) = keep(o, &mine) {
            out.push(n);
        }
    }
    for n in [cost(o, &mine, places, rec), try_next(o, &mine, places, rec)].into_iter().flatten() {
        out.push(match v {
            Voice::Career => n,
            Voice::Play => {
                let mut n = n;
                n.key = voiced(v, &n.key);
                n.args.insert("them".into(), json!(them_word(o)));
                n
            }
        });
    }
    out
}

/// Keep doing this: the one who won the opening duels, else the side you won most on, else
/// your best player's night
fn keep(o: &Outcome, mine: &dyn Fn(&str) -> bool) -> Option<Note> {
    let us = o.teams[0].iter().filter(|l| mine(&l.id));
    if let Some(l) = us.clone().filter(|l| l.ok >= 3 && l.ok > l.od).max_by_key(|l| (l.ok as i64 - l.od as i64, l.ok)) {
        let rounds = first_kills(o).into_iter().filter(|(_, k)| k.by == l.id).map(|(r, _)| r + 1).collect();
        return Some(Note { kind: "keep".into(), key: "coach.keepOpenings".into(), args: args(json!({"id": l.id, "name": l.name, "won": l.ok, "lost": l.od})), rounds, replay: None });
    }
    for side in ["CT", "T"] {
        let on: Vec<(usize, &Round)> = o.log.iter().enumerate().filter(|(_, r)| our_side(r) == Some(side)).collect();
        let won: Vec<u32> = on.iter().filter(|(_, r)| r.w == 0).map(|(i, _)| *i as u32 + 1).collect();
        if on.len() >= 5 && won.len() * 3 >= on.len() * 2 {
            return Some(Note { kind: "keep".into(), key: "coach.keepSide".into(), args: args(json!({"side": side, "won": won.len(), "of": on.len()})), rounds: won, replay: None });
        }
    }
    let best = us.max_by_key(|l| (l.k as i64 * 2 - l.d as i64, l.k))?;
    (best.k > 0).then(|| Note { kind: "keep".into(), key: "coach.keepBest".into(), args: args(json!({"id": best.id, "name": best.name, "k": best.k, "d": best.d})), rounds: vec![], replay: None })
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

/// This cost you: the place most of you died, else the opening duels lost
fn cost(o: &Outcome, mine: &dyn Fn(&str) -> bool, places: Places, rec: RoundStarts) -> Option<Note> {
    let deaths: Vec<&Kill> = o.kills.iter().filter(|k| mine(&k.of) && !mine(&k.by)).collect();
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
            let first = ks[0];
            return Some(Note {
                kind: "cost".into(),
                key: "coach.costPlace".into(),
                args: args(json!({"place": place_words(place), "count": ks.len(), "deaths": deaths.len()})),
                rounds,
                replay: replay_at(rec, first.round, first.t),
            });
        }
    }
    // opening duels
    let firsts = first_kills(o);
    let lost: Vec<&(u32, &Kill)> = firsts.iter().filter(|(_, k)| mine(&k.of)).collect();
    if lost.len() >= 3 && lost.len() * 2 > firsts.len() {
        let mut who: BTreeMap<&str, u32> = BTreeMap::new();
        for (_, k) in &lost {
            *who.entry(k.of.as_str()).or_default() += 1;
        }
        let (id, n) = who.iter().max_by_key(|(_, n)| **n).map(|(id, n)| (id.to_string(), *n))?;
        let name = o.teams[0].iter().find(|l| l.id == id).map(|l| l.name.clone()).unwrap_or(id.clone());
        return Some(Note {
            kind: "cost".into(),
            key: "coach.costOpenings".into(),
            args: args(json!({"lost": lost.len(), "of": firsts.len(), "id": id, "name": name, "count": n})),
            rounds: lost.iter().map(|(r, _)| r + 1).collect(),
            replay: lost.first().and_then(|(r, k)| replay_at(rec, *r, k.t)),
        });
    }
    None
}

/// Try this next time: when and where their first kill came on their T rounds (their habit),
/// else the force buys that didn't pay
fn try_next(o: &Outcome, mine: &dyn Fn(&str) -> bool, places: Places, rec: RoundStarts) -> Option<Note> {
    // their T rounds: yours on CT
    let ct_rounds: Vec<u32> = o.log.iter().enumerate().filter(|(_, r)| our_side(r) == Some("CT")).map(|(i, _)| i as u32).collect();
    let firsts: Vec<(u32, &Kill)> = first_kills(o).into_iter().filter(|(r, k)| ct_rounds.contains(r) && mine(&k.of) && !mine(&k.by)).collect();
    if ct_rounds.len() >= 5 && firsts.len() >= 3 {
        let mut by_place: BTreeMap<String, Vec<&(u32, &Kill)>> = BTreeMap::new();
        for f in &firsts {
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
            return Some(Note {
                kind: "try".into(),
                key: "coach.tryTiming".into(),
                args: args(json!({"place": place_words(place), "from": clock(lo), "to": clock(hi), "count": fs.len(), "of": ct_rounds.len()})),
                rounds: fs.iter().map(|f| f.0 + 1).collect(),
                replay: replay_at(rec, first.0, first.1.t),
            });
        }
    }
    // force buys of yours that were lost
    let forced: Vec<u32> = o
        .log
        .iter()
        .enumerate()
        .filter(|(_, r)| match our_side(r) {
            Some("T") => r.buy[0] == 2,
            Some("CT") => r.buy[1] == 2,
            _ => false,
        })
        .map(|(i, r)| (i as u32 + 1, r.w))
        .filter(|(_, w)| *w == 1)
        .map(|(i, _)| i)
        .collect();
    (forced.len() >= 2).then(|| Note { kind: "try".into(), key: "coach.tryForce".into(), args: args(json!({"count": forced.len()})), rounds: forced, replay: None })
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
        // their T rounds (0-5): the first kill at B between 0:50 and 0:58, Nap dying
        for (r, t) in [(0, 50.0), (1, 55.0), (2, 58.0), (3, 52.0)] {
            kills.push(kill(r, t, "kevin", "nap", 150));
        }
        kills.push(kill(4, 30.0, "leek", "kevin", 300));
        // then Leek opens your T rounds
        for r in 6..12 {
            kills.push(kill(r, 20.0, "leek", "clamp", 300));
        }
        let o = Outcome { log, kills, teams: [vec![line("leek", 7, 0, 20, 8), line("nap", 0, 4, 5, 12), line("you", 0, 0, 8, 8)], vec![]], ..Default::default() };
        let starts = [10.0, 100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0, 800.0, 900.0, 1000.0, 1100.0];
        let n = notes(&o, &ours, &places, Some(("rec-1", &starts)));
        assert_eq!(n.iter().map(|x| (x.kind.as_str(), x.key.as_str())).collect::<Vec<_>>(), [("keep", "coach.keepOpenings"), ("cost", "coach.costPlace"), ("try", "coach.tryTiming")]);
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
        let o = Outcome { kills, teams: [vec![line("nap", 1, 5, 4, 5)], vec![]], ..Default::default() };
        let none = |_: [i32; 3]| String::new();
        let career = notes(&o, &ours, &none, None);
        assert_eq!(career, notes_in(&o, &ours, &none, None, Voice::Career));
        assert!(career.iter().any(|n| n.kind == "keep") && career.iter().all(|n| !n.key.contains(".play.")));
        // Play: no keep (playcoach.rs writes the person's own), your team's words, the other side named
        let play = notes_in(&o, &ours, &none, None, Voice::Play);
        assert!(play.iter().all(|n| n.kind != "keep" && n.key.starts_with("coach.play.") && n.args.contains_key("them")), "{play:?}");
        assert_eq!(play.len(), career.len() - 1);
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
        assert_eq!(n.iter().map(|x| x.key.as_str()).collect::<Vec<_>>(), ["coach.tryForce"]);
        assert_eq!(n[0].rounds, [2, 3]);
    }

    #[test]
    fn why_a_round_was_lost() {
        let mut o = Outcome::default();
        o.teams[0].push(super::super::save::Line { id: "leek".into(), name: "Leek".into(), ..Default::default() });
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
}
