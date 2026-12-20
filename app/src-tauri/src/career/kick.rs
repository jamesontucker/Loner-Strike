//! Kicking a clan member (CAREER-PLAN.md 2.4b): a Locker room moment, then one of two fates.
//!
//! - **How**: you tell him (a private message first, then #clan hears it) or you don't (the topic
//!   changes and he finds out in the channel). Not telling him costs more with everyone.
//! - **The clan reacts**: his two closest mates (nearest in age) feel it (-1, -2 untold) and
//!   remember; if he was dragging the clan down (cold form or sulking), the rest are a little
//!   relieved (+1 morale).
//! - **His fate**, from who he is (temper: aggression; ego: aim), how it was done, how long he was
//!   in (nights played for you) and how he felt about you, plus a seeded roll:
//!   - **Gone**: a last away message and his name greyed out; never seen again.
//!   - **Back for revenge**: he joins a league clan (your rival if it's in your league), starting
//!     for them in the place of their weakest. He keeps his memories of you, talks trash in
//!     #find-a-scrim when he joins and before you meet, plays that match fired up (nerve +6,
//!     aggression +10), and **he knows your plans**: his clan's CT book stacks the site your T
//!     rounds hit most while he was with you. That fades: an eighth a match night, and more than
//!     half at once when your T rounds since went mostly to the other site.
//! - A clan short of players opens tryouts again.
//!
//! State: the player's extra "left" {why: "kicked", season, year} when gone, or "grudge" {clan,
//! site, done, season, year} when back for revenge.

use super::save::{Career, Night, Player};
use serde_json::{json, Value};

/// Fate score from which he comes back for revenge (0-20ish)
pub const REVENGE_AT: i32 = 11;
/// What he knows fades by this a match night
const FADE: f32 = 0.125;

fn roll(c: &Career, key: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in c.id.bytes().chain(key.bytes()) {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    (h ^ (h >> 15)).wrapping_mul(2246822519)
}

/// Nights he played for you (his line in your team's results)
fn tenure(c: &Career, id: &str) -> u32 {
    c.nights.iter().filter_map(|n| n.result.as_ref()).filter(|o| o.teams[0].iter().any(|l| l.id == id)).count() as u32
}

/// How likely he comes back for revenge: temper, ego, how it was done, time in, how he felt
pub fn fate_score(c: &Career, p: &Player, told: bool) -> i32 {
    let temper = (p.stats.aggression as i32 - 40) / 8;
    let ego = (p.stats.aim as i32 - 60) / 6;
    let untold = if told { 0 } else { 3 };
    let time = (tenure(c, &p.id) as i32 / 2).min(3);
    let cold = if p.feel <= -2 { 2 } else { 0 };
    temper.max(0) + ego.max(0) + untold + time + cold + (roll(c, &format!("kick/{}", p.id)) % 5) as i32
}

/// The site your T rounds went to (0 A, 1 B), and how many T rounds that's from, over nights
/// done after `from` (a count of nights done)
fn your_t_site(c: &Career, from: usize) -> Option<(usize, u32)> {
    let (mut a, mut b) = (0u32, 0u32);
    for n in c.nights.iter().filter(|n| n.state == "done").skip(from) {
        let Some(o) = &n.result else { continue };
        for r in &o.log {
            // your side that round: the winner's side if you won, else the other
            let ours = match (r.w, r.side.as_str()) {
                (0, s) => s.to_string(),
                (1, "T") => "CT".into(),
                (1, _) => "T".into(),
                _ => continue,
            };
            if ours != "T" {
                continue;
            }
            match super::scouting::site_of(r.plans.first().map(String::as_str).unwrap_or("")) {
                "A" => a += 1,
                "B" => b += 1,
                _ => {}
            }
        }
    }
    (a + b > 0).then(|| (if b > a { 1 } else { 0 }, a + b))
}

/// Who his closest mates are: the two clanmates nearest his age
fn mates(c: &Career, p: &Player) -> Vec<String> {
    let mut m: Vec<&Player> = c.players.iter().filter(|q| q.clan == c.clan.id && q.id != p.id).collect();
    m.sort_by_key(|q| ((q.age as i32 - p.age as i32).abs(), q.id.clone()));
    m.iter().take(2).map(|q| q.id.clone()).collect()
}

/// Kicks him. Returns his fate: "gone" or "revenge".
pub fn kick(c: &mut Career, who: &str, told: bool) -> Result<&'static str, String> {
    let p = c.players.iter().find(|p| p.id == who && p.clan == c.clan.id).cloned().ok_or_else(|| crate::i18n::Msg::new("career.notMember", "That player isn't in your clan.").en())?;
    if c.nights.iter().any(|n| n.state == "playing" || n.state == "simulating") {
        return Err(crate::i18n::Msg::new("career.nightOn", "A night is on right now. Wait for it to end.").en());
    }
    let night = c.nights.iter().rev().find(|n| n.state == "done").map(|n| n.id.clone()).unwrap_or_default();
    // ("g": the page says him or her)
    let a = json!({"name": p.name, "g": super::people::gender(&p)});
    // how it happened
    if told {
        super::story::say(c, who, "you", "kick.irc.tellYou", a.clone(), &night);
        super::story::say(c, who, who, "kick.irc.tellHim", a.clone(), &night);
        super::story::say(c, "#clan", "*", "kick.irc.tellClan", a.clone(), &night);
    } else {
        super::story::say(c, "#clan", "*", "kick.irc.topic", a.clone(), &night);
        super::story::say(c, "#clan", who, "kick.irc.findsOut", a.clone(), &night);
    }
    // the clan
    let dragging = super::people::form(&p) < 0.85 || p.morale <= -2;
    let close = mates(c, &p);
    for m in &close {
        let d = if told { -1 } else { -2 };
        if let Some(q) = c.player_mut(m) {
            q.feel = (q.feel + d).clamp(-5, 5);
        }
        super::story::remember(c, m, "memories.kickedMate", a.clone(), d, &night);
    }
    if let Some(m) = close.first() {
        super::story::say(c, "#clan", m, if told { "kick.irc.mateSad" } else { "kick.irc.mateAngry" }, a.clone(), &night);
    }
    if dragging {
        let rest: Vec<String> = c.players.iter().filter(|q| q.clan == c.clan.id && q.id != who && !close.contains(&q.id)).map(|q| q.id.clone()).collect();
        for r in &rest {
            if let Some(q) = c.player_mut(r) {
                q.morale = (q.morale + 1).clamp(-5, 5);
            }
        }
        if let Some(r) = rest.first() {
            super::story::say(c, "#clan", r, "kick.irc.relieved", a.clone(), &night);
        }
    }
    // his fate
    let revenge = fate_score(c, &p, told) >= REVENGE_AT;
    let (season, year) = (c.season.clone(), c.year);
    super::story::remember(c, who, if told { "memories.kickedTold" } else { "memories.kickedUntold" }, json!({}), -3, &night);
    let to = if revenge { new_clan(c) } else { None };
    let fate = if let Some(to) = to {
        // he starts for them, in the place of their weakest starter
        if let Some(weakest) = c.players.iter().filter(|q| q.clan == to && !q.bench).min_by_key(|q| (super::people::tonight(q).stats.aim as u32 * 2 + q.stats.reflexes as u32, q.id.clone())).map(|q| q.id.clone()) {
            if let Some(q) = c.player_mut(&weakest) {
                q.bench = true;
            }
        }
        let site = your_t_site(c, 0).map(|s| s.0);
        let done = c.nights.iter().filter(|n| n.state == "done").count();
        let me = c.clan.id.clone();
        let q = c.player_mut(who).expect("him");
        q.clan = to.clone();
        q.bench = false;
        q.extra.remove("askedToSit");
        q.extra.insert("grudge".into(), json!({"clan": me, "site": site, "done": done, "season": season, "year": year}));
        let clan = c.clan_name(&to);
        super::story::say(c, "#find-a-scrim", who, "kick.irc.joined", json!({"clan": clan}), &night);
        let lead = super::story::voice(c, "celery", "lead");
        super::story::say(c, "#clan", &lead, "kick.irc.traitor", json!({"name": p.name, "clan": clan}), &night);
        // (and his new clan lets its weakest sixth man go when it's too many now: S-04)
        trim(c, &to, who, &night);
        "revenge"
    } else {
        let q = c.player_mut(who).expect("him");
        q.clan = super::people::LEFT.into();
        q.bench = false;
        q.extra.remove("askedToSit");
        q.extra.insert("left".into(), json!({"season": season, "year": year, "why": "kicked"}));
        super::story::say(c, "#clan", "*", "kick.irc.gone", a.clone(), &night);
        "gone"
    };
    super::tryouts::fill_starters(c);
    if super::tryouts::signed(c) < super::tryouts::need(c) {
        super::tryouts::reopen(c);
    }
    Ok(fate)
}

/// The most a league clan keeps (five who play and a bench)
pub const CLAN_MAX: usize = 7;

/// A league clan that took in players you kicked, over CLAN_MAX (or its own size, when that's
/// bigger), lets go of its weakest player who isn't one of its five, one with no
/// grudge against you first, and he says so in #find-a-scrim, where the players you kick turn up
/// (soak S-04: the clan that took in every player a career kicked reached 13). `newcomer` is the
/// one they made room for (the line names him; "" at the season turn: the newest of them).
pub fn trim(c: &mut Career, clan: &str, newcomer: &str, night: &str) {
    if clan == c.clan.id || clan == super::people::LEFT || clan == super::tryouts::TRIAL || !c.others.iter().any(|o| o.id == clan) {
        return;
    }
    // (only a clan that took in someone you kicked; one bigger than that of its own, a league or
    // roster file's, keeps its own size: counted the first time, without those it took in)
    if !c.players.iter().any(|p| p.clan == clan && grudge_of(p).is_some()) {
        return;
    }
    let own = c.players.iter().filter(|p| p.clan == clan && grudge_of(p).is_none()).count();
    let Some(o) = c.others.iter_mut().find(|o| o.id == clan) else { return };
    let keeps = match o.extra.get("keeps").and_then(Value::as_u64) {
        Some(k) => k as usize,
        None => {
            let k = own.max(CLAN_MAX);
            o.extra.insert("keeps".into(), json!(k));
            k
        }
    };
    loop {
        let members: Vec<&Player> = c.players.iter().filter(|p| p.clan == clan).collect();
        if members.len() <= keeps {
            break;
        }
        let five: Vec<String> = super::season::five(c, clan).iter().map(|p| p.id.clone()).collect();
        let Some(id) = members.iter().filter(|p| p.id != newcomer && !five.contains(&p.id)).min_by_key(|q| (grudge_of(q).is_some(), q.stats.aim as u32 * 2 + q.stats.reflexes as u32, q.id.clone())).map(|q| q.id.clone()) else { break };
        let made_room = if newcomer.is_empty() { members.iter().filter(|p| p.extra.contains_key("grudge")).last().map(|p| p.name.clone()).unwrap_or_default() } else { c.player(newcomer).map(|p| p.name.clone()).unwrap_or_default() };
        let (season, year) = (c.season.clone(), c.year);
        let name = c.clan_name(clan);
        let Some(q) = c.player_mut(&id) else { break };
        q.clan = super::people::LEFT.into();
        q.bench = false;
        q.extra.remove("askedToSit");
        q.extra.insert("left".into(), json!({"season": season, "year": year, "why": "released", "from": clan}));
        super::story::say(c, "#find-a-scrim", &id, "kick.irc.released", json!({"clan": name, "name": made_room}), night);
    }
}

/// What kicking him would do, told and untold, without doing it (the Team tab's kick dialog):
/// his nights with you, his mates' feeling change, who'd be relieved, who comes off the bench,
/// how many are left, his likely fate and why, the clan he'd join and the plans it would learn
/// (your T rounds' site and the plans you ran there most).
pub fn preview(c: &Career, who: &str) -> Result<Value, String> {
    let p = c.players.iter().find(|p| p.id == who && p.clan == c.clan.id).ok_or_else(|| crate::i18n::Msg::new("career.notMember", "That player isn't in your clan.").en())?;
    let close = mates(c, p);
    let dragging = super::people::form(p) < 0.85 || p.morale <= -2;
    let relieved: Vec<&String> = if dragging { c.players.iter().filter(|q| q.clan == c.clan.id && q.id != who && !close.contains(&q.id)).map(|q| &q.id).collect() } else { vec![] };
    // (fill_starters: the best aim on the bench takes his place)
    let sub = (!p.bench).then(|| c.players.iter().filter(|q| q.clan == c.clan.id && q.bench).max_by_key(|q| q.stats.aim).map(|q| q.id.clone())).flatten();
    let site = your_t_site(c, 0).map(|s| s.0);
    let mut ran: Vec<(String, u32)> = Vec::new();
    if let Some(s) = site {
        let want = if s == 0 { "A" } else { "B" };
        for o in c.nights.iter().filter(|n| n.state == "done").filter_map(|n| n.result.as_ref()) {
            for r in &o.log {
                let Some(plan) = r.plans.first() else { continue };
                if super::scouting::site_of(plan) != want {
                    continue;
                }
                match ran.iter_mut().find(|x| x.0 == *plan) {
                    Some(x) => x.1 += 1,
                    None => ran.push((plan.clone(), 1)),
                }
            }
        }
    }
    ran.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let way = |told: bool| {
        let score = fate_score(c, p, told);
        json!({"fate": if score >= REVENGE_AT { "revenge" } else { "gone" }, "mates": close.iter().map(|m| json!({"id": m, "d": if told { -1 } else { -2 }})).collect::<Vec<_>>()})
    };
    Ok(json!({
        "player": who,
        "nights": tenure(c, who),
        "relieved": relieved,
        "sub": sub,
        "left": super::tryouts::signed(c).saturating_sub(1),
        "need": super::tryouts::need(c),
        "temper": p.stats.aggression >= 64,
        "ego": p.stats.aim >= 78,
        "sulking": p.feel <= -2,
        "clan": new_clan(c).map(|id| c.clan_name(&id)),
        "site": site.map(|s| if s == 0 { "A" } else { "B" }),
        "plans": ran.iter().take(3).map(|x| &x.0).collect::<Vec<_>>(),
        "dm": way(true),
        "topic": way(false),
    }))
}

/// The clan he goes to: your rival if it's in your league, else the league's strongest
fn new_clan(c: &Career) -> Option<String> {
    let s = c.league.as_ref()?;
    let league: Vec<&String> = s.clans.iter().filter(|id| **id != c.clan.id).collect();
    if league.iter().any(|id| **id == s.rival) {
        return Some(s.rival.clone());
    }
    league.into_iter().max_by_key(|id| (super::quick::strength(&super::season::five(c, id)) * 10.0) as i64).cloned()
}

fn grudge_of(p: &Player) -> Option<&Value> {
    p.extra.get("grudge").filter(|g| g.is_object())
}

/// What a clan knows of your plans from someone who was kicked: (the site your T rounds hit most
/// then, 0 A / 1 B, how well it still holds 0-1), when it's worth anything
pub fn knows(c: &Career, clan: &str) -> Option<(usize, f32)> {
    let done_now = c.nights.iter().filter(|n| n.state == "done").count();
    // (a clan you scrimmed or played: half as much, fading the same way: knows.rs leak)
    let leaked = c.others.iter().find(|o| o.id == clan).and_then(|o| o.extra.get("leak")).and_then(|l| {
        let site = l["site"].as_u64()? as usize;
        let since = l["done"].as_u64().unwrap_or(0) as usize;
        let matches = c.nights.iter().filter(|n| n.state == "done").skip(since).filter(|n| n.kind == "match").count();
        let mut w = 0.5 - FADE * 0.5 * matches as f32;
        if let Some((now, rounds)) = your_t_site(c, since) {
            if now != site && rounds >= 10 {
                w *= 0.4;
            }
        }
        (w > 0.15).then_some((site, w))
    });
    let kicked = c.players
        .iter()
        .filter(|p| p.clan == clan)
        .filter_map(|p| {
            let g = grudge_of(p)?;
            if g["clan"] != json!(c.clan.id) {
                return None;
            }
            let site = g["site"].as_u64()? as usize;
            let since = g["done"].as_u64().unwrap_or(0) as usize;
            let matches = c.nights.iter().filter(|n| n.state == "done").skip(since).filter(|n| n.kind == "match").count();
            let mut w = 1.0 - FADE * matches as f32;
            // (your T rounds since went mostly elsewhere: what he knows is old news)
            if let Some((now, rounds)) = your_t_site(c, since) {
                if now != site && rounds >= 10 {
                    w *= 0.4;
                }
            }
            let _ = done_now;
            (w > 0.15).then_some((site, w))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1));
    match (kicked, leaked) {
        (Some(k), Some(l)) => Some(if k.1 >= l.1 { k } else { l }),
        (k, l) => k.or(l),
    }
}

/// A night's players as they play it: someone back for revenge plays his old clan fired up
pub fn fired_up(c: &Career, n: &Night, players: &[&Player]) -> Vec<Player> {
    players
        .iter()
        .map(|p| {
            let mut q = (*p).clone();
            if p.clan == n.vs && grudge_of(p).is_some_and(|g| g["clan"] == json!(c.clan.id)) {
                q.stats.nerve = (q.stats.nerve as u32 + 6).min(99) as u8;
                q.stats.aggression = (q.stats.aggression as u32 + 10).min(99) as u8;
                q.extra.insert("firedUp".into(), json!(true));
            }
            q
        })
        .collect()
}

/// Before you meet his new clan (the next night is against them): his trash talk, once a night
pub fn taunts(c: &mut Career) {
    let Some(n) = c.next_night().cloned() else { return };
    let me = c.clan.id.clone();
    let who: Vec<String> = c.players.iter().filter(|p| p.clan == n.vs && grudge_of(p).is_some_and(|g| g["clan"] == json!(me))).map(|p| p.id.clone()).collect();
    for id in who {
        let key = format!("taunt/{}/{}", id, n.id);
        if c.extra.get("taunted").and_then(|t| t.get(&key)).is_some() {
            continue;
        }
        let t = c.extra.entry("taunted").or_insert_with(|| json!({}));
        if !t.is_object() {
            *t = json!({});
        }
        t[&key] = json!(true);
        let line = roll(c, &key) % 3;
        super::story::say(c, "#find-a-scrim", &id, &format!("kick.irc.taunt.{line}"), json!({"map": n.map}), "");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::save::{Line, Outcome, Round};

    fn career() -> Career {
        super::super::new_career("c-1", "cstrike", 1)
    }

    fn mine(c: &Career) -> Vec<String> {
        c.players.iter().filter(|p| p.clan == c.clan.id && !p.bench).map(|p| p.id.clone()).collect()
    }

    #[test]
    fn told_or_not_the_clan_reacts() {
        let mut c = career();
        let id = mine(&c)[0].clone();
        let p = c.player(&id).unwrap().clone();
        let close = mates(&c, &p);
        let before: Vec<i8> = close.iter().map(|m| c.player(m).unwrap().feel).collect();
        let fate = kick(&mut c, &id, false).unwrap();
        assert!(c.messages.iter().any(|m| m.key == "kick.irc.topic"));
        assert!(c.messages.iter().any(|m| m.key == "kick.irc.findsOut" && m.who == id));
        for (m, b) in close.iter().zip(before) {
            assert_eq!(c.player(m).unwrap().feel, (b - 2).clamp(-5, 5), "untold costs two with his mates");
        }
        let him = c.player(&id).unwrap();
        assert_ne!(him.clan, c.clan.id);
        assert!(him.memories.iter().any(|m| m.key == "memories.kickedUntold" && m.weight == -3));
        match fate {
            "gone" => assert_eq!(him.clan, super::super::people::LEFT),
            _ => assert!(him.extra.get("grudge").is_some()),
        }
        // the bench steps in
        assert_eq!(mine(&c).len(), 4);
        assert!(kick(&mut c, &id, true).is_err(), "he's gone already");
    }

    #[test]
    fn the_preview_says_what_a_kick_would_do_and_changes_nothing() {
        let mut c = career();
        {
            let p = c.player_mut("leek").unwrap();
            p.stats.aggression = 95;
            p.stats.aim = 95;
            p.feel = -4;
        }
        let n0 = c.nights[0].id.clone();
        let log: Vec<Round> = (0..12).map(|i| Round { w: 0, side: "T".into(), plans: vec![if i % 3 == 0 { "Split B".into() } else { "Rush B".into() }, "".into()], ..Default::default() }).collect();
        {
            let n = c.night_mut(&n0).unwrap();
            n.state = "done".into();
            n.result = Some(Outcome { score: [12, 0], log, teams: [vec![Line { id: "leek".into(), ..Default::default() }], vec![]], ..Default::default() });
        }
        let before = c.clone();
        let v = preview(&c, "leek").unwrap();
        assert_eq!(c, before, "nothing changed");
        let close = mates(&c, c.player("leek").unwrap());
        assert_eq!(v["dm"]["mates"], json!(close.iter().map(|m| json!({"id": m, "d": -1})).collect::<Vec<_>>()));
        assert_eq!(v["topic"]["mates"][0]["d"], json!(-2));
        assert_eq!(v["topic"]["fate"], json!("revenge"));
        assert_eq!((v["sub"].as_str(), v["left"].as_u64(), v["nights"].as_u64()), (Some("ethan"), Some(4), Some(1)));
        assert_eq!((v["site"].as_str(), v["plans"].clone()), (Some("B"), json!(["Rush B", "Split B"])));
        assert_eq!(v["clan"], json!(c.clan_name(&c.league.as_ref().unwrap().rival)));
        assert_eq!((v["temper"].as_bool(), v["ego"].as_bool(), v["sulking"].as_bool()), (Some(true), Some(true), Some(true)));
        // what really happens matches it
        let fate = kick(&mut c, "leek", false).unwrap();
        assert_eq!(fate, "revenge");
        assert!(!c.player("ethan").unwrap().bench, "the bench came in");
        assert!(preview(&c, "leek").is_err(), "not yours anymore");
        assert!(preview(&c, "ethan").unwrap()["sub"].is_null(), "nobody left on the bench");
    }

    #[test]
    fn fate_from_who_he_is_and_how() {
        let c = career();
        let mut calm = c.player(&mine(&c)[0]).unwrap().clone();
        calm.stats.aggression = 20;
        calm.stats.aim = 50;
        calm.feel = 3;
        assert!(fate_score(&c, &calm, true) < REVENGE_AT, "a calm, average, happy player told nicely goes");
        let mut hot = calm.clone();
        hot.stats.aggression = 90;
        hot.stats.aim = 90;
        hot.feel = -3;
        assert!(fate_score(&c, &hot, false) >= REVENGE_AT, "a hothead star, cold, kicked without a word comes back");
        assert!(fate_score(&c, &hot, false) > fate_score(&c, &hot, true));
    }

    #[test]
    fn back_for_revenge_he_knows_your_plans_and_comes_fired_up() {
        let mut c = career();
        let id = mine(&c)[0].clone();
        {
            let p = c.player_mut(&id).unwrap();
            p.stats.aggression = 95;
            p.stats.aim = 95;
            p.feel = -4;
        }
        // your T rounds so far went to B
        let n0 = c.nights[0].id.clone();
        let log: Vec<Round> = (0..12).map(|_| Round { w: 0, side: "T".into(), plans: vec!["Rush B".into(), "".into()], ..Default::default() }).collect();
        {
            let n = c.night_mut(&n0).unwrap();
            n.state = "done".into();
            n.result = Some(Outcome { score: [12, 0], log, teams: [vec![Line { id: id.clone(), ..Default::default() }], vec![]], ..Default::default() });
        }
        assert_eq!(kick(&mut c, &id, false).unwrap(), "revenge");
        let rival = c.league.as_ref().unwrap().rival.clone();
        let him = c.player(&id).unwrap().clone();
        assert_eq!(him.clan, rival, "to your rival");
        assert!(!him.bench, "he starts for them");
        assert_eq!(super::super::season::five(&c, &rival).iter().filter(|p| p.id == id).count(), 1);
        assert!(c.messages.iter().any(|m| m.key == "kick.irc.joined" && m.chan == "#find-a-scrim"));
        assert!(c.messages.iter().any(|m| m.key == "kick.irc.traitor"));
        let (site, w) = knows(&c, &rival).unwrap();
        assert_eq!(site, 1, "B");
        assert!(w > 0.99);
        // fired up against you only
        let n = c.nights.iter().find(|n| n.vs == rival).cloned().unwrap();
        let up = fired_up(&c, &n, &[&him]);
        assert_eq!(up[0].stats.nerve, (him.stats.nerve as u32 + 6).min(99) as u8);
        let other = Night { vs: "zzz".into(), ..n.clone() };
        assert_eq!(fired_up(&c, &other, &[&him])[0].stats.nerve, him.stats.nerve);
        // you change your plans: 12 T rounds at A since, and some matches: it fades
        for (i, nn) in c.nights.iter_mut().filter(|n| n.state != "done").take(3).enumerate() {
            nn.state = "done".into();
            let log: Vec<Round> = (0..4).map(|_| Round { w: 0, side: "T".into(), plans: vec!["Execute A".into(), "".into()], ..Default::default() }).collect();
            nn.result = Some(Outcome { score: [4, 0], log, ..Default::default() });
            let _ = i;
        }
        let (_, w2) = knows(&c, &rival).unwrap_or((1, 0.0));
        assert!(w2 < 0.5, "old news ({w2})");
        // the taunt before you meet, once
        c.nights.retain(|n| n.state == "done" || n.vs == rival);
        taunts(&mut c);
        taunts(&mut c);
        let next = c.next_night().map(|n| n.vs.clone());
        if next.as_deref() == Some(rival.as_str()) {
            assert_eq!(c.messages.iter().filter(|m| m.key.starts_with("kick.irc.taunt.")).count(), 1);
        }
    }

    #[test]
    fn a_clan_that_takes_in_your_kicked_players_stays_at_seven() {
        let mut c = career();
        let to = new_clan(&c).unwrap();
        // every one of yours kicked with a revenge in him goes to them: after a few, they let go
        let mut joined = vec![];
        for _ in 0..12 {
            let Some(id) = mine(&c).first().cloned() else { break };
            if let Some(p) = c.player_mut(&id) {
                p.feel = -5;
                p.morale = 5;
                p.stats.aim = 99;
                p.stats.aggression = 99;
            }
            if kick(&mut c, &id, false).unwrap() == "revenge" {
                joined.push(id);
            }
            // (your clan topped up again, so there's someone to kick)
            let trial: Vec<String> = c.players.iter().filter(|p| p.clan == super::super::tryouts::TRIAL).map(|p| p.id.clone()).take(2).collect();
            let me = c.clan.id.clone();
            for t in trial {
                if let Some(p) = c.player_mut(&t) {
                    p.clan = me.clone();
                }
            }
            assert!(c.players.iter().filter(|p| p.clan == to).count() <= CLAN_MAX);
        }
        assert!(joined.len() >= 3, "{joined:?}");
        let let_go: Vec<&Player> = c.players.iter().filter(|p| p.extra.get("left").is_some_and(|l| l["why"] == "released" && l["from"] == to.as_str())).collect();
        assert!(!let_go.is_empty(), "someone was let go");
        assert!(c.messages.iter().any(|m| m.key == "kick.irc.released" && m.chan == "#find-a-scrim"));
        // his five still play for them
        assert_eq!(super::super::season::five(&c, &to).len(), 5);
    }

    #[test]
    fn a_short_clan_opens_tryouts() {
        let mut c = career();
        for id in c.players.iter().filter(|p| p.clan == c.clan.id).map(|p| p.id.clone()).collect::<Vec<_>>().into_iter().take(3) {
            kick(&mut c, &id, true).unwrap();
        }
        assert!(super::super::tryouts::open(&c));
        assert!(c.players.iter().any(|p| p.clan == super::super::tryouts::TRIAL));
    }
}
