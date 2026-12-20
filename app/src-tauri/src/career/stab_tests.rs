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

fn png() -> Vec<u8> {
    let img = image::RgbaImage::from_pixel(32, 32, image::Rgba([200, 10, 10, 255]));
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img).write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

fn scratch(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("ls-stab-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// STAB-C1: a career file through the page's import (import-file -> import_bundle), as a zip career
/// file and as the plain JSON text of one from before, keeps every person's photo
#[test]
fn stab_c1_bundle_import_keeps_photos() {
    let base = scratch("photo");
    let (here, recs, there, recs2) = (base.join("here"), base.join("recs"), base.join("there"), base.join("recs2"));
    std::fs::create_dir_all(&recs).unwrap();
    let mut c = new_career("c-1", "cstrike", 1);
    let dir = here.join(&c.id);
    std::fs::create_dir_all(&dir).unwrap();
    let who = c.players.iter().find(|p| p.clan == c.clan.id).unwrap().id.clone();
    persona::set_photo(&mut c, &dir, &who, &png()).unwrap();
    save::save_to(&dir, &c).unwrap();
    let file = save::export(&dir, &c);
    assert_eq!(file["photos"].as_object().map(|o| o.len()), Some(1), "the file carries the photo");
    let zip = base.join("c.lscareer");
    bundle::write(&zip, &file, &bundle::parts(&c, &dir, &recs)).unwrap();
    let txt = base.join("c.json");
    std::fs::write(&txt, file.to_string()).unwrap();
    for p in [&zip, &txt] {
        let back = import_bundle(&there, p, &recs2).unwrap();
        let nd = there.join(&back.id);
        let stamp = persona::photo_of(&back, &who);
        let on_disk = !stamp.is_empty() && persona::photo_file(&nd, &stamp).is_some_and(|f| f.is_file());
        assert!(on_disk, "STAB-C1 {}: the imported career names photo {stamp:?} but its folder has no photos/ file", p.display());
        // and it goes out again with the next export
        assert_eq!(save::export(&nd, &back)["photos"].as_object().map(|o| o.len()), Some(1), "STAB-C1: re-exported with its photo");
    }
    let _ = std::fs::remove_dir_all(&base);
}

/// STAB-C1 (era): the veteran a new career takes from the old one keeps his photo: the file comes
/// along, or the stamp goes (never a portrait pointing at nothing)
#[test]
fn stab_c1_the_veteran_keeps_his_photo() {
    let base = scratch("vet");
    let (od, nd) = (base.join("old"), base.join("new"));
    let mut old = new_career("c-old", "cstrike", 1);
    let me = old.clan.id.clone();
    for p in old.players.iter_mut().filter(|p| p.clan == me) {
        p.stats.aim = 10;
    }
    let vet = old.players.iter().find(|p| p.clan == me).unwrap().id.clone();
    old.player_mut(&vet).unwrap().stats.aim = 99;
    // (nobody of that name in the new world, so the veteran comes along as himself, vet_<id>)
    old.player_mut(&vet).unwrap().name = "Zed Onlyhere".into();
    persona::set_photo(&mut old, &od, &vet, &png()).unwrap();
    let mut n = new_career("c-new", "cstrike", 1);
    era::carry_over(&mut n, &old);
    let carried = format!("vet_{vet}");
    assert!(n.player(&carried).is_some(), "the veteran came along");
    persona::carry_photos(&mut n, &od, &nd);
    let stamp = persona::photo_of(&n, &carried);
    assert!(!stamp.is_empty() && persona::photo_file(&nd, &stamp).is_some_and(|f| f.is_file()), "STAB-C1: the veteran's photo came along");
    // a stamp whose file is nowhere: dropped
    let mut m = new_career("c-new2", "cstrike", 1);
    era::carry_over(&mut m, &old);
    persona::carry_photos(&mut m, &base.join("gone"), &base.join("new2"));
    assert!(persona::photo_of(&m, &carried).is_empty(), "no file anywhere: no stamp");
    let _ = std::fs::remove_dir_all(&base);
}

/// HC-1: on Hardcore a losing clan's miserable player "wants out" (S-06 quit_morale) and is warned as
/// leaving: at the season's turn he leaves, although the new league's table is 0-0 by then
#[test]
fn hc1_losing_clan_leaver_leaves_at_the_turn() {
    let mut c = new_career("c-stabhc1", "cstrike", 1);
    c.consequences = "hardcore".into();
    let me = c.clan.id.clone();
    c.extra.insert("history".into(), json!([{"season": "winter", "year": 2003, "division": "open", "place": 6, "clans": 8, "won": 2, "lost": 5}]));
    c.league.as_mut().unwrap().level = "quick".into();
    for _ in 0..40 {
        let Some(n) = c.nights.iter().find(|n| n.state != "done" && n.kind == "match").cloned() else { break };
        let o = save::Outcome { score: [3, 16], how: "play".into(), ..Default::default() };
        c.night_mut(&n.id).unwrap().state = "done".into();
        season::after_my_night(&mut c, &n, &o);
    }
    assert!(!c.league.as_ref().unwrap().ended.is_empty(), "season over");
    assert!(consequences::keeps_losing(&c), "losing two seasons running");
    for p in c.players.iter_mut().filter(|p| p.clan == me) {
        p.morale = 0;
        p.feel = 1;
    }
    let id = c.players.iter().find(|p| p.clan == me && !p.bench && p.id != "you").unwrap().id.clone();
    c.player_mut(&id).unwrap().morale = consequences::HARD.quit_morale;
    assert_eq!(people::wants_out(&c), vec![id.clone()], "wants out before the turn");
    assert!(consequences::warnings(&c).iter().any(|w| w["key"] == "leaving"), "warned: will leave in the off-season");
    assert_eq!(consequences::death(&c, &people::wants_out(&c)), None);
    turn_season(&mut c).unwrap();
    let p = c.player(&id).unwrap();
    assert_eq!(p.clan, people::LEFT, "HC-1: warned he'd leave in the off-season, but he's still in the clan (morale {})", p.morale);
}

/// STAB-C2 / CALL-1: a co-op friend's player is never the bot caller: not when the caller goes to the
/// bench (mend_caller, best_caller), not in the night file's fallback, not picked on the Team page
#[test]
fn stab_c2_a_coop_friend_is_never_the_bot_caller() {
    let mut c = new_career("c-stab-c2", "cstrike", 1);
    let me = c.clan.id.clone();
    let five: Vec<String> = c.players.iter().filter(|p| p.clan == me && !p.bench).map(|p| p.id.clone()).collect();
    let (bot_caller, human) = (five[0].clone(), five[1].clone());
    {
        let h = c.player_mut(&human).unwrap();
        h.stats.teamwork = 99;
        h.stats.nerve = 99;
        h.extra.insert("coop".into(), json!("m1"));
    }
    c.extra.insert("role".into(), json!({"caller": bot_caller}));
    let bench = c.players.iter().find(|p| p.clan == me && p.bench).map(|p| p.id.clone()).unwrap();
    c.player_mut(&bot_caller).unwrap().bench = true;
    c.player_mut(&bench).unwrap().bench = false;
    assert!(role::mend_caller(&mut c));
    let now = role::caller(&c);
    assert!(now != "you" && !coop::is_human(c.player(&now).unwrap()), "STAB-C2: a co-op friend's player was made the bot caller ({now})");
    assert_ne!(role::best_caller(&c), Some(human.clone()));
    // the night file's fallback (a caller not in tonight's five): the best bot of them
    let n = c.nights.iter().find(|n| n.kind == "match").unwrap().clone();
    let mut d = c.clone();
    d.extra.insert("role".into(), json!({"caller": bot_caller}));
    let [home, _] = night::lineup(&d, &n);
    let lines = role::ini_lines(&d, &n, &home, true);
    let friend = clan::game_name(&c, c.player(&human).unwrap());
    assert!(!lines.iter().any(|l| *l == format!("caller={friend}")), "STAB-C2: the night file names the friend as caller: {lines:?}");
    // picked by hand: refused
    assert!(role::set(&mut c, None, None, Some(&human)).is_err(), "a friend's player can't be set as the bot caller");
    // an older save whose caller is a friend's player: mended on load
    c.extra.insert("role".into(), json!({"caller": human}));
    assert!(role::mend_caller(&mut c));
    assert!(!coop::is_human(c.player(&role::caller(&c)).unwrap()));
}

/// STAB-C3: stats.json has copies like career.json: damaged once, the next season turn still has every
/// earlier season's stats, and the damaged file is kept aside, not written over
#[test]
fn stab_c3_damaged_stats_json_keeps_past_seasons() {
    let dir = scratch("stats");
    let mut c = new_career("c-3", "cstrike", 1);
    c.extra.insert("history".into(), json!([{"season": "spring", "year": 2004}]));
    c.moved.stats = vec![json!({"season": "spring", "year": 2004, "matches": [{"night": "m1"}]})];
    save::save_to(&dir, &c).unwrap();
    for _ in 0..4 {
        let c = save::load_from(&dir).unwrap().0;
        save::save_to(&dir, &c).unwrap();
    }
    // (a torn write / disk error: stats.json unreadable)
    std::fs::write(dir.join(archive::STATS), "{\"seasons\": [").unwrap();
    let back = save::load_from(&dir).unwrap().0;
    assert_eq!(archive::stats(&dir, &back).len(), 1, "STAB-C3: read from the copy while stats.json is damaged");
    let mut c = back;
    c.extra.insert("history".into(), json!([{"season": "spring", "year": 2004}, {"season": "summer", "year": 2004}]));
    c.moved.stats = vec![json!({"season": "summer", "year": 2004, "matches": [{"night": "m2"}]})];
    save::save_to(&dir, &c).unwrap();
    let back = save::load_from(&dir).unwrap().0;
    assert_eq!(archive::stats(&dir, &back).len(), 2, "STAB-C3: spring 2004's stats are gone for good");
    assert!(dir.join(format!("{}.bad", archive::STATS)).is_file(), "the damaged stats.json is kept aside");
    let _ = std::fs::remove_dir_all(&dir);
}

/// STAB-C6: an imported career's recording parts (N-03) are names from a file: only a plain name of
/// ours stays, in a night's result and in a stopped night's part so far; and the recordings a result
/// is matched against are opened only from the recordings folder
#[test]
fn stab_c6_imported_recording_parts_are_plain_names() {
    let dir = scratch("parts");
    let mut c = new_career("c-6", "cstrike", 1);
    let bad = ["../../../../Windows/win.ini", "/etc/passwd", "C:\\\\Windows\\\\win.ini", "career-a/../../b.csv"];
    let parts = |good: &str| bad.iter().map(|b| (b.to_string(), 0u32)).chain([(good.to_string(), 3)]).collect::<Vec<_>>();
    c.nights[0].state = "stopped".into();
    c.nights[0].so_far = Some(save::Outcome { parts: parts("career-x_1.csv"), log: vec![Default::default(); 3], ..Default::default() });
    c.nights[1].state = "done".into();
    c.nights[1].result = Some(save::Outcome { parts: parts("career-y_2.csv"), recording: Some("../z.csv".into()), ..Default::default() });
    save::save_to(&dir, &c).unwrap();
    let text = save::export(&dir, &c).to_string();
    let (back, _) = save::import(&text, "c-6b").unwrap();
    let so_far = back.nights[0].so_far.as_ref().unwrap();
    assert_eq!(so_far.parts, vec![("career-x_1.csv".to_string(), 3)], "STAB-C6: a stopped night's parts from a file are plain names only");
    let r = back.nights[1].result.as_ref().unwrap();
    assert_eq!(r.parts, vec![("career-y_2.csv".to_string(), 3)], "STAB-C6: a result's parts from a file are plain names only");
    assert_eq!(r.recording, None);
    // (a path never reaches the file system: a recording outside the folder isn't opened)
    assert!(ended_rounds("../../../../Windows/win.ini").is_none() && ended_rounds("/etc/passwd").is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

/// STAB-C7: a Hardcore transfer file is used up only once the career it brings is saved: an import
/// whose save fails (a full disk) can be tried again with the same file
#[test]
fn stab_c7_a_failed_import_doesnt_use_up_the_transfer() {
    let base = scratch("transfer");
    let (from, to) = (base.join("from"), base.join("to"));
    let mut c = new_career("c-7", "cstrike", 1);
    c.consequences = "hardcore".into();
    let tid = consequences::begin_transfer(&mut c).unwrap();
    let dir = from.join(&c.id);
    save::save_to(&dir, &c).unwrap();
    let mut file = save::export(&dir, &c);
    file["transfer"] = json!(tid);
    let txt = base.join("c.lscareer.json");
    std::fs::write(&txt, file.to_string()).unwrap();
    save::FAIL_SAVES.with(|f| f.set(true));
    let first = import_bundle(&to, &txt, &base.join("recs"));
    save::FAIL_SAVES.with(|f| f.set(false));
    assert!(first.is_err(), "the save failed");
    assert_eq!(std::fs::read_dir(&to).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).count(), 0, "nothing of the failed import stays");
    let again = import_bundle(&to, &txt, &base.join("recs"));
    assert!(again.is_ok(), "STAB-C7: the same transfer file after the failed save: {:?}", again.err());
    // and then it's used
    assert!(import_bundle(&to, &txt, &base.join("recs")).is_err(), "once on this computer");
    let _ = std::fs::remove_dir_all(&base);
}

/// STAB-C8: a change that benches the bot caller (a story, here) is saved with the handover, and the
/// reply shows it at once: the new caller, and his line in #clan
#[test]
fn stab_c8_the_reply_shows_the_new_caller() {
    let mut c = new_career("c-8", "cstrike", 1);
    let me = c.clan.id.clone();
    let old = c.players.iter().find(|p| p.clan == me && !p.bench).unwrap().id.clone();
    role::set(&mut c, None, None, Some(&old)).unwrap();
    let bench = c.players.iter().find(|p| p.clan == me && p.bench).map(|p| p.id.clone()).unwrap();
    c.player_mut(&old).unwrap().bench = true;
    c.player_mut(&bench).unwrap().bench = false;
    let v = view(&c, None);
    let now = v["career"]["role"]["caller"].as_str().unwrap_or("").to_string();
    assert!(now != old && !now.is_empty(), "STAB-C8: the reply still names the benched caller ({now})");
    assert_eq!(v["role"]["caller"].as_str(), Some(now.as_str()));
    let last = v["career"]["messages"].as_array().unwrap().iter().rev().find(|m| m["chan"] == "#clan").unwrap();
    assert_eq!((last["who"].as_str(), last["key"].as_str()), (Some(now.as_str()), Some("role.irc.callerBenched")), "STAB-C8: the handover line is in the reply");
}

/// HC-2: at the era's finale, a Hardcore clan that has earned its end (here three of the four who
/// play with you walking out) can't pick Continue past it: Continue runs the same death check as
/// Next season
#[tokio::test(flavor = "multi_thread")]
async fn hc2_the_finales_continue_runs_the_death_check() {
    use axum::extract::{Path as UrlPath, State};
    use axum::http::HeaderMap;
    use axum::Json;
    let mut h = HeaderMap::new();
    h.insert("x-panel", "1".parse().unwrap());
    let st = std::sync::Arc::new(crate::server::AppState {
        current: std::sync::RwLock::new(None),
        hosts: std::sync::RwLock::new(vec!["127.0.0.1:1".into()]),
        lan_hosts: std::sync::RwLock::new(vec![]),
        token: std::sync::RwLock::new(String::new()),
        app: std::sync::OnceLock::new(),
        phone: std::sync::Mutex::new(crate::app_api::Phone::default()),
    });
    let mut c = new_career("c-stab-hc2", "cstrike", 1);
    c.consequences = "hardcore".into();
    c.year = era::FINALE_YEAR;
    c.season = "winter".into();
    c.league.as_mut().unwrap().level = "quick".into();
    for _ in 0..40 {
        let Some(n) = c.nights.iter().find(|n| n.state != "done" && n.kind == "match").cloned() else { break };
        let o = save::Outcome { score: [16, 10], how: "play".into(), ..Default::default() };
        c.night_mut(&n.id).unwrap().state = "done".into();
        season::after_my_night(&mut c, &n, &o);
    }
    assert!(era::finale_due(&c), "2007's end: the finale");
    let me = c.clan.id.clone();
    for p in c.players.iter_mut().filter(|p| p.clan == me && !p.bench && p.id != "you").take(3) {
        p.feel = -5;
    }
    assert_eq!(consequences::death(&c, &people::wants_out(&c)), Some("walkout"));
    let dir = save::dir(&c.id);
    let _ = std::fs::remove_dir_all(&dir);
    save::save_to(&dir, &c).unwrap();
    let (_, Json(v)) = api_finale(State(st), UrlPath(c.id.clone()), h, Json(FinaleReq { what: "continue".into() })).await;
    let back = load(&c.id).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(v["error"].is_null(), "{v}");
    assert!(consequences::dead(&back).is_some(), "HC-2: the clan that walked out went on past the finale (now {} {})", back.season, back.year);
    assert_eq!((back.season.as_str(), back.year), ("winter", era::FINALE_YEAR), "it ended where it died");
}

/// PPL-1: a player with eight long traits (an imported .lsplayer card keeps eight under 24 characters)
/// still gets his skills, utility and mic spam to gm_people: the line fits what gm_people reads (256
/// bytes a line, 200 after the second bar, 32 a word) by dropping traits, never a key word
#[test]
fn ppl1_a_long_people_line_keeps_utility_and_micspam() {
    let mut c = new_career("c-ppl1", "cstrike", 1);
    let me = c.clan.id.clone();
    let id = c.players.iter().find(|p| p.clan == me && !p.bench).unwrap().id.clone();
    {
        let p = c.player_mut(&id).unwrap();
        p.traits = (0..8).map(|i| format!("hobby=collect_{i}abcdefgh")).collect::<Vec<_>>().join(" ");
        assert!(p.traits.split_whitespace().all(|t| t.len() < 24));
        p.extra.insert("micspam".into(), json!("music"));
        p.stats.utility = 77;
    }
    let p = c.player(&id).unwrap().clone();
    let ini = night::people_ini(&c, &[&p]);
    let name = clan::game_name(&c, &p);
    let line = ini.split("\r\n").find(|l| l.starts_with(&format!("{name}|"))).unwrap();
    let fixed = line.splitn(3, '|').nth(2).unwrap();
    assert!(line.len() <= 255 && fixed.len() <= 199, "PPL-1: gm_people cuts this line ({} bytes, {} after the bars): {line}", line.len(), fixed.len());
    for k in ["sex=", "aim=", "reflexes=", "aggression=", "teamwork=", "utility=77", "micspam=music", "temper=", "style="] {
        assert!(fixed.split(' ').any(|w| w.starts_with(k)), "PPL-1: {k} lost from the people line: {line}");
    }
    assert!(fixed.contains("hobby=collect_0abcdefgh"), "the first traits stay as far as they fit: {line}");
    // a short line is as it always was
    let q = c.players.iter().find(|q| q.clan == me && q.id != id).unwrap().clone();
    let short = night::people_ini(&c, &[&q]);
    assert!(short.contains(&format!(" utility={}", q.stats.utility.min(100))), "{short}");
}

/// CUT-1: a mixed-clans cut (N-01) keeps only the kept rounds' damage, multi-kills, clutches and the
/// like, and after a resume the part before it as it was: nothing counted twice
#[test]
fn cut1_a_mixed_cut_counts_nothing_twice() {
    use super::save::{Kill, Line, Outcome, Round};
    let k = |r: u32, by: &str, of: &str| Kill { round: r, by: by.into(), of: of.into(), ..Default::default() };
    let round = |mixed: bool, clutch: &str| Round { w: 0, mixed, clutch: clutch.into(), ..Default::default() };
    // a night in one go: 6 rounds, mixed from round 4 (index 3); Leek's 3K in round 0 and 4K in round 4, a clutch in 1 and 5
    let mut kills = vec![k(0, "leek", "a"), k(0, "leek", "b"), k(0, "leek", "c"), k(1, "leek", "a")];
    kills.extend((0..4).map(|_| k(4, "leek", "a")));
    let line = |dmg: u32, rounds: u32| Line { id: "leek".into(), name: "Leek".into(), dmg, k3: 1, k4: 1, clutch: 2, plant: 2, defuse: 2, tk: 2, rounds, ..Default::default() };
    let o = Outcome {
        log: vec![round(false, ""), round(false, "leek"), round(false, ""), round(true, ""), round(false, ""), round(false, "leek")],
        kills,
        teams: [vec![line(600, 6)], vec![]],
        ..Default::default()
    };
    let kept = night::cut_at(&o, 3);
    let l = &kept.teams[0][0];
    assert_eq!((l.k, l.k3, l.k4, l.clutch), (4, 1, 0, 1), "CUT-1: the dropped rounds' 4K and clutch counted");
    assert_eq!((l.dmg, l.plant, l.defuse, l.tk, l.rounds), (300, 1, 1, 1, 3), "CUT-1: the whole try's damage and the like kept for half its rounds");
    // after a resume: 4 rounds before (kept as they were), then a try of 4 mixed from its third (index 2)
    let before = Outcome { log: vec![round(false, ""); 4], kills: vec![k(0, "leek", "a")], teams: [vec![Line { id: "leek".into(), name: "Leek".into(), k: 1, dmg: 400, k3: 0, rounds: 4, ..Default::default() }], vec![]], ..Default::default() };
    let try2 = Outcome {
        resumed_at: 4,
        log: vec![round(false, ""), round(false, ""), round(true, ""), round(false, "")],
        kills: vec![k(0, "leek", "a"), k(3, "leek", "a"), k(3, "leek", "b"), k(3, "leek", "c")],
        teams: [vec![Line { id: "leek".into(), name: "Leek".into(), k: 4, dmg: 400, k3: 1, clutch: 1, rounds: 4, ..Default::default() }], vec![]],
        ..Default::default()
    };
    let merged = night::merge(&before, &try2, 4);
    let cut = merged.log.iter().position(|r| r.mixed).unwrap();
    assert_eq!(cut, 6);
    let kept = night::cut_mixed(Some(&before), &try2, &merged, cut);
    let l = &kept.teams[0][0];
    assert_eq!(kept.log.len(), 6);
    assert_eq!((l.k, l.k3, l.clutch), (2, 0, 0), "CUT-1: kills and multi-kills of the kept rounds only");
    assert_eq!((l.dmg, l.rounds), (600, 6), "CUT-1: the part before as it was (400), this try's half (200)");
}
