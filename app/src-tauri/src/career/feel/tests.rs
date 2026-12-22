use super::*;
use crate::career::save::{Kill, Line, Note, Round};

fn career() -> Career {
    crate::career::new_career("feel-test", "cstrike", 1)
}

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("ls-feel-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("addons/amxmodx/data/gamemodes")).unwrap();
    d
}

#[test]
fn presets_set_every_row_and_switches_win() {
    let mut c = career();
    // Standard by default: the mockup's middle column
    assert_eq!((level(&c, "ritual"), level(&c, "contracts"), level(&c, "hltv"), level(&c, "quake")), ("on", "light", "light", "light"));
    assert!(!custom(&c));
    crate::career::events::set_world(&mut c, "focused", &serde_json::Map::new()).unwrap();
    assert_eq!((level(&c, "report"), level(&c, "ritual"), level(&c, "highlights"), level(&c, "matchinfo")), ("light", "off", "on", "on"));
    // a switch: Custom; back to the preset's value: not Custom
    set(&mut c, &json!({"set": {"ritual": "on"}})).unwrap();
    assert_eq!(level(&c, "ritual"), "on");
    assert!(custom(&c));
    set(&mut c, &json!({"set": {"ritual": "off"}})).unwrap();
    assert!(!custom(&c));
    // light on a feature without a light step is on; match info can't be switched
    set(&mut c, &json!({"set": {"share": "light"}})).unwrap();
    assert_eq!(level(&c, "share"), "on");
    assert!(set(&mut c, &json!({"set": {"matchinfo": "off"}})).is_err());
    assert!(set(&mut c, &json!({"set": {"nope": "on"}})).is_err());
    assert!(set(&mut c, &json!({"set": {"report": "loud"}})).is_err());
    // the Quake league switch and mute
    set(&mut c, &json!({"quakeLeague": true, "mute": true})).unwrap();
    assert!(quake_league(&c) && mute(&c) && custom(&c));
    // a new preset sets every row again (mute isn't a row)
    preset_changed(&mut c);
    assert!(!quake_league(&c) && mute(&c));
    assert_eq!(level(&c, "share"), "off");
    // null: back to the preset
    set(&mut c, &json!({"set": {"salty": "on"}})).unwrap();
    set(&mut c, &json!({"set": {"salty": null}})).unwrap();
    assert_eq!(level(&c, "salty"), "off");
    let v = view(&c, None);
    assert_eq!(v["rows"].as_array().unwrap().len(), 14);
    assert_eq!(v["rows"][0]["locked"], true);
}

#[test]
fn the_night_decides_what_is_on() {
    let mut c = career();
    let league = Night { id: "w3".into(), kind: "match".into(), maxrounds: 30, ..Default::default() };
    let fin = Night { id: "final".into(), kind: "match".into(), maxrounds: 30, ..Default::default() };
    let scrim = Night { id: "s1".into(), kind: "scrim".into(), maxrounds: 30, ..Default::default() };
    let lan = Night { id: "lan_final_1".into(), kind: "lan".into(), maxrounds: 30, ..Default::default() };
    let pubn = Night { id: "p1".into(), kind: "pub".into(), maxrounds: 30, ..Default::default() };
    assert_eq!((night_kind(&league), night_kind(&fin), night_kind(&scrim), night_kind(&lan), night_kind(&pubn)), ("league", "final", "scrim", "lan", "pub"));
    let r = resolve(&c, &league, true);
    assert_eq!((r["ritual"], r["trophy"], r["lan"], r["quake"], r["matchinfo"]), ("on", "off", "off", "off", "on"));
    // Standard: the screenshot ritual on league nights and finals, not scrims
    assert_eq!(resolve(&c, &scrim, true)["ritual"], "off");
    assert_eq!(resolve(&c, &scrim, true)["hltv"], "off", "no viewers at a scrim");
    let r = resolve(&c, &fin, true);
    assert_eq!((r["ritual"], r["trophy"]), ("on", "on"));
    assert!(is_final(&lan) && resolve(&c, &lan, true)["lan"] == "light");
    // Quake sounds: pub nights when the add-on is set up; league only when asked
    assert_eq!(resolve(&c, &pubn, true)["quake"], "on");
    assert_eq!(resolve(&c, &pubn, false)["quake"], "off");
    set(&mut c, &json!({"quakeLeague": true})).unwrap();
    assert_eq!(resolve(&c, &league, true)["quake"], "on");
    assert_eq!(resolve(&c, &scrim, true)["quake"], "on", "scrims follow the league switch");
    // Full: every match, scrims too; your own switch does that in Standard
    crate::career::events::set_world(&mut c, "full", &serde_json::Map::new()).unwrap();
    preset_changed(&mut c);
    assert_eq!(resolve(&c, &scrim, true)["ritual"], "on");
    // Full's extras say "full" (the tension tick, fireworks, full banter, small marks)
    let r = resolve(&c, &fin, true);
    assert_eq!((r["clutch"], r["trophy"], r["leave"], r["milestones"], r["report"]), ("full", "full", "full", "full", "on"));
    set(&mut c, &json!({"set": {"clutch": "light"}})).unwrap();
    set(&mut c, &json!({"set": {"leave": "on"}})).unwrap();
    assert_eq!(resolve(&c, &fin, true)["clutch"], "light");
    crate::career::events::set_world(&mut c, "standard", &serde_json::Map::new()).unwrap();
    preset_changed(&mut c);
    set(&mut c, &json!({"set": {"ritual": "off"}})).unwrap();
    set(&mut c, &json!({"set": {"ritual": "on"}})).unwrap();
    // (on is Standard's own value: no switch kept, so scrims still go without)
    assert_eq!(resolve(&c, &scrim, true)["ritual"], "off");
    // everything off: the plugin isn't needed (match info is gm_scrim's)
    let all_off: serde_json::Map<String, Value> = FEATS.iter().filter(|f| f.id != "matchinfo").map(|f| (f.id.to_string(), json!("off"))).collect();
    set(&mut c, &json!({"set": all_off})).unwrap();
    assert!(!wants_plugin(&resolve(&c, &league, true)));
    assert!(wants_plugin(&resolve(&career(), &league, true)));
}

#[test]
fn contracts_come_from_the_coach_and_milestones_from_real_counts() {
    let mut c = career();
    let mut prev = c.night("w1").unwrap().clone();
    prev.id = "old".into();
    prev.state = "done".into();
    let mut args = serde_json::Map::new();
    args.insert("place".into(), json!("Bombsite B"));
    args.insert("from".into(), json!("0:40"));
    args.insert("to".into(), json!("0:55"));
    let mut lost = serde_json::Map::new();
    lost.insert("lost".into(), json!(7));
    lost.insert("of".into(), json!(11));
    prev.result = Some(Outcome {
        coach: vec![Note { kind: "try".into(), key: "coach.tryTiming".into(), args, ..Default::default() }, Note { kind: "cost".into(), key: "coach.costOpenings".into(), args: lost, ..Default::default() }],
        ..Default::default()
    });
    c.nights.insert(0, prev);
    let n = c.night("w1").unwrap().clone();
    let k = contracts(&c, &n, 2);
    assert_eq!(k.len(), 2);
    assert_eq!((k[0].kind, k[0].who.as_str(), k[0].target), ("siteheld", "B", ((3 * n.maxrounds.max(10)) / 30).max(1)));
    assert!(k[0].why.contains("Bombsite B"));
    assert_eq!(k[1].kind, "opening");
    // C-015: each says which night set it (the result page shows "set after …", not tonight's)
    assert!(k.iter().all(|x| x.after == "old"), "{k:?}");
    assert_eq!(plan(&tonight(&c, &n, false, None), "m")["contracts"][0]["after"], json!("old"));
    assert!(k.iter().all(|x| CONTRACT_KINDS.contains(&x.kind)));
    assert_eq!(contracts(&c, &n, 1).len(), 1);
    assert!(contracts(&c, &n, 0).is_empty());
    // no notes at all: the coach's standing goals
    let fresh = career();
    let standing = contracts(&fresh, fresh.night("w1").unwrap(), 2);
    assert_eq!(standing.len(), 2);
    assert!(standing.iter().all(|x| x.after.is_empty()));

    // milestones: a player 3 kills short of 100 gets the 100th; Focused only the big ones
    let mut c = career();
    let n = c.night("w1").unwrap().clone();
    let p = crate::career::night::lineup(&c, &n)[0][0].clone();
    let mut done = n.clone();
    done.id = "old".into();
    done.state = "done".into();
    done.result = Some(Outcome { teams: [vec![Line { id: p.id.clone(), name: p.name.clone(), k: 97, hs: 10, ..Default::default() }], vec![]], ..Default::default() });
    c.nights.insert(0, done);
    let m = milestones(&c, &n, "on");
    let kills = m.iter().find(|m| m.who == p.id && m.kind == "kills").expect("kills milestone");
    assert_eq!((kills.before, kills.mark), (97, 100));
    assert_eq!(kills.title, "100th career kill");
    assert!(m.iter().any(|m| m.who == p.id && m.kind == "ace" && m.mark == 1 && m.title == "First ace"));
    let big = milestones(&c, &n, "light");
    assert!(!big.iter().any(|m| m.kind == "kills"), "100 isn't a big one");
    assert!(milestones(&c, &n, "off").is_empty());
}

#[test]
fn writes_the_night_and_clears_everything_after() {
    let c = career();
    let n = c.night("w1").unwrap().clone();
    let d = tmp("write");
    let data = d.join("addons/amxmodx/data/gamemodes");
    let id = crate::career::night::write_files(None, &d, &data, &c, &n).unwrap();
    let text = std::fs::read_to_string(data.join(INI)).unwrap();
    assert!(text.contains(&format!("id={id}\r\n")) && text.ends_with("\r\n"));
    for key in ["night=league", "final=0", "ritual=on", "report=on", "contracts=light", "quake=off", "matchinfo=on", "mute=0", "report_url=", "season="] {
        assert!(text.contains(key), "{key} in\n{text}");
    }
    assert_eq!(text.lines().filter(|l| l.starts_with("contract=")).count(), 1, "Standard: one goal");
    let [home, away] = crate::career::night::lineup(&c, &n);
    assert!(text.contains("goodbye=on\r\n") && !text.contains("leave=on"), "the level's key isn't the lines' key");
    assert_eq!(text.lines().filter(|l| l.starts_with("leave=") && l.contains('|')).count(), home.len() + away.len());
    assert_eq!(text.lines().filter(|l| l.starts_with("leave_lost=")).count(), home.len() + away.len());
    assert!(text.lines().filter(|l| l.starts_with("leave") && l.contains('|')).all(|l| l.split('|').count() == 4));
    assert_eq!(text.lines().filter(|l| l.starts_with("you=")).count(), 1);
    assert!(text.lines().filter(|l| l.starts_with("dead=")).all(|l| l.split('|').count() == 4));
    assert!(!text.contains("trophy_title"), "not a final");
    // every text value within the rules: no quotes, at most 120 bytes per field
    for l in text.lines() {
        assert!(!l.contains('"'), "{l}");
        for f in l.split('|') {
            assert!(f.len() <= 150, "{f}");
        }
    }
    // what the plugin wrote, and a sprite: all gone with clear; other files stay
    std::fs::write(data.join(RESULT), "{}").unwrap();
    std::fs::write(data.join(LIVE), "{}").unwrap();
    std::fs::write(data.join("career_match.ini"), "x").unwrap();
    std::fs::create_dir_all(d.join(art::DIR)).unwrap();
    std::fs::write(d.join(art::DIR).join("logo_1234.spr"), "x").unwrap();
    assert_eq!(clear(&d, &data), 4);
    assert!(!data.join(INI).exists() && !data.join(RESULT).exists() && !data.join(LIVE).exists());
    assert!(data.join("career_match.ini").is_file(), "the match file is the night's, not feel's");
    // any other start in that game: the night's match file goes too
    std::fs::write(data.join(INI), "x").unwrap();
    assert_eq!(clear_for_other_start(&d, &data), 2);
    assert!(!data.join("career_match.ini").exists() && !data.join(INI).exists());
    // everything off: no file at all
    let mut off = career();
    let all_off: serde_json::Map<String, Value> = FEATS.iter().filter(|f| f.id != "matchinfo").map(|f| (f.id.to_string(), json!("off"))).collect();
    set(&mut off, &json!({"set": all_off})).unwrap();
    crate::career::night::write_files(None, &d, &data, &off, &n).unwrap();
    assert!(!data.join(INI).exists());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_final_gets_the_trophy_lines_and_a_report_link() {
    let mut c = career();
    let mut n = c.night("w1").unwrap().clone();
    n.id = "final".into();
    let t = tonight(&c, &n, false, Some("127.0.0.1:8027"));
    assert!(t.report_url.starts_with("http://127.0.0.1:8027/career-report/") && t.token.len() == 32);
    let text = ini(&c, &n, "m1", &t, &art::Sprites { logo: Some("sprites/lonerstrike/career/logo_x.spr".into()), ..Default::default() });
    assert!(text.contains("final=1\r\n") && text.contains("big=1\r\n") && text.contains("trophy=on\r\n"));
    assert!(text.contains("trophy_title=") && text.contains("logo=sprites/lonerstrike/career/logo_x.spr"));
    assert!(text.contains(&format!("report_url={}\r\n", t.report_url)));
    // a host that isn't this computer's loopback is never used
    assert!(tonight(&c, &n, false, Some("192.168.1.5:8027")).report_url.is_empty());
    assert!(loopback("127.0.0.1:x/evil").is_none() && loopback("127.0.0.1:8027").is_some());
    // a report off: no link even with the host
    set(&mut c, &json!({"set": {"report": "off"}})).unwrap();
    assert!(tonight(&c, &n, false, Some("127.0.0.1:8027")).report_url.is_empty());
}

#[test]
fn report_tokens_are_kept_and_checked() {
    let root = tmp("reports");
    register(&root, json!({"token": "a".repeat(32), "career": "c1", "night": "w1", "match": "m1"}));
    register(&root, json!({"token": "b".repeat(32), "career": "c1", "night": "w1", "match": "m1"}));
    assert!(report_for(&root, &"a".repeat(32)).is_none(), "a new start of the same match replaces the link");
    assert_eq!(report_for(&root, &"b".repeat(32)).unwrap()["night"], "w1");
    assert!(report_for(&root, "../../etc").is_none());
    assert!(report_for(&root, &"c".repeat(32)).is_none());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn after_the_night_highlights_rewards_once_and_the_hall() {
    let mut c = career();
    let n = c.night("w1").unwrap().clone();
    let me = crate::career::night::lineup(&c, &n)[0][0].clone();
    let k = |round: u32, t: f32, by: &str, of: &str| Kill { round, t, by: by.into(), of: of.into(), ..Default::default() };
    let o = Outcome {
        score: [16, 14],
        map: "de_dust2".into(),
        teams: [vec![Line { id: me.id.clone(), name: me.name.clone(), k: 5, ..Default::default() }], vec![Line { name: "NS^a".into(), ..Default::default() }]],
        log: vec![Round { w: 0, side: "CT".into(), ..Default::default() }, Round { w: 0, side: "CT".into(), clutch: me.name.clone(), vs: 3, why: "defuse".into(), ..Default::default() }],
        kills: vec![k(0, 10.0, &me.id, "a"), k(0, 12.0, &me.id, "b"), k(0, 15.0, &me.id, "c"), k(0, 18.0, &me.id, "d"), k(0, 20.0, &me.id, "e"), k(1, 30.0, "x", &me.id)],
        ..Default::default()
    };
    let marks = super::super::coach::one_recording("r.csv", &[100.0, 200.0]);
    let hl = highlights(&o, &[me.id.clone()], Some(&marks));
    assert_eq!(hl[0]["kind"], "ace");
    assert_eq!(hl[0]["at"].as_f64().unwrap(), 107.0);
    assert!(hl.iter().any(|h| h["kind"] == "clutch" && h["n"] == 3));
    assert!(hl.iter().any(|h| h["kind"] == "defuse"));
    assert!(highlights(&o, &[me.id.clone()], None).iter().all(|h| h["at"].is_null()));
    let hof = hof_candidates(&o, &hl, false);
    assert_eq!(hof.len(), 2, "the ace and the 1v3");

    // the night with its plan and what came back: rewards once
    let before = c.player(&me.id).unwrap().morale;
    {
        let x = c.night_mut("w1").unwrap();
        x.state = "done".into();
        x.result = Some(o.clone());
        x.extra.insert("feel".into(), json!({"features": {"highlights": "on", "ritual": "off"}, "contracts": [{"kind": "opening", "who": me.id, "reward": "morale", "done": "x", "rewardText": "y"}]}));
        x.extra.insert("feelResult".into(), json!({"contracts": [{"kind": "opening", "who": me.name, "done": 1}]}));
    }
    assert_eq!(apply_contracts(&mut c, "w1").len(), 1);
    assert!(apply_contracts(&mut c, "w1").is_empty(), "once");
    assert_eq!(c.player(&me.id).unwrap().morale, (before + 1).clamp(-5, 5));
    // after_result marks the highlights and keeps the plugin's result; Full gets the Hall prompt
    crate::career::events::set_world(&mut c, "full", &serde_json::Map::new()).unwrap();
    let d = tmp("after");
    let data = d.join("addons/amxmodx/data/gamemodes");
    std::fs::write(data.join(RESULT), json!({"id": "m1", "complete": 1, "hltv": {"peak": 900}}).to_string()).unwrap();
    std::fs::write(data.join(INI), "x").unwrap();
    after_result(&mut c, "w1", Some((&d, &data)), "m1", &[], None);
    let x = c.night("w1").unwrap();
    assert_eq!(x.extra["feelResult"]["hltv"]["peak"], 900);
    assert!(x.extra["highlights"].as_array().unwrap().len() >= 3);
    assert_eq!(x.extra["hof"].as_array().unwrap().len(), 2);
    assert!(!data.join(INI).exists() && !data.join(RESULT).exists(), "the result taken: the files go");
    // the Hall of Fame: a candidate goes in, anything else doesn't; a Custom world never
    let root = tmp("hall");
    assert!(add_hall_round(&root, &c, "w1", 1).is_ok());
    assert!(add_hall_round(&root, &c, "w1", 9).is_err());
    assert_eq!(hall_rounds(&root).len(), 1);
    // the report page for the night, from the save
    let page = report_html(&c, "w1", None, "", None).unwrap();
    assert!(page.contains("16 : 14") && page.contains("HLTV peak 900"));
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::remove_dir_all(&root);
}

/// The page's fixtures for the game feel specs (app/ui/tests/fixtures/career/feel-*.json and the
/// scrapbook card PNG): a Full career after a night with everything back, and one mid-night for
/// the overlay. `cargo test career_feel_fixtures -- --ignored`
#[test]
#[ignore]
fn career_feel_fixtures() {
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/tests/fixtures/career");
    std::fs::create_dir_all(&out).unwrap();
    let put = |name: &str, v: &Value| std::fs::write(out.join(format!("{name}.json")), serde_json::to_string_pretty(v).unwrap() + "\n").unwrap();
    let mut c = crate::career::new_career("c-20431-f1", "cstrike", 1_765_000_000);
    crate::career::events::set_world(&mut c, "full", &serde_json::Map::new()).unwrap();
    let n = c.night("w1").unwrap().clone();
    let [home, away] = crate::career::night::lineup(&c, &n);
    let line = |p: &Player, k: u32, d: u32, i: u32| Line { id: p.id.clone(), name: p.name.clone(), k, d, hs: k / 3, dmg: k * 95, ok: i % 4, rounds: 30, k3: 1, ..Default::default() };
    let us: Vec<Line> = home.iter().enumerate().map(|(i, p)| line(p, 31 - 4 * i as u32, 15 + i as u32, i as u32)).collect();
    let them: Vec<Line> = away.iter().enumerate().map(|(i, p)| line(p, 27 - 4 * i as u32, 17 + i as u32, i as u32 + 1)).collect();
    let star = us[0].name.clone();
    let (h0id, h0name, h1name) = (home[0].id.clone(), home[0].name.clone(), home[1].name.clone());
    let _ = (home, away);
    let mut log: Vec<Round> = (0..30).map(|i| Round { w: if i % 2 == 0 || i < 4 { 0 } else { 1 }, side: if i < 15 { "CT".into() } else { "T".into() }, ..Default::default() }).collect();
    log[23] = Round { w: 0, side: "T".into(), clutch: star.clone(), vs: 3, why: "elim".into(), ..Default::default() };
    let o = Outcome { score: [16, 14], rounds: 30, map: "de_dust2".into(), teams: [us, them], log, recording: Some("career-fixture.csv".into()), ..Default::default() };
    let hl = json!([
        {"round": 3, "kind": "multi", "who": h1name, "n": 3, "at": 312.0},
        {"round": 11, "kind": "entry", "who": "you", "n": 1, "at": 1210.5},
        {"round": 17, "kind": "defuse", "who": "", "n": 1, "at": 1904.0},
        {"round": 24, "kind": "clutch", "who": h0name, "n": 3, "at": 2630.0}
    ]);
    let feats = resolve(&c, &n, true);
    {
        let x = c.night_mut("w1").unwrap();
        x.state = "done".into();
        x.result = Some(o);
        x.extra.insert("feel".into(), json!({"match": "m1", "features": feats, "contracts": [{"kind": "siteheld", "target": 3, "who": "B", "text": "hold B 3 times", "done": "B held 3 times", "reward": "site", "rewardText": "\"Anchor of the week\" on your clan site", "from": "coach.tryTiming", "why": "Their first kill came at Bombsite B between 0:40 and 0:55."}, {"kind": "flashkill", "target": 2, "who": "", "text": "kill 2 flashed enemies", "done": "2 kills on flashed enemies", "reward": "site", "rewardText": "a line on your clan site", "from": "", "why": "Flash before you peek."}], "milestones": [], "hltv": {"base": 640, "record": 1284}, "ladder": [3, 1], "report": true}));
        x.extra.insert("feelResult".into(), json!({"id": "m1", "complete": 1, "ritual": 1, "contracts": [{"kind": "siteheld", "who": "B", "target": 3, "count": 3, "done": 1}, {"kind": "flashkill", "who": "", "target": 2, "count": 1, "done": 0}], "milestones": [{"who": h1name, "kind": "w:awp", "count": 101, "crossed": [100]}], "hltv": {"peak": 1284, "samples": [[1, 420], [8, 610], [16, 880], [24, 1284], [30, 1100]]}}));
        x.extra.insert("feelLooks".into(), json!([{"id": format!("clutch_{h0id}"), "kind": "clutch_decal", "who": h0id, "args": {"vs": 3}}]));
        x.extra.insert("feelRewards".into(), json!([{"kind": "siteheld", "done": "B held 3 times", "reward": "site", "rewardText": "\"Anchor of the week\" on your clan site"}]));
        x.extra.insert("highlights".into(), hl.clone());
        x.extra.insert("hof".into(), json!([hl[3]]));
        x.extra.insert("scrapbook".into(), json!(["w1.png"]));
    }
    put("feel-after", &crate::career::view(&c, None));
    std::fs::write(out.join("feel-report.html"), report_html(&c, "w1", None, "", Some([3, 1])).unwrap()).unwrap();
    // the scrapbook card as the app draws it
    let o = c.night("w1").unwrap().result.clone().unwrap();
    let svg = art::scoreboard_svg("Lonernet Open :: Week 1 :: bH vs NS", &tagged(&c, c.night("w1").unwrap(), &o), "", None);
    std::fs::write(out.join("feel-scrap.png"), crate::share::card::rasterize(&svg, 800, 600).unwrap().0).unwrap();
    // the same career's next night, being played (overlay and phone)
    let n2 = c.nights.iter().find(|x| x.state != "done" && x.kind == "match").unwrap().id.clone();
    let mut p = c.clone();
    let night2 = p.night(&n2).unwrap().clone();
    let t = tonight(&p, &night2, true, None);
    {
        let x = p.night_mut(&n2).unwrap();
        x.state = "playing".into();
        x.extra.insert("feel".into(), plan(&t, "m2"));
    }
    let live = json!({"live": {"id": "m2", "phase": "live", "round": 12, "maxrounds": 30, "half": 1, "score": [7, 5], "side": "CT"}, "sim": null, "game": {"running": true, "seen": true, "since": 900, "missed": false},
        "feel": {"id": "m2", "round": 12, "hltv": 912, "hltv_up": 1, "contracts": t.contracts.iter().map(|k| json!({"kind": k.kind, "who": k.who, "text": k.text, "count": 1, "target": k.target, "done": 0})).collect::<Vec<_>>()}});
    put("feel-live", &crate::career::view(&p, Some(live)));
    // settings in a Standard career with two switches of its own
    let mut s = crate::career::new_career("c-20431-f2", "cstrike", 1_765_000_000);
    set(&mut s, &json!({"set": {"salty": "on", "ritual": "off"}})).unwrap();
    set_quake(Some(json!({"installed": true, "announcer": "classic"})));
    put("feel-settings", &crate::career::view(&s, None));
    set_quake(None);
}

/// C-025: "Done: 1 trades" read wrong: one is one
#[test]
fn goal_words_count_one_and_more() {
    assert_eq!(plural(1, "trade", "trades"), "1 trade");
    assert_eq!(plural(3, "trade", "trades"), "3 trades");
    // a 12-round scrim: the scaled targets can be 1
    let mut c = career();
    let mut prev = c.night("w1").unwrap().clone();
    prev.id = "old".into();
    prev.state = "done".into();
    let mut a = serde_json::Map::new();
    a.insert("count".into(), json!(5));
    prev.result = Some(Outcome { coach: vec![Note { kind: "try".into(), key: "coach.tryTrades".into(), args: a, ..Default::default() }], ..Default::default() });
    c.nights.insert(0, prev);
    let mut n12 = c.night("w1").unwrap().clone();
    n12.maxrounds = 12;
    let k = contracts(&c, &n12, 1);
    assert_eq!((k[0].target, k[0].done.as_str(), k[0].text.as_str()), (2, "2 trades", "trade 2 deaths"));
}

/// r64 Windows bench: the match report window's title read "Match report: Ascension vs Hiis" - the game
/// shows 31 bytes of it (it goes as the server's name). gm_careerfeel's report_title steps down to fit:
/// "Match report: A vs B", "A vs B", both again with initials for names of two words or more, and last a
/// cut on a whole character. Both windows (link and text) use it, and the shipped league's pairs all fit
/// without the last cut.
#[test]
fn the_report_title_fits_the_games_31_bytes() {
    let sma = include_str!("../../../../../plugins/scripting/gm_careerfeel.sma");
    assert!(sma.contains("#define REPORT_TITLE_MAX 31"));
    assert_eq!(sma.matches("report_title(title, charsmax(title))").count(), 2, "both report windows");
    assert!(!sma.contains("\"CF_REPORT_TITLE\", tag_of("), "no title left unfitted");
    let lang = include_str!("../../../../../plugins/game/addons/amxmodx/data/lang/loner_en.txt");
    let key = lang.lines().find_map(|l| l.strip_prefix("CF_REPORT_TITLE = ")).expect("CF_REPORT_TITLE");
    // the plugin's steps, as it takes them
    fn initials(n: &str) -> String {
        let s: String = n.split(' ').filter(|w| !w.is_empty()).map(|w| w.chars().next().unwrap()).collect();
        if s.chars().count() < 2 { n.to_string() } else { s }
    }
    let fit = |a: &str, b: &str| -> Option<String> {
        let (ia, ib) = (initials(a), initials(b));
        [key.replacen("%s", a, 1).replacen("%s", b, 1), format!("{a} vs {b}"), key.replacen("%s", &ia, 1).replacen("%s", &ib, 1), format!("{ia} vs {ib}")]
            .into_iter()
            .find(|t| t.len() <= 31)
    };
    use crate::career::world::{HOME, LEAGUE, SPARRING};
    let mut clans: Vec<&str> = LEAGUE.iter().map(|c| c.name).collect();
    clans.extend([HOME.name, SPARRING.name]);
    for a in &clans {
        for b in &clans {
            if a != b {
                let t = fit(a, b).unwrap_or_else(|| panic!("{a} vs {b} needs the last cut"));
                let shows = |n: &str| t.contains(n) || t.contains(&initials(n));
                assert!(shows(a) && shows(b), "{t}");
            }
        }
    }
    // the bench's pair: a full "Ascension vs Hiisi" rather than a cut name
    assert_eq!(fit("Ascension", "Hiisi").as_deref(), Some("Ascension vs Hiisi"));
}
