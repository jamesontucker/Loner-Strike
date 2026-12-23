//! The Career additions in the night flow (CAREER-PLAN.md "Additions approved 2026-12-09").
//!
//! One place that calls the extras after a night and before one starts, so mod.rs only gets a
//! few hooks:
//! - `before_start`: our unanswered questions take their default (they never block a night), then
//!   every rest night before the night passes by itself (own pace: a rest night is never a wait).
//! - `after_night`: tiredness, gear, the crowd, the site, rivalries, looks, claims; on a match week
//!   the week's extras (gear comfort, cooling rivalries, verdicts, the sponsor patch, cups,
//!   transfers, pickups) and at most one question for the week.
//! - `answered`: what our questions' answers change (story.rs calls it from `answer`).
//! - `act`: the one route's actions (`POST /api/career/:id/more {do, ...}`).
//! - `view`: everything the page shows ("more" in the career view).
//!
//! Every extra respects the Living world settings (events.rs `feature`/`on`).

use super::events;
use super::save::{Career, Event, Night, Outcome};
use serde_json::{json, Value};

/// Our questions (texts under more.events.<id>; choices in story.rs)
pub const OURS: &[&str] = &["pcBroke", "lifeAway", "claimDemo", "sponsorOffer", "poachOffer", "pickupFind"];

pub fn ours(id: &str) -> bool {
    OURS.contains(&id)
}

/// Asks one of our questions if nothing was asked this week (at most one a week). Returns
/// whether it was asked.
fn ask(c: &mut Career, id: &str, who: &str, chan: &str, a: Value, night: &str) -> bool {
    // (the most pressing of the night's questions: story.rs trim_asks makes room for it)
    if !events::may_ask(c) {
        return false;
    }
    super::story::ask(c, id, who, chan, a, night);
    events::asked(c);
    true
}

/// The answer a question takes when it isn't answered before the next night starts
pub fn default_choice(c: &Career, e: &Event) -> usize {
    match e.id.as_str() {
        "pcBroke" => super::gear::default_answer(c),
        "claimDemo" => super::accuse::default_answer(c),
        "poachOffer" => super::transfers::default_answer(c, &e.who),
        // lifeAway: take the time; sponsorOffer: yes; pickupFind: invite him to a tryout
        _ => 0,
    }
}

/// What an answer to one of ours changes (story::answer has said the lines and moved feelings)
pub fn answered(c: &mut Career, e: &Event, choice: usize) {
    match e.id.as_str() {
        "pcBroke" => super::gear::answered(c, &e.who, choice),
        "lifeAway" => super::life::answered(c, &e.who, choice),
        "claimDemo" => super::accuse::answered(c, choice),
        "sponsorOffer" => super::rep::sponsor_answered(c, choice),
        "poachOffer" => super::transfers::answered(c, &e.who, choice),
        "pickupFind" => super::pickup::answered(c, e, choice),
        _ => {}
    }
}

/// Before a night starts (play, watch, skip or the clock): our open questions take their
/// default, and the rest nights before it pass (own pace). Returns how many rest nights passed.
pub fn before_start(c: &mut Career, night: &str) -> usize {
    default_answers(c);
    super::rest::pass_before(c, night)
}

/// Our unanswered questions take their defaults (the lines are said as if you'd clicked), and so
/// do the Locker room deck's (deck.rs)
pub fn default_answers(c: &mut Career) {
    super::deck::default_answers(c);
    for i in 0..c.events.len() {
        let e = c.events[i].clone();
        if e.answer.is_none() && ours(&e.id) {
            let ch = default_choice(c, &e);
            let _ = super::story::answer(c, i, ch);
        }
    }
}

/// The night after `night` (the next one not done)
fn next_after<'a>(c: &'a Career, night: &str) -> Option<&'a Night> {
    c.nights.iter().skip_while(|n| n.id != night).skip(1).find(|n| n.state != "done")
}

/// After one of your nights (finish_night calls it last, with the result)
pub fn after_night(c: &mut Career, n: &Night, o: &Outcome) {
    if n.kind == super::rest::KIND {
        return;
    }
    if events::feature(c, "burnout") {
        super::rest::after_night(c, n, o);
    }
    super::gear::after_night(c);
    // (a no-show or a forfeit wasn't played out: no growth, crowd rating, rivalry heat, star or
    // bench grumbling from it; the site says what it was; the week and the cup go on: story::given)
    let given = super::story::given(o);
    if !given {
        grow_into_potential(c, n, o);
    }
    if matches!(n.kind.as_str(), "match" | "cup" | "lan") {
        let sponsor_due = !given && events::feature(c, "hltv") && super::rep::after_night(c, n, o);
        if !given {
            super::rivalry::after_night(c, n, o);
            super::looks::after_night(c, n, o);
        }
        if events::feature(c, "site") {
            super::site::after_night(c, n, o);
        }
        if n.kind == "cup" {
            super::cups::after_my_night(c, n, o);
        }
        if n.kind == "match" {
            if !given {
                restless_bench(c, n, o);
            }
            match_week(c, n, o, sponsor_due);
        }
    }
    // the night before a match: maybe a PC breaks (said ahead, one question or a quiet fix)
    if let Some(next) = next_after(c, &n.id).filter(|x| x.kind == "match").map(|x| x.id.clone()) {
        if let Some((who, fixed)) = super::gear::maybe_break(c, &next) {
            if !fixed {
                let name = c.player(&who).map(|p| p.name.clone()).unwrap_or_default();
                if !ask(c, "pcBroke", &who, &who, json!({"name": name, "repair": super::gear::REPAIR}), &next) {
                    // (a question already this week: the sensible default, said in one line)
                    let ch = super::gear::default_answer(c);
                    super::gear::answered(c, &who, ch);
                    super::story::say(c, "#clan", &who, &format!("more.irc.pcBrokeDefault.{ch}"), json!({}), &next);
                }
            }
        }
    }
    super::rivalry::banter(c);
    // the league forum: the week's threads, then this match's (scene.rs)
    super::scene::week(c);
    super::scene::after_night(c, n, o);
}

/// Made and imported players grow toward their potential with nights played (budget.rs)
fn grow_into_potential(c: &mut Career, n: &Night, o: &Outcome) {
    let steps = if n.extra.get("practice").is_some() || n.kind == "dryrun" || n.kind == "tryout" { 1 } else { 2 };
    let played: Vec<String> = o.teams[0].iter().map(|l| l.id.clone()).collect();
    for p in c.players.iter_mut().filter(|p| played.contains(&p.id) && p.extra.contains_key("potential")) {
        super::budget::grow(p, steps);
    }
}

/// Only five play a match: a benchwarmer who hasn't played three matches running loses a little
/// morale (a big roster has a cost); one who plays starts counting again. Player extra
/// "benchRun".
pub const RESTLESS_AFTER: u64 = 3;

fn restless_bench(c: &mut Career, n: &Night, o: &Outcome) {
    let me = c.clan.id.clone();
    let played: Vec<String> = o.teams[0].iter().map(|l| l.id.clone()).collect();
    let away: Vec<String> = c.players.iter().filter(|p| p.clan == me && super::life::away(c, p, "match")).map(|p| p.id.clone()).collect();
    let mut restless = Vec::new();
    // (benchwarmer morale is for bots only: co-op)
    for p in c.players.iter_mut().filter(|p| p.clan == me && !super::coop::is_human(p)) {
        if played.contains(&p.id) || away.contains(&p.id) {
            p.extra.remove("benchRun");
            continue;
        }
        let run = p.extra.get("benchRun").and_then(|v| v.as_u64()).unwrap_or(0) + 1;
        if run >= RESTLESS_AFTER {
            p.morale = (p.morale - 1).clamp(-5, 5);
            p.extra.insert("benchRun".into(), json!(1));
            restless.push(p.id.clone());
        } else {
            p.extra.insert("benchRun".into(), json!(run));
        }
    }
    // (one line at most, not one per player)
    if let Some(id) = restless.first() {
        super::story::say(c, "#clan", id, "more.irc.benchRestless", json!({}), &n.id);
    }
}

/// A match week is over (c.week already moved on): the week's extras, then at most one question
fn match_week(c: &mut Career, n: &Night, o: &Outcome, sponsor_due: bool) {
    let nid = n.id.clone();
    super::gear::after_week(c);
    super::rivalry::after_week(c, &n.vs);
    super::accuse::after_week(c);
    super::looks::sync_sponsor(c);
    super::cups::after_week(c);
    super::pickup::after_week(c);
    // one question for the week, the most pressing first
    if let Some(who) = super::accuse::maybe(c, n, o) {
        let name = c.player(&who).map(|p| p.name.clone()).unwrap_or_default();
        let a = json!({"name": name, "vs": c.clan_name(&n.vs), "demo": super::accuse::has_demo(c)});
        if !ask(c, "claimDemo", &who, "#clan", a, &nid) {
            let ch = super::accuse::default_answer(c);
            super::accuse::answered(c, ch);
        }
    }
    if let Some((who, a)) = super::transfers::after_week(c) {
        if !ask(c, "poachOffer", &who, &who, a, &nid) {
            // (asked later: the offer waits a week)
            super::transfers::hold(c);
        }
    }
    if events::may_ask(c) && events::feature(c, "life") {
        if let Some((who, why)) = super::life::maybe(c, &nid) {
            let name = c.player(&who).map(|p| p.name.clone()).unwrap_or_default();
            super::story::say(c, &who, &who, &format!("more.irc.life.{why}"), json!({}), &nid);
            if !ask(c, "lifeAway", &who, &who, json!({"name": name, "why": why}), &nid) {
                super::life::answered(c, &who, 0);
            }
        }
    }
    if sponsor_due && events::may_ask(c) {
        let who = super::story::voice(c, "ethan", "vet");
        ask(c, "sponsorOffer", &who, "#clan", json!({"pays": super::rep::LOCAL_PAYS}), &nid);
    }
    if events::may_ask(c) {
        if let Some((who, a)) = super::pickup::found(c) {
            ask(c, "pickupFind", &who, "#pickup", a, &nid);
        }
    }
}

/// The route's actions. Returns a short result for the page (the page reloads the view).
pub fn act(c: &mut Career, req: &Value, now: u64) -> Result<Value, String> {
    let s = |k: &str| req[k].as_str().unwrap_or("").to_string();
    let bad = || crate::i18n::Msg::new("career.badMore", "That isn't something the clan can do here.").en();
    match req["do"].as_str().unwrap_or("") {
        "rest" => super::rest::rest_now(c).map(|id| json!({"rested": id})),
        "restInstead" => super::rest::rest_instead(c, &s("night")).map(|_| json!({})),
        "buy" => {
            let what = s("what");
            if super::gear::ITEMS.iter().any(|i| i.id == what) {
                super::gear::buy(c, &what, &s("who"))?;
            } else {
                super::looks::buy(c, &what)?;
            }
            Ok(json!({"fund": c.fund}))
        }
        "events" => {
            let off: Vec<String> = req["off"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            events::set(c, &s("freq"), &off).map(|_| json!({}))
        }
        "world" => {
            let f = req["features"].as_object().cloned().unwrap_or_default();
            let was = events::preset(c);
            let r = events::set_world(c, &s("preset"), &f).map(|_| json!({}));
            // (a new preset sets every game feel row too: feel.rs)
            if r.is_ok() && events::preset(c) != was {
                super::feel::preset_changed(c);
            }
            r
        }
        "site" => super::site::set_custom(c, &req["custom"]).map(|_| json!({})),
        "siteFile" => {
            use base64::Engine;
            let data = base64::engine::general_purpose::STANDARD.decode(s("data").as_bytes()).map_err(|_| bad())?;
            let dir = super::save::dir(&c.id);
            super::site::save_file(c, &dir, &s("kind"), &s("name"), &data).map(|f| json!({"file": f}))
        }
        "siteFileRemove" => {
            let dir = super::save::dir(&c.id);
            super::site::remove_file(c, &dir, &s("kind")).map(|_| json!({}))
        }
        "siteMute" => super::site::set_muted(req["on"].as_bool().unwrap_or(true)).map(|_| json!({})),
        "siteDelete" => super::site::delete(c, &s("what"), req["index"].as_u64().unwrap_or(u64::MAX) as usize).map(|_| json!({})),
        "claimThem" => super::accuse::claim_them(c, &s("clan")).map(|_| json!({})),
        "cupJoin" => super::cups::join(c, &s("cup"), now).map(|_| json!({})),
        "cupSkip" => super::cups::skip(c, &s("cup")).map(|_| json!({})),
        "poach" => super::transfers::approach(c, &s("player"), req["quiet"].as_bool().unwrap_or(true)).map(|v| json!({"answer": v})),
        "pickupInvite" => super::pickup::invite(c, &s("player")).map(|_| json!({})),
        // a player of your clan's mic habit: "loves", "sometimes", "rarely", or "auto" (worked out from him)
        "mic" => {
            let habit = s("habit");
            if habit != "auto" && !crate::botvoice::HABITS.contains(&habit.as_str()) {
                return Err(bad());
            }
            let clan = c.clan.id.clone();
            let p = c.players.iter_mut().find(|p| p.id == s("player") && p.clan == clan).ok_or_else(bad)?;
            if habit == "auto" {
                p.extra.remove("mic");
            } else {
                p.extra.insert("mic".into(), json!(habit));
            }
            Ok(json!({"mic": super::night::player_mic(p)}))
        }
        _ => Err(bad()),
    }
}

/// Everything the page shows
pub fn view(c: &Career) -> Value {
    let open: Vec<Value> = c.events.iter().filter(|e| e.answer.is_none() && ours(&e.id)).map(|e| json!({"id": e.id, "who": e.who, "default": default_choice(c, e), "choices": super::story::choices(&e.id).len()})).collect();
    json!({
        "events": events::view(c),
        "world": events::world_view(c),
        "open": open,
        "rest": super::rest::view(c),
        "gear": super::gear::view(c),
        "life": super::life::view(c),
        "rivalry": super::rivalry::view(c),
        "rep": super::rep::view(c),
        "looks": super::looks::view(c),
        "site": super::site::view(c),
        "accuse": super::accuse::view(c),
        "cups": super::cups::view(c),
        "transfers": super::transfers::view(c),
        "pickup": super::pickup::view(c),
        "budget": super::budget::view(c),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career as cr;

    /// Plays nights with the quick model the way Skip does, answering the old Locker room
    /// questions with their first choice and leaving ours alone (they must never block)
    fn play_season(c: &mut Career, nights: usize) -> Vec<(u32, String)> {
        let mut ours_asked = Vec::new();
        for _ in 0..nights {
            for i in 0..c.events.len() {
                if c.events[i].answer.is_none() && !super::ours(&c.events[i].id) {
                    let _ = cr::story::answer(c, i, 0);
                }
            }
            let Some(n) = c.nights.iter().find(|n| n.state != "done" && n.kind != cr::rest::KIND).cloned() else { break };
            let before = c.events.len();
            let started = cr::ready_to_start(c, &n.id, "quick", false).map(|x| x.clone());
            let n = started.unwrap_or_else(|e| panic!("night {} blocked: {e}", n.id));
            let o = cr::quick_night(c, &n);
            cr::finish_night(c, &n, o);
            for e in &c.events[before.min(c.events.len())..] {
                if super::ours(&e.id) {
                    ours_asked.push((events::abs_week(c), e.id.clone()));
                }
            }
        }
        ours_asked
    }

    /// The Playwright fixtures for the Career additions' screens (app/ui/tests/fixtures/career/more-*.json):
    /// real views from seasons played with the quick model. `cargo test career_more_fixtures -- --ignored`
    #[test]
    #[ignore]
    fn career_more_fixtures() {
        let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/tests/fixtures/career");
        std::fs::create_dir_all(&out).unwrap();
        let put = |name: &str, v: Value| std::fs::write(out.join(format!("{name}.json")), serde_json::to_string_pretty(&v).unwrap() + "\n").unwrap();
        let fresh = cr::new_career("c-20430-m1", "cstrike", 1_765_000_000);
        put("more-fresh", cr::view(&fresh, None));
        // a Full world on Lots, half a season in, with the clan's own MP3 on the site
        let mut f = cr::new_career("c-20430-m2", "cstrike", 1_765_000_000);
        events::set_world(&mut f, "full", &serde_json::Map::new()).unwrap();
        events::set(&mut f, "lots", &[]).unwrap();
        f.fund = 120;
        play_season(&mut f, 9);
        let dir = std::env::temp_dir().join(format!("ls-more-fixtures-{}", std::process::id()));
        cr::site::save_file(&mut f, &dir, "music", "Dust2 Anthem (bH remix).mp3", b"ID3\x03\x00fixture").unwrap();
        cr::site::set_custom(&mut f, &json!({"theme": "camo", "title": "", "slogan": "", "music": {"on": true}})).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        put("more-full", cr::view(&f, None));
        // a Focused world (core only) and a Custom world
        let mut fo = cr::new_career("c-20430-m3", "cstrike", 1_765_000_000);
        events::set_world(&mut fo, "focused", &serde_json::Map::new()).unwrap();
        put("more-focused", cr::view(&fo, None));
        let mut cw = cr::new_career("c-20430-m4", "cstrike", 1_765_000_000);
        cw.extra.insert("customWorld".into(), json!(true));
        put("more-custom", cr::view(&cw, None));
    }

    #[test]
    fn rest_nights_are_in_the_calendar_and_never_a_wait() {
        let mut c = cr::new_career("more1", "cstrike", 1);
        let rests = c.nights.iter().filter(|n| n.kind == cr::rest::KIND).count();
        assert!(rests > 0, "Standard: burnout on, a rest night before each week's scrim");
        let first_rest = c.nights.iter().position(|n| n.kind == cr::rest::KIND).unwrap();
        let after = c.nights[first_rest + 1..].iter().find(|n| n.state != "done").unwrap().id.clone();
        // starting the night after it passes it by itself (own pace)
        let skipped = c.nights[..first_rest].iter().filter(|n| n.state != "done").map(|n| n.id.clone()).collect::<Vec<_>>();
        for id in skipped {
            c.night_mut(&id).unwrap().state = "done".into();
        }
        assert!(cr::ready_to_start(&mut c, &after, "quick", false).is_ok());
        assert_eq!(c.nights[first_rest].state, "done");
        assert_eq!(c.nights[first_rest].how, "rested");
        // a rest night itself isn't played
        let next_rest = c.nights.iter().find(|n| n.kind == cr::rest::KIND && n.state != "done").map(|n| n.id.clone());
        if let Some(r) = next_rest {
            assert!(cr::ready_to_start(&mut c, &r, "quick", false).is_err());
        }
        // a Focused world has none
        let mut f = cr::new_career("more2", "cstrike", 1);
        events::set_world(&mut f, "focused", &serde_json::Map::new()).unwrap();
        f.nights.retain(|n| n.kind != cr::rest::KIND && n.kind != "scrim" && n.kind != "match");
        cr::season::add_my_nights(&mut f);
        assert_eq!(f.nights.iter().filter(|n| n.kind == cr::rest::KIND).count(), 0);
    }

    #[test]
    fn a_full_world_season_never_blocks_and_asks_once_a_week_at_most() {
        let mut c = cr::new_career("more3", "cstrike", 1);
        events::set_world(&mut c, "full", &serde_json::Map::new()).unwrap();
        events::set(&mut c, "lots", &[]).unwrap();
        c.fund = 80;
        let asked = play_season(&mut c, 40);
        let mut weeks: Vec<u32> = asked.iter().map(|a| a.0).collect();
        let n = weeks.len();
        weeks.dedup();
        assert_eq!(weeks.len(), n, "one of our questions a week at most: {asked:?}");
        assert_eq!(c.events.iter().filter(|e| e.answer.is_none() && super::ours(&e.id)).count() <= 1, true, "ours took their defaults");
        assert!(c.nights.iter().filter(|n| n.kind == "match" && n.state == "done").count() >= 3);
        let v = view(&c);
        assert!(v["rest"]["players"].as_array().is_some_and(|a| !a.is_empty()));
        assert!(v["site"]["posts"].as_array().is_some_and(|a| !a.is_empty()), "the site wrote about the matches");
        // a won match with a crowd thanks its viewers (the crowd is on the career's night, set just before)
        let crowd_win = c.nights.iter().any(|n| n.kind == "match" && n.extra.get("viewers").and_then(|v| v.as_u64()).unwrap_or(0) > 0 && n.result.as_ref().is_some_and(|r| r.score[0] > r.score[1]));
        if crowd_win {
            assert!(v["site"]["posts"].as_array().unwrap().iter().any(|p| p["key"] == json!("more.site.post.won") && p["args"]["viewers"].as_u64().unwrap_or(0) > 0));
        }
    }

    #[test]
    fn our_questions_take_their_defaults_before_a_night() {
        let mut c = cr::new_career("more4", "cstrike", 1);
        c.fund = 50;
        let me = c.clan.id.clone();
        let who = c.players.iter().find(|p| p.clan == me).unwrap().id.clone();
        assert!(ask(&mut c, "pcBroke", &who, &who, json!({"name": "x", "repair": 15}), "w1"));
        assert!(!ask(&mut c, "lifeAway", &who, &who, json!({}), "w1"), "one a week");
        let next = c.next_night().unwrap().id.clone();
        before_start(&mut c, &next);
        let e = c.events.iter().find(|e| e.id == "pcBroke").unwrap();
        assert_eq!(e.answer, Some(0), "the fund pays (it can)");
        assert_eq!(c.fund, 50 - cr::gear::REPAIR);
        // the route's actions: Policy-free here, just the rules
        assert!(act(&mut c, &json!({"do": "nonsense"}), 1).is_err());
        assert!(act(&mut c, &json!({"do": "world", "preset": "full", "features": {"cups": false}}), 1).is_ok());
        assert!(!events::feature(&c, "cups") && events::feature(&c, "pickup"));
    }
}
