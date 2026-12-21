//! Weekend cups (CAREER-PLAN.md additions, item 8): one-day brackets outside the league, an
//! optional opportunity for prize money, reputation and a trophy.
//!
//! - **Offered** every three weeks or so (two in a short season; Living world "cups" on): one line in #clan, a card on
//!   the page. Nothing to answer: join it (an entry fee from the fund) or let it go; an offer
//!   nobody joined is gone after the next match.
//! - **The day**: eight clans, three rounds (quarterfinal, semifinal, final), MR12 with overtime.
//!   Your rounds are nights of kind "cup" before the week's match (play, watch or skip as usual);
//!   the other games come from the quick model. Real time: the rounds are at 2, 5 and 8 pm the day
//!   before the match night (later when that's past).
//! - **Prizes**: the winner takes the prize, a trophy (looks.rs) and a cup win (budget.rs raises
//!   the player cap); the finalist a third of it. Reputation: +6 / +3 / +1 (semifinal).
//!
//! State: career extra "cup" {id, name, state offer|on|done|skipped, entry, prize, offered,
//! slots[8], alive[], round, games[{r, a, b, sa, sb}], place}, "cupLast" (week offered),
//! "cupWins", "cupHistory" [{name, place, year, season, week}].

use super::events;
use super::save::{Career, Night, Outcome};
use serde_json::{json, Value};

pub const KIND: &str = "cup";
pub const EVERY: u32 = 3;
pub const ENTRY: i32 = 5;
pub const PRIZE: i32 = 30;
pub const ROUNDS: u32 = 3;
pub const MAXROUNDS: u32 = 24;
/// The weekend cups: parodies of the era's online cups and ladders (never a real organizer's name;
/// an old save keeps the ones of before, oldworld.rs)
pub const NAMES: &[&str] = &["Go4Frags Cup", "ClanHub OpenCup", "QuackNet Sunday Cup", "TeamFrag Ladder Cup", "LANfare Weekend", "CXL Weekend Ladder", "DreamLAN Online Qualifier", "ESWS Online Qualifier"];

fn cup(c: &Career) -> Option<Value> {
    c.extra.get("cup").filter(|v| v.is_object()).cloned()
}

fn put(c: &mut Career, v: Value) {
    c.extra.insert("cup".into(), v);
}

/// The cup you're in now (state "on")
pub fn on_now(c: &Career) -> Option<Value> {
    cup(c).filter(|v| v["state"] == json!("on"))
}

/// A match week: an old offer goes; maybe a new one
pub fn after_week(c: &mut Career) {
    let w = events::abs_week(c);
    if let Some(mut v) = cup(c).filter(|v| v["state"] == json!("offer")) {
        if v["offered"].as_u64().unwrap_or(0) < w as u64 {
            v["state"] = json!("skipped");
            put(c, v);
        }
    }
    if !events::feature(c, "cups") || on_now(c).is_some() || cup(c).is_some_and(|v| v["state"] == json!("offer")) {
        return;
    }
    // (your regional cup comes first: no weekend cup from its draw to your last game in it, U-017)
    if super::regions::cup_pending_for_me(c) {
        return;
    }
    let last = c.extra.get("cupLast").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    if last > 0 && w < last + super::length::span(c, EVERY) {
        return;
    }
    // (no match left this season: no cup)
    if !c.nights.iter().any(|n| n.kind == "match" && n.state != "done") {
        return;
    }
    if events::roll(c, "cupOffer") % 100 >= 70 {
        return;
    }
    let names = if super::world::new_names(c) { NAMES } else { super::oldworld::CUPS };
    let name = names[events::roll(c, "cupName") as usize % names.len()];
    let id = format!("c{w}");
    put(c, json!({"id": id, "name": name, "state": "offer", "entry": ENTRY, "prize": PRIZE, "offered": w}));
    c.extra.insert("cupLast".into(), json!(w));
    super::story::say(c, "#clan", "*", "more.irc.cupOffer", json!({"name": name, "prize": PRIZE, "entry": ENTRY}), "");
}

/// Real time: when round `r` (1-3) is, the day before `match_at` at 2, 5 or 8 pm local, never
/// sooner than half an hour from now. (K-07: the floor also added three hours a round, and the
/// next round's `now` is the round before's start, so the hours were counted twice: the final
/// came at midnight.)
pub(super) fn round_at(match_at: Option<u64>, r: u32, now: u64) -> u64 {
    let base = match_at.map(|a| a.saturating_sub(86400)).unwrap_or(now);
    let off = super::pace::offset(base as i64);
    let local = base as i64 + off;
    let midnight = (local - local.rem_euclid(86400) - off) as u64;
    let t = midnight + (14 + 3 * (r as u64 - 1)) * 3600;
    t.max(now + 1800)
}

/// Real time: the least time between two nights' starts (a night runs about 40 minutes, with
/// GRACE to start it late), so no night sits on another's slot and turns into a no-show (U-017)
pub(super) const SPACING: u64 = 90 * 60;

/// Real time: the first time from `want` that's at least SPACING from every night not played yet
pub(super) fn free_at(c: &Career, want: u64) -> u64 {
    let taken: Vec<u64> = c.nights.iter().filter(|n| n.state != "done").filter_map(super::pace::at).collect();
    let mut t = want;
    for _ in 0..=taken.len() {
        match taken.iter().filter(|a| a.abs_diff(t) < SPACING).max() {
            Some(a) => t = a + SPACING,
            None => break,
        }
    }
    t
}

/// A cup night (a weekend cup's or a regional cup's, regions.rs) among the nights not played yet:
/// before the next match night, and with a time (Real time) before the first night due after it,
/// so the nights come in the order of their times
pub(super) fn insert_night(c: &mut Career, n: Night) {
    let at_match = c.nights.iter().position(|x| x.kind == "match" && x.state != "done");
    let later = super::pace::at(&n).and_then(|t| c.nights.iter().position(|x| x.state != "done" && super::pace::at(x).is_some_and(|a| a > t)));
    let pos = match (later, at_match) {
        (Some(l), Some(m)) => Some(l.min(m)),
        (l, m) => l.or(m),
    };
    match pos {
        Some(i) => c.nights.insert(i, n),
        None => c.nights.push(n),
    }
}

/// A map for a round: one of the season's maps, seeded by the cup
fn cup_map(c: &Career, id: &str, r: u32) -> String {
    let mut maps: Vec<String> = c.nights.iter().filter(|n| n.kind == "match" && !n.map.is_empty()).map(|n| n.map.clone()).collect();
    maps.sort();
    maps.dedup();
    if maps.is_empty() {
        return "de_dust2".into();
    }
    maps[(events::roll(c, &format!("cupMap/{id}/{r}")) as usize) % maps.len()].clone()
}

/// A cup night for round `r` against `vs`, before the next match night
/// A cup's rounds: three for eight clans, fewer when fewer signed up (a small league of your own:
/// four is a semifinal and a final, two a final; K-26)
pub fn rounds_for(slots: usize) -> u32 {
    let mut r = 0;
    while (1usize << r) < slots.max(2) {
        r += 1;
    }
    (r as u32).clamp(1, ROUNDS)
}

/// Round `r`'s stage, counted from the final back: "final", "semi" or "quarter"
pub fn stage_of(v: &Value, r: u32) -> &'static str {
    let total = v["rounds"].as_u64().map(|x| x as u32).unwrap_or(ROUNDS);
    match total.saturating_sub(r) {
        0 => "final",
        1 => "semi",
        _ => "quarter",
    }
}

fn add_night(c: &mut Career, v: &Value, r: u32, vs: &str, now: u64) {
    let id = format!("{}r{r}", v["id"].as_str().unwrap_or("cup"));
    let map = cup_map(c, &v["id"].as_str().unwrap_or("").to_string(), r);
    let mut n = Night { id: id.clone(), kind: KIND.into(), vs: vs.into(), map, maxrounds: MAXROUNDS, overtime: true, state: "next".into(), ..Default::default() };
    n.extra.insert("cup".into(), v["id"].clone());
    n.extra.insert("cupName".into(), v["name"].clone());
    n.extra.insert("round".into(), json!(r));
    // (named by the rounds left, as a regional cup's games are: stage)
    n.extra.insert("stage".into(), json!(stage_of(v, r)));
    if super::pace::realtime(c) {
        let ma = c.nights.iter().find(|x| x.kind == "match" && x.state != "done").and_then(super::pace::at);
        n.extra.insert("at".into(), json!(free_at(c, round_at(ma, r, now))));
    }
    insert_night(c, n);
}

/// Join the offered cup: the entry fee from the fund, the bracket drawn, your first night added
pub fn join(c: &mut Career, id: &str, now: u64) -> Result<(), String> {
    let mut v = cup(c).filter(|v| v["state"] == json!("offer") && v["id"] == json!(id)).ok_or_else(|| crate::i18n::Msg::new("more.cupGone", "That cup isn't open anymore.").en())?;
    let entry = v["entry"].as_i64().unwrap_or(ENTRY as i64) as i32;
    if c.fund < entry {
        return Err(crate::i18n::Msg::new("more.cupFund", "The clan fund can't pay the entry fee.").en());
    }
    // (your regional cup comes first: its nights and a weekend cup's would fight over one evening, U-017)
    if super::regions::cup_pending_for_me(c) {
        return Err(crate::i18n::Msg::new("more.cupRegional", "Your regional cup comes first. No weekend cup until you've played your last game in it.").en());
    }
    // (clans of your region: never another region's best, regions.rs)
    let mut pool: Vec<String> = c.others.iter().filter(|o| !super::regions::abroad(o)).map(|o| o.id.clone()).filter(|o| c.players.iter().any(|p| &p.clan == o)).collect();
    pool.sort_by_key(|o| events::roll(c, &format!("cupDraw/{id}/{o}")));
    pool.truncate(7);
    if pool.is_empty() {
        return Err(crate::i18n::Msg::new("more.cupNoClans", "Not enough clans signed up for that cup.").en());
    }
    c.fund -= entry;
    super::money::ledger(c, json!({"key": "more.money.cupEntry", "name": v["name"], "amount": -entry}));
    let mut slots = vec![c.clan.id.clone()];
    slots.extend(pool);
    v["state"] = json!("on");
    v["rounds"] = json!(rounds_for(slots.len()));
    v["slots"] = json!(slots);
    v["alive"] = json!(slots);
    v["round"] = json!(1);
    v["games"] = json!([]);
    let vs = slots.get(1).cloned().unwrap_or_default();
    put(c, v.clone());
    add_night(c, &v, 1, &vs, now);
    let who = super::story::voice(c, "celery", "lead");
    super::story::say(c, "#clan", &who, "more.irc.cupJoined", json!({"name": v["name"]}), "");
    Ok(())
}

/// Let the offered cup go
pub fn skip(c: &mut Career, id: &str) -> Result<(), String> {
    let mut v = cup(c).filter(|v| v["state"] == json!("offer") && v["id"] == json!(id)).ok_or_else(|| crate::i18n::Msg::new("more.cupGone", "That cup isn't open anymore.").en())?;
    v["state"] = json!("skipped");
    put(c, v);
    Ok(())
}

/// One quick game between two other clans: the winner
fn quick(c: &Career, cup_id: &str, r: u32, a: &str, b: &str) -> (String, [u32; 2]) {
    let fa = super::season::five(c, a);
    let fb = super::season::five(c, b);
    let seed = events::roll(c, &format!("cup/{cup_id}/{r}/{a}/{b}")) as u64;
    let o = super::quick::play(&fa, &fb, MAXROUNDS, true, seed);
    let w = if o.score[0] > o.score[1] || (o.score[0] == o.score[1] && seed % 2 == 0) { a } else { b };
    (w.to_string(), o.score)
}

/// Plays a round's other games: the next `alive` (pairs in bracket order), the games recorded.
/// `mine` is your game's winner and score when you were in the round.
fn play_round(c: &Career, v: &mut Value, r: u32, mine: Option<(String, [u32; 2])>) -> Vec<String> {
    let alive: Vec<String> = v["alive"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let me = &c.clan.id;
    let cup_id = v["id"].as_str().unwrap_or("").to_string();
    let mut next = Vec::new();
    for pair in alive.chunks(2) {
        if pair.len() < 2 {
            next.push(pair[0].clone());
            continue;
        }
        let (a, b) = (&pair[0], &pair[1]);
        let (w, s) = match (&mine, a == me || b == me) {
            (Some((w, s)), true) => (w.clone(), if a == me { *s } else { [s[1], s[0]] }),
            _ => quick(c, &cup_id, r, a, b),
        };
        if let Some(g) = v["games"].as_array_mut() {
            g.push(json!({"r": r, "a": a, "b": b, "sa": s[0], "sb": s[1]}));
        }
        next.push(w);
    }
    v["alive"] = json!(next);
    v["round"] = json!(r + 1);
    next
}

/// After one of your cup nights: the round finished, your next night or your place
pub fn after_my_night(c: &mut Career, n: &Night, o: &Outcome) {
    let Some(mut v) = on_now(c).filter(|v| Some(&v["id"]) == n.extra.get("cup")) else { return };
    let r = n.extra.get("round").and_then(|x| x.as_u64()).unwrap_or(1) as u32;
    let me = c.clan.id.clone();
    let won = o.how != "noshow" && (o.score[0] > o.score[1] || (o.score[0] == o.score[1] && events::roll(c, &format!("cupTie/{}", n.id)) % 2 == 0));
    let winner = if won { me.clone() } else { n.vs.clone() };
    let mut alive = play_round(c, &mut v, r, Some((winner, o.score)));
    // (the next round: never sooner than half an hour after this one ended)
    let now = n.started.max(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)).max(1);
    if won && alive.len() > 1 {
        let vs = alive.iter().find(|x| **x != me).cloned().unwrap_or_default();
        // (the bracket keeps you first in your half: your next opponent is the winner beside you)
        let vs = alive.chunks(2).find(|p| p.contains(&me)).and_then(|p| p.iter().find(|x| **x != me).cloned()).unwrap_or(vs);
        put(c, v.clone());
        add_night(c, &v, r + 1, &vs, now);
        return;
    }
    // out (or champions): the rest of the day from the quick model
    let mut rr = r + 1;
    while alive.len() > 1 && rr <= ROUNDS {
        alive = play_round(c, &mut v, rr, None);
        rr += 1;
    }
    let place = if won { "won" } else { stage_of(&v, r) };
    v["state"] = json!("done");
    v["place"] = json!(place);
    v["winner"] = json!(alive.first().cloned().unwrap_or_default());
    put(c, v.clone());
    finish(c, &v, place, &n.id);
}

fn finish(c: &mut Career, v: &Value, place: &str, night: &str) {
    let name = v["name"].as_str().unwrap_or("").to_string();
    let prize = v["prize"].as_i64().unwrap_or(PRIZE as i64) as i32;
    let (money, rep) = match place {
        "won" => (prize, 6),
        "final" => (prize / 3, 3),
        "semi" => (0, 1),
        _ => (0, 0),
    };
    if money > 0 {
        c.fund += money;
        super::money::ledger(c, json!({"key": "more.money.cupPrize", "name": name, "amount": money}));
    }
    super::rep::add(c, rep);
    let id = v["id"].as_str().unwrap_or("").to_string();
    if place == "won" {
        let wins = c.extra.get("cupWins").and_then(|x| x.as_u64()).unwrap_or(0) + 1;
        c.extra.insert("cupWins".into(), json!(wins));
        super::looks::earn(c, &format!("cup_{id}"), "trophy", "", json!({"kind": "cup", "name": name, "year": c.year}));
    } else if place == "final" {
        super::looks::earn(c, &format!("cup_{id}"), "trophy", "", json!({"kind": "cupFinal", "name": name, "year": c.year}));
    }
    let (year, season, week) = (c.year, c.season.clone(), c.week);
    let h = c.extra.entry("cupHistory").or_insert_with(|| json!([]));
    if let Some(a) = h.as_array_mut() {
        a.push(json!({"name": name, "place": place, "year": year, "season": season, "week": week}));
    }
    let who = super::story::voice(c, "celery", "lead");
    super::story::say(c, "#clan", &who, &format!("more.irc.cupDone.{place}"), json!({"name": name, "prize": money}), night);
    if events::feature(c, "news") {
        let winner = c.clan_name(v["winner"].as_str().unwrap_or(""));
        super::site::news(c, "more.news.cup", json!({"name": name, "winner": winner}));
    }
}

/// The server's name part for a cup night
pub fn title(n: &Night) -> String {
    let name = n.extra.get("cupName").and_then(|v| v.as_str()).unwrap_or("Cup");
    // (a regional cup's third-place game: regions.rs)
    // (and a weekend cup's stage by the rounds left: a small cup's first game can be its semifinal)
    let stage = n.extra.get("stage").and_then(|v| v.as_str());
    let round = match (stage, n.extra.get("round").and_then(|v| v.as_u64()).unwrap_or(1)) {
        (Some("third"), _) => "third place",
        (Some("quarter"), _) => "quarterfinal",
        (Some("semi"), _) => "semifinal",
        (Some("final"), _) => "final",
        (_, 1) => "quarterfinal",
        (_, 2) => "semifinal",
        _ => "final",
    };
    format!("{name} {round}")
}

pub fn view(c: &Career) -> Value {
    json!({
        "cup": cup(c),
        "wins": c.extra.get("cupWins").cloned().unwrap_or(json!(0)),
        "history": c.extra.get("cupHistory").cloned().unwrap_or(json!([])),
        "entry": ENTRY, "prize": PRIZE, "every": super::length::span(c, EVERY),
        "on": events::feature(c, "cups"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::save::Line;

    fn career() -> Career {
        let mut c = crate::career::new_career("cup1", "cstrike", 1);
        c.fund = 50;
        c
    }

    fn result(won: bool) -> Outcome {
        let l = |id: &str| Line { id: id.into(), name: id.into(), k: 15, d: 12, ..Default::default() };
        Outcome { score: if won { [13, 8] } else { [8, 13] }, how: "skip".into(), teams: [vec![l("a")], vec![l("b")]], ..Default::default() }
    }

    fn offer(c: &mut Career) -> String {
        let w = events::abs_week(c);
        put(c, json!({"id": format!("c{w}"), "name": NAMES[0], "state": "offer", "entry": ENTRY, "prize": PRIZE, "offered": w}));
        c.extra.insert("cupLast".into(), json!(w));
        format!("c{w}")
    }

    #[test]
    fn a_cup_won_end_to_end() {
        let mut c = career();
        let id = offer(&mut c);
        join(&mut c, &id, 1000).unwrap();
        assert_eq!(c.fund, 50 - ENTRY);
        let first_match = c.nights.iter().position(|n| n.kind == "match" && n.state != "done").unwrap();
        let cup_at = c.nights.iter().position(|n| n.kind == KIND).unwrap();
        assert!(cup_at < first_match, "the cup comes before the week's match");
        for r in 1..=ROUNDS {
            let n = c.nights.iter().find(|n| n.kind == KIND && n.state != "done").cloned().unwrap();
            assert_eq!(n.extra["round"], json!(r));
            c.night_mut(&n.id).unwrap().state = "done".into();
            after_my_night(&mut c, &n, &result(true));
        }
        let v = cup(&c).unwrap();
        assert_eq!(v["state"], json!("done"));
        assert_eq!(v["place"], json!("won"));
        assert_eq!(c.fund, 50 - ENTRY + PRIZE);
        assert_eq!(c.extra["cupWins"], json!(1));
        assert!(super::super::looks::has(&c, &format!("cup_{id}")));
        assert_eq!(v["games"].as_array().unwrap().len(), 7, "a full bracket of eight: 4 + 2 + 1 games");
    }

    #[test]
    fn out_in_the_first_round_and_offers_expire() {
        let mut c = career();
        let id = offer(&mut c);
        join(&mut c, &id, 1000).unwrap();
        let n = c.nights.iter().find(|n| n.kind == KIND).cloned().unwrap();
        after_my_night(&mut c, &n, &result(false));
        let v = cup(&c).unwrap();
        assert_eq!(v["place"], json!("quarter"));
        assert!(v["winner"].as_str().is_some_and(|w| !w.is_empty() && w != c.clan.id));
        assert_eq!(c.nights.iter().filter(|n| n.kind == KIND).count(), 1, "no second round");
        // an offer not joined goes after the next match week
        let mut c = career();
        offer(&mut c);
        c.week += 1;
        after_week(&mut c);
        assert_ne!(cup(&c).unwrap()["state"], json!("offer"));
        assert!(skip(&mut c, "nope").is_err());
    }

    /// K-26: a small cup (a league of your own with three or four clans in it) is a semifinal and a
    /// final, named so, and losing that final pays the runner-up
    #[test]
    fn a_small_cup_has_a_semifinal_and_a_final() {
        assert_eq!((rounds_for(8), rounds_for(5), rounds_for(4), rounds_for(3), rounds_for(2)), (3, 3, 2, 2, 1));
        let v = json!({"rounds": rounds_for(4)});
        assert_eq!((stage_of(&v, 1), stage_of(&v, 2)), ("semi", "final"));
        assert_eq!((stage_of(&json!({}), 1), stage_of(&json!({}), 3)), ("quarter", "final"), "older cups: three rounds");
        let mut n = Night { kind: KIND.into(), ..Default::default() };
        n.extra.insert("cupName".into(), json!("Frag Fest"));
        n.extra.insert("round".into(), json!(1));
        n.extra.insert("stage".into(), json!("semi"));
        assert_eq!(title(&n), "Frag Fest semifinal");
        n.extra.insert("stage".into(), json!("third"));
        assert_eq!(title(&n), "Frag Fest third place");
    }

    /// U-017: Real time cup nights never share a slot with another night not played yet, and the
    /// nights come in the order of their times
    #[test]
    fn two_cup_nights_never_share_a_slot() {
        let mut c = career();
        let m = c.nights.iter().position(|n| n.kind == "match" && n.state != "done").unwrap();
        let match_at = 1_800_000_000u64;
        c.nights[m].extra.insert("at".into(), json!(match_at));
        let night = |id: &str, at: u64| {
            let mut n = Night { id: id.into(), kind: KIND.into(), state: "next".into(), ..Default::default() };
            n.extra.insert("at".into(), json!(at));
            n
        };
        // a weekend cup's round 2 at 5 pm the day before
        let five = round_at(Some(match_at), 2, 1000);
        // (K-07: the rounds at 2, 5 and 8 pm, three hours apart, the final not at midnight)
        let two = round_at(Some(match_at), 1, 1000);
        assert_eq!((five - two, round_at(Some(match_at), 3, two) - five), (3 * 3600, 3 * 3600));
        assert_eq!(round_at(Some(match_at), 3, five + 3 * 3600), five + 3 * 3600 + 1800, "late: half an hour from now");
        assert_eq!(free_at(&c, five), five, "nothing there yet");
        insert_night(&mut c, night("wk2", five));
        // the regional semifinal wants the same 5 pm: it goes an hour and a half later
        let semi = free_at(&c, five);
        assert_eq!(semi, five + SPACING);
        insert_night(&mut c, night("rc", semi));
        // a third wanting 5:30: past both
        assert_eq!(free_at(&c, five + 1800), semi + SPACING);
        // one wanting the morning is fine where it is, and goes first
        let early = five - 6 * 3600;
        assert_eq!(free_at(&c, early), early);
        insert_night(&mut c, night("am", early));
        let pos = |id: &str| c.nights.iter().position(|n| n.id == id).unwrap();
        let first_match = c.nights.iter().position(|n| n.kind == "match" && n.state != "done").unwrap();
        assert!(pos("am") < pos("wk2") && pos("wk2") < pos("rc") && pos("rc") < first_match, "in the order of their times, before the match");
        // (a night already played doesn't hold its slot)
        c.night_mut("wk2").unwrap().state = "done".into();
        assert_eq!(free_at(&c, five - 600), five - 600, "wk2 played: its slot is free again");
    }

    #[test]
    fn focused_world_offers_no_cups() {
        let mut c = career();
        events::set_world(&mut c, "focused", &serde_json::Map::new()).unwrap();
        for _ in 0..12 {
            c.week += 1;
            after_week(&mut c);
        }
        assert!(cup(&c).is_none());
    }
}
