//! Poaching and transfers (CAREER-PLAN.md additions, item 9): an optional opportunity, never a
//! surprise.
//!
//! - **Your star** (your best player, never you) can only be poached when he's unhappy (morale or
//!   how he feels about you at -2 or lower), and only after a **warning week**: first a rumor in
//!   #clan and on the forum, then, if he's still unhappy a week later, a bigger clan's offer (one
//!   question). Nothing before week 2 or after the roster lock (week 6; week 4 in a short
//!   season, length.rs).
//! - **Loyalty** = how he feels + morale + his memories' weights + seasons with you; **pull** =
//!   how much stronger their clan is, and the money. Your answers: talk to him (he stays when
//!   loyalty beats pull, else he goes anyway), the fund pays him (always stays, -$20) or let him
//!   go (a fee in, he joins them, the rivalry heats).
//! - **Theirs**: you can approach another clan's player: ask quietly (free) or make an offer
//!   ($10). He comes to Tryouts as a candidate if he's interested; found out, that clan turns
//!   down scrims with you for two weeks. Once a week, not after the roster lock.
//!
//! State: player extra "warned" (week), career extra "transfers" {offer {who, from, fee, week},
//! held, approached (week), cold {clan: until week}, log [..]}.

use super::events;
use super::save::{Career, Player};
use serde_json::{json, Value};

/// The roster lock in a normal season (a short one's: `length::lock_week`)
pub const LOCK_WEEK: u32 = 6;
pub const PAY: i32 = 20;
pub const APPROACH: i32 = 10;
pub const FEE: i32 = 25;
pub const COLD_WEEKS: u32 = 2;

fn st(c: &Career) -> Value {
    c.extra.get("transfers").filter(|v| v.is_object()).cloned().unwrap_or_else(|| json!({}))
}

fn st_mut(c: &mut Career) -> &mut Value {
    let v = c.extra.entry("transfers").or_insert_with(|| json!({}));
    if !v.is_object() {
        *v = json!({});
    }
    v
}

fn power(p: &Player) -> u32 {
    let s = &p.stats;
    s.aim as u32 * 2 + s.reflexes as u32 + s.nerve as u32
}

/// Your star: your best player (not you)
pub fn star(c: &Career) -> Option<String> {
    let me = &c.clan.id;
    // (poaching never targets a person's player: co-op)
    c.players.iter().filter(|p| &p.clan == me && !super::coop::is_human(p)).max_by_key(|p| power(p)).map(|p| p.id.clone())
}

pub fn unhappy(p: &Player) -> bool {
    p.morale <= -2 || p.feel <= -2
}

/// How much he wants to stay
pub fn loyalty(c: &Career, p: &Player) -> i32 {
    let mem: i32 = p.memories.iter().map(|m| m.weight as i32).sum::<i32>().clamp(-6, 6);
    let seasons = p.extra.get("seasons").and_then(|v| v.as_u64()).unwrap_or(0) as i32;
    let _ = c;
    p.feel as i32 + p.morale as i32 + mem + seasons.min(4)
}

/// How much the other clan pulls (their strength over yours, in steps)
pub fn pull(c: &Career, from: &str) -> i32 {
    let ours = super::quick::strength(&super::season::five(c, &c.clan.id));
    let theirs = super::quick::strength(&super::season::five(c, from));
    (((theirs - ours) * 20.0).round() as i32).clamp(0, 6) + 1
}

fn locked(c: &Career) -> bool {
    c.week > super::length::lock_week(c)
}

/// A match week: a warning first; a week later, still unhappy, an offer (returns the one to
/// ask: the star and the question's values). Also: clans that found you out go cold.
pub fn after_week(c: &mut Career) -> Option<(String, Value)> {
    cool_scrims(c);
    if !events::feature(c, "transfers") || !events::on(c, "transfer") {
        return None;
    }
    // an offer held from last week (a question was already asked then); not once the rosters are
    // locked: it lapses (K-28)
    if st(c)["held"].as_bool() == Some(true) && locked(c) {
        st_mut(c)["held"] = json!(false);
        if let Some(o) = st_mut(c).as_object_mut() {
            o.remove("offer");
        }
    }
    if st(c)["held"].as_bool() == Some(true) {
        if let Some(o) = st(c)["offer"].as_object().cloned() {
            st_mut(c)["held"] = json!(false);
            let who = o.get("who").and_then(|v| v.as_str()).unwrap_or("").to_string();
            return Some((who, Value::Object(o)));
        }
    }
    if c.week < 2 || locked(c) || st(c)["offer"].is_object() {
        return None;
    }
    let who = star(c)?;
    let p = c.player(&who)?.clone();
    let w = events::abs_week(c);
    if !unhappy(&p) {
        if let Some(pm) = c.player_mut(&who) {
            pm.extra.remove("warned");
        }
        return None;
    }
    let warned = p.extra.get("warned").and_then(|v| v.as_u64()).map(|v| v as u32);
    // (a clan of your region: another region's best never poaches, regions.rs)
    let from = c.others.iter().filter(|o| !super::regions::abroad(o)).map(|o| o.id.clone()).filter(|o| c.players.iter().any(|x| &x.clan == o)).max_by(|a, b| {
        let sa = super::quick::strength(&super::season::five(c, a));
        let sb = super::quick::strength(&super::season::five(c, b));
        sa.total_cmp(&sb)
    })?;
    match warned {
        None => {
            // the warning: a rumor, nothing to answer
            if let Some(pm) = c.player_mut(&who) {
                pm.extra.insert("warned".into(), json!(w));
            }
            let them = c.clan_name(&from);
            super::story::say(c, "#clan", "*", "more.irc.poachRumor", json!({"name": p.name, "them": them}), "");
            if events::on(c, "drama") {
                super::site::forum(c, &format!("rumor{w}"), "*", "more.forum.rumor.0", json!({"name": p.name, "them": them}));
            }
            None
        }
        Some(at) if w > at && events::happens(c, "transfer", &format!("offer/{who}"), 60) => {
            let them = c.clan_name(&from);
            let a = json!({"who": who, "name": p.name, "from": from, "them": them, "fee": FEE, "pay": PAY, "week": w});
            st_mut(c)["offer"] = a.clone();
            Some((who, a))
        }
        _ => None,
    }
}

/// The offer couldn't be asked this week (one question a week): it's asked next week
pub fn hold(c: &mut Career) {
    st_mut(c)["held"] = json!(true);
}

/// The default answer: the fund pays when it can, else a talk
pub fn default_answer(c: &Career, _who: &str) -> usize {
    if c.fund >= PAY {
        1
    } else {
        0
    }
}

/// The answer: 0 talk to him, 1 the fund pays him, 2 let him go
pub fn answered(c: &mut Career, who: &str, choice: usize) {
    let Some(o) = st(c)["offer"].as_object().cloned() else { return };
    let from = o.get("from").and_then(|v| v.as_str()).unwrap_or("").to_string();
    st_mut(c).as_object_mut().map(|m| m.remove("offer"));
    let Some(p) = c.player(who).cloned() else { return };
    let stays = match choice {
        0 => loyalty(c, &p) >= pull(c, &from),
        1 if c.fund >= PAY => {
            c.fund -= PAY;
            super::money::ledger(c, json!({"key": "more.money.keepStar", "who": who, "amount": -PAY}));
            true
        }
        1 => loyalty(c, &p) >= pull(c, &from),
        _ => false,
    };
    log(c, json!({"who": who, "name": p.name, "from": from, "stayed": stays, "choice": choice}));
    if stays {
        if let Some(pm) = c.player_mut(who) {
            pm.extra.remove("warned");
            pm.morale = (pm.morale + 2).clamp(-5, 5);
        }
        super::story::say(c, "#clan", who, "more.irc.starStays", json!({}), "");
        return;
    }
    // he goes: a fee in, he plays for them now, the rivalry heats
    c.fund += FEE;
    super::money::ledger(c, json!({"key": "more.money.transferFee", "who": who, "amount": FEE}));
    if let Some(pm) = c.player_mut(who) {
        pm.clan = from.clone();
        pm.bench = false;
        pm.extra.remove("warned");
        pm.extra.insert("formerly".into(), json!(true));
    }
    // (he starts for them: their weakest goes to the bench, so they're still five; L-01)
    super::season::bench_extra(c, &from, who);
    super::tryouts::fill_starters(c);
    // (short of players now: Tryouts open again, as after a kick; K-28)
    if super::tryouts::signed(c) < super::tryouts::need(c) {
        super::tryouts::reopen(c);
    }
    super::rivalry::add(c, &from, 15, "more.rivalry.why.poached");
    let them = c.clan_name(&from);
    super::story::say(c, "#clan", "*", "more.irc.starLeft", json!({"name": p.name, "them": them}), "");
    if events::feature(c, "news") {
        super::site::news(c, "more.news.transfer", json!({"name": p.name, "them": them, "us": c.clan.name}));
    }
}

fn log(c: &mut Career, v: Value) {
    let s = st_mut(c);
    if !s["log"].is_array() {
        s["log"] = json!([]);
    }
    if let Some(a) = s["log"].as_array_mut() {
        a.push(v);
        let n = a.len();
        if n > 20 {
            a.drain(..n - 20);
        }
    }
}

/// You approach another clan's player: quietly (free) or with an offer ($10). Returns "yes"
/// (he comes to Tryouts as a candidate), "no" or "foundOut" (no, and his clan goes cold on you).
pub fn approach(c: &mut Career, player: &str, quiet: bool) -> Result<String, String> {
    if !events::feature(c, "transfers") {
        return Err(crate::i18n::Msg::new("more.transfersOff", "Transfers are off in this career's Living world settings.").en());
    }
    if locked(c) {
        return Err(crate::i18n::Msg::new("more.rosterLocked", "Rosters are locked after week {{week}}.").arg("week", super::length::lock_week(c)).en());
    }
    let w = events::abs_week(c);
    if st(c)["approached"].as_u64() == Some(w as u64) {
        return Err(crate::i18n::Msg::new("more.oneApproach", "One approach a week.").en());
    }
    let me = c.clan.id.clone();
    let p = c.player(player).filter(|p| p.clan != me && p.clan != super::tryouts::TRIAL && !p.clan.is_empty()).cloned().ok_or_else(|| crate::i18n::Msg::new("more.noSuchTarget", "That player isn't in another clan.").en())?;
    if super::tryouts::full(c) {
        return Err(super::tryouts::full_msg(c));
    }
    if !quiet && c.fund < APPROACH {
        return Err(crate::i18n::Msg::new("more.approachFund", "The clan fund can't pay for an offer.").en());
    }
    st_mut(c)["approached"] = json!(w);
    if !quiet {
        c.fund -= APPROACH;
        super::money::ledger(c, json!({"key": "more.money.approach", "who": player, "amount": -APPROACH}));
    }
    // interest: an unhappy player, a stronger clan (yours) and an offer help
    let ours = super::quick::strength(&super::season::five(c, &me));
    let theirs = super::quick::strength(&super::season::five(c, &p.clan));
    let chance: i32 = 15 + if unhappy(&p) { 30 } else { 0 } + if ours > theirs { 20 } else { 0 } + if quiet { 0 } else { 15 };
    let r = (events::roll(c, &format!("approach/{player}")) % 100) as i32;
    let found = (events::roll(c, &format!("found/{player}")) % 100) < if quiet { 15 } else { 30 };
    let answer = if r < chance {
        // he comes to Tryouts, and his clan finds a stand-in so it's still five (L-02: it played a
        // man short for good)
        super::era::new_talent(c, &p.clan, player);
        if let Some(pm) = c.player_mut(player) {
            pm.extra.insert("fromClan".into(), json!(pm.clan.clone()));
            pm.clan = super::tryouts::TRIAL.into();
            pm.bench = false;
            pm.extra.insert("line".into(), json!(0));
            pm.extra.insert("cond".into(), json!(""));
            pm.extra.insert("known".into(), json!("report"));
        }
        super::rivalry::add(c, &p.clan, 8, "more.rivalry.why.poachedTheirs");
        "yes"
    } else if found {
        let until = w + super::length::span(c, COLD_WEEKS);
        let s = st_mut(c);
        if !s["cold"].is_object() {
            s["cold"] = json!({});
        }
        s["cold"][&p.clan] = json!(until);
        super::rivalry::add(c, &p.clan, 5, "more.rivalry.why.approach");
        "foundOut"
    } else {
        "no"
    };
    log(c, json!({"approach": player, "name": p.name, "clan": p.clan, "quiet": quiet, "answer": answer}));
    Ok(answer.into())
}

/// Whether a clan turns down scrims with you now (it found out you approached its player)
pub fn cold(c: &Career, clan: &str) -> bool {
    st(c)["cold"][clan].as_u64().is_some_and(|u| events::abs_week(c) < u as u32)
}

/// A clan gone cold: your next scrims against it find another partner
fn cool_scrims(c: &mut Career) {
    let cold: Vec<String> = c.others.iter().map(|o| o.id.clone()).filter(|o| cold(c, o)).collect();
    if cold.is_empty() {
        return;
    }
    let pool: Vec<String> = c.others.iter().filter(|o| !super::regions::abroad(o)).map(|o| o.id.clone()).filter(|o| !cold.contains(o)).collect();
    if pool.is_empty() {
        return;
    }
    for i in 0..c.nights.len() {
        let n = &c.nights[i];
        if n.kind == "scrim" && n.state == "next" && cold.contains(&n.vs) {
            let next_vs = c.nights.iter().skip(i).find(|x| x.kind == "match").map(|x| x.vs.clone()).unwrap_or_default();
            if let Some(p) = pool.iter().find(|p| **p != next_vs) {
                c.nights[i].vs = p.clone();
            }
        }
    }
}

pub fn view(c: &Career) -> Value {
    let s = st(c);
    let star = star(c);
    let warned = star.as_ref().and_then(|id| c.player(id)).and_then(|p| p.extra.get("warned").cloned());
    // (the page's bars: his loyalty, and the pull of the clan that made the offer; he stays after a
    // talk when loyalty >= pull)
    let loy = star.as_ref().and_then(|id| c.player(id)).map(|p| loyalty(c, p));
    let pul = s["offer"]["from"].as_str().map(|f| pull(c, f));
    json!({
        "loyalty": loy, "pull": pul,
        "on": events::feature(c, "transfers"),
        "locked": locked(c), "lockWeek": super::length::lock_week(c),
        "star": star, "warned": warned,
        "offer": s["offer"].clone(),
        "approachedThisWeek": s["approached"].as_u64() == Some(events::abs_week(c) as u64),
        "cold": s["cold"].clone(),
        "log": s["log"].clone(),
        "costs": {"pay": PAY, "approach": APPROACH, "fee": FEE},
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn career() -> Career {
        let mut c = crate::career::new_career("tr1", "cstrike", 1);
        events::set_world(&mut c, "full", &serde_json::Map::new()).unwrap();
        events::set(&mut c, "lots", &[]).unwrap();
        c.week = 3;
        c.fund = 40;
        c
    }

    #[test]
    fn happy_star_is_never_poached() {
        let mut c = career();
        for _ in 0..4 {
            assert!(after_week(&mut c).is_none());
            c.week += 1;
            if c.week > LOCK_WEEK {
                c.week = 3;
            }
        }
        assert!(st(&c)["offer"].is_null());
    }

    #[test]
    fn warning_week_comes_first_then_maybe_an_offer() {
        let mut c = career();
        let star = star(&c).unwrap();
        c.player_mut(&star).unwrap().morale = -4;
        assert!(after_week(&mut c).is_none(), "the first week only warns");
        assert!(c.player(&star).unwrap().extra.contains_key("warned"));
        let mut offered = None;
        for _ in 0..3 {
            c.week += 1;
            if let Some(o) = after_week(&mut c) {
                offered = Some(o);
                break;
            }
        }
        let (who, a) = offered.expect("lots of events, unhappy: an offer within three weeks");
        assert_eq!(who, star);
        let from = a["from"].as_str().unwrap().to_string();
        // the fund pays: he stays
        answered(&mut c, &who, 1);
        assert_eq!(c.fund, 40 - PAY);
        assert_eq!(c.player(&star).unwrap().clan, c.clan.id);
        // let go: he joins them, a fee in
        st_mut(&mut c)["offer"] = a.clone();
        answered(&mut c, &who, 2);
        assert_eq!(c.player(&star).unwrap().clan, from);
        assert_eq!(c.fund, 40 - PAY + FEE);
        assert!(super::super::rivalry::heat(&c, &from) >= 15);
    }

    #[test]
    fn a_star_let_go_reopens_tryouts_and_a_held_offer_lapses_at_the_lock() {
        // (K-28: three left, no Recruit page, every night refused)
        let mut c = career();
        let star = star(&c).unwrap();
        let mine: Vec<String> = c.players.iter().filter(|p| p.clan == c.clan.id && p.id != star).map(|p| p.id.clone()).collect();
        // (the bench player gone already: letting the star go leaves the clan short)
        let bench = c.players.iter().find(|p| p.clan == c.clan.id && p.bench).map(|p| p.id.clone());
        if let Some(b) = bench {
            c.player_mut(&b).unwrap().clan = "left".into();
        }
        let from = c.others[0].id.clone();
        st_mut(&mut c)["offer"] = json!({"who": star, "from": from});
        answered(&mut c, &star, 2);
        assert!(super::super::tryouts::signed(&c) < super::super::tryouts::NEED, "{mine:?}");
        assert!(super::super::tryouts::open(&c), "Tryouts open again");
        // a held offer past the lock goes
        let mut h = career();
        st_mut(&mut h)["offer"] = json!({"who": star, "from": from});
        st_mut(&mut h)["held"] = json!(true);
        h.week = LOCK_WEEK + 1;
        assert!(after_week(&mut h).is_none());
        assert!(st(&h)["offer"].is_null());
    }

    #[test]
    fn approaches_once_a_week_and_never_after_the_lock() {
        let mut c = career();
        let target = c.players.iter().find(|p| p.clan != c.clan.id && !p.clan.is_empty()).unwrap().id.clone();
        let a = approach(&mut c, &target, true).unwrap();
        assert!(["yes", "no", "foundOut"].contains(&a.as_str()));
        assert!(approach(&mut c, &target, true).is_err(), "one a week");
        c.week = LOCK_WEEK + 1;
        assert!(approach(&mut c, &target, false).is_err(), "rosters locked");
    }

    #[test]
    fn view_shows_loyalty_and_the_offers_pull() {
        let mut c = career();
        let v = view(&c);
        assert!(v["loyalty"].is_i64(), "the star's loyalty");
        assert!(v["pull"].is_null(), "no offer, no pull");
        let from = c.others[0].id.clone();
        st_mut(&mut c)["offer"] = json!({"who": star(&c), "from": from});
        let p = view(&c)["pull"].as_i64().unwrap();
        assert!((1..=7).contains(&p));
    }
}
