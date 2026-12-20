// The Career stability review's findings (loner-strike-bench/stab/STAB-career.md: COOP-1, STAB-C1..C8,
// HC-1, HC-2, IA-1, TO-1, PPL-1, CUT-1), each as a regression test of the right behavior. The repros
// came from the review's throwaway stab_parent_tests / stab_hc_tests.
use super::save::{Career, Night, Stats};
use super::*;
use serde_json::json;

/// A co-op career whose host coaches, with Kev (a friend in the five) ready for night `w1`
fn coop_coach_night(id: &str) -> (Career, Night, String) {
    coop::link::forget_career(id);
    let mut c = new_career(id, "cstrike", 1);
    coop::set_on(&mut c, true).unwrap();
    let mut k = coop::get(&c);
    k.host = "Gizmo".into();
    coop::put(&mut c, &k);
    let (m, _) = coop::link::test_add(&c.id, "Kev", "STEAM_0:1:4242", "");
    let r = coop::MakeReq { name: "Kev".into(), country: "fi".into(), age: 19, pos: "entry".into(), gun: "ak47".into(), stats: Stats { aim: 70, reflexes: 70, nerve: 70, teamwork: 70, aggression: 50, utility: 70 }, ..Default::default() };
    let pid = coop::make_player(&mut c, &m, &r).unwrap();
    let clan = c.clan.id.clone();
    let out = c.players.iter().find(|p| p.clan == clan && !p.bench && p.id != pid).map(|p| p.id.clone()).unwrap();
    c.player_mut(&out).unwrap().bench = true;
    c.player_mut(&pid).unwrap().bench = false;
    role::set(&mut c, Some("coach"), None, None).unwrap();
    let mut k = coop::get(&c);
    k.ready = Some(coop::Ready { night: "w1".into(), answers: [(m.id.clone(), "ready".to_string())].into_iter().collect(), ..Default::default() });
    coop::put(&mut c, &k);
    let mut n = Night { id: "w1".into(), kind: "match".into(), vs: c.others[0].id.clone(), map: "de_dust2".into(), maxrounds: 30, how: "coop".into(), state: "next".into(), ..Default::default() };
    // (as coop::nights::start marks a Coach host's night)
    n.extra.insert("watch".into(), json!(true));
    (c, n, pid)
}

/// COOP-1: a Coach host's co-op night must still be co-op in gm_scrim: `human=0` (the clan has people
/// tonight, the friends) and `hostwatch=1` (the host watches), never `human=-1`, which made gm_scrim turn
/// co-op off and keep every person in Spectator
#[test]
fn coop1_a_coach_hosts_coop_night_lets_the_friends_play() {
    let (c, n, pid) = coop_coach_night("c-stab-coop1");
    assert!(!night::you_play(&n), "the Coach host watches");
    let ini = night::match_ini(&c, &n, "x");
    let friend = clan::game_name(&c, c.player(&pid).unwrap());
    assert!(ini.contains("human=0\r\n"), "COOP-1: the friends play for your clan tonight, co-op stays on: {ini}");
    assert!(ini.contains("hostwatch=1\r\n"), "COOP-1: the host watches from the side: {ini}");
    assert!(ini.contains(&format!("humans=STEAM_0:1:4242|{friend}|entry\r\n")), "{ini}");
    let bots0 = ini.lines().find(|l| l.starts_with("bots0=")).unwrap();
    assert!(!bots0.contains(&friend), "the friend isn't a bot tonight: {bots0}");
    // the host's place: the first on the bench plays it, so the five are full
    assert_eq!(bots0.trim_start_matches("bots0=").split(',').count(), 4, "four bots and the friend: {bots0}");
    assert!(!ini.contains("youpos="), "the host plays no spot: {ini}");
    // a host who plays: no hostwatch
    let mut plays = n.clone();
    plays.extra.remove("watch");
    let ini = night::match_ini(&c, &plays, "x");
    assert!(ini.contains("human=0\r\n") && ini.contains("hostwatch=0\r\n"), "{ini}");
}
