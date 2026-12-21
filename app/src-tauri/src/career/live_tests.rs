// The live match page's feed (live.rs): the recording read as it grows, kills and deaths, who's
// who, the answer for a night in your game and a match on the hidden server, and the recordings
// of the other clans' matches.
use super::*;
use crate::career::save::Outcome;
use std::io::Write;

fn career(id: &str) -> Career {
    super::super::new_career(id, "cstrike", 1_765_000_000)
}

/// The scrim's in-game names: [yours, theirs]
fn names(c: &Career, night_id: &str) -> [Vec<String>; 2] {
    let n = c.night(night_id).unwrap();
    let [a, b] = night::lineup(c, n);
    [a.iter().map(|p| super::super::clan::game_name(c, p)).collect(), b.iter().map(|p| super::super::clan::game_name(c, p)).collect()]
}

fn s_row(t: f32, id: u8, team: u8, x: f32, y: f32, hp: i32) -> String {
    format!("S,{t:.2},{id},{team},{x:.0},{y:.0},0,0,0,0,90.0,0.0,0,1,28,30,0,{hp},0,99999,99999\n")
}

#[test]
fn the_recording_is_read_in_pieces_as_it_grows() {
    let mut t = Tail::default();
    let text = "P,1,Tester,0\nP,2,Vex,1\nR,10.00,start\n".to_string() + &s_row(10.1, 1, 1, 100.0, 200.0, 100) + &s_row(10.1, 2, 2, -50.0, 75.0, 88) + "K,12.00,1,2,1,ak47\nE,13.00,1,planted,\nR,20.00,end,1\n";
    // (cut anywhere: a part line waits for its rest)
    let b = text.as_bytes();
    for chunk in b.chunks(7) {
        t.bytes(chunk);
    }
    assert_eq!(t.names.get(&1), Some(&("Tester".to_string(), false)));
    assert_eq!(t.names.get(&2), Some(&("Vex".to_string(), true)));
    let s = t.spots[&2];
    assert_eq!((s.team, s.x, s.y, s.yaw, s.hp), (2, -50.0, 75.0, 90.0, 88));
    assert_eq!(t.kills.len(), 1);
    let k = &t.kills[0];
    assert_eq!((k.n, k.killer, k.victim, k.hs, k.weapon.as_str(), k.killer_team, k.victim_team, k.at), (1, 1, 2, true, "ak47", 1, 2, [-50.0, 75.0]));
    assert_eq!(t.bomb, Some((13.0, [100.0, 200.0])));
    assert_eq!((t.starts.clone(), t.ends.clone(), t.now), (vec![10.0], vec![20.0], 20.0));
    // a round over: none on
    assert_eq!(t.round_on(), None);
    // the living are the ones sampled lately
    t.bytes(b"R,25.00,start\n");
    assert_eq!(t.round_on(), Some(25.0));
    assert_eq!(t.bomb, None, "a new round, no bomb");
    t.bytes(s_row(25.5, 1, 1, 0.0, 0.0, 100).as_bytes());
    assert!(t.alive(1));
    assert!(!t.alive(2), "not sampled since 10.1");
    // junk and an overlong line are skipped
    t.bytes(&[b'x'; 5000]);
    t.bytes(b"\nS,bad\nK,1,2\nP,99,Too high,1\n");
    assert_eq!(t.names.len(), 2);
    assert_eq!(t.kills.len(), 1);
}

#[test]
fn only_whats_new_is_read_each_time() {
    let dir = std::env::temp_dir().join(format!("ls-live-read-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("de_dust2_1.csv");
    std::fs::write(&p, "P,1,Tester,0\nR,1.00,start\nK,2.00,1,").unwrap();
    let mut t = Tail::new(&p);
    t.read_more().unwrap();
    assert_eq!((t.names.len(), t.starts.len(), t.kills.len()), (1, 1, 0), "the part line waits");
    let mut f = std::fs::OpenOptions::new().append(true).open(&p).unwrap();
    f.write_all(b"3,0,knife\nK,3.00,1,4,0,awp\n").unwrap();
    drop(f);
    t.read_more().unwrap();
    assert_eq!(t.kills.iter().map(|k| (k.victim, k.weapon.as_str())).collect::<Vec<_>>(), vec![(3, "knife"), (4, "awp")]);
    assert!(t.mtime > 0);
    // read again with nothing new: the same
    t.read_more().unwrap();
    assert_eq!(t.kills.len(), 2);
    // a new file under the same name (shorter): read from the start
    std::fs::write(&p, "P,5,Sable,1\n").unwrap();
    t.read_more().unwrap();
    assert_eq!((t.names.len(), t.kills.len()), (1, 0));
    // the newest recording of a folder is the one written last (since the night started)
    std::thread::sleep(Duration::from_millis(1100));
    std::fs::write(dir.join("de_dust2_2.csv"), "P,1,x,0\n").unwrap();
    assert_eq!(newest_csv(&dir, 0).unwrap().file_name().unwrap(), "de_dust2_2.csv");
    let far = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs() + 3600;
    assert_eq!(newest_csv(&dir, far), None, "none since then");
    let _ = std::fs::remove_dir_all(&dir);
}

/// a live json with each name's kills and deaths
fn live_json(rounds: u64, ts: u64, us: &[(&str, u32, u32)], them: &[(&str, u32, u32)]) -> Value {
    let team = |name: &str, ps: &[(&str, u32, u32)]| json!({"name": name, "players": ps.iter().map(|(n, k, d)| json!({"name": n, "bot": 1, "k": k, "d": d})).collect::<Vec<_>>()});
    json!({"id": "m1", "phase": "live", "round": rounds, "rounds": rounds, "half": 1, "maxrounds": 12, "ts": ts, "score": [1, 0], "side": "T", "teams": [team("Us", us), team("Them", them)]})
}

#[test]
fn kills_and_deaths_add_the_round_being_played_to_the_last_counted() {
    // a knife round (its end), live round 1 (Vex kills Kevin), round 2 on: Kevin kills Vex, Sable kills Mara (a teammate), Kevin falls to his death
    let mut t = Tail::default();
    t.bytes(b"P,2,Vex,1\nP,3,Kevin,1\nP,4,Sable,1\nP,5,Mara,1\n");
    t.bytes((s_row(5.0, 2, 1, 0.0, 0.0, 100) + &s_row(5.0, 3, 2, 0.0, 0.0, 100) + &s_row(5.0, 4, 1, 0.0, 0.0, 100) + &s_row(5.0, 5, 1, 0.0, 0.0, 100)).as_bytes());
    t.bytes(b"R,10.00,start\nR,30.00,end,1\nR,40.00,start\nK,45.00,2,3,1,ak47\nR,60.00,end,1\nR,70.00,start\nK,75.00,3,2,0,awp\nK,76.00,4,5,0,m4a1\nK,77.00,0,3,0,world\n");
    let live = live_json(1, 1000, &[("Vex", 1, 0), ("Sable", 0, 0), ("Mara", 0, 0)], &[("Kevin", 0, 1)]);
    // the recording last written right with the json: not worked out yet, the json's numbers only
    t.mtime = 1001;
    let mut off = None;
    let kd1 = kd(&t, &live, &mut off);
    assert_eq!(off, None);
    assert_eq!(kd1["Vex"], (1, 0));
    // written 2 s later: the knife round's end is the one before the match (off 1)
    t.mtime = 1002;
    let kd2 = kd(&t, &live, &mut off);
    assert_eq!(off, Some(1));
    assert_eq!(kd2["Vex"], (1, 1), "Kevin's kill this round");
    assert_eq!(kd2["Kevin"], (1, 2), "his kill, and his fall");
    assert_eq!(kd2["Sable"], (0, 0), "a teammate killed isn't a kill");
    assert_eq!(kd2["Mara"], (0, 1));
    // round 2 ends: the json has it at once, the recording a second later: nothing added twice
    let live2 = live_json(2, 1010, &[("Vex", 1, 1), ("Sable", 0, 0), ("Mara", 0, 1)], &[("Kevin", 1, 2)]);
    let kd3 = kd(&t, &live2, &mut off);
    assert_eq!(kd3["Vex"], (1, 1));
    assert_eq!(kd3["Kevin"], (1, 2));
    t.bytes(b"R,80.00,end,2\n");
    assert_eq!(kd(&t, &live2, &mut off)["Kevin"], (1, 2), "after the end, before the next start");
    t.bytes(b"R,90.00,start\nK,91.00,2,3,1,deagle\n");
    let kd4 = kd(&t, &live2, &mut off);
    assert_eq!((kd4["Vex"], kd4["Kevin"]), ((2, 1), (1, 3)));
    // not live (warm-up, knife): no numbers
    let mut warm = live2.clone();
    warm["phase"] = json!("knife");
    assert!(kd(&t, &warm, &mut off).is_empty());
}

#[test]
fn the_feed_names_everyone_by_clan_with_the_kill_feed() {
    let c = career("c-live-feed");
    let [us, them] = names(&c, "scrim1");
    let n = c.night("scrim1").unwrap();
    let sides = night_sides(&c, n);
    let mut t = Tail::default();
    // you (no bot), two of yours, two of theirs, a spectator with no samples
    let rows = format!("P,1,Tester,0\nP,2,{},1\nP,3,{},1\nP,7,{},1\nP,8,{},1\nP,9,HLTV,0\n", us[0], us[1], them[0], them[1]);
    t.bytes(rows.as_bytes());
    t.bytes(b"R,10.00,start\n");
    for (id, team, x) in [(1u8, 1u8, 0.0f32), (2, 1, 10.0), (3, 1, 20.0), (7, 2, 500.0), (8, 2, 520.0)] {
        t.bytes(s_row(10.5, id, team, x, -x, 100).as_bytes());
    }
    t.bytes(format!("K,11.00,7,2,1,awp\nE,11.50,3,planted,\n{}{}{}", s_row(11.6, 1, 1, 1.0, 1.0, 76), s_row(11.6, 3, 1, 21.0, 1.0, 100), s_row(11.6, 7, 2, 499.0, 0.0, 100)).as_bytes());
    let live = json!({"id": "m", "map": "de_dust2", "phase": "live", "round": 3, "rounds": 3, "maxrounds": 12, "half": 1, "ts": 0, "score": [2, 1], "side": "T", "teams": [{"name": "x", "players": [{"name": us[0], "bot": 1, "k": 3, "d": 1}]}, {"name": "y", "players": [{"name": them[0], "bot": 1, "k": 1, "d": 2}, {"name": them[4], "bot": 1, "k": 0, "d": 3}]}]});
    t.mtime = 100;
    let mut off = None;
    let v = feed_json(Some(&t), Some(&live), Some(&sides), &mut off, 0);
    assert_eq!(v["on"], true);
    assert_eq!((v["score"].clone(), v["round"].clone(), v["sides"].clone()), (json!([2, 1]), json!(4), json!(["T", "CT"])));
    let ps = v["players"].as_array().unwrap();
    let by = |name: &str| ps.iter().find(|p| p["name"] == name).unwrap_or_else(|| panic!("{name}: {v}"));
    // the person: no bot, not on a roster: yours by his side, "you"
    let you = by("Tester");
    assert_eq!((you["id"].as_str(), you["clan"].as_u64(), you["alive"].as_bool(), you["hp"].as_i64()), (Some("you"), Some(0), Some(true), Some(76)));
    let p0 = c.players.iter().find(|p| super::super::clan::game_name(&c, p) == us[0]).unwrap();
    let leek = by(&p0.name);
    assert_eq!((leek["id"].as_str(), leek["clan"].as_u64(), leek["alive"].as_bool(), leek["side"].as_str()), (Some(p0.id.as_str()), Some(0), Some(false), Some("T")));
    // the json's numbers, and the kill this round (the recording was written well after the json)
    assert_eq!((leek["k"].as_u64(), leek["d"].as_u64()), (Some(3), Some(2)));
    let q0 = c.players.iter().find(|p| super::super::clan::game_name(&c, p) == them[0]).unwrap();
    let kev = by(&q0.name);
    assert_eq!((kev["clan"].as_u64(), kev["k"].as_u64(), kev["x"].as_f64(), kev["side"].as_str()), (Some(1), Some(2), Some(499.0), Some("CT")));
    // one of theirs only in the json (not in the game yet): his numbers, no spot
    let q4 = c.players.iter().find(|p| super::super::clan::game_name(&c, p) == them[4]).unwrap();
    let late = by(&q4.name);
    assert_eq!((late["clan"].as_u64(), late["d"].as_u64(), late["x"].is_null()), (Some(1), Some(3), true));
    assert!(ps.iter().all(|p| p["name"] != "HLTV"), "no spectators");
    // the kill feed: who, whose, how; where he fell; the bomb
    let k = &v["kills"][0];
    assert_eq!((k["by"].as_str(), k["byClan"].as_u64(), k["of"].as_str(), k["ofClan"].as_u64(), k["hs"].as_bool(), k["weapon"].as_str(), k["bySide"].as_str()), (Some(q0.name.as_str()), Some(1), Some(p0.name.as_str()), Some(0), Some(true), Some("awp"), Some("CT")));
    assert_eq!(v["last"], 1);
    assert_eq!(v["fallen"], json!([{"at": [10.0, -10.0], "side": "T"}]));
    assert_eq!(v["bomb"], json!([20.0, -20.0]), "where the planter was");
    // asked after kill 1: nothing new
    let v2 = feed_json(Some(&t), Some(&live), Some(&sides), &mut off, 1);
    assert_eq!(v2["kills"], json!([]));
    // no recording yet (warm-up in your game): the json's players and the score
    let v3 = feed_json(None, Some(&live), Some(&sides), &mut None, 0);
    assert_eq!((v3["on"].as_bool(), v3["players"].as_array().map(Vec::len)), (Some(true), Some(3)));
    // neither: off
    assert_eq!(feed_json(None, None, None, &mut None, 0)["on"], false);
}

/// The person reconnected (the game named him "(1)Tester" while his old slot was still there):
/// one "you", the slot sampled last, with the kills and deaths of both names
#[test]
fn a_reconnect_is_one_person_with_both_names_numbers() {
    let c = career("c-live-again");
    let n = c.night("scrim1").unwrap();
    let sides = night_sides(&c, n);
    let mut t = Tail::default();
    t.bytes(b"P,1,Tester,0\nP,6,(1)Tester,0\nR,10.00,start\n");
    t.bytes((s_row(10.0, 1, 1, 5.0, 5.0, 100) + &s_row(20.0, 6, 1, 7.0, 8.0, 90)).as_bytes());
    let live = json!({"id": "m", "phase": "live", "rounds": 4, "ts": 0, "side": "T", "teams": [{"name": "x", "players": [{"name": "Tester", "bot": 0, "k": 2, "d": 3}, {"name": "(1)Tester", "bot": 0, "k": 1, "d": 0}]}, {"name": "y", "players": []}]});
    t.mtime = 100;
    let v = feed_json(Some(&t), Some(&live), Some(&sides), &mut None, 0);
    let you: Vec<&Value> = v["players"].as_array().unwrap().iter().filter(|p| p["id"] == "you").collect();
    assert_eq!(you.len(), 1, "{v}");
    assert_eq!((you[0]["k"].as_u64(), you[0]["d"].as_u64(), you[0]["x"].as_f64(), you[0]["alive"].as_bool()), (Some(3), Some(3), Some(7.0), Some(true)));
    assert!(you[0].get("gameName").is_none() && you[0].get("t").is_none());
}

#[test]
fn a_cups_clans_come_from_the_live_files_names() {
    let c = career("c-live-named");
    let (a, b) = (&c.others[0], &c.others[1]);
    let live = json!({"teams": [{"name": night::safe_name(&a.name)}, {"name": b.name}]});
    let s = named_sides(&c, &live).unwrap();
    assert_eq!(s.clans, [a.id.clone(), b.id.clone()]);
    let p = season::five(&c, &b.id)[0];
    assert_eq!(s.who(&super::super::clan::game_name(&c, p)).map(|x| (x.0, x.1.clone())), Some((1, p.id.clone())));
    assert!(named_sides(&c, &json!({"teams": [{"name": "Nobody"}, {"name": b.name}]})).is_none());
}

/// A night in "your game" (a folder standing in for it) and a match on the hidden server, through
/// the route's own answer: the recording, the live json and the career on disk
#[test]
fn the_answer_for_a_night_in_your_game_and_a_hidden_server_match() {
    // (the hidden server's one running match is the process's: tools::health career_live_test_lock)
    let _live = crate::tools::health::career_live_test_lock();
    let base = std::env::temp_dir().join(format!("ls-live-answer-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let hl = base.join("hl");
    std::fs::create_dir_all(hl.join("cstrike/addons/amxmodx/data/simrec")).unwrap();
    std::fs::create_dir_all(hl.join("cstrike/addons/amxmodx/data/gamemodes")).unwrap();
    let g = std::sync::Arc::new(crate::game::Game::new(&hl, "cstrike"));
    let st: Shared = std::sync::Arc::new(crate::server::AppState {
        current: std::sync::RwLock::new(Some(g.clone())),
        hosts: std::sync::RwLock::new(vec!["127.0.0.1:1".into()]),
        lan_hosts: std::sync::RwLock::new(vec![]),
        token: std::sync::RwLock::new("testtoken0123456789".into()),
        app: std::sync::OnceLock::new(),
        phone: std::sync::Mutex::new(crate::app_api::Phone::default()),
    });
    let id = format!("c-live-ans-{}", std::process::id());
    let mut c = career(&id);
    let started = super::super::now();
    {
        let n = c.night_mut("scrim1").unwrap();
        n.state = "playing".into();
        n.starts = 1;
        n.started = started;
    }
    save::save_to(&save::dir(&id), &c).unwrap();
    let n = c.night("scrim1").unwrap().clone();
    let mid = night::match_id(&c, &n);
    let [us, them] = names(&c, "scrim1");
    // nothing written yet: on (the game is starting), nothing on the map
    let ask = Ask { night: Some("scrim1".into()), match_id: None, since: None };
    let v = answer(&st, &id, &ask).unwrap();
    assert_eq!((v["on"].as_bool(), v["recording"].as_bool()), (Some(false), Some(false)), "{v}");
    // an old recording from before the night isn't read
    let rec_dir = g.dir.join("addons/amxmodx/data/simrec");
    std::fs::write(rec_dir.join("de_dust2_old.csv"), "P,1,Old,1\n").unwrap();
    let old = std::fs::File::options().write(true).open(rec_dir.join("de_dust2_old.csv")).unwrap();
    old.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(started - 3600)).unwrap();
    drop(old);
    // the night's recording and live json
    let rec = rec_dir.join("de_dust2_1.csv");
    std::fs::write(&rec, format!("P,1,Tester,0\nP,2,{},1\nP,3,{},1\nR,5.00,start\n{}{}K,6.00,3,2,0,usp\n", us[0], them[0], s_row(5.1, 1, 1, 1.0, 2.0, 100), s_row(5.1, 2, 1, 3.0, 4.0, 100) + &s_row(5.1, 3, 2, 5.0, 6.0, 100))).unwrap();
    std::fs::write(g.data.join(night::LIVE_FILE), json!({"id": mid, "map": "de_dust2", "phase": "warmup", "round": 0, "rounds": 0, "maxrounds": 12, "score": [0, 0], "teams": []}).to_string()).unwrap();
    // (the feed works its files out again every RESOLVE: start it fresh)
    FEEDS.lock().unwrap().retain(|f| !f.key.starts_with(&id));
    let v = answer(&st, &id, &ask).unwrap();
    assert_eq!((v["on"].as_bool(), v["phase"].as_str(), v["match"].as_str()), (Some(true), Some("warmup"), Some(mid.as_str())), "{v}");
    assert_eq!(v["players"].as_array().unwrap().len(), 3);
    assert_eq!(v["kills"][0]["weapon"], "usp");
    assert!(v["players"].as_array().unwrap().iter().all(|p| p["name"] != "Old"));
    // more of it: only the kill after the one the page has
    let mut f = std::fs::OpenOptions::new().append(true).open(&rec).unwrap();
    f.write_all(format!("{}K,7.00,1,3,1,ak47\n", s_row(6.9, 1, 1, 9.0, 9.0, 100)).as_bytes()).unwrap();
    drop(f);
    let v = answer(&st, &id, &Ask { since: Some(1), ..ask.clone() }).unwrap();
    assert_eq!(v["kills"].as_array().unwrap().len(), 1);
    assert_eq!((v["kills"][0]["n"].as_u64(), v["kills"][0]["byId"].as_str()), (Some(2), Some("you")));
    assert_eq!(v["picture"]["state"], "none", "no map in this stand-in game");
    // a night that isn't on: off
    let v = answer(&st, &id, &Ask { night: Some("match1".into()), ..ask.clone() }).unwrap();
    assert_eq!((v["on"].as_bool(), v["why"].as_str()), (Some(false), Some("noton")));

    // a league match on the hidden server: its gm_simrec folder, the json next to the result
    let mut c = load(&id).unwrap();
    c.night_mut("scrim1").unwrap().state = "done".into();
    let (a, b) = (c.others[0].id.clone(), c.others[1].id.clone());
    let fmid = season::fixture_match_id(&c, 0, 1);
    if let Some(s) = c.league.as_mut() {
        s.fixtures.insert(0, crate::career::league::Fixture { week: 1, stage: "league".into(), a: a.clone(), b: b.clone(), map: "de_inferno".into(), ..Default::default() });
        s.running = Some((0, fmid.clone()));
    }
    save::save_to(&save::dir(&id), &c).unwrap();
    let hidden = base.join("hidden/simrec");
    std::fs::create_dir_all(&hidden).unwrap();
    let pa = super::super::clan::game_name(&c, season::five(&c, &a)[0]);
    let pb = super::super::clan::game_name(&c, season::five(&c, &b)[0]);
    std::fs::write(hidden.join("de_inferno_9.csv"), format!("P,4,{pa},1\nP,5,{pb},1\n{}{}", s_row(3.0, 4, 2, 100.0, 100.0, 100), s_row(3.0, 5, 1, -100.0, -100.0, 64))).unwrap();
    let ask_m = Ask { night: None, match_id: Some(fmid.clone()), since: None };
    // not running (yet): off
    crate::tools::health::set_career_live(None);
    assert_eq!(answer(&st, &id, &ask_m).unwrap()["on"], false);
    crate::tools::health::set_career_live(Some(crate::tools::health::CareerLive { match_id: fmid.clone(), simrec: hidden.clone(), speed: 3.0, now: 3.0 }));
    FEEDS.lock().unwrap().retain(|f| !f.key.starts_with(&id));
    let v = answer(&st, &id, &ask_m).unwrap();
    assert_eq!(v["clans"], json!([a, b]), "{v}");
    let ps = v["players"].as_array().unwrap();
    assert_eq!(ps.len(), 2);
    assert_eq!((ps[0]["clan"].as_u64(), ps[0]["side"].as_str(), ps[1]["clan"].as_u64(), ps[1]["hp"].as_i64()), (Some(0), Some("CT"), Some(1), Some(64)));
    assert_eq!(v["speed"], json!({"own": 3.0, "now": 3.0}));
    // watching it: the speed asked for while it's said, never above its own, never under 1x
    assert!(crate::tools::health::career_watch(&fmid, 1.0));
    assert_eq!(crate::tools::health::speed_for(&fmid, 3.0), 1.0);
    assert!(crate::tools::health::career_watch(&fmid, 9.0));
    assert_eq!(crate::tools::health::speed_for(&fmid, 3.0), 3.0);
    assert!(crate::tools::health::career_watch(&fmid, 0.2));
    assert_eq!(crate::tools::health::speed_for(&fmid, 3.0), 1.0);
    assert_eq!(crate::tools::health::speed_for("another", 3.0), 3.0, "another match plays at its own speed");
    assert!(!crate::tools::health::career_watch("another", 1.0), "only the match that's running");
    crate::tools::health::set_career_live(None);
    assert!(!crate::tools::health::career_watch(&fmid, 1.0));
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::remove_dir_all(save::dir(&id));
}

#[test]
fn the_other_clans_recordings_keep_the_last_n_and_the_ones_kept_by_hand() {
    let dir = std::env::temp_dir().join(format!("ls-live-recs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut c = career("c-live-recs");
    let pre = "career-c_live_recs_";
    let old = SystemTime::now() - Duration::from_secs(5 * 3600);
    // six league matches' recordings (1 MB each, oldest first), one of your nights', one fresh
    let mut names = vec![];
    for i in 0..6 {
        let name = format!("{pre}f{i}_1_de_dust2_{i}.csv");
        std::fs::write(dir.join(&name), vec![b'x'; 1 << 20]).unwrap();
        let f = std::fs::File::options().write(true).open(dir.join(&name)).unwrap();
        f.set_modified(old + Duration::from_secs(i * 60)).unwrap();
        names.push(name);
    }
    let night_rec = format!("{pre}scrim1_1_de_dust2_9.csv");
    std::fs::write(dir.join(&night_rec), vec![b'x'; 1 << 20]).unwrap();
    let fresh = format!("{pre}f9_1_de_nuke_1.csv");
    std::fs::write(dir.join(&fresh), b"P,1,x,1\n").unwrap();
    // (another career's, a night named like one: never counted)
    std::fs::write(dir.join("career-c_live_recs2_f1_1_x.csv"), b"x").unwrap();
    std::fs::write(dir.join(format!("{pre}final_1_x.csv")), b"x").unwrap();
    {
        let n = c.night_mut("scrim1").unwrap();
        n.state = "done".into();
        n.result = Some(Outcome { recording: Some(night_rec.clone()), ..Default::default() });
    }
    // fixture 1 kept by hand ("Replay later"), fixture 4 has its recording named
    if let Some(s) = c.league.as_mut() {
        s.fixtures[1].recording = Some(names[1].clone());
        s.fixtures[1].keep = true;
        s.fixtures[4].recording = Some(names[4].clone());
    }
    let others = super::super::recordings::others(&c, &dir);
    assert_eq!(others.iter().map(|o| o.0.clone()).collect::<Vec<_>>(), [names.clone(), vec![fresh.clone()]].concat());
    assert!(others.iter().find(|o| o.0 == names[1]).unwrap().3, "kept by hand");
    // keep the last 2: the oldest ordinary ones go (a named one too: its fixture loses the name), the one
    // kept by hand and the fresh one stay
    super::super::recordings::set(&mut c, 2, 500);
    let gone = super::super::recordings::trim(&mut c, &dir);
    for n in [&names[0], &names[2], &names[3], &names[4]] {
        assert!(gone.contains(n), "{n}: {gone:?}");
        assert!(!dir.join(n).exists());
    }
    assert!(c.league.as_ref().unwrap().fixtures[4].recording.is_none(), "trimmed: no Replay button");
    for n in [&names[1], &names[5], &fresh, &night_rec] {
        assert!(dir.join(n).exists(), "{n}");
    }
    // the cap: what's left after your nights; the oldest ordinary one goes, never the fresh one
    let all = super::super::recordings::others(&c, &dir);
    let gone = super::super::recordings::others_to_trim(&all, 10, (1 << 20) + 100, SystemTime::now());
    assert_eq!(gone, vec![names[5].clone()]);
    assert!(super::super::recordings::others_to_trim(&all, 10, 0, SystemTime::now()).iter().all(|n| *n != fresh && *n != names[1]));
    // your nights kept by hand stay like big ones
    let mut c2 = career("c-live-recs3");
    let ids: Vec<String> = c2.nights.iter().take(3).map(|n| n.id.clone()).collect();
    for (i, id) in ids.iter().enumerate() {
        let name = format!("career-c_live_recs3_{id}_1_x.csv");
        std::fs::write(dir.join(&name), vec![b'x'; 1 << 20]).unwrap();
        let n = c2.night_mut(id).unwrap();
        n.state = "done".into();
        n.result = Some(Outcome { recording: Some(name), ..Default::default() });
        if i == 0 {
            n.extra.insert(super::super::recordings::KEEP_MARK.into(), json!(true));
        }
    }
    super::super::recordings::set(&mut c2, 1, 500);
    super::super::recordings::trim(&mut c2, &dir);
    let has = |c: &Career, id: &str| c.night(id).unwrap().result.as_ref().unwrap().recording.is_some();
    assert!(has(&c2, &ids[0]), "kept by hand");
    assert!(!has(&c2, &ids[1]), "past the last one");
    assert!(has(&c2, &ids[2]), "the last one");
    let _ = std::fs::remove_dir_all(&dir);
}

/// MCP: the feed and the map's picture are plain reads; watching slower and keeping a recording are
/// plain changes (nothing spent, deleted or sent), and app_routes describes all four
#[test]
fn the_live_routes_follow_the_policy() {
    use crate::mcp::routes::{area_of, policy, Policy};
    assert_eq!(policy("GET", "/api/career/c-1/live", &json!({})), Policy::Read);
    assert_eq!(policy("GET", "/api/career/c-1/live/map/de_dust2", &json!({})), Policy::Read);
    assert_eq!(policy("POST", "/api/career/c-1/live/watch", &json!({"match": "c_1_f3_1", "speed": 1})), Policy::Change);
    assert_eq!(policy("POST", "/api/career/c-1/live/keep", &json!({"fixture": 3, "keep": true})), Policy::Change);
    // letting a kept recording go (it can then be trimmed away) asks, saying which match; so does a
    // body that doesn't plainly say keep: true
    match policy("POST", "/api/career/c-1/live/keep", &json!({"fixture": 3, "keep": false})) {
        Policy::Ask(why) => assert!(why.contains("let go of a career recording kept for Replay") && why.contains("fixture 3") && why.contains("keep false"), "{why}"),
        p => panic!("{p:?}"),
    }
    match policy("POST", "/api/career/c-1/live/keep", &json!({"night": "w3", "keep": false})) {
        Policy::Ask(why) => assert!(why.contains("night") && why.contains("w3"), "{why}"),
        p => panic!("{p:?}"),
    }
    assert!(matches!(policy("POST", "/api/career/c-1/live/keep", &json!({"fixture": 3, "keep": "yes"})), Policy::Ask(_)));
    assert!(matches!(policy("POST", "/api/career/c-1/live/keep", &json!({"fixture": 3})), Policy::Ask(_)));
    let area = area_of("/api/career/c-1/live");
    for w in ["/:id/live {night | match, since}", "/:id/live/map/:map", "POST /:id/live/watch", "POST /:id/live/keep", "Replay later"] {
        assert!(area.contains(w), "{w}");
    }
}

#[test]
fn a_finished_league_match_keeps_its_recording() {
    let mut c = career("c-live-done");
    let o = Outcome { score: [16, 9], recording: Some("career-c_live_done_f0_1_de_dust2_1.csv".into()), ..Default::default() };
    let i = c.league.as_ref().unwrap().fixtures.iter().position(|f| f.a != c.clan.id && f.b != c.clan.id).unwrap();
    season::real_done(&mut c, i, &o);
    let f = &c.league.as_ref().unwrap().fixtures[i];
    assert_eq!((f.score, f.recording.as_deref()), (Some([16, 9]), Some("career-c_live_done_f0_1_de_dust2_1.csv")));
    // (an old save without the fields reads, and a fixture without them writes none)
    let s = serde_json::to_value(&c.league.as_ref().unwrap().fixtures[(i + 1) % 2]).unwrap();
    assert!(s.get("keep").is_none() && s.get("recording").is_none(), "{s}");
}

/// The live map's picture of a real map (LS_LOCAL_GAME: a Half-Life folder with cstrike; LS_LOCAL_MAP,
/// de_dust2 by default): drawn on its own thread, kept on disk with its framing, served once it's
/// there. LS_LOCAL_OUT: the picture and its framing are copied there (the page's test picture).
#[test]
#[ignore]
fn the_live_maps_picture_of_a_real_map() {
    let hl = PathBuf::from(std::env::var("LS_LOCAL_GAME").expect("LS_LOCAL_GAME"));
    let map = std::env::var("LS_LOCAL_MAP").unwrap_or_else(|_| "de_dust2".into());
    let g = std::sync::Arc::new(crate::game::Game::new(&hl, "cstrike"));
    let st: Shared = std::sync::Arc::new(crate::server::AppState {
        current: std::sync::RwLock::new(Some(g.clone())),
        hosts: std::sync::RwLock::new(vec!["127.0.0.1:1".into()]),
        lan_hosts: std::sync::RwLock::new(vec![]),
        token: std::sync::RwLock::new("testtoken0123456789".into()),
        app: std::sync::OnceLock::new(),
        phone: std::sync::Mutex::new(crate::app_api::Phone::default()),
    });
    let m = crate::tools::mapinfo::locate(&g, &map).expect("the map");
    let (png, js) = picture_files(&m).unwrap();
    let _ = std::fs::remove_file(&png);
    let _ = std::fs::remove_file(&js);
    let started = Instant::now();
    assert_eq!(picture_state(&st, &map, None)["state"], "making");
    let mut v = Value::Null;
    while started.elapsed() < Duration::from_secs(300) {
        v = picture_state(&st, &map, None);
        if v["state"] != "making" {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    println!("drawn in {:?}: {v}", started.elapsed());
    assert_eq!(v["state"], "ready", "{v}");
    let bytes = std::fs::read(&png).unwrap();
    assert!(bytes.starts_with(b"\x89PNG"));
    // (the frame puts the map's spawns inside the picture)
    let f = &v["frame"];
    assert!(f["zoom"].as_f64().unwrap() > 0.0);
    if let Ok(out) = std::env::var("LS_LOCAL_OUT") {
        std::fs::create_dir_all(&out).unwrap();
        std::fs::copy(&png, PathBuf::from(&out).join(format!("live-{map}.png"))).unwrap();
        std::fs::write(PathBuf::from(&out).join(format!("live-{map}.json")), f.to_string()).unwrap();
    }
}

/// A regional cup's game between two other clans on the hidden server (career-regions): the live
/// feed knows its clans by its queue entry, its result keeps its recording, Replay later keeps that
/// past the career's last N, and its file name (career-<id>_f<cup code>_<try>_...) is in the trim's
/// pattern like a league fixture's; World Cyber Gathering codes too.
#[test]
fn cup_and_world_finals_games_watch_keep_and_trim_like_fixtures() {
    // (the hidden server's one running match is the process's: tools::health career_live_test_lock)
    let _live = crate::tools::health::career_live_test_lock();
    use super::super::regions;
    let mut c = career("c-live-cup");
    // (the quick model plays the league to the cut; the cups are drawn there)
    c.league.as_mut().unwrap().level = "quick".into();
    // (your nights until the cups are drawn at the cut)
    for _ in 0..40 {
        if regions::get(&c).is_some() {
            break;
        }
        let Some(n) = c.nights.iter().find(|n| n.state != "done" && matches!(n.kind.as_str(), "match" | "cup" | "lan" | "scrim")).cloned() else { break };
        super::super::finish_night(&mut c, &n, Outcome { score: [16, 9], how: "skip".into(), map: n.map.clone(), ..Default::default() });
    }
    let (code, mut g) = regions::world_games(&c).into_iter().find(|(q, f)| *q >= regions::CUP_BASE && f.a != c.clan.id && f.b != c.clan.id).expect("a cup game between two other clans");
    // (as if the hidden server were playing it now)
    regions::edit(&mut c, code, |f| {
        f.score = None;
        f.recording = None;
    });
    g.score = None;
    assert_eq!(regions::fixture(&c, code).map(|f| (f.a, f.b)), Some((g.a.clone(), g.b.clone())));
    // the live feed: its clans from its queue entry while it runs
    let mid = season::fixture_match_id(&c, code, 1);
    assert!(mid.contains(&format!("_f{code}_1")), "{mid}");
    c.league.as_mut().unwrap().running = Some((code, mid.clone()));
    let id = format!("c-live-cup-{}", std::process::id());
    c.id = id.clone();
    save::save_to(&save::dir(&id), &c).unwrap();
    let base = std::env::temp_dir().join(format!("ls-live-cup-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("hl/cstrike")).unwrap();
    let hidden = base.join("simrec");
    std::fs::create_dir_all(&hidden).unwrap();
    let pa = super::super::clan::game_name(&c, season::five(&c, &g.a)[0]);
    std::fs::write(hidden.join("de_x_1.csv"), format!("P,4,{pa},1\n{}", s_row(3.0, 4, 1, 1.0, 2.0, 100))).unwrap();
    let st: Shared = std::sync::Arc::new(crate::server::AppState {
        current: std::sync::RwLock::new(Some(std::sync::Arc::new(crate::game::Game::new(&base.join("hl"), "cstrike")))),
        hosts: std::sync::RwLock::new(vec!["127.0.0.1:1".into()]),
        lan_hosts: std::sync::RwLock::new(vec![]),
        token: std::sync::RwLock::new("testtoken0123456789".into()),
        app: std::sync::OnceLock::new(),
        phone: std::sync::Mutex::new(crate::app_api::Phone::default()),
    });
    crate::tools::health::set_career_live(Some(crate::tools::health::CareerLive { match_id: mid.clone(), simrec: hidden.clone(), speed: 3.0, now: 3.0 }));
    let v = answer(&st, &id, &Ask { night: None, match_id: Some(mid.clone()), since: None }).unwrap();
    crate::tools::health::set_career_live(None);
    assert_eq!(v["clans"], json!([g.a, g.b]), "{v}");
    assert_eq!((v["players"][0]["clan"].as_u64(), v["map"].is_null()), (Some(0), true));
    // its result in, from the hidden server: the recording kept on the game; "Replay later" (the
    // route's edit) on it
    let pre = format!("career-{}_", id.replace('-', "_"));
    let name = format!("{pre}f{code}_1_de_x_1.csv");
    regions::result_in(&mut c, code, &Outcome { score: [16, 12], recording: Some(name.clone()), ..Default::default() }, "skip");
    assert_eq!(regions::fixture(&c, code).and_then(|f| f.recording), Some(name.clone()));
    assert!(c.league.as_ref().unwrap().running.is_none());
    regions::edit(&mut c, code, |f| f.keep = true);
    let dir = base.join("recs");
    std::fs::create_dir_all(&dir).unwrap();
    let old = SystemTime::now() - Duration::from_secs(5 * 3600);
    let lan = format!("{pre}f{}_1_de_y_1.csv", regions::LAN_BASE + 3);
    for (i, n) in [&name, &lan].iter().enumerate() {
        std::fs::write(dir.join(n), vec![b'x'; 1 << 20]).unwrap();
        std::fs::File::options().write(true).open(dir.join(n)).unwrap().set_modified(old + Duration::from_secs(i as u64)).unwrap();
    }
    let others = super::super::recordings::others(&c, &dir);
    assert_eq!(others.iter().map(|o| (o.0.clone(), o.3)).collect::<Vec<_>>(), vec![(name.clone(), true), (lan.clone(), false)], "both in the pattern; the cup game's kept by hand");
    // keep none: the World Cyber Gathering's unkept one goes, the cup game's kept one stays; let go, it goes and its game loses the name
    super::super::recordings::set(&mut c, 1, 50);
    c.extra.insert("recordings".into(), json!({"keep": 1, "cap_mb": 50}));
    let gone = super::super::recordings::others_to_trim(&others, 0, 50 << 20, SystemTime::now());
    assert_eq!(gone, vec![lan.clone()]);
    regions::edit(&mut c, code, |f| f.keep = false);
    let all = super::super::recordings::others(&c, &dir);
    assert_eq!(super::super::recordings::others_to_trim(&all, 0, 50 << 20, SystemTime::now()), vec![name.clone(), lan.clone()]);
    // (trim with the career's own settings: keep 1 → the older one goes and its game forgets it)
    c.extra.insert("recordings".into(), json!({"keep": 1, "cap_mb": 50}));
    let gone = super::super::recordings::trim(&mut c, &dir);
    assert!(gone.contains(&name), "{gone:?}");
    assert!(regions::fixture(&c, code).and_then(|f| f.recording).is_none(), "trimmed: no Replay button");
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::remove_dir_all(save::dir(&id));
}
