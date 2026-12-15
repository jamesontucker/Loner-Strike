use super::*;

/// A sample line: S,t,id,team,x,y,z,vx,vy,vz,yaw,pitch,duck,ground,weapon,clip,keys,hp,venemy,enemydist,matedist
fn s(t: f32, id: u8, team: u8, x: i32) -> String {
    format!("S,{t:.2},{id},{team},{x},0,0,0,0,0,0.0,0.0,0,1,28,30,8,100,0,99999,99999\n")
}

/// Four rounds, you (id 1) and Mate (2) on T against Kevin (3) and Clamp (4) on CT
fn game() -> String {
    let mut c = String::from("P,1,Tester,0\nP,2,Mate,1\nP,3,Kevin,1\nP,4,Clamp,1\n");
    // (round: start, end, winner, deaths [(t, killer, victim)], loadouts [(id, detail)])
    let rounds: [(f32, f32, u8, Vec<(f32, u8, u8)>, Vec<(u8, &str)>); 4] = [
        (10.0, 60.0, 2, vec![(15.0, 3, 1), (16.0, 2, 3), (40.0, 4, 2)], vec![(1, "131072;0;0;0;800;0;0;0"), (2, "131072;0;0;0;800;0;0;0"), (3, "65536;0;0;0;800;0;0;0"), (4, "65536;0;0;0;800;0;0;0")]),
        (70.0, 120.0, 1, vec![(75.0, 1, 3), (80.0, 4, 1), (90.0, 2, 4)], vec![(1, "131072;100;0;0;1500;0;1;0"), (2, "131072;100;0;0;1500;0;0;0"), (3, "65536;100;1;0;2400;0;0;0"), (4, "65536;100;1;0;2400;0;0;0")]),
        // you on a full buy (AK, armor and helmet), they on a save with a Deagle: they win it
        (130.0, 180.0, 2, vec![(140.0, 3, 2), (150.0, 4, 1)], vec![(1, "268566528;100;1;0;300;1;0;0"), (2, "268566528;100;1;0;300;0;0;0"), (3, "67174400;0;0;0;1000;0;0;0"), (4, "67174400;0;0;0;1000;0;0;0")]),
        // Mate goes first, you win it 1v2
        (190.0, 240.0, 1, vec![(195.0, 3, 2), (200.0, 1, 3), (210.0, 1, 4)], vec![(1, "268566528;100;1;0;300;0;0;0"), (2, "268566528;100;1;0;300;0;0;0"), (3, "4194304;100;1;1;800;0;0;0"), (4, "4194304;100;1;1;800;0;0;0")]),
    ];
    for (i, (start, end, winner, deaths, gear)) in rounds.iter().enumerate() {
        c.push_str(&format!("R,{start:.2},start\n"));
        if i == 0 {
            c.push_str(&format!("E,{:.2},0,plan,T;Rush B\nE,{:.2},0,plan,CT;Stack A\n", start + 1.0, start + 1.0));
        }
        for (id, d) in gear {
            c.push_str(&format!("E,{:.2},{id},loadout,{d}\n", start + 5.0));
        }
        if i == 1 {
            c.push_str(&format!("E,{:.2},1,throw,25\nE,85.00,2,planted,\n", start + 2.0));
        }
        if i == 2 {
            c.push_str("E,135.00,3,throw,4\nH,136.00,3,1,40,0,1\n");
        }
        let mut t = *start;
        while t <= *end {
            for (id, team, x) in [(1u8, 1u8, 50), (2, 1, 60), (3, 2, 150), (4, 2, 160)] {
                if !deaths.iter().any(|(dt, _, v)| *v == id && *dt < t) {
                    c.push_str(&s(t, id, team, x));
                }
            }
            for (dt, k, v) in deaths {
                if *dt >= t && *dt < t + 1.0 {
                    c.push_str(&format!("H,{dt:.2},{k},{v},100,1\nK,{dt:.2},{k},{v},1,ak47\n"));
                }
            }
            t += 1.0;
        }
        c.push_str(&format!("R,{end:.2},end,{winner}\n"));
    }
    c.push_str("E,250.00,0,mapend,\n");
    c
}

fn places(p: [i32; 3]) -> String {
    match p[0] {
        0..=99 => "LongA".into(),
        100..=199 => "BombsiteB".into(),
        _ => String::new(),
    }
}

fn review() -> Review {
    let rec = crate::tools::replay::parse_recording(std::io::BufReader::new(game().as_bytes())).unwrap();
    build(&rec, "de_dust2", &places, Some("coach-m1_de_dust2_1.csv")).expect("a review")
}

#[test]
fn a_game_becomes_careers_outcome_with_the_coachs_notes() {
    let r = review();
    let o = &r.outcome;
    assert_eq!(r.you, "Tester");
    assert_eq!(r.team, 1);
    assert_eq!(o.score, [2, 2]);
    assert_eq!(o.log.iter().map(|x| x.w).collect::<Vec<_>>(), [1, 0, 1, 0]);
    assert_eq!(o.log.iter().map(|x| x.side.as_str()).collect::<Vec<_>>(), ["CT", "T", "CT", "T"]);
    // your side first, you as "you"
    let ours: Vec<&str> = o.teams[0].iter().map(|l| l.id.as_str()).collect();
    assert!(ours.contains(&"you") && ours.contains(&"Mate") && o.teams[0].len() == 2, "{ours:?}");
    let me = o.teams[0].iter().find(|l| l.id == "you").unwrap();
    assert_eq!((me.k, me.d, me.clutch, me.ok, me.od), (3, 3, 1, 1, 1));
    // the kills as Career keeps them: seconds into the round
    assert_eq!(o.kills.len(), 11);
    assert_eq!((o.kills[0].round, o.kills[0].t, o.kills[0].by.as_str(), o.kills[0].of.as_str()), (0, 5.0, "Kevin", "you"));
    // plans, buys, the clutch, how rounds ended
    assert_eq!(o.log[0].plans, ["Rush B", "Stack A"]);
    assert_eq!(o.log[2].buy, [0, 1], "your full buy against their save");
    assert_eq!((o.log[3].clutch.as_str(), o.log[3].vs), ("you", 2));
    assert_eq!(o.log[0].why, "elim");
    // the same coach as Career, in Play's voice: your team's notes, and "keep doing this" about you
    assert!(!o.coach.is_empty());
    assert!(o.coach.iter().all(|n| n.key.starts_with("coach.play.")), "{:?}", o.coach);
    assert_eq!((o.coach[0].kind.as_str(), o.coach[0].key.as_str()), ("keep", "coach.play.keepClutch"));
    assert!(!o.coach.iter().any(|n| n.key.contains("keepBest")), "a bot is never the advice");
    assert!(o.coach.iter().filter(|n| n.kind != "keep").all(|n| n.args.contains_key("them")));
    assert!(o.coach.iter().all(|n| ["keep", "cost", "try"].contains(&n.kind.as_str())));
    assert!(o.coach.iter().filter(|n| n.replay.is_some()).all(|n| n.replay.as_ref().unwrap().0 == "coach-m1_de_dust2_1.csv"));
}

#[test]
fn each_round_has_its_deaths_trades_grenades_and_buys() {
    let r = review();
    assert_eq!(r.more.len(), 4);
    let r1 = &r.more[0];
    assert_eq!(r1.side, "T");
    assert_eq!(r1.deaths.len(), 3);
    // you died first, and Mate traded you a second later
    assert_eq!((r1.deaths[0].of.as_str(), r1.deaths[0].by.as_str(), r1.deaths[0].traded, r1.deaths[0].ours), ("you", "Kevin", true, true));
    assert_eq!(r1.deaths[0].place, "Long A");
    assert_eq!(r1.sides[0].traded, 1);
    assert!(r1.died && r1.died_at == "Long A");
    // your flash, their HE and its damage
    assert_eq!(r.more[1].sides[0].flash, 1);
    assert_eq!(r.more[2].sides[1].he, 1);
    assert_eq!(r.more[2].sides[1].he_dmg, 40);
    // gear: an AK, armor and a helmet (and your HE), averaged over the side
    assert_eq!(r.more[2].sides[0].value, (3800 + 3500) / 2);
    assert_eq!(r.more[2].sides[1].value, 650);
    // why each round went the way it did (career/coach.rs why)
    let keys: Vec<&str> = r.more[0].why.iter().map(|w| w["key"].as_str().unwrap()).collect();
    assert_eq!(keys[0], "why.openedLostTraded");
    assert!(keys.contains(&"why.plansPicked"), "{keys:?}");
    assert!(r.more[3].why.iter().any(|w| w["key"] == "why.clutchOurs"));
}

#[test]
fn the_swings_and_the_tips() {
    let r = review();
    let keys: Vec<(u32, &str)> = r.swings.iter().map(|s| (s.round, s.key.as_str())).collect();
    assert!(keys.contains(&(3, "swing.upsetLost")), "{keys:?}");
    assert!(keys.contains(&(4, "swing.clutchOurs")) || keys.contains(&(4, "swing.comeback")), "{keys:?}");
    assert!(r.swings.len() <= 3 && r.swings.windows(2).all(|w| w[0].round < w[1].round));
    assert!(!r.tips.is_empty() && r.tips.len() <= 4);
}

#[test]
fn too_short_or_nobody_to_coach() {
    // two rounds only
    let text: String = game().lines().take_while(|l| !l.starts_with("R,130")).map(|l| format!("{l}\n")).collect();
    let rec = crate::tools::replay::parse_recording(std::io::BufReader::new(text.as_bytes())).unwrap();
    assert!(build(&rec, "de_dust2", &places, None).is_none());
    // bots only
    let bots = game().replace("P,1,Tester,0", "P,1,Tester,1");
    let rec = crate::tools::replay::parse_recording(std::io::BufReader::new(bots.as_bytes())).unwrap();
    assert!(build(&rec, "de_dust2", &places, None).is_none());
}

#[test]
fn gear_and_buys() {
    // AK (bit 28), armor with a helmet, a kit, an HE and two flashes
    assert_eq!(gear("268435456;100;1;1;4200;1;2;0"), Some((2500 + 1000 + 200 + 300 + 400, 4200)));
    // the spawn pistols are free
    assert_eq!(gear("131072;0;0;0;800;0;0;0"), Some((0, 800)));
    assert_eq!(gear("bad"), None);
    assert_eq!((buy_of(3100, 1), buy_of(3100, 2), buy_of(900, 1), buy_of(3400, 2)), (0, 2, 1, 0));
}

#[test]
fn whole_files_and_ids() {
    let dir = std::env::temp_dir().join(format!("ls-coach-whole-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let done = dir.join("coach_de_dust2_1.csv");
    std::fs::write(&done, game()).unwrap();
    assert!(whole(&done, true), "the map ended");
    let going = dir.join("coach_de_dust2_2.csv");
    std::fs::write(&going, "R,1.00,start\n").unwrap();
    assert!(!whole(&going, true), "still being written");
    assert!(!whole(&going, false), "closed, but written a moment ago");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(plain_id("m1765600000"));
    for bad in ["", "m", "x123", "m12a", "m../1", "m1/2"] {
        assert!(!plain_id(bad), "{bad}");
    }
}

/// The review the Playwright spec shows (tests/fixtures/coach): `LS_COACH_FIXTURE=<folder>`
#[test]
fn write_the_page_fixture() {
    let Ok(dir) = std::env::var("LS_COACH_FIXTURE") else { return };
    let mut r = review();
    r.id = "m1765640000".into();
    r.at = 1765640000;
    r.places = true;
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(Path::new(&dir).join("synthetic.json"), serde_json::to_string_pretty(&r).unwrap()).unwrap();
}

/// A review made again from a kept recording, with the map's place names from a game copy
/// (LS_COACH_REC=<coach-...csv> LS_LOCAL_GAME=<game copy> LS_COACH_FIXTURE=<folder>: real.json),
/// so the page's fixture follows the review's code without playing the game again
#[test]
#[ignore]
fn review_again_from_a_recording() {
    let rec_path = std::path::PathBuf::from(std::env::var("LS_COACH_REC").expect("LS_COACH_REC"));
    let g = crate::game::Game::new(Path::new(&std::env::var("LS_LOCAL_GAME").expect("LS_LOCAL_GAME")), "cstrike");
    let rec = crate::tools::replay::parse_recording(std::io::BufReader::new(std::fs::File::open(&rec_path).unwrap())).unwrap();
    let name = rec_path.file_name().unwrap().to_string_lossy().to_string();
    let nav = crate::career::coach_nav(&g, "de_dust2");
    let places = |q: [i32; 3]| crate::tools::health::place_at(nav.as_ref(), [q[0] as f32, q[1] as f32, q[2] as f32]);
    // (LS_COACH_AS: the game from that player's seat, a bot that really played)
    let who = std::env::var("LS_COACH_AS").ok();
    let mut r = build_for(&rec, "de_dust2", &places, Some(&name), who.as_deref()).expect("a review");
    if who.is_some() {
        r.you = "you".into();
    }
    let at: u64 = name.trim_end_matches(".csv").rsplit('_').next().unwrap().parse().unwrap();
    r.id = format!("m{at}");
    r.at = at;
    r.places = nav.is_some();
    println!("tips: {:?}\nswings: {:?}", r.tips, r.swings);
    let dir = std::env::var("LS_COACH_FIXTURE").expect("LS_COACH_FIXTURE");
    std::fs::create_dir_all(&dir).unwrap();
    let file = if who.is_some() { "real-active.json" } else { "real.json" };
    std::fs::write(Path::new(&dir).join(file), serde_json::to_string_pretty(&r).unwrap()).unwrap();
}

/// R-040: a review that can't be written (a full disk) doesn't lose the game's recording: its copy
/// goes, the recording stays for the next look; a recording that can never be a review goes
#[test]
fn a_review_that_cant_be_written_keeps_the_recording() {
    let d = std::env::temp_dir().join(format!("ls-coach-keep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let src = d.join("coach-game_de_dust2_1700000000.csv");
    std::fs::write(&src, game()).unwrap();
    let recs = d.join("recordings");
    // (the reviews folder can't be made: a file is in its place)
    let blocked = d.join("reviews");
    std::fs::write(&blocked, b"not a folder").unwrap();
    let mut r = review();
    r.id = "m1700000000".into();
    let name = "coach-m1700000000_de_dust2_1700000000.csv";
    assert!(keep_review(r.clone(), &src, name, &recs, &blocked).is_err());
    assert!(!recs.join(name).exists(), "the copy goes with the review");
    assert!(src.is_file());
    assert!(!source_goes(&Err(Fail::Write("disk full".into()))), "kept for the next look");
    assert!(source_goes(&Err(Fail::Bad("not a recording".into()))));
    assert!(source_goes(&Ok(None)) && source_goes(&Ok(Some("m1".into()))));
    // the next look, with room: the review and its copy
    let reviews = d.join("reviews2");
    keep_review(r, &src, name, &recs, &reviews).unwrap();
    assert!(reviews.join("m1700000000.json").is_file() && recs.join(name).is_file());
    let _ = std::fs::remove_dir_all(&d);
}
