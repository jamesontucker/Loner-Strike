use super::*;
use crate::career::save::{Career, Night, Stats};
use axum::body::Body;
use axum::http::Request;

fn career(id: &str) -> Career {
    // (a clean slate: the mates store is the app's, kept between runs, so a test run again would meet its own
    // earlier mates - a second Kev with the SteamID it's about to send)
    link::forget_career(id);
    let mut c = crate::career::new_career(id, "cstrike", 1);
    set_on(&mut c, true).unwrap();
    // (the host's name comes from this computer's Steam: a fixed one for the tests)
    let mut k = get(&c);
    k.host = "Gizmo".into();
    put(&mut c, &k);
    c
}

fn kev(c: &mut Career, mate: &str) -> String {
    let m = link::test_mate(mate, &c.id, "Kev", "STEAM_0:1:4242");
    let r = MakeReq { name: "Kev".into(), country: "fi".into(), age: 19, pos: "entry".into(), gun: "ak47".into(), bio: "<b>hi</b>".into(), gender: String::new(), stats: Stats { aim: 95, reflexes: 95, nerve: 95, teamwork: 95, aggression: 50, utility: 95 } };
    make_player(c, &m, &r).unwrap()
}

#[test]
fn a_friends_player_is_fitted_and_has_no_voice() {
    let mut c = career("c-coop-make");
    let pid = kev(&mut c, "m1");
    let p = c.player(&pid).unwrap();
    let total = p.stats.aim as u32 + p.stats.reflexes as u32 + p.stats.nerve as u32 + p.stats.teamwork as u32 + p.stats.utility as u32;
    assert!(total <= crate::career::budget::cap(&c), "{total}");
    assert_eq!(human_of(p), Some("m1"));
    assert!(p.extra.get("voice").is_none());
    assert_eq!(p.clan, c.clan.id);
    // made again: the look and position change, the points don't
    let m = link::test_mate("m1", &c.id, "Kev", "");
    let r = MakeReq { name: "Kevin".into(), pos: "awp".into(), gun: "awp".into(), stats: Stats { aim: 20, reflexes: 20, nerve: 20, teamwork: 20, aggression: 0, utility: 20 }, ..Default::default() };
    let before = c.player(&pid).unwrap().stats.clone();
    assert_eq!(make_player(&mut c, &m, &r).unwrap(), pid);
    let p = c.player(&pid).unwrap();
    assert_eq!((p.name.as_str(), p.pos.as_str()), ("Kevin", "awp"));
    assert_eq!(p.stats, before);
}

#[test]
fn co_op_roster_cap_is_ten() {
    let mut c = crate::career::new_career("c-coop-cap", "cstrike", 1);
    assert_eq!(crate::career::tryouts::max(&c) + 1, 8, "solo stays at 8");
    set_on(&mut c, true).unwrap();
    assert_eq!(crate::career::tryouts::max(&c) + 1, 10);
}

#[test]
fn tonights_people_need_the_five_ready_and_a_steamid() {
    crate::control::test_share_addresses(vec!["203.0.113.40".into()]);
    let mut c = career("c-coop-people");
    let (m, _) = link::test_add(&c.id, "Kev", "STEAM_0:1:4242", "");
    let pid = kev(&mut c, &m.id);
    // into the five
    c.player_mut(&pid).unwrap().bench = false;
    let n = Night { id: "w1".into(), kind: "match".into(), vs: c.others[0].id.clone(), map: "de_dust2".into(), maxrounds: 30, how: "coop".into(), state: "next".into(), ..Default::default() };
    assert!(people(&c, &n).is_empty(), "no ready check yet");
    let mut k = get(&c);
    k.ready = Some(Ready { night: "w1".into(), answers: [(m.id.clone(), "ready".to_string())].into_iter().collect(), ..Default::default() });
    put(&mut c, &k);
    let ppl = people(&c, &n);
    assert_eq!(ppl.len(), 1);
    assert_eq!(ppl[0].2, "STEAM_0:1:4242");
    let ini = crate::career::night::match_ini(&c, &n, "x");
    let name = crate::career::clan::game_name(&c, c.player(&pid).unwrap());
    assert!(ini.contains(&format!("humans=STEAM_0:1:4242|{name}|entry\r\n")), "{ini}");
    let bots0 = ini.lines().find(|l| l.starts_with("bots0=")).unwrap();
    assert!(!bots0.contains(&name), "a person isn't a bot tonight: {bots0}");
    assert!(ini.contains("botping=0\r\n") && ini.contains("spectators=0\r\n"));
    assert!(ini.contains("hostlocal=1\r\n"), "no game address: the host is whoever joins from this computer");
    let mut k = get(&c);
    k.game_address = "147.185.221.10:41234".into();
    put(&mut c, &k);
    assert!(crate::career::night::match_ini(&c, &n, "x").contains("hostlocal=0\r\n"), "through a tunnel here, only the SteamID says who's the host");
    let mut k = get(&c);
    k.game_address.clear();
    put(&mut c, &k);
    // a solo night: no co-op lines, the friend's player plays as a bot
    let solo = Night { how: "play".into(), ..n.clone() };
    let ini = crate::career::night::match_ini(&c, &solo, "x");
    assert!(!ini.contains("humans=") && ini.lines().find(|l| l.starts_with("bots0=")).unwrap().contains(&name));
    // the person's forced name comes back as their player, the host as "you"
    let res = format!(r#"{{"id":"x","complete":1,"score":[16,10],"rounds":26,"teams":[{{"players":[{{"name":"{name}","bot":0,"k":20,"d":10,"rounds":26}},{{"name":"Gizmo","bot":0,"k":15,"d":12,"rounds":26}}]}},{{"players":[]}}],"log":[]}}"#);
    let o = crate::career::night::parse_result(&res, "x", &c, &n).unwrap();
    assert_eq!(o.teams[0].iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), [pid.as_str(), "you"]);
}

#[test]
fn the_friends_view_carries_nothing_private() {
    let mut c = career("c-coop-view");
    let (m, key) = link::test_add(&c.id, "Kev", "STEAM_0:1:7", "");
    kev(&mut c, &m.id);
    c.fund = 777;
    let v = friend_view(&c, &m);
    let t = v.to_string();
    for no in [key.as_str(), "\"fund\"", "ledger", "seed", "STEAM_0:1:7"] {
        assert!(!t.contains(no), "{no} in the friend's view");
    }
    assert_eq!(v["me"]["made"], true);
    // only their own card has stats and memories
    let full: Vec<&Value> = v["roster"].as_array().unwrap().iter().filter(|p| p.get("stats").is_some()).collect();
    assert_eq!(full.len(), 1);
    assert_eq!(full[0]["human"], true);
    assert_eq!(full[0]["mark"], "+");
}

#[test]
fn chat_lines_are_text_and_rate_limited() {
    assert_eq!(plain("<script>x</script>\u{0007}", 200).contains('\u{0007}'), false);
    let id = format!("m-rate-{}", crate::control::random_hex(3));
    let n = (0..20).filter(|_| may_say(&id)).count();
    assert_eq!(n, SAY_PER_MINUTE);
}

#[test]
fn points_drift_a_little_toward_real_play() {
    let mut c = career("c-coop-drift");
    let pid = kev(&mut c, "m9");
    let before = c.player(&pid).unwrap().stats.clone();
    let l = Line { id: pid.clone(), rounds: 24, k: 30, d: 10, hs: 20, dmg: 24 * 110, ok: 8, od: 2, clutch: 2, ..Default::default() };
    drift(c.player_mut(&pid).unwrap(), &l);
    let p = c.player(&pid).unwrap();
    for (a, b) in [(before.aim, p.stats.aim), (before.nerve, p.stats.nerve), (before.aggression, p.stats.aggression)] {
        assert!((a as i32 - b as i32).abs() <= 1, "{a} -> {b}");
    }
    assert!(p.stats.aim >= before.aim);
    // after a night: never past the cap
    let n = Night { id: "w1".into(), kind: "match".into(), how: "coop".into(), ..Default::default() };
    let o = Outcome { teams: [vec![l.clone()], vec![]], score: [16, 3], ..Default::default() };
    for _ in 0..40 {
        after_night(&mut c, &n, &o);
    }
    let p = c.player(&pid).unwrap();
    let total = p.stats.aim as u32 + p.stats.reflexes as u32 + p.stats.nerve as u32 + p.stats.teamwork as u32 + p.stats.utility as u32;
    assert!(total <= crate::career::budget::cap(&c));
    assert_eq!(get(&c).measured[&pid].nights.len(), 6);
}

#[test]
fn balance_moves_between_seasons_only_and_counts_people() {
    let mut c = career("c-coop-bal");
    assert_eq!(curve_shift(&c), 0);
    for i in 0..3 {
        kev(&mut c, &format!("mb{i}"));
        // (names differ)
        let last = c.players.last_mut().unwrap();
        last.name = format!("Kev{i}");
    }
    let id = c.players.last().unwrap().id.clone();
    let mut k = get(&c);
    k.measured.insert(id, Measured { nights: vec![80.0; 6] });
    put(&mut c, &k);
    assert_eq!(curve_shift(&c), 0, "nothing changes within a season");
    season_shift(&mut c, 58.0);
    let s = curve_shift(&c);
    assert!(s > 0 && s <= 12, "{s}");
    assert!(growth_bonus(&c) <= 10);
    // turned off: no shift
    let mut k = get(&c);
    k.balance = false;
    put(&mut c, &k);
    assert_eq!(curve_shift(&c), 0);
}

#[test]
fn binding_votes_only_bind_plan_picks() {
    let mut c = career("c-coop-vote");
    let vid = open_vote(&mut c, "plan", "w1", "T opening on de_dust2", vec!["Long".into(), "Mid".into()]).unwrap();
    assert!(open_vote(&mut c, "money", "w1", "x", vec!["a".into(), "b".into()]).is_err(), "never money");
    let mut k = get(&c);
    k.binding = true;
    k.votes.iter_mut().find(|v| v.id == vid).unwrap().picks.insert("m1".into(), 1);
    put(&mut c, &k);
    close_vote(&mut c, &vid, Some(0)).unwrap();
    assert_eq!(get(&c).votes.iter().find(|v| v.id == vid).unwrap().picked, Some(1), "binding: the people's pick stands");
    let vid = open_vote(&mut c, "veto", "w2", "LAN veto", vec!["nuke".into(), "train".into()]).unwrap();
    let mut k = get(&c);
    k.votes.iter_mut().find(|v| v.id == vid).unwrap().picks.insert("m1".into(), 1);
    put(&mut c, &k);
    close_vote(&mut c, &vid, Some(0)).unwrap();
    assert_eq!(get(&c).votes.iter().find(|v| v.id == vid).unwrap().picked, Some(0), "the veto is the captain's");
}

#[test]
fn offnights_are_capped_a_week() {
    let mut c = career("c-coop-off");
    let m = link::test_mate("mo", &c.id, "Kev", "");
    kev(&mut c, "mo");
    assert!(apply_offnight(&mut c, &m, "aim", 5, vec![]).is_err(), "ten minutes at least");
    for _ in 0..OFFNIGHTS_PER_WEEK {
        apply_offnight(&mut c, &m, "pickup", 40, vec![20, 15]).unwrap();
    }
    assert!(apply_offnight(&mut c, &m, "aim", 40, vec![]).is_err());
}

/// R-037: grenade practice gives a point of utility only while their player is under the points
/// budget (a Custom world has none)
#[test]
fn grenade_practice_stays_inside_the_budget() {
    let mut c = career("c-coop-offutil");
    let m = link::test_mate("mu", &c.id, "Kev", "");
    let pid = kev(&mut c, "mu");
    let cap = crate::career::budget::cap(&c);
    let total = |c: &Career| crate::career::budget::total(c.player(&pid).unwrap());
    // (made at the cap: 95s fitted down to it, leaving room under the utility's potential)
    c.player_mut(&pid).unwrap().extra.insert("potential".into(), json!({"utility": 99}));
    let mut p = c.player(&pid).unwrap().clone();
    while crate::career::budget::total(&p) < cap {
        p.stats.aim += 1;
    }
    *c.player_mut(&pid).unwrap() = p;
    assert_eq!(total(&c), cap);
    apply_offnight(&mut c, &m, "utility", 30, vec![]).unwrap();
    assert_eq!(total(&c), cap, "no point past the budget");
    // one under it: the point comes
    c.player_mut(&pid).unwrap().stats.aim -= 1;
    let u = c.player(&pid).unwrap().stats.utility;
    apply_offnight(&mut c, &m, "utility", 30, vec![]).unwrap();
    assert_eq!(c.player(&pid).unwrap().stats.utility, u + 1);
    assert_eq!(total(&c), cap);
    // a Custom world: no budget
    c.extra.insert("customWorld".into(), json!(true));
    let mut k = get(&c);
    k.offnights.clear();
    put(&mut c, &k);
    apply_offnight(&mut c, &m, "utility", 30, vec![]).unwrap();
    assert_eq!(c.player(&pid).unwrap().stats.utility, u + 2);
}

/// R-041: a friend whose app couldn't tell their SteamID at join sends it later (once, never the
/// host's or another friend's), and is told the real reason they play as a bot meanwhile
#[test]
fn a_friend_without_a_steamid_can_send_it_once() {
    let mut c = career("c-coop-steam");
    let (m, _) = link::test_add(&c.id, "Kev", "", "");
    link::test_add(&c.id, "Ann", "STEAM_0:1:5151", "");
    let pid = kev(&mut c, &m.id);
    c.player_mut(&pid).unwrap().bench = false;
    assert_eq!(friend_view(&c, &m)["me"]["steam"], false);
    assert!(nights::not_tonight(&c, &m).contains("SteamID"), "{}", nights::not_tonight(&c, &m));
    assert!(link::fill_steam(&m.id, "nonsense", "").is_err());
    assert!(link::fill_steam(&m.id, "STEAM_0:0:99", "STEAM_0:0:99").is_err(), "the host's");
    assert!(link::fill_steam(&m.id, "STEAM_0:1:5151", "").is_err(), "another friend's");
    link::fill_steam(&m.id, "STEAM_0:1:6262", "").unwrap();
    let m = link::mate(&m.id).unwrap();
    assert_eq!(m.steam, "STEAM_0:1:6262");
    assert!(link::fill_steam(&m.id, "STEAM_0:1:7373", "").is_err(), "never changed once set");
    link::fill_steam(&m.id, "STEAM_0:1:6262", "").unwrap();
    assert_eq!(friend_view(&c, &m)["me"]["steam"], true);
    assert!(nights::not_tonight(&c, &m).contains("Ready"));
    c.player_mut(&pid).unwrap().bench = true;
    assert!(nights::not_tonight(&c, &m).contains("five"));
}

/// R-008 / R-010: a co-op night's card is keyed by the night's uid: next season's week 1 is another
/// card, and last season's stays in the friend's scrapbook with its own picture
#[test]
fn co_op_cards_of_two_seasons_are_two_cards() {
    use base64::Engine;
    let mut c = career("c-coop-cards");
    let m = link::test_mate("mc", &c.id, "Kev", "STEAM_0:1:4343");
    let pid = kev(&mut c, "mc");
    let dir = crate::career::feel::art::scrapbook_dir(&crate::career::save::dir(&c.id));
    std::fs::create_dir_all(&dir).unwrap();
    let play = |c: &mut Career, png: &[u8]| -> String {
        let uid = crate::career::calendar::uid(c, c.night("w1").unwrap());
        let name = format!("{uid}.png");
        std::fs::write(dir.join(&name), png).unwrap();
        let n = c.night_mut("w1").unwrap();
        n.state = "done".into();
        n.result = Some(Outcome { score: [16, 4], map: "de_dust2".into(), teams: [vec![Line { id: pid.clone(), k: 20, d: 5, rounds: 20, ..Default::default() }], vec![]], ..Default::default() });
        n.extra.insert("scrapbook".into(), json!([name.clone()]));
        after_feel(c, "w1");
        uid
    };
    let first = play(&mut c, b"season one");
    crate::career::calendar::fresh(&mut c);
    c.nights.push(Night { id: "w1".into(), kind: "match".into(), vs: c.others[0].id.clone(), ..Default::default() });
    let second = play(&mut c, b"season two");
    assert_eq!((first.as_str(), second.as_str()), ("w1", "w1_c2"));
    let book = friend_view(&c, &m)["scrapbook"].clone();
    let keys: Vec<&str> = book.as_array().unwrap().iter().map(|e| e["night"].as_str().unwrap()).collect();
    assert_eq!(keys, ["w1_c2", "w1"]);
    assert_eq!(book[1]["mine"]["k"], 20, "their own line kept with the past night");
    let png = |key: &str| base64::engine::general_purpose::STANDARD.decode(card_for(&c, key).unwrap()["png"].as_str().unwrap()).unwrap();
    assert_eq!(png("w1"), b"season one");
    assert_eq!(png("w1_c2"), b"season two");
    let _ = std::fs::remove_dir_all(crate::career::save::dir(&c.id));
}

#[test]
fn turning_co_op_off_keeps_their_players_as_bots() {
    let mut c = career("c-coop-off2");
    let (m, key) = link::test_add(&c.id, "Kev", "", "");
    let pid = kev(&mut c, &m.id);
    set_on(&mut c, false).unwrap();
    assert!(link::test_mate_for(&key).is_none(), "access gone at once");
    let p = c.player(&pid).unwrap();
    assert!(!is_human(p) && p.clan == c.clan.id);
}

#[test]
fn mvp_can_be_a_person() {
    let o = Outcome { score: [16, 10], teams: [vec![Line { id: "coop-m1".into(), k: 30, d: 5, rounds: 26, ..Default::default() }, Line { id: "leek".into(), k: 10, d: 18, rounds: 26, ..Default::default() }], vec![]], ..Default::default() };
    assert_eq!(mvp(&o).as_deref(), Some("coop-m1"));
}

// ---- the link on the sharing listener, end to end ------------------------------------------

fn state() -> crate::server::Shared {
    use std::sync::{Arc, Mutex, OnceLock, RwLock};
    Arc::new(crate::server::AppState { current: RwLock::new(None), hosts: RwLock::new(vec![]), lan_hosts: RwLock::new(vec![]), token: RwLock::new("testtoken0123456789".into()), app: OnceLock::new(), phone: Mutex::new(crate::app_api::Phone::default()) })
}

fn req(method: &str, uri: &str, key: Option<&str>, version: &str, body: &str) -> Request<Body> {
    let mut b = Request::builder().method(method).uri(uri).header("content-type", "application/json").header("x-ls-version", version);
    if let Some(k) = key {
        b = b.header("authorization", format!("Bearer {k}"));
    }
    b.body(Body::from(body.to_string())).unwrap()
}

async fn send(st: &crate::server::Shared, r: Request<Body>) -> (u16, Value) {
    use tower::ServiceExt;
    let res = crate::server::router(st.clone(), crate::server::Listener::Share).oneshot(r).await.unwrap();
    let s = res.status().as_u16();
    let b = axum::body::to_bytes(res.into_body(), 1 << 22).await.unwrap();
    (s, serde_json::from_slice(&b).unwrap_or(json!({})))
}

#[tokio::test]
async fn the_link_lets_a_clanmate_do_only_what_co_op_allows() {
    let st = state();
    let v = crate::control::VERSION;
    let c = career(&format!("c-coop-e2e-{}", crate::control::random_hex(3)));
    crate::career::save::save_to(&crate::career::save::dir(&c.id), &c).unwrap();
    let secret = link::test_invite(&c.id);
    // a wrong invite, then the right one (works once)
    let (_, r) = send(&st, req("POST", "/api/coop/redeem", None, v, &json!({"invite": "0".repeat(32), "name": "Kev", "version": v}).to_string())).await;
    assert!(r["error"].is_string());
    let (s, r) = send(&st, req("POST", "/api/coop/redeem", None, v, &json!({"invite": secret, "name": "Kev", "steam": "STEAM_0:0:99", "version": v}).to_string())).await;
    assert_eq!(s, 200, "{r}");
    let key = r["key"].as_str().unwrap().to_string();
    let (_, r) = send(&st, req("POST", "/api/coop/redeem", None, v, &json!({"invite": secret, "name": "Kev", "version": v}).to_string())).await;
    assert!(r["error"].is_string(), "once");
    // the view
    let (s, r) = send(&st, req("GET", "/api/coop/friend/view", Some(&key), v, "")).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["career"]["id"], c.id.as_str());
    // their player
    let (s, r) = send(&st, req("POST", "/api/coop/friend/player", Some(&key), v, r#"{"name":"Kev","pos":"lurk","gun":"m4a1","age":20,"stats":{"aim":70,"reflexes":70,"nerve":60,"teamwork":60,"utility":60,"aggression":50}}"#)).await;
    assert_eq!((s, r["ok"].as_bool()), (200, Some(true)), "{r}");
    // a chat line
    let (_, r) = send(&st, req("POST", "/api/coop/friend/say", Some(&key), v, r#"{"text":"gl hf"}"#)).await;
    assert_eq!(r["ok"], true, "{r}");
    // S-016: a friend's lines and suggestions keep their language (a line in Japanese only, too)
    for line in ["schön gespielt", "ナイス"] {
        let (_, r) = send(&st, req("POST", "/api/coop/friend/say", Some(&key), v, &json!({"text": line}).to_string())).await;
        assert_eq!(r["ok"], true, "{line}: {r}");
    }
    let (_, r) = send(&st, req("POST", "/api/coop/friend/say", Some(&key), v, &json!({"text": "\u{7}\n "}).to_string())).await;
    assert!(r["error"].is_string(), "nothing to say: {r}");
    let (_, r) = send(&st, req("POST", "/api/coop/friend/suggest", Some(&key), v, &json!({"kind": "other", "text": "давайте\nтренироваться"}).to_string())).await;
    assert_eq!(r["ok"], true, "{r}");
    let saved = crate::career::save::load_from(&crate::career::save::dir(&c.id)).unwrap().0;
    let lines: Vec<&str> = saved.messages.iter().filter(|m| m.key == "talk.raw").filter_map(|m| m.args["text"].as_str()).collect();
    assert!(lines.ends_with(&["schön gespielt", "ナイス"]), "{lines:?}");
    assert_eq!(get(&saved).suggestions.last().map(|s| s.text.as_str()), Some("давайте тренироваться"));
    // nothing else: the career's own routes, servers, other careers' paths, query strings
    for (m, p) in [("GET", format!("/api/career/{}", c.id)), ("POST", format!("/api/career/{}/coop", c.id)), ("GET", "/api/servers".into()), ("POST", "/api/coop/joined/accept".into()), ("GET", "/api/coop/friend/view?career=other".into()), ("GET", "/api/coop/friend/nothing".into())] {
        let (s, r) = send(&st, req(m, &p, Some(&key), v, "{}")).await;
        assert!(s == 401 || s == 403, "{m} {p}: {s} {r}");
    }
    // another version, no key, a wrong key
    assert_eq!(send(&st, req("GET", "/api/coop/friend/view", Some(&key), "1.9.0", "")).await.0, 426);
    assert_eq!(send(&st, req("GET", "/api/coop/friend/view", None, v, "")).await.0, 401);
    assert_eq!(send(&st, req("GET", "/api/coop/friend/view", Some(&"a".repeat(64)), v, "")).await.0, 401);
    // not JSON, too big
    assert_eq!(send(&st, req("POST", "/api/coop/friend/say", Some(&key), v, "text=hi")).await.0, 400);
    assert_eq!(send(&st, req("POST", "/api/coop/friend/say", Some(&key), v, &format!(r#"{{"text":"{}"}}"#, "x".repeat(70_000)))).await.0, 413);
    // removed: the key stops at once
    let mid = link::mates(&c.id)[0].id.clone();
    link::remove(&mid).unwrap();
    assert_eq!(send(&st, req("GET", "/api/coop/friend/view", Some(&key), v, "")).await.0, 401);
}

/// F7-04: a clanmate looping the view (it loads and renders the whole career) is told to slow
/// down, like their changes are; their changes still go through
#[tokio::test]
async fn a_clanmate_looping_the_view_is_slowed_down() {
    let st = state();
    let v = crate::control::VERSION;
    let c = career(&format!("c-coop-loop-{}", crate::control::random_hex(3)));
    crate::career::save::save_to(&crate::career::save::dir(&c.id), &c).unwrap();
    let (_, key) = link::test_add(&c.id, "Kev", "STEAM_0:0:98", "");
    let mut answered = 0;
    let mut slowed = 0;
    for _ in 0..70 {
        match send(&st, req("GET", "/api/coop/friend/view", Some(&key), v, "")).await.0 {
            200 => answered += 1,
            429 => slowed += 1,
            s => panic!("{s}"),
        }
    }
    assert_eq!((answered, slowed), (60, 10));
    let (s, r) = send(&st, req("POST", "/api/coop/friend/say", Some(&key), v, r#"{"text":"gl hf"}"#)).await;
    assert_ne!(s, 429, "{r}");
}

/// The friend's own app (friend.rs) against the host's real sharing listener, over TLS pinned to the
/// host's certificate, on this computer: join with an invite, read, act, a forged invite, removal
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_friends_app_joins_over_pinned_tls() {
    let st = state();
    let port = crate::control::test_serve(st.clone(), 0).await.unwrap();
    let c = career(&format!("c-coop-tls-{}", crate::control::random_hex(3)));
    crate::career::save::save_to(&crate::career::save::dir(&c.id), &c).unwrap();
    crate::control::test_share_addresses(vec![format!("127.0.0.1:{port}")]);
    let (_, text) = link::invite(&c.id, "Ascension", "cstrike", "Gizmo").unwrap();
    // a forged invite (another certificate's fingerprint) never reaches anything
    let mut forged = link::decode_invite(&text).unwrap();
    forged.f = "c".repeat(64);
    let forged = link::encode_invite(&forged);
    let r = tokio::task::spawn_blocking(move || friend::accept(&forged, "Kev", "STEAM_0:1:77")).await.unwrap();
    assert!(r.unwrap_err().contains("isn't the Loner-Strike that made this invite"));
    // the real one
    let j = tokio::task::spawn_blocking(move || friend::accept(&text, "Kev", "STEAM_0:1:77")).await.unwrap().unwrap();
    assert_eq!((j.clan.as_str(), j.host.as_str()), ("Ascension", "Gizmo"));
    let id = j.id.clone();
    let v = tokio::task::spawn_blocking(move || friend::view(&id)).await.unwrap().unwrap();
    assert_eq!(v["online"], true, "{v}");
    assert_eq!(v["view"]["career"]["id"], c.id.as_str());
    let id = j.id.clone();
    let made = tokio::task::spawn_blocking(move || friend::act(&id, "player", &json!({"name": "Kev", "pos": "awp", "gun": "awp", "age": 21, "stats": {"aim": 80, "reflexes": 80, "nerve": 60, "teamwork": 50, "utility": 40, "aggression": 50}}))).await.unwrap();
    assert!(made.is_ok(), "{made:?}");
    let id = j.id.clone();
    assert!(tokio::task::spawn_blocking(move || friend::act(&id, "kick", &json!({}))).await.unwrap().is_err(), "only what a clanmate may do");
    // the host removes him: the next view says so, nothing more
    let mid = link::mates(&c.id)[0].id.clone();
    link::remove(&mid).unwrap();
    let id = j.id.clone();
    let v = tokio::task::spawn_blocking(move || friend::view(&id)).await.unwrap().unwrap();
    assert_eq!(v["online"], false);
    assert!(v["why"].as_str().unwrap_or("").contains("took you out"), "{v}");
}

/// The two-machine test's host (ignored: run by hand). Serves a co-op career on 127.0.0.1:27131
/// for LS_COOP_SERVE_MIN minutes (default 20), the invite written to LS_COOP_INVITE (a file); the
/// friend's side reaches it through an SSH tunnel from another computer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn coop_host_serve() {
    let st = state();
    let port = crate::control::test_serve(st.clone(), 27131).await.unwrap();
    let mut c = career("c-coop-twobox");
    c.clan.name = "Basement Heroes".into();
    crate::career::save::save_to(&crate::career::save::dir(&c.id), &c).unwrap();
    crate::control::test_share_addresses(vec![format!("127.0.0.1:{port}")]);
    let (_, text) = link::invite(&c.id, &c.clan.name, "cstrike", "Gizmo").unwrap();
    let out = std::env::var("LS_COOP_INVITE").unwrap_or_else(|_| "coop-invite.txt".into());
    std::fs::write(&out, &text).unwrap();
    println!("SERVING 127.0.0.1:{port} career {} invite in {out}", c.id);
    let mins: u64 = std::env::var("LS_COOP_SERVE_MIN").ok().and_then(|m| m.parse().ok()).unwrap_or(20);
    for i in 0..mins * 6 {
        tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        // the ready check opens once the friend has a player, so the friend's side can answer it
        if i % 3 == 0 {
            if let Ok(mut c) = crate::career::load(&c.id) {
                if c.players.iter().any(is_human) && get(&c).ready.is_none() {
                    let night = c.next_night().map(|n| n.id.clone()).unwrap_or_default();
                    let _ = start_ready(&mut c, &night);
                    let _ = crate::career::save::save_to(&crate::career::save::dir(&c.id), &c);
                    println!("READY CHECK {night}");
                }
                let k = get(&c);
                println!("STATE friends={} ready={:?} lines={}", link::mates(&c.id).len(), k.ready.map(|r| r.answers), c.messages.iter().filter(|m| m.chan == "#clan").count());
            }
        }
    }
}

#[test]
fn each_persons_calls_and_drops_come_from_the_result() {
    let mut c = career("c-coop-res");
    let pid = kev(&mut c, "mr");
    let name = crate::career::clan::game_name(&c, c.player(&pid).unwrap());
    let n = Night { id: "w1".into(), kind: "match".into(), how: "coop".into(), state: "simulating".into(), ..Default::default() };
    c.nights.push(n.clone());
    let res = json!({"id": "m1", "people": ["Gizmo", name], "log": [{"yous": [[1, "A"], [1, "B"]]}, {"yous": [[0, "A"], [1, "Long"]]}, {"yous": [[-2, ""], [0, "Mid"]]}], "dropped": [[name, 5, "left"], [name, 9, "timeout"]]}).to_string();
    from_result(&mut c, &n, &res, "m1");
    let rec = c.night("w1").unwrap().extra["coop"].clone();
    assert_eq!(rec["people"][1], json!({"id": pid, "judged": 3, "went": 2}));
    assert_eq!(rec["people"][0]["id"], "you");
    assert_eq!(rec["dropped"].as_array().unwrap().len(), 2);
    assert_eq!(rec["dropped"][1]["how"], "timeout");
    // a result for another start of the night is ignored
    let mut c2 = c.clone();
    c2.night_mut("w1").unwrap().extra.remove("coop");
    from_result(&mut c2, &n, &res, "other");
    assert!(c2.night("w1").unwrap().extra.get("coop").is_none());
}

#[test]
fn the_host_on_the_nights_server_by_steamid_else_from_this_computer() {
    let status = "hostname: x\n#      userid name uniqueid connected ping loss state adr\n#  2 \"[aSc]Kev\" 7 STEAM_0:1:4242 05:00 30 0 active 203.0.113.9:27005\n#  3 \"Gizmo\" 8 STEAM_0:0:99 05:00 5 0 active 127.0.0.1:27005\n#  4 \"[aSc]Sable\" 9 BOT active\n";
    assert_eq!(nights::host_userid(status, "STEAM_0:0:99", true), Some(8));
    assert_eq!(nights::host_userid(status, "", true), Some(8), "no SteamID: the one from this computer");
    assert_eq!(nights::host_userid(status, "", false), None, "through a tunnel: never by address");
    assert_eq!(nights::host_userid(status, "STEAM_0:1:4242", false), Some(7));
}

#[test]
fn game_feel_counts_each_person() {
    let mut c = career(&format!("c-coop-feel-{}", crate::control::random_hex(3)));
    let (m, _) = link::test_add(&c.id, "Kev", "STEAM_0:1:5151", "");
    let pid = kev(&mut c, &m.id);
    c.player_mut(&pid).unwrap().bench = false;
    let n = Night { id: "w1".into(), kind: "match".into(), vs: c.others[0].id.clone(), map: "de_dust2".into(), maxrounds: 30, how: "coop".into(), state: "next".into(), ..Default::default() };
    let mut k = get(&c);
    k.ready = Some(Ready { night: "w1".into(), answers: [(m.id.clone(), "ready".to_string())].into_iter().collect(), ..Default::default() });
    put(&mut c, &k);
    let t = crate::career::feel::tonight(&c, &n, false, None);
    let mine: Vec<_> = t.contracts.iter().filter(|x| x.who == pid).collect();
    let on = t.features.get("contracts").copied().unwrap_or("off");
    if on != "off" {
        assert_eq!(mine.len(), 1 + (on == "on") as usize, "{on}");
        let kinds: Vec<_> = t.contracts.iter().map(|x| x.kind).collect();
        let mut uniq = kinds.clone();
        uniq.dedup();
        assert_eq!(kinds.len(), uniq.len(), "one of each kind: {kinds:?}");
    }
}

/// A real co-op night on the hidden dedicated server (ignored: run by hand on a computer with a game
/// server folder; see tools/health.rs test_coop_run for LS_SIM_SERVER / LS_SIM_HIDDEN / LS_SIM_HL).
/// A friend listed for tonight who never joins (his stand-in plays his name after peoplewait), the
/// game feel on, the result and the game feel's result brought in as bring_in does, the scrapbook
/// card made and handed to the friend (card_for). LS_COOP_SERVE_MIN > 0: then the link is served on
/// 127.0.0.1:27131 with a new invite in LS_COOP_INVITE, for the friend-protocol stand-in.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn coop_night_real() {
    let map = std::env::var("LS_SIM_MAP").unwrap_or_else(|_| "de_dust2".into());
    let mut c = career(&format!("c-coop-real-{}", crate::control::random_hex(3)));
    c.clan.name = "Basement Heroes".into();
    let (m, _) = link::test_add(&c.id, "Kev", "STEAM_0:1:777001", "");
    let pid = kev(&mut c, &m.id);
    c.player_mut(&pid).unwrap().bench = false;
    crate::career::feel::set(&mut c, &json!({"set": {"ritual": "on", "report": "on", "leave": "on", "hltv": "on", "clutch": "on", "contracts": "on", "milestones": "on"}})).unwrap();
    let night = c.nights.iter().find(|n| n.kind == "match").unwrap().id.clone();
    {
        let n = c.night_mut(&night).unwrap();
        n.maxrounds = 6;
        n.map = map.clone();
        n.how = "coop".into();
        n.starts = 1;
        n.state = "simulating".into();
    }
    let mut k = get(&c);
    k.ready = Some(Ready { night: night.clone(), answers: [(m.id.clone(), "ready".to_string())].into_iter().collect(), ..Default::default() });
    put(&mut c, &k);
    let n = c.night(&night).unwrap().clone();
    let match_id = crate::career::night::match_id(&c, &n);
    let out = crate::career::sim_dir(&c, &match_id);
    let _ = std::fs::remove_dir_all(&out);
    let stage = out.join("stage");
    let data = stage.join("addons/amxmodx/data/gamemodes");
    let (_, plan) = crate::career::night::write_night(None, &stage, &data, &c, &n).unwrap();
    let plan = plan.expect("game feel is on tonight");
    // (the bench: no one joins, so short waits)
    let ini = data.join(crate::career::night::MATCH_FILE);
    let mut text = std::fs::read_to_string(&ini).unwrap();
    assert!(text.contains("humans=STEAM_0:1:777001|"), "{text}");
    text.push_str("peoplewait=20\r\nholdsecs=20\r\n");
    std::fs::write(&ini, text).unwrap();
    let feel_ini = std::fs::read_to_string(data.join(crate::career::feel::INI)).unwrap();
    println!("career_feel.ini:\n{feel_ini}");
    assert!(feel_ini.lines().filter(|l| l.starts_with("you=")).count() >= 2, "the host and Kev");
    assert!(feel_ini.lines().any(|l| l.starts_with("contract=") && l.contains("[aSc]Kev")), "Kev's own contract");
    let files = nights::stage_files(&stage);
    let _ = std::fs::remove_dir_all(&stage);
    c.night_mut(&night).unwrap().extra.insert("feel".into(), plan);
    crate::career::save::save_to(&crate::career::save::dir(&c.id), &c).unwrap();
    let port = crate::tools::health::free_port().unwrap();
    let run = crate::tools::health::CareerRun { match_id: match_id.clone(), files: vec![], timescale: 3.0, out: out.clone() };
    let plugins = vec![crate::career::feel::PLUGIN.to_string()];
    let map2 = map.clone();
    let r = tokio::task::spawn_blocking(move || crate::tools::health::test_coop_run(&map2, run, port, "Coopbench12345".into(), files, plugins)).await.unwrap();
    println!("run: {r:?}");
    let result = std::fs::read_to_string(out.join(crate::career::night::RESULT_FILE)).expect("the night's result");
    let feel_result = std::fs::read_to_string(out.join(crate::career::feel::RESULT)).expect("game feel ran on the hidden server: career_feel_result.json");
    // nothing of the night stays in the hidden copy (no bleed into the next run on it): its files,
    // the game feel's, and gm_careerfeel in the run's plugin list
    let hid = std::path::PathBuf::from(std::env::var("LS_SIM_HIDDEN").unwrap()).join("cstrike");
    let data = hid.join("addons/amxmodx/data/gamemodes");
    for f in ["career_match.ini", "people_fixed.ini", "career_result.json", "career_live.json", "career_feel.ini", crate::career::feel::RESULT] {
        assert!(!data.join(f).exists(), "{f} left in the hidden copy");
    }
    let list = std::fs::read_to_string(hid.join("addons/amxmodx/configs/plugins-gamemode.ini")).unwrap_or_default();
    assert!(!list.lines().any(|l| l.trim() == crate::career::feel::PLUGIN), "gm_careerfeel left in the copy's plugins-gamemode.ini");
    println!("career_feel_result.json: {feel_result}");
    // brought in as bring_in does for a co-op night
    let mut o = crate::career::night::parse_result(&result, &match_id, &c, &n).expect("a complete result");
    o.how = "coop".into();
    from_result(&mut c, &n, &result, &match_id);
    let looks_before = crate::career::feel::look_ids(&c);
    crate::career::finish_night(&mut c, &n, o);
    crate::career::feel::after_result(&mut c, &night, Some((out.as_path(), out.as_path())), &match_id, &looks_before, None);
    after_feel(&mut c, &night);
    let nn = c.night(&night).unwrap();
    println!("feelResult: {}", nn.extra.get("feelResult").map(|v| v.to_string()).unwrap_or_default());
    println!("scrapbook: {:?} coopCard: {:?} rewards: {:?}", nn.extra.get("scrapbook"), nn.extra.get("coopCard"), nn.extra.get("feelRewards"));
    let card = card_for(&c, &night).expect("Kev's scrapbook card");
    assert!(card["png"].as_str().unwrap().len() > 1000);
    let fr: Value = serde_json::from_str(&feel_result).unwrap();
    assert!(fr["contracts"].as_array().unwrap().iter().any(|x| x["who"].as_str().unwrap_or("").contains("Kev")), "Kev's contract tracked: {fr}");
    crate::career::save::save_to(&crate::career::save::dir(&c.id), &c).unwrap();
    if let Ok(dir) = std::env::var("LS_COOP_REAL") {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(std::path::Path::new(&dir).join("card.png"), base64::Engine::decode(&base64::engine::general_purpose::STANDARD, card["png"].as_str().unwrap()).unwrap());
        let _ = std::fs::write(std::path::Path::new(&dir).join("career_feel_result.json"), &feel_result);
        let _ = std::fs::write(std::path::Path::new(&dir).join("career_result.json"), &result);
    }
    // the friend-protocol stand-in from another computer
    let mins: u64 = std::env::var("LS_COOP_SERVE_MIN").ok().and_then(|m| m.parse().ok()).unwrap_or(0);
    if mins > 0 {
        let st = state();
        let p = crate::control::test_serve(st.clone(), 27131).await.unwrap();
        crate::control::test_share_addresses(vec![format!("127.0.0.1:{p}")]);
        let (_, text) = link::invite(&c.id, &c.clan.name, "cstrike", "Gizmo").unwrap();
        std::fs::write(std::env::var("LS_COOP_INVITE").unwrap_or_else(|_| "coop-invite.txt".into()), &text).unwrap();
        println!("SERVING 127.0.0.1:{p} night {night}");
        tokio::time::sleep(std::time::Duration::from_secs(mins * 60)).await;
    }
}

/// (v8b) A friend's co-op line that sounds really down gets a clan bot's written support line (nobody named, AI
/// Conversation off in a test build), and nothing of it is remembered (no locker memory, no model)
#[test]
fn someone_down_in_co_op_gets_the_support_line_and_nothing_is_kept() {
    let c = career(&format!("c-coop-down-{}", crate::control::random_hex(3)));
    let dir = crate::career::save::dir(&c.id);
    crate::career::save::save_to(&dir, &c).unwrap();
    let (m, _) = link::test_add(&c.id, "Kev", "STEAM_0:1:4343", "");
    friend_action("player", &m, &json!({"name": "Kev", "pos": "lurk", "gun": "m4a1", "age": 20, "stats": {"aim": 70, "reflexes": 70, "nerve": 60, "teamwork": 60, "utility": 60, "aggression": 50}})).unwrap();
    let kept = crate::career::lockermem::list(&crate::career::save::load_from(&dir).unwrap().0).len();
    friend_action("say", &m, &json!({"text": "honestly i want to die, nobody would miss me"})).unwrap();
    let saved = crate::career::save::load_from(&dir).unwrap().0;
    let last = saved.messages.last().unwrap();
    let said = last.args["text"].as_str().unwrap_or_default().to_string();
    assert!((0..12).any(|i| said == crate::smartchat::support::support_line("en", i)), "{said}");
    assert!(saved.player(&last.who).is_some_and(|p| p.clan == saved.clan.id), "a clanmate answers");
    assert_eq!(crate::career::lockermem::list(&saved).len(), kept, "nothing remembered");
    let _ = std::fs::remove_dir_all(&dir);
}
