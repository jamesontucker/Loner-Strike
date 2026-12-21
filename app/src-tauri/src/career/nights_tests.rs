// The real-night audit's findings (CAREER-AUDIT-nights.md, N-01..N-13), the app's side of each, as
// regression tests of the right behavior. The game's side (gm_scrim, gm_tactics, gm_trail, gm_simrec,
// gm_botvoice) is proven on the stand-in nights (the caudit3 harness).
use super::save::{Kill, Line, Night, Outcome, Round};
use super::*;

fn rec_file(name: &str, rounds: &[(f32, f32)]) -> std::path::PathBuf {
    let dir = crate::localdata::dir("tools/recordings");
    std::fs::create_dir_all(&dir).unwrap();
    let mut t = String::new();
    for (s, e) in rounds {
        t.push_str(&format!("R,{s:.2},start\nR,{e:.2},end,1\n"));
    }
    let p = dir.join(name);
    std::fs::write(&p, t).unwrap();
    p
}

/// N-03: a night that stopped and went on keeps each try's recording, and every round has its
/// place: the first try's rounds in its file, the rest in the last try's, its warmup rounds left out
#[test]
fn n03_a_resumed_night_has_replay_in_both_recordings() {
    let first = "career-c_n03_w1_1_de_dust2_1.csv";
    let last = "career-c_n03_w1_2_de_dust2_2.csv";
    // the first try: a warmup round, then live rounds 1-3; the second: rounds 4-6
    let a = rec_file(first, &[(5.0, 20.0), (100.0, 150.0), (160.0, 210.0), (220.0, 260.0)]);
    let b = rec_file(last, &[(10.0, 40.0), (50.0, 90.0), (100.0, 140.0)]);
    let o = Outcome { log: vec![Round::default(); 6], recording: Some(last.into()), resumed_at: 3, parts: vec![(first.into(), 0)], ..Default::default() };
    let m = round_marks(&o);
    assert_eq!(m.iter().map(|x| x.as_ref().map(|(f, s)| (f.as_str(), *s))).collect::<Vec<_>>(), vec![Some((first, 100.0)), Some((first, 160.0)), Some((first, 220.0)), Some((last, 10.0)), Some((last, 50.0)), Some((last, 100.0))]);
    // the coach's notes and the highlights point into the right file
    let hl = feel::highlights(&Outcome { kills: (0..3).map(|i| Kill { round: 1, t: 5.0 + i as f32, by: "you".into(), of: format!("t{i}"), ..Default::default() }).collect(), teams: [vec![Line { id: "you".into(), name: "you".into(), ..Default::default() }], vec![]], ..o.clone() }, &["you".into()], Some(&m));
    assert!(hl.iter().any(|h| h["round"] == 2 && h["rec"] == first && h["at"].as_f64() == Some(162.0)), "{hl:?}");
    // a night in one go: as before, its last rounds
    let one = Outcome { log: vec![Round::default(); 3], recording: Some(last.into()), ..Default::default() };
    assert!(round_marks(&one).iter().all(|x| x.as_ref().is_some_and(|(f, _)| f == last)));
    // the merge keeps the earlier tries' recordings
    let before = Outcome { log: vec![Round::default(); 3], parts: vec![(first.into(), 0)], calls: [1, 0, 0], ..Default::default() };
    let rest = Outcome { log: vec![Round::default(); 3], recording: Some(last.into()), calls: [1, 1, 0], ..Default::default() };
    let merged = night::merge(&before, &rest, 3);
    assert_eq!((merged.parts.clone(), merged.resumed_at, merged.recording.clone()), (vec![(first.to_string(), 0)], 3, Some(last.to_string())));
    // (and the calls made before the stop: N-06)
    assert_eq!(merged.calls, [2, 1, 0]);
    // and the recordings kept count it, a trim takes it with its night
    let mut c = new_career("c-n03", "cstrike", 1);
    c.nights[0].state = "done".into();
    c.nights[0].result = Some(merged);
    assert!(recordings::named(&c).contains(first));
    let _ = (std::fs::remove_file(a), std::fs::remove_file(b));
}

/// N-05: the recording is taken only once gm_simrec has closed it (its close line, or the map's
/// end), never while it's still being written
#[test]
fn n05_a_recording_is_whole_before_it_is_taken() {
    let d = std::env::temp_dir().join(format!("ls-n05-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let open = d.join("open.csv");
    std::fs::write(&open, "R,1.00,start\nS,2.00,1\n").unwrap();
    assert!(!simrec_closed(&open));
    let closed = d.join("closed.csv");
    std::fs::write(&closed, "R,1.00,start\nR,9.00,end,1\nE,10.00,0,close,\n").unwrap();
    assert!(simrec_closed(&closed));
    let mapend = d.join("mapend.csv");
    std::fs::write(&mapend, "R,1.00,start\nE,10.00,0,mapend,\n").unwrap();
    assert!(simrec_closed(&mapend));
    let _ = std::fs::remove_dir_all(&d);
    // (gm_scrim closes it before it writes the result: the call is there)
    let sma = include_str!("../../../../plugins/scripting/gm_scrim.sma");
    let w = sma.find("lsc_write_result()\n{").expect("lsc_write_result");
    assert!(sma[w..w + 300].contains("simrec_close"), "gm_scrim closes the recording before the result");
    assert!(include_str!("../tools/health/gm_simrec.sma").contains("public simrec_close()"));
}

/// N-01: a result whose clans got mixed across the sides isn't taken as played: it's cut at the
/// first mixed round, the score and each player's kills counted again from what's kept
#[test]
fn n01_a_mixed_night_is_cut_at_the_last_good_round() {
    let k = |r: u32, by: &str, of: &str| Kill { round: r, by: by.into(), of: of.into(), ..Default::default() };
    let o = Outcome {
        score: [6, 3],
        log: vec![Round { w: 0, ..Default::default() }, Round { w: 1, ..Default::default() }, Round { w: 0, ..Default::default() }, Round { w: 0, mixed: true, ..Default::default() }, Round { w: 0, ..Default::default() }],
        kills: vec![k(0, "leek", "kev"), k(1, "kev", "leek"), k(2, "leek", "kev"), k(3, "leek", "celery"), k(4, "nap", "celery")],
        teams: [vec![Line { id: "leek".into(), name: "Vex".into(), k: 3, d: 1, ..Default::default() }, Line { id: "nap".into(), name: "Sable".into(), k: 1, ..Default::default() }], vec![Line { id: "kev".into(), name: "Kevin".into(), k: 1, d: 2, ..Default::default() }]],
        ..Default::default()
    };
    let cut = o.log.iter().position(|r| r.mixed).unwrap();
    let kept = night::cut_at(&o, cut);
    assert_eq!((kept.log.len(), kept.score, kept.kills.len()), (3, [2, 1], 3));
    assert_eq!((kept.teams[0][0].k, kept.teams[0][0].d, kept.teams[0][1].k), (2, 1, 0), "the teamkill-looking kills of the mixed rounds don't count");
    // ("mixed" comes from gm_scrim's log)
    let c = new_career("c-n01", "cstrike", 1);
    let n = c.nights[0].clone();
    let id = night::match_id(&c, &n);
    let text = format!("{{\"id\":\"{id}\",\"complete\":1,\"score\":[1,0],\"log\":[{{\"w\":0,\"side\":\"CT\",\"why\":\"elim\"}},{{\"w\":0,\"side\":\"CT\",\"why\":\"elim\",\"mixed\":1}}],\"teams\":[[],[]],\"kills\":[]}}");
    let p = night::parse_result(&text, &id, &c, &n).expect("the result parses");
    assert_eq!(p.log.iter().map(|r| r.mixed).collect::<Vec<_>>(), vec![false, true]);
}

/// N-07: a bench player who played tonight (in the Coach's or a watcher's place) isn't the one the
/// deck has asking "so am i ever going to play"
#[test]
fn n07_a_bench_player_who_played_tonight_isnt_asked_about_sitting() {
    let c = new_career("c-n07", "cstrike", 1);
    let me = c.clan.id.clone();
    let bench = c.players.iter().find(|p| p.clan == me && p.bench).map(|p| p.id.clone()).expect("a bench player");
    let played = Outcome { teams: [vec![Line { id: bench.clone(), name: "x".into(), k: 2, ..Default::default() }], vec![]], ..Default::default() };
    assert!(deck::select(&c, &played, "bench", &[], "s", &[]).is_none_or(|p| p.id != bench));
    let sat = Outcome::default();
    assert_eq!(deck::select(&c, &sat, "bench", &[], "s", &[]).map(|p| p.id), Some(bench));
}

/// N-09: "you start next match" is judged on a match night, never kept by a scrim
#[test]
fn n09_a_start_promise_is_for_a_match_night() {
    let mut c = new_career("c-n09", "cstrike", 1);
    let me = c.clan.id.clone();
    let bench = c.players.iter().find(|p| p.clan == me && p.bench).map(|p| p.id.clone()).unwrap();
    c.extra.insert(lockermem::KEY.into(), json!([{"id": 1, "who": bench, "person": "you", "kind": "promise", "act": "start", "weight": 2, "week": c.week, "until": c.week + 20, "src": "choice", "key": "lockermem.choice.bench.0"}]));
    let state = |c: &Career| c.extra[lockermem::KEY][0]["state"].as_str().unwrap_or("").to_string();
    let played = Outcome { score: [13, 5], teams: [vec![Line { id: bench.clone(), name: "x".into(), ..Default::default() }, Line { id: "you".into(), name: "you".into(), ..Default::default() }], vec![]], ..Default::default() };
    let scrim = Night { id: "s2".into(), kind: "scrim".into(), ..Default::default() };
    lockermem::after_night(&mut c, &scrim, &played, &[]);
    assert_eq!(state(&c), "", "a scrim keeps nothing");
    let m = Night { id: "w2".into(), kind: "match".into(), ..Default::default() };
    lockermem::after_night(&mut c, &m, &played, &[]);
    assert_eq!(state(&c), "kept");
}
