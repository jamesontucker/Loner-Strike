// Round 4's Locker room fixes (B6): words about a next match only when there is one (U-012),
// the ladder's top and bottom (U-013), money the fund doesn't have (U-014), the rival after he
// lost (U-021), and the cup stage (U-057).

use super::super::new_career;
use super::super::save::{Career, Line, Night, Outcome};
use super::*;

fn outcome(c: &Career, vs: &str, us: u32, them: u32) -> Outcome {
    let me = c.clan.id.clone();
    let ours: Vec<Line> = c.players.iter().filter(|p| p.clan == me && !p.bench).map(|p| Line { id: p.id.clone(), name: p.name.clone(), bot: 1, k: 14, d: 12, ok: 2, od: 2, rounds: us + them, ..Default::default() }).collect();
    let theirs: Vec<Line> = c.players.iter().filter(|p| p.clan == vs).map(|p| Line { id: p.id.clone(), name: p.name.clone(), bot: 1, k: 12, d: 14, rounds: us + them, ..Default::default() }).collect();
    Outcome { score: [us, them], rounds: us + them, map: "de_dust2".into(), teams: [ours, theirs], ..Default::default() }
}

/// U-012: after your last league night (no match left to play), nothing talks about "the next
/// match, against ," or "next week's map: "
#[test]
fn no_words_about_a_next_match_that_isnt_there() {
    let mut c = new_career("c-b6-next", "cstrike", 1);
    events::set(&mut c, "lots", &[]).unwrap();
    c.fund = 500;
    let vs = c.others[0].id.clone();
    // (with a match still to play: the fact holds and the words have a name)
    let n = Night { id: "w1".into(), kind: "match".into(), vs: vs.clone(), map: "de_dust2".into(), ..Default::default() };
    let o = outcome(&c, &vs, 16, 10);
    assert_eq!(facts(&c, &n, &o)["nextMatch"], 1);
    // every match night played: the season's last one is tonight
    for x in c.nights.iter_mut().filter(|x| x.kind == "match") {
        x.state = "done".into();
    }
    let f = facts(&c, &n, &o);
    assert_eq!(f["nextMatch"], 0);
    let about_next = |uses: &[String]| uses.iter().any(|u| u == "nextVs" || u == "nextMap");
    for e in deck().events.iter().filter(|e| about_next(e.spec.uses.as_slice())) {
        assert!(eligible(&c, &n, &o, e, &f, &[]).is_none(), "{} asked with no next match", e.spec.id);
    }
    for ch in deck().chatter.iter().filter(|x| about_next(x.spec.uses.as_slice())) {
        assert!(chat_ok(&c, &n, &o, ch, &f).is_none(), "{} said with no next match", ch.spec.id);
    }
    // and through the deck, many nights over: never an empty name or map
    for k in 0..300u32 {
        c.week = 2 + k % 7;
        c.extra.remove("deck");
        c.events.clear();
        let n = Night { id: format!("w{}-{k}", c.week), ..n.clone() };
        let o = outcome(&c, &vs, if k % 2 == 0 { 16 } else { 9 }, if k % 2 == 0 { 9 } else { 16 });
        run(&mut c, &n, &o);
    }
    for m in &c.messages {
        for k in ["nextVs", "nextMap"] {
            assert!(m.args.get(k).is_none_or(|v| v.as_str() != Some("")), "{} with an empty {k}", m.key);
        }
    }
    for e in &c.events {
        assert!(!about_next(get(&e.id).map(|x| x.spec.uses.clone()).unwrap_or_default().as_slice()), "{} asked with no next match", e.id);
    }
}

/// U-013: the top of the ladder and its bottom, by the ladder you're on
#[test]
fn the_ladders_top_and_bottom() {
    let mut c = new_career("c-b6-tier", "cstrike", 1);
    let vs = c.others[0].id.clone();
    let n = Night { id: "w1".into(), kind: "match".into(), vs: vs.clone(), map: "de_dust2".into(), ..Default::default() };
    let o = outcome(&c, &vs, 16, 10);
    let div = |c: &mut Career, d: &str| c.league.as_mut().unwrap().division = d.into();
    div(&mut c, "open");
    let f = facts(&c, &n, &o);
    assert_eq!((f["top"], f["bottom"]), (0, 1));
    div(&mut c, "main");
    let f = facts(&c, &n, &o);
    assert_eq!((f["top"], f["bottom"]), (0, 0));
    div(&mut c, "invite");
    let f = facts(&c, &n, &o);
    assert_eq!((f["top"], f["bottom"]), (1, 0));
    // (the deck's ladder words follow it: no "move up" from the top, no "drop back" from the bottom)
    let has = |id: &str, cond: &str| get(id).unwrap().when.iter().any(|x| *x == Cond::parse(cond).unwrap());
    assert!(has("promotionRace", "!top") && has("invitePressure", "top") && has("relegationFear", "!bottom"));
    assert!(get("invitePressure").unwrap().spec.uses.iter().any(|u| u == "division"));
}

/// U-014: an answer the fund can't pay is refused and greyed out, and a default never overdraws
#[test]
fn money_the_fund_doesnt_have_is_never_spent() {
    let mut c = new_career("c-b6-fund", "cstrike", 1);
    c.events.clear();
    c.fund = 12;
    // (a deck question whose default spends: the first that does)
    let ev = deck().events.iter().find(|e| e.choices.get(e.spec.default.min(e.choices.len() - 1)).is_some_and(|ch| ch.fund < -12)).expect("a default that costs");
    story::ask(&mut c, &ev.spec.id, "leek", "#clan", json!({}), "w1");
    let i = c.events.len() - 1;
    let d = ev.spec.default.min(ev.choices.len() - 1);
    assert!(story::answer(&mut c, i, d).is_err(), "refused");
    assert_eq!((c.fund, c.events[i].answer), (12, None), "nothing spent, still waiting");
    // the page: that one greyed out, and the default one the fund can pay
    let v = view(&c);
    let p = v["pending"].as_array().unwrap().iter().find(|p| p["i"] == i).unwrap();
    assert_eq!(p["affordable"][d], false);
    let free = default_choice(&c, ev);
    assert_ne!(free, d);
    assert!(ev.choices[free].fund >= 0);
    assert_eq!(p["default"], free);
    // the next night: it takes that one, and the fund never goes under
    default_answers(&mut c);
    assert_eq!(c.events[i].answer, Some(free));
    assert!(c.fund >= 0, "{}", c.fund);
    // the first slice's too (Leek's jerseys, $20)
    story::ask(&mut c, "poach", "leek", "leek", json!({"vs": "x"}), "w1");
    let i = c.events.len() - 1;
    c.fund = 5;
    assert!(story::answer(&mut c, i, 0).is_err());
    story::answer(&mut c, i, 1).unwrap();
    assert_eq!(c.fund, 5);
}

/// U-021: their best after they lost is salty, not a winner's taunt; both call your clan by name
#[test]
fn the_rival_after_he_lost_is_salty() {
    let mut c = new_career("c-b6-salty", "cstrike", 1);
    c.events.clear();
    let clan = c.clan.name.to_lowercase();
    story::ask(&mut c, "rivalTaunt", "kiuas", "#find-a-scrim", json!({"us": 13, "them": 8, "result": "lost", "k": 9}), "w1");
    let e = c.events.last().unwrap();
    assert_eq!((e.id.as_str(), e.args["clan"].as_str()), ("rivalSalty", Some(clan.as_str())));
    assert!(c.messages.iter().any(|m| m.key == "events.rivalSalty.say.0" && m.args["them"] == 8));
    assert!(!c.messages.iter().any(|m| m.key.starts_with("events.rivalTaunt.")));
    story::ask(&mut c, "rivalTaunt", "kiuas", "#find-a-scrim", json!({"us": 8, "them": 13, "result": "won", "k": 20}), "w2");
    let e = c.events.last().unwrap();
    assert_eq!((e.id.as_str(), e.args["clan"].as_str()), ("rivalTaunt", Some(clan.as_str())));
    // its words: no "basement heroes", your clan's name
    let w: Value = serde_json::from_str(&std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/src/locales/en/career.json")).unwrap()).unwrap();
    assert!(w["events"]["rivalTaunt"]["say"]["1"].as_str().unwrap().contains("{{clan}}"));
    assert_eq!(story::choices("rivalSalty").len(), 2);
}

/// U-057: the cup's stage: a final isn't "how many more rounds", a third-place game isn't "out"
#[test]
fn the_cup_knows_its_stage() {
    let c = new_career("c-b6-cup", "cstrike", 1);
    let vs = c.others[0].id.clone();
    let o = outcome(&c, &vs, 16, 10);
    let mut n = Night { id: "cup3".into(), kind: super::super::cups::KIND.into(), vs: vs.clone(), map: "de_dust2".into(), ..Default::default() };
    n.extra.insert("round".into(), json!(1));
    let f = facts(&c, &n, &o);
    assert_eq!((f["cupFinal"], f["cupThird"], f["regionalCup"]), (0, 0, 0));
    n.extra.insert("round".into(), json!(3));
    assert_eq!(facts(&c, &n, &o)["cupFinal"], 1);
    n.extra.insert("rcup".into(), json!("eu"));
    n.extra.insert("stage".into(), json!("semi"));
    n.extra.insert("round".into(), json!(2));
    let f = facts(&c, &n, &o);
    assert_eq!((f["cupFinal"], f["cupThird"], f["regionalCup"]), (0, 0, 1));
    assert!(eligible(&c, &n, &o, get("cupRun").unwrap(), &f, &[]).is_some(), "a semifinal won is a cup run");
    n.extra.insert("stage".into(), json!("third"));
    n.extra.insert("round".into(), json!(3));
    let f = facts(&c, &n, &o);
    assert_eq!((f["cupFinal"], f["cupThird"], f["regionalCup"]), (0, 1, 1));
    assert!(eligible(&c, &n, &o, get("cupRun").unwrap(), &f, &[]).is_none());
    let ch = deck().chatter.iter().find(|x| x.spec.id == "qualifierBrackets").unwrap();
    assert!(chat_ok(&c, &n, &o, ch, &f).is_none(), "no group of death in a regional cup");
}
