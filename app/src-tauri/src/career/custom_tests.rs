// Custom leagues (custom.rs): files in and out, strict checks (with a fuzz of bad files), and whole
// seasons of user-made leagues through every system a night touches.
use super::*;
use crate::career as cr;
use crate::career::save::{Career, Stats};

fn pf(name: &str, pos: &str, s: u8) -> PlayerFile {
    PlayerFile { name: name.into(), country: "se".into(), age: 21, pos: pos.into(), gun: if pos == "awp" { "awp".into() } else { "ak47".into() }, stats: Stats { aim: s, reflexes: s, nerve: s, teamwork: s, aggression: 50, utility: s }, ..Default::default() }
}

fn clan(key: &str, name: &str, strength: u8, players: Vec<PlayerFile>) -> ClanEntry {
    ClanEntry { key: key.into(), name: name.into(), tag: name.chars().take(3).collect(), region: "us".into(), style: "plain".into(), strength, players, ..Default::default() }
}

/// A league of `tiers` tiers, each listing `per` clans (made players only)
fn league(tiers: &[usize]) -> LeagueFile {
    let mut clans = Vec::new();
    let mut tf = Vec::new();
    let mut n = 0;
    for (t, &per) in tiers.iter().enumerate() {
        let mut keys = Vec::new();
        for i in 0..per {
            n += 1;
            let key = format!("k{n}");
            clans.push(clan(&key, &format!("Clan {t}-{i}"), 50 + (t as u8) * 8 + (i as u8 % 5), vec![]));
            keys.push(key);
        }
        tf.push(TierFile { name: format!("Tier {}", t + 1), clans: keys });
    }
    LeagueFile { format: FORMAT.into(), version: VERSION, name: "Basement LAN League".into(), length: "normal".into(), maps: vec![], tiers: tf, clans, sparring: None, start: 0 }
}

/// A new Custom world career with your own clan in the league `f` (as the new-career request makes it)
fn career_in(id: &str, f: &LeagueFile) -> Career {
    let own = cr::tryouts::own_clan("Old Crew", "OC", "[tag]", "us", &[]).unwrap();
    let mut c = cr::new_own_career(id, "cstrike", 1, own);
    c.extra.insert("customWorld".into(), json!(true));
    apply_new(&mut c, f, None, &|m| m.to_string()).unwrap();
    // (four signed: the season can be played)
    let ids: Vec<String> = c.players.iter().filter(|p| p.clan == cr::tryouts::TRIAL).map(|p| p.id.clone()).take(4).collect();
    let me = c.clan.id.clone();
    for id in ids {
        if let Some(p) = c.player_mut(&id) {
            p.clan = me.clone();
        }
    }
    cr::tryouts::fill_starters(&mut c);
    // (as api_new: the slider's genders, a file's kept)
    cr::people::genders_for_new(&mut c);
    c
}

/// Plays nights as Skip does on Quick (old Locker room questions answered first choice), calling
/// what the page, notifications and game feel call along the way; up to `nights`, or the season's end
fn play(c: &mut Career, nights: usize) {
    c.league.as_mut().unwrap().level = "quick".into();
    for _ in 0..nights {
        for i in 0..c.events.len() {
            if c.events[i].answer.is_none() {
                let _ = cr::story::answer(c, i, 0);
            }
        }
        if c.league.as_ref().is_some_and(|s| !s.ended.is_empty()) {
            break;
        }
        let Some(n) = c.nights.iter().find(|n| n.state != "done" && n.kind != cr::rest::KIND).cloned() else { break };
        // (a rest night before it passes by itself)
        let n = cr::ready_to_start(c, &n.id, "quick", false).unwrap_or_else(|e| panic!("night {} blocked: {e}", n.id)).clone();
        // the night's files as the game gets them (team names, people, game feel)
        if n.kind == "match" {
            let d = std::env::temp_dir().join(format!("ls-custom-{}-{}", c.id, n.id));
            let (_, _feel) = cr::night::write_night(None, &d, &d.join("data"), c, &n).unwrap();
            let _ = std::fs::remove_dir_all(&d);
        }
        let o = cr::quick_night(c, &n);
        cr::finish_night(c, &n, o);
        let _ = cr::view(c, None);
        let _ = cr::alerts::moments(c, 1_765_000_000);
        let _ = cr::feel::scrapbook(c);
        let _ = cr::transfers::view(c);
    }
}

fn play_season(c: &mut Career) {
    play(c, 200);
    assert!(!c.league.as_ref().unwrap().ended.is_empty(), "the season ends: {:?}", c.nights.iter().filter(|n| n.state != "done").map(|n| &n.id).collect::<Vec<_>>());
    // (the top tier's champion goes to the World Cyber Gathering since regions: stayed home, these seasons
    // are about the league; regions.rs)
    if cr::worlds::qualified(c) {
        cr::regions::stay_home(c).unwrap();
    }
}

#[test]
fn templates_are_invented_and_check_clean() {
    let d = template_dialtone("t1", "cstrike");
    assert_eq!(d.tiers.len(), 4);
    assert_eq!(d.tiers[0].clans.len(), 7, "the Dial Tone League's seven (you make eight)");
    let (back, notes) = check(&parse(&serde_json::to_string(&d).unwrap()).unwrap()).unwrap();
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(back.clans.len(), d.clans.len());
    // every clan is one of the pre-made world's or the ladder's made-up names
    for e in &back.clans {
        let made = cr::world::LEAGUE.iter().any(|s| s.name == e.name) || cr::ladder::ADJ.iter().any(|a| e.name.starts_with(a));
        assert!(made, "{}", e.name);
        assert!(e.players.len() >= 5);
    }
    assert_eq!(back.sparring.as_ref().unwrap().name, cr::world::SPARRING.name);
    let s = template_small("t2");
    let (s2, _) = check(&s).unwrap();
    assert_eq!((s2.tiers.len(), s2.clans.len()), (1, 7));
    assert!(s2.clans.iter().all(|e| e.players.len() == 5 && e.players.iter().all(|p| p.gender.is_empty())));
    // the same seed, the same league
    assert_eq!(template_small("t2"), s);
}

#[test]
fn check_cleans_names_and_refuses_what_it_cant_fix() {
    let mut f = league(&[3]);
    f.clans[0].name = "  <b>\"Old;Crew\"</b>  ".into();
    f.clans[0].tag = "O C|=".into();
    f.clans[0].players = vec![pf("#dvst", "awp", 99), pf("dvst", "entry", 60), pf("x\ny", "lurk", 60)];
    f.clans[0].logo = Some(json!({"sh": 1, "pat": 2, "sym": 3, "c1": "#112233", "c2": "#445566", "c3": "javascript:x"}));
    f.clans[1].region = "../etc".into();
    f.maps = vec!["de_dust2.bsp".into(), "DE_NUKE".into(), "de_dust2".into()];
    let (g, notes) = check(&f).unwrap();
    let c0 = &g.clans[0];
    assert_eq!(c0.name, "bOldCrew/b");
    assert_eq!(c0.tag, "OC");
    assert!(c0.logo.is_none(), "a crest with a bad color is dropped");
    assert_eq!(c0.players[0].name, "dvst");
    assert_eq!(c0.players[1].name, "dvst2", "a clash gets a number");
    assert!(!notes.is_empty());
    assert_eq!(c0.players[2].name, "xy");
    assert_eq!(c0.players[0].stats.aim, 95, "no points budget, but 95 at most");
    assert_eq!(g.clans[1].region, "us");
    assert_eq!(g.maps, ["de_dust2", "de_nuke"]);
    // refused, with why
    let refuse = |mut f: LeagueFile, edit: &dyn Fn(&mut LeagueFile)| {
        edit(&mut f);
        check(&f).expect_err("refused")
    };
    let base = league(&[3, 3]);
    assert!(refuse(base.clone(), &|f| f.maps = vec!["../../maps/x".into()]).contains("no folders"));
    assert!(refuse(base.clone(), &|f| f.maps = vec!["C:\\maps\\de_x".into()]).contains("no folders"));
    assert!(refuse(base.clone(), &|f| f.maps = vec!["aim_map".into()]).contains("de_ and cs_"));
    refuse(base.clone(), &|f| f.maps = (0..17).map(|i| format!("de_m{i}")).collect());
    refuse(base.clone(), &|f| f.tiers.clear());
    refuse(base.clone(), &|f| f.tiers = vec![f.tiers[0].clone(); 5]);
    refuse(base.clone(), &|f| f.tiers[1].clans = f.tiers[0].clans.clone());
    refuse(base.clone(), &|f| f.tiers[0].clans.truncate(1));
    refuse(base.clone(), &|f| f.tiers[0].clans.push("nope".into()));
    refuse(base.clone(), &|f| f.clans[1].key = f.clans[0].key.clone());
    refuse(base.clone(), &|f| f.clans[0].key = "../x".into());
    refuse(base.clone(), &|f| f.clans[0].name = "<>".into());
    refuse(base.clone(), &|f| f.clans[0].players = vec![pf("ok", "awp", 60); 13]);
    refuse(base.clone(), &|f| f.clans[0].players = vec![pf("\"", "awp", 60)]);
    refuse(base.clone(), &|f| f.name = String::new());
    let mut big = league(&[40, 40, 40, 40]);
    big.clans.push(clan("k999", "One Too Many", 60, vec![]));
    check(&big).expect_err("161 clans");
    assert!(parse(&format!("{{\"format\":\"lsleague\",\"version\":1,\"name\":\"{}\"}}", "x".repeat(MAX_BYTES))).unwrap_err().contains("too big"));
    assert!(parse("{\"format\":\"lsleague\",\"version\":2}").unwrap_err().contains("newer"));
    assert!(parse("{\"format\":\"lsroster\",\"version\":1}").is_err());
    assert!(parse("{\"format\":\"lsleague\",\"version\":1,\"tiers\":\"x\"}").is_err(), "a type that's wrong is refused");
}

/// The import fuzz: valid files broken at random (types swapped, numbers and strings out of range,
/// paths, markup, huge and deep values, keys dropped) never panic; what's accepted always holds
/// the rules, and a career can be made from it
#[test]
fn league_file_fuzz() {
    let base = serde_json::to_value(template_dialtone("fz", "cstrike")).unwrap();
    let mut rng: u64 = 0x5eed_1ea9_0e00_0001;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    let nasty = [json!(null), json!(-1), json!(1e300), json!(u64::MAX), json!("../../../etc/passwd"), json!("C:\\Windows\\x.bsp"), json!("<script>alert(1)</script>"), json!("\u{0}\u{1b}[31m"), json!("x".repeat(5000)), json!([]), json!({}), json!([[[[[[[[1]]]]]]]]), json!(true), json!("de_dust2"), json!(""), json!(" ; # name"), json!("😀😀😀")];
    // (every place in the file, as a JSON pointer)
    fn paths(v: &Value, at: String, out: &mut Vec<String>) {
        out.push(at.clone());
        match v {
            Value::Object(m) => m.iter().for_each(|(k, x)| paths(x, format!("{at}/{}", k.replace('~', "~0").replace('/', "~1")), out)),
            Value::Array(a) => a.iter().enumerate().for_each(|(i, x)| paths(x, format!("{at}/{i}"), out)),
            _ => {}
        }
    }
    let mut all = Vec::new();
    paths(&base, String::new(), &mut all);
    let (mut accepted, mut refused) = (0, 0);
    for round in 0..3000 {
        let mut v = base.clone();
        for _ in 0..(1 + next() % 4) {
            let p = all[(next() as usize) % all.len()].clone();
            let (pick, n1, n2) = (next(), next(), next());
            let Some(cur) = v.pointer_mut(&p) else { continue };
            match pick % 5 {
                0 => *cur = nasty[(n1 as usize) % nasty.len()].clone(),
                1 => {
                    if let Value::Array(a) = cur {
                        if !a.is_empty() {
                            let x = a[0].clone();
                            for _ in 0..(n1 % 50) {
                                a.push(x.clone());
                            }
                        }
                    }
                }
                2 => {
                    if let Value::Object(m) = cur {
                        if let Some(k) = m.keys().nth((n1 as usize) % m.len().max(1)).cloned() {
                            m.remove(&k);
                        }
                    }
                }
                3 => {
                    if let Value::Array(a) = cur {
                        a.truncate((n2 % 3) as usize);
                    }
                }
                _ => {
                    if let Value::String(s) = cur {
                        s.push_str(nasty[(n2 as usize) % nasty.len()].as_str().unwrap_or("/.."));
                    }
                }
            }
        }
        let text = serde_json::to_string(&v).unwrap();
        let got = parse(&text).and_then(|f| check(&f));
        match got {
            Ok((f, _)) => {
                accepted += 1;
                assert!((1..=MAX_TIERS).contains(&f.tiers.len()));
                assert!(f.clans.len() <= MAX_CLANS && f.maps.len() <= MAX_MAPS);
                for m in &f.maps {
                    assert!(clean_map(m).is_ok() && !m.contains('/') && !m.contains('\\') && !m.contains(".."), "{m}");
                }
                for e in f.clans.iter().chain(f.sparring.iter()) {
                    assert!(e.name.chars().count() >= 2 && e.name.chars().count() <= 24);
                    assert!(!e.name.chars().any(|c| c.is_control() || "<>\"`;,|=\\".contains(c)), "{:?}", e.name);
                    assert!(e.players.len() <= MAX_PLAYERS);
                    assert!(cr::tryouts::REGIONS.contains(&e.region.as_str()));
                    for p in &e.players {
                        assert!(p.name.chars().count() >= 2 && !p.name.chars().any(|c| c.is_control() || "<>\"`;,|=\\".contains(c)), "{:?}", p.name);
                        assert!(p.stats.aim <= 95 && p.stats.aim >= 20);
                    }
                }
                for t in &f.tiers {
                    assert!((MIN_TIER..=MAX_TIER).contains(&t.clans.len()));
                }
                // (every 25th accepted one made into a career and a week played)
                if accepted % 25 == 1 {
                    let mut c = career_in(&format!("c-fz-{round}"), &f);
                    play(&mut c, 3);
                }
            }
            Err(e) => {
                refused += 1;
                assert!(!e.is_empty());
            }
        }
    }
    assert!(accepted > 100 && refused > 100, "the fuzz reached both sides: {accepted} accepted, {refused} refused");
    // and plain junk
    for junk in ["", "null", "[]", "{", "\u{feff}{}", "{\"format\":\"lsleague\"}", "{\"format\":\"lsleague\",\"version\":\"1\"}", "{\"format\":\"lsleague\",\"version\":1,\"clans\":[{\"players\":[{\"stats\":{\"aim\":999}}]}]}"] {
        assert!(parse(junk).and_then(|f| check(&f)).is_err(), "{junk}");
    }
    assert!(from_request(&json!(42)).is_err());
}

#[test]
fn a_three_clan_league_plays_through_seasons() {
    let mut f = league(&[2]);
    f.clans[0].players = vec![pf("Doorstop", "entry", 70), pf("Mop", "awp", 72), pf("Bucket", "support", 68)];
    let mut c = career_in("c-cl3", &f);
    let s = c.league.as_ref().unwrap();
    assert_eq!(s.clans.len(), 3);
    assert_eq!(s.name, "Basement LAN League", "one tier: the league's own name");
    assert_eq!(cr::season::rr(s), 3, "three round-robin weeks, a bye each");
    // (the file's three kept, two more made at its strength; the bench past five)
    let k1 = c.others.iter().find(|o| o.extra.get("key") == Some(&json!("k1"))).unwrap().id.clone();
    assert_eq!(c.players.iter().filter(|p| p.clan == k1).count(), 5);
    assert!(c.players.iter().any(|p| p.name == "Doorstop" && p.extra.get("custom").is_none()));
    assert!(c.others.iter().all(|o| !cr::world::LEAGUE.iter().any(|s| s.id == o.id)), "the pre-made league is gone");
    for season in 0..3 {
        play_season(&mut c);
        let s = c.league.as_ref().unwrap();
        assert!(!s.fixtures.iter().any(|f| f.stage == "semi"), "no semifinals with three");
        assert_eq!(s.fixtures.iter().filter(|f| f.stage == "final").count(), 1);
        assert!(s.fixtures.iter().all(|f| f.score.is_some()), "every match played, byes too");
        let table = cr::league::standings(&s.clans, &s.fixtures);
        let played: Vec<u32> = table.iter().map(|r| r.played).collect();
        assert!(played.iter().all(|&p| p >= 2), "{played:?}");
        cr::turn_season(&mut c).unwrap();
        let s = c.league.as_ref().unwrap();
        assert_eq!((s.division.as_str(), s.clans.len()), ("open", 3), "one tier: nowhere up or down (season {season})");
    }
    assert!(!cr::coop::may_start_up(&c), "no division up in a one-tier league");
}

#[test]
fn a_forty_clan_league_plays_the_seasons_weeks() {
    let f = league(&[40]);
    let mut c = career_in("c-cl40", &f);
    let s = c.league.as_ref().unwrap();
    assert_eq!(s.clans.len(), MAX_SEASON, "you and the 39 strongest");
    assert_eq!(cr::season::rr(s), 7, "a normal season's seven round-robin weeks");
    assert_eq!(cr::length::season_weeks(&c), 8);
    // every clan the same count, nobody twice a week
    for w in 1..=7 {
        let mut seen = std::collections::BTreeSet::new();
        for fx in s.fixtures.iter().filter(|f| f.week == w) {
            assert!(seen.insert(fx.a.clone()) && seen.insert(fx.b.clone()));
        }
        assert_eq!(seen.len(), 40);
    }
    play_season(&mut c);
    let s = c.league.as_ref().unwrap();
    assert_eq!(s.fixtures.iter().filter(|f| f.stage == "semi").count(), 2);
    let table = cr::league::standings(&s.clans, &s.fixtures);
    assert!(table.iter().all(|r| r.played == 8), "seven and the positional week each");
    cr::turn_season(&mut c).unwrap();
    // short seasons in a big league: five round-robin weeks
    c.extra.get_mut(STATE).unwrap()["length"] = json!("short");
    play_season(&mut c);
    cr::turn_season(&mut c).unwrap();
    assert_eq!(cr::season::rr(c.league.as_ref().unwrap()), 5);
}

#[test]
fn four_tiers_up_and_down_the_ladder_with_their_names() {
    let mut f = league(&[3, 4, 5, 3]);
    f.maps = vec!["de_nuke".into(), "de_train".into(), "cs_office".into()];
    f.tiers[3].name = "Champions".into();
    let mut c = career_in("c-cl4", &f);
    assert_eq!(c.league.as_ref().unwrap().clans.len(), 4);
    assert!(c.league.as_ref().unwrap().fixtures.iter().all(|x| ["de_nuke", "de_train", "cs_office"].contains(&x.map.as_str())), "the custom pool");
    assert_eq!(c.nights[0].map, "de_nuke", "the preseason scrim on the pool's first map");
    // win everything: up a tier a season, the tier's own name and size
    for (i, size) in [(1usize, 5usize), (2, 6), (3, 4)] {
        let me = c.clan.id.clone();
        c.league.as_mut().unwrap().level = "quick".into();
        // (your nights won 16-0: as the quick model can't promise)
        for _ in 0..100 {
            for i in 0..c.events.len() {
                if c.events[i].answer.is_none() {
                    let _ = cr::story::answer(&mut c, i, 0);
                }
            }
            let Some(n) = c.nights.iter().find(|n| n.state != "done" && n.kind != cr::rest::KIND).cloned() else { break };
            if c.league.as_ref().unwrap().ended.len() > 0 {
                break;
            }
            let n = cr::ready_to_start(&mut c, &n.id, "quick", false).unwrap().clone();
            let o = cr::save::Outcome { score: [16, 0], how: "skip".into(), map: n.map.clone(), ..Default::default() };
            cr::finish_night(&mut c, &n, o);
        }
        assert_eq!(c.league.as_ref().unwrap().ended, "champions");
        let _ = me;
        // (the third tier's leader won its region's cup as the wild card: stayed home; regions.rs)
        if cr::worlds::qualified(&c) {
            cr::regions::stay_home(&mut c).unwrap();
        }
        cr::turn_season(&mut c).unwrap();
        let s = c.league.as_ref().unwrap();
        assert_eq!(s.division, cr::ladder::DIVISIONS[i]);
        assert_eq!(s.clans.len(), size);
        assert!(s.name.starts_with("Basement LAN League "), "{}", s.name);
    }
    assert_eq!(c.league.as_ref().unwrap().name, "Basement LAN League Champions");
    // the top tier: the World Cyber Gathering for its finalists
    let mut top = c.clone();
    {
        let me = top.clan.id.clone();
        let s = top.league.as_mut().unwrap();
        s.ended = "champions".into();
        let _ = me;
    }
    assert!(cr::worlds::qualified(&top));
    assert_eq!(cr::ladder::next_division(&top), "invite", "no tier above the top");
    // lose everything: down a tier
    c.league.as_mut().unwrap().level = "quick".into();
    for _ in 0..100 {
        for i in 0..c.events.len() {
            if c.events[i].answer.is_none() {
                let _ = cr::story::answer(&mut c, i, 0);
            }
        }
        let Some(n) = c.nights.iter().find(|n| n.state != "done" && n.kind != cr::rest::KIND).cloned() else { break };
        if !c.league.as_ref().unwrap().ended.is_empty() {
            break;
        }
        let n = cr::ready_to_start(&mut c, &n.id, "quick", false).unwrap().clone();
        let o = cr::save::Outcome { score: [0, 16], how: "skip".into(), map: n.map.clone(), ..Default::default() };
        cr::finish_night(&mut c, &n, o);
    }
    assert_eq!(cr::ladder::next_division(&c), "premier");
}

#[test]
fn taking_over_one_of_its_clans() {
    let mut f = league(&[4, 3]);
    f.clans[5].name = "Lan Rats".into();
    f.clans[5].players = vec![pf("Ratking", "awp", 80), pf("Squeak", "entry", 70), pf("Cheddar", "support", 66), pf("Whisker", "lurk", 64), pf("Tail", "anchor", 62), pf("Pup", "entry", 50)];
    let mut c = cr::new_career("c-take", "cstrike", 1);
    c.extra.insert("customWorld".into(), json!(true));
    assert!(apply_new(&mut c.clone(), &f, Some("nope"), &|m| m.to_string()).is_err());
    apply_new(&mut c, &f, Some("k6"), &|m| m.to_string()).unwrap();
    assert_eq!(c.clan.name, "Lan Rats");
    assert_eq!(c.name, "Lan Rats");
    assert!(!c.others.iter().any(|o| o.id == cr::world::HOME.id) && !c.players.iter().any(|p| p.clan == cr::world::HOME.id), "Basement Heroes isn't in a custom league");
    let s = c.league.as_ref().unwrap();
    assert_eq!((s.division.as_str(), s.clans.len()), ("main", 3), "the clan's own tier");
    assert!(cr::takeover::goal(&c).is_some());
    assert!(c.messages.iter().any(|m| m.key == "takeover.irc.joined"));
    assert_eq!(c.players.iter().filter(|p| p.clan == c.clan.id && !p.bench).count(), 4, "you take a spot");
    play_season(&mut c);
    cr::turn_season(&mut c).unwrap();
    // a tier of two can't be taken over from
    let mut g = league(&[2]);
    g.tiers[0].clans.truncate(2);
    let mut c2 = cr::new_career("c-take2", "cstrike", 1);
    c2.extra.insert("customWorld".into(), json!(true));
    assert!(apply_new(&mut c2, &g, Some("k1"), &|m| m.to_string()).is_err());
    // never outside a Custom world
    let mut c3 = cr::new_career("c-take3", "cstrike", 1);
    assert!(apply_new(&mut c3, &f, None, &|m| m.to_string()).unwrap_err().contains("Custom world"));
}

#[test]
fn edits_between_seasons_keep_history_and_export_round_trips() {
    let f = league(&[3, 4]);
    let mut c = career_in("c-edit", &f);
    // before the first night: editable, and the season made again
    assert!(editable(&c).is_ok());
    let mut e = export(&c);
    assert_eq!(e.tiers[0].clans.len(), 4, "your clan in your tier");
    e.tiers[0].clans.push("new1".into());
    e.clans.push(clan("new1", "Fresh Faces", 64, vec![]));
    apply_edit(&mut c, &e, &|m| m.to_string()).unwrap();
    assert_eq!(c.league.as_ref().unwrap().clans.len(), 5);
    play(&mut c, 3);
    assert!(editable(&c).is_err(), "not mid-season");
    play_season(&mut c);
    assert!(editable(&c).is_ok());
    // a clan renamed, a player out, one in, a tier renamed, a clan moved up, the pool
    let mut e = export(&c);
    let (ck, cid) = {
        let o = c.others.iter().find(|o| o.extra.get("key") == Some(&json!("k1"))).unwrap();
        ("k1".to_string(), o.id.clone())
    };
    let ce = e.clans.iter_mut().find(|x| x.key == ck).unwrap();
    ce.name = "Renamed Crew".into();
    let out = ce.players.remove(0);
    ce.players.push(pf("Newbie", "entry", 55));
    let kept = ce.players[0].key.clone();
    let mem_before = c.players.iter().find(|p| p.id == kept).map(|p| p.memories.len());
    e.tiers[1].name = "Upstairs".into();
    let moved = e.tiers[0].clans.iter().find(|k| **k != ck && **k != my_key(&c)).cloned().unwrap();
    e.tiers[0].clans.retain(|k| *k != moved);
    e.tiers[1].clans.push(moved.clone());
    e.maps = vec!["de_train".into()];
    let notes = apply_edit(&mut c, &e, &|m| m.to_string()).unwrap();
    assert!(notes.iter().any(|n| n.contains("Team and Clan")), "{notes:?}");
    assert_eq!(c.clan_name(&cid), "Renamed Crew", "the same clan id, renamed");
    let gone = c.players.iter().find(|p| p.id == out.key).unwrap();
    assert_eq!(gone.clan, cr::people::LEFT);
    assert_eq!(c.players.iter().find(|p| p.id == kept).map(|p| p.memories.len()), mem_before, "history kept");
    assert!(c.players.iter().any(|p| p.name == "Newbie" && p.clan == cid));
    assert_eq!(tiers(&c)[1].0, "Upstairs");
    assert_eq!(maps(&c).unwrap(), ["de_train"]);
    cr::turn_season(&mut c).unwrap();
    assert!(c.league.as_ref().unwrap().fixtures.iter().all(|f| f.map == "de_train"));
    // the export makes a new career elsewhere (your clan in it as a clan of the league)
    let e2 = export(&c);
    let (e3, _) = check(&parse(&serde_json::to_string(&e2).unwrap()).unwrap()).unwrap();
    let c2 = career_in("c-edit2", &e3);
    assert!(c2.others.iter().any(|o| o.name == "Old Crew"), "the first career's clan is a rival now");
    // never outside a Custom world
    let mut plain = cr::new_career("c-edit3", "cstrike", 1);
    assert!(apply_edit(&mut plain, &e2, &|m| m.to_string()).is_err());
    // a pre-made Custom world made into a league of its own from its export
    plain.extra.insert("customWorld".into(), json!(true));
    let pre = export(&plain);
    assert_eq!(pre.tiers.len(), 1);
    apply_edit(&mut plain, &pre, &|m| m.to_string()).unwrap();
    assert!(on(&plain));
    assert_eq!(plain.league.as_ref().unwrap().clans.len(), 8);
}

#[test]
fn every_system_copes_with_user_made_data() {
    let mut f = league(&[5, 6]);
    // odd data: a 12-player clan, all-AWP rosters, old and young, women and men, a sparring partner
    f.clans[0].players = (0..12).map(|i| pf(&format!("Twelve{i}"), "awp", 40 + i as u8 * 4)).collect();
    f.clans[1].players = vec![pf("Gran", "anchor", 90), pf("Kiddo", "entry", 25)];
    f.clans[1].players[0].age = 60;
    f.clans[1].players[1].age = 13;
    f.clans[1].players[0].gender = "f".into();
    f.clans[1].players[0].real = "Margaret Smith".into();
    f.clans[1].players[0].arch = "salty_vet".into();
    f.clans[1].players[0].traits = "talk=chatty humor=dry ego=showoff".into();
    f.sparring = Some(clan("sp", "Practice Pals", 55, vec![]));
    let mut c = career_in("c-cope", &f);
    cr::events::set_world(&mut c, "full", &serde_json::Map::new()).unwrap();
    assert_eq!(c.clan_name(cr::world::SPARRING.id), "Practice Pals");
    assert!(c.players.iter().any(|p| p.extra.get("real") == Some(&json!("Margaret Smith")) && cr::people::gender(p) == "f"));
    // co-op on a custom league: a friend's player, the host's and the friend's views
    cr::coop::set_on(&mut c, true).unwrap();
    let m = cr::coop::link::test_mate("m1", &c.id, "Kev", "STEAM_0:1:4242");
    let r = cr::coop::MakeReq { name: "Kev".into(), country: "fi".into(), age: 19, pos: "entry".into(), gun: "ak47".into(), stats: Stats { aim: 95, reflexes: 95, nerve: 95, teamwork: 95, aggression: 50, utility: 95 }, ..Default::default() };
    cr::coop::make_player(&mut c, &m, &r).unwrap();
    let _ = cr::coop::friend_view(&c, &m);
    let _ = cr::coop::host_view(&c);
    // two seasons of everything: transfers, cups, events, the site, people leaving and retiring
    play_season(&mut c);
    cr::turn_season(&mut c).unwrap();
    play_season(&mut c);
    cr::turn_season(&mut c).unwrap();
    let _ = cr::view(&c, None);
    // a roster brought in as a rival joins a tier of the league for good
    let roster = cr::rosters::RosterFile { format: "lsroster".into(), version: 1, clan: cr::rosters::ClanFile { name: "Roster Kids".into(), tag: "RK".into(), ..Default::default() }, players: (0..5).map(|i| pf(&format!("Rk{i}"), "entry", 94)).collect() };
    let id = cr::rosters::as_rival(&mut c, &roster).unwrap();
    assert!(c.players.iter().filter(|p| p.clan == id).all(|p| p.stats.aim == 94), "a Custom world keeps the roster's numbers");
    play_season(&mut c);
    cr::turn_season(&mut c).unwrap();
    let div = c.league.as_ref().unwrap().division.clone();
    assert!(tier_clans(&c, &div).unwrap().contains(&id) || c.league.as_ref().unwrap().clans.contains(&id));
    // out of the Hall of Fame
    let root = std::env::temp_dir().join(format!("ls-custom-hall-{}", std::process::id()));
    let l = cr::era::write_legacy(&root, &mut c, 1);
    assert_eq!(l["custom"], json!(true));
    assert!(cr::era::hall(&root).is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn options_rank_each_tier() {
    let mut f = league(&[3, 3]);
    fill(&mut f, "o");
    let o = options(&f);
    assert_eq!(o.len(), 6);
    assert_eq!(o.iter().filter(|x| x["tier"] == 0).count(), 3);
    assert_eq!(o.iter().find(|x| x["tier"] == 1 && x["rank"] == 1).unwrap()["goal"], "win");
    let mut e = f.clans[0].clone();
    set_strength(&mut e, 80);
    let avg: u32 = e.players.iter().map(|p| (p.stats.aim as u32 + p.stats.reflexes as u32 + p.stats.nerve as u32 + p.stats.teamwork as u32 + p.stats.utility as u32) / 5).sum::<u32>() / 5;
    assert!((77..=83).contains(&avg), "{avg}");
    let _ = choices();
}

/// The Playwright fixtures for the league editor (app/ui/tests/fixtures/career/league-*.json): real
/// answers. `cargo test career_league_fixtures -- --ignored`
#[test]
#[ignore]
fn career_league_fixtures() {
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/tests/fixtures/career");
    std::fs::create_dir_all(&out).unwrap();
    let put = |name: &str, v: Value| std::fs::write(out.join(format!("{name}.json")), serde_json::to_string_pretty(&v).unwrap() + "\n").unwrap();
    let t = template_dialtone("lt-fixture", "cstrike");
    put("league-template", json!({"league": t, "choices": choices(), "options": options(&t)}));
    let s = template_small("lt-fixture");
    put("league-small", json!({"league": s, "choices": choices(), "options": options(&s)}));
    // a Custom world career in a league of its own, its first season over: the League tab between seasons
    let mut f = league(&[5, 4]);
    f.name = "Basement LAN League".into();
    f.tiers[0].name = "Division 2".into();
    f.tiers[1].name = "Division 1".into();
    f.maps = vec!["de_dust2".into(), "de_nuke".into(), "de_train".into()];
    f.clans[0].name = "Lan Rats".into();
    f.clans[0].players = vec![pf("Ratking", "awp", 74), pf("Squeak", "entry", 66)];
    f.clans[0].players[0].real = "Pete Kowalski".into();
    let mut c = career_in("c-20430-lg", &f);
    c.created = 1_765_000_000;
    play_season(&mut c);
    put("league-career", cr::view(&c, None));
    let editable = editable(&c);
    put("league-file", json!({"league": export(&c), "custom": on(&c), "editable": editable.is_ok(), "why": editable.err(), "myKey": my_key(&c), "choices": choices()}));
    put("league-list", json!({"careers": [cr::summary(&c)]}));
}

/// A real night of a user-made league on the hidden dedicated server, as Skip and the league's
/// queue run them (ignored: by hand on a computer with a game server folder; LS_SIM_HL,
/// LS_SIM_SERVER, LS_SIM_HIDDEN as tools/health.rs real_run, LS_SIM_MAP, LS_LEAGUE_OUT keeps the
/// results): your league night skipped (your bench in your place), then a league match between
/// two of the league's own clans; both results brought in; names typed by the player in the game.
#[test]
#[ignore]
fn custom_league_night_real() {
    let var = |k: &str| std::env::var(k).ok();
    let map = var("LS_SIM_MAP").unwrap_or_else(|| "de_dust2".into());
    let hl = std::path::PathBuf::from(var("LS_SIM_HL").expect("LS_SIM_HL"));
    let g = crate::game::Game::new(&hl, "cstrike");
    let keep = var("LS_LEAGUE_OUT").map(std::path::PathBuf::from);
    // a three-clan league as a player would type it: their old clan, real names, the map they like
    let mut f = league(&[2]);
    f.name = "Old Days LAN".into();
    f.maps = vec![map.clone()];
    f.clans[0] = clan("lan-rats", "Lan Rats", 70, vec![pf("Ratking", "awp", 76), pf("Squeak", "entry", 70), pf("Cheddar", "support", 66), pf("Whisker", "lurk", 64), pf("Tail", "anchor", 62)]);
    f.clans[0].players[0].real = "Pete Kowalski".into();
    f.clans[1] = clan("dialup", "Dial-Up Demons", 64, vec![pf("m0dem", "entry", 66)]);
    f.tiers[0].clans = vec!["lan-rats".into(), "dialup".into()];
    let mut c = career_in(&format!("c-lgreal-{}", crate::control::random_hex(3)), &f);
    let maxrounds = 6;
    let mut ran = Vec::new();
    // 1) your first league night, skipped
    let night = c.nights.iter().find(|n| n.kind == "match").unwrap().id.clone();
    {
        let n = c.night_mut(&night).unwrap();
        n.maxrounds = maxrounds;
        n.map = map.clone();
        n.how = "skip".into();
        n.starts = 1;
        n.state = "simulating".into();
    }
    let n = c.night(&night).unwrap().clone();
    let match_id = cr::night::match_id(&c, &n);
    let [home, away] = cr::night::lineup(&c, &n);
    let fired = cr::kick::fired_up(&c, &n, &home.iter().chain(away.iter()).copied().collect::<Vec<_>>());
    let all: Vec<&cr::save::Player> = fired.iter().collect();
    let data = "addons/amxmodx/data/gamemodes";
    let mut files = vec![
        (cr::night::PROFILE.to_string(), cr::night::profile_db(&c, &all, 100)),
        (format!("{data}/{}", cr::night::PEOPLE_FILE), cr::night::people_ini(&c, &all)),
        (format!("{data}/{}", cr::night::MATCH_FILE), cr::night::match_ini(&c, &n, &match_id)),
    ];
    cr::with_plans(&mut files, cr::plan_files(&g, &c, &n.map, &c.clan.id.clone(), &n.vs, &n.kind));
    let ini = &files.iter().find(|(p, _)| p.ends_with(cr::night::MATCH_FILE)).unwrap().1;
    println!("career_match.ini:\n{ini}");
    assert!(ini.contains("Lan Rats") || ini.contains("Dial-Up Demons"), "the league's own clan on the night");
    let out = std::env::temp_dir().join(format!("ls-lgreal-{match_id}"));
    let _ = std::fs::remove_dir_all(&out);
    let run = crate::tools::health::CareerRun { match_id: match_id.clone(), files, timescale: cr::SPEED, out: out.clone() };
    let r = crate::tools::health::test_career_run(&map, run);
    println!("night run: {r:?}");
    let text = std::fs::read_to_string(out.join(cr::night::RESULT_FILE)).expect("the night's result");
    let mut o = cr::night::parse_result(&text, &match_id, &c, &n).expect("a complete result");
    o.how = "skip".into();
    let names: Vec<String> = o.teams.iter().flatten().map(|l| l.name.clone()).collect();
    println!("score {:?} names {names:?}", o.score);
    assert!(o.teams.iter().flatten().filter(|l| !l.id.is_empty()).count() >= 8, "the players known by id: {names:?}");
    let vs = n.vs.clone();
    assert!(o.teams.iter().flatten().any(|l| c.player(&l.id).is_some_and(|p| p.clan == vs)), "the league clan's players on the board");
    cr::finish_night(&mut c, &n, o.clone());
    ran.push(json!({"night": night, "score": o.score, "names": names}));
    if let Some(k) = &keep {
        let _ = std::fs::create_dir_all(k);
        let _ = std::fs::write(k.join("night_result.json"), &text);
    }
    // 2) a league match between the league's two clans (the queue's real one)
    let s = c.league.as_ref().unwrap();
    let i = s.fixtures.iter().position(|f| f.a != c.clan.id && f.b != c.clan.id && f.score.is_none()).or_else(|| s.fixtures.iter().position(|f| f.a != c.clan.id && f.b != c.clan.id)).expect("a match of theirs");
    {
        let sm = c.league.as_mut().unwrap();
        sm.fixtures[i].score = None;
        sm.fixtures[i].map = map.clone();
        sm.extra.insert("maxrounds".into(), json!(maxrounds));
        sm.queue = vec![i];
    }
    let mid = cr::season::fixture_match_id(&c, i, 1);
    let mut files = cr::season::fixture_files(&c, i, &mid, 100).unwrap();
    let fx = c.league.as_ref().unwrap().fixtures[i].clone();
    cr::with_plans(&mut files, cr::plan_files(&g, &c, &fx.map, &fx.a, &fx.b, "match"));
    let out2 = std::env::temp_dir().join(format!("ls-lgreal-{mid}"));
    let _ = std::fs::remove_dir_all(&out2);
    let run = crate::tools::health::CareerRun { match_id: mid.clone(), files, timescale: cr::SPEED, out: out2.clone() };
    let r = crate::tools::health::test_career_run(&map, run);
    println!("league match run: {r:?}");
    let text2 = std::fs::read_to_string(out2.join(cr::night::RESULT_FILE)).expect("the league match's result");
    let o2 = cr::season::parse_fixture_score(&text2, &mid).expect("its score");
    println!("{} v {}: {:?}", c.clan_name(&fx.a), c.clan_name(&fx.b), o2.score);
    cr::season::real_done(&mut c, i, &o2);
    assert!(c.league.as_ref().unwrap().fixtures[i].score.is_some());
    assert_eq!(c.league.as_ref().unwrap().fixtures[i].how, "skip");
    ran.push(json!({"fixture": i, "a": c.clan_name(&fx.a), "b": c.clan_name(&fx.b), "score": o2.score}));
    let _ = cr::view(&c, None);
    if let Some(k) = &keep {
        let _ = std::fs::write(k.join("league_result.json"), &text2);
        let _ = std::fs::write(k.join("ran.json"), serde_json::to_string_pretty(&ran).unwrap());
    }
    let _ = std::fs::remove_dir_all(&out);
    let _ = std::fs::remove_dir_all(&out2);
}
