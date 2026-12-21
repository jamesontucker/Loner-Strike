// The Career logic audit's findings (CAREER-AUDIT-logic.md, L-01..L-16), each as a regression test
// of the right behavior. The repros came from the audit's throwaway caudit1 tests; these assert
// what should happen instead.
use super::custom::{ClanEntry, LeagueFile, TierFile};
use super::rosters::PlayerFile;
use super::save::{Career, Night, Outcome, Stats};
use super::*;
use serde_json::json;

fn pf(name: &str, pos: &str, s: u8) -> PlayerFile {
    PlayerFile { name: name.into(), country: "se".into(), age: 21, pos: pos.into(), gun: if pos == "awp" { "awp".into() } else { "ak47".into() }, stats: Stats { aim: s, reflexes: s, nerve: s, teamwork: s, aggression: 50, utility: s }, ..Default::default() }
}

fn centry(key: &str, name: &str, strength: u8, players: Vec<PlayerFile>) -> ClanEntry {
    ClanEntry { key: key.into(), name: name.into(), tag: name.chars().take(3).collect(), region: "us".into(), style: "plain".into(), strength, players, ..Default::default() }
}

fn lfile(tiers: &[usize]) -> LeagueFile {
    let mut clans = Vec::new();
    let mut tf = Vec::new();
    let mut n = 0;
    for (t, &per) in tiers.iter().enumerate() {
        let mut keys = Vec::new();
        for i in 0..per {
            n += 1;
            let key = format!("k{n}");
            clans.push(centry(&key, &format!("Clan {t}-{i}"), 50 + (t as u8) * 8 + (i as u8 % 5), vec![]));
            keys.push(key);
        }
        tf.push(TierFile { name: format!("Tier {}", t + 1), clans: keys });
    }
    LeagueFile { format: custom::FORMAT.into(), version: custom::VERSION, name: "Audit League".into(), length: "normal".into(), maps: vec![], tiers: tf, clans, sparring: None, start: 0 }
}

/// A Custom world career of your own clan in `f`, its four first candidates signed
fn career_in(id: &str, f: &LeagueFile) -> Career {
    let own = tryouts::own_clan("Old Crew", "OC", "[tag]", "us", &[]).unwrap();
    let mut c = new_own_career(id, "cstrike", 1, own);
    c.extra.insert("customWorld".into(), json!(true));
    custom::apply_new(&mut c, f, None, &|m| m.to_string()).unwrap();
    let ids: Vec<String> = c.players.iter().filter(|p| p.clan == tryouts::TRIAL).map(|p| p.id.clone()).take(4).collect();
    let me = c.clan.id.clone();
    for id in ids {
        if let Some(p) = c.player_mut(&id) {
            p.clan = me.clone();
        }
    }
    tryouts::fill_starters(&mut c);
    people::genders_for_new(&mut c);
    c
}

fn answer_all(c: &mut Career) {
    for i in 0..c.events.len() {
        if c.events[i].answer.is_none() {
            let _ = story::answer(c, i, 0);
        }
    }
}

fn bots1(ini: &str) -> usize {
    ini.lines().find(|l| l.starts_with("bots1=")).map(|l| l["bots1=".len()..].trim_matches('"').split(',').filter(|s| !s.is_empty()).count()).unwrap_or(0)
}

/// Plays the season to its end (the World Cyber Gathering stayed home from); `score` a fixed score for a
/// night, None the quick model. False when it got stuck.
fn play_out(c: &mut Career, score: &dyn Fn(&Career, &Night) -> Option<[u32; 2]>) -> bool {
    for _ in 0..500 {
        answer_all(c);
        if c.league.as_ref().is_some_and(|s| !s.ended.is_empty()) {
            if worlds::qualified(c) {
                if regions::get(c).is_some() {
                    regions::stay_home(c).unwrap();
                } else {
                    c.extra.insert("worlds".into(), json!({"stayed": true}));
                }
            }
            if worlds::holds_season(c).is_none() {
                return true;
            }
        }
        let Some(n) = c.nights.iter().find(|n| n.state != "done" && n.kind != rest::KIND).cloned() else {
            regions::settle_all(c);
            let q: Vec<usize> = c.league.as_ref().map(|s| s.queue.clone()).unwrap_or_default();
            for i in q {
                season::settle_quick(c, i);
            }
            season::advance(c);
            continue;
        };
        let Ok(n) = ready_to_start(c, &n.id, "quick", false).map(|n| n.clone()) else { return false };
        let o = match score(c, &n) {
            Some(s) => Outcome { score: s, how: "skip".into(), map: n.map.clone(), ..Default::default() },
            None => quick_night(c, &n),
        };
        finish_night(c, &n, o);
    }
    false
}

/// L-01: an opponent with more than five (a custom clan's bench) sends five to your night, starters
/// first, and the quick model rates those five
#[test]
fn l01_an_opponent_brings_five() {
    let mut f = lfile(&[3]);
    f.clans[0].players = (0..8).map(|i| pf(&format!("Deep{i}"), ["entry", "awp", "support", "lurk", "anchor", "entry", "support", "lurk"][i], 60 + i as u8)).collect();
    let c = career_in("c-l01", &f);
    let k1 = c.others.iter().find(|o| o.extra.get("key") == Some(&json!("k1"))).unwrap().id.clone();
    let n = c.nights.iter().find(|n| n.kind == "match" && n.vs == k1).expect("a night against the eight").clone();
    let [home, away] = night::lineup(&c, &n);
    let ini = night::match_ini(&c, &n, "x");
    assert_eq!((away.len(), bots1(&ini)), (5, 5), "home {}", home.len());
    assert!(away.iter().all(|p| !p.bench), "starters first");
    let five: Vec<&str> = season::five(&c, &k1).iter().map(|p| p.id.as_str()).collect();
    assert!(away.iter().all(|p| five.contains(&p.id.as_str())), "the same five as its league fixtures");
}

/// L-01 / L-15: your star let go to a clan makes him one of their five, their weakest to the
/// bench: five on your night against them, and their fixtures drop the weakest, not the last listed
#[test]
fn l01_l15_a_poached_star_starts_and_their_weakest_sits() {
    let mut c = new_career("c-l01b", "cstrike", 1);
    let star = transfers::star(&c).unwrap();
    let vs = c.nights.iter().find(|n| n.kind == "match").unwrap().vs.clone();
    let measure = |p: &save::Player| people::tonight(p).stats.aim as u32 * 2 + p.stats.reflexes as u32;
    let weakest = c.players.iter().filter(|p| p.clan == vs && !p.bench).min_by_key(|p| (measure(p), p.id.clone())).unwrap().id.clone();
    c.extra.insert("transfers".into(), json!({"offer": {"who": star, "from": vs}}));
    transfers::answered(&mut c, &star, 2);
    assert_eq!(c.player(&star).unwrap().clan, vs);
    assert_eq!(c.players.iter().filter(|p| p.clan == vs && !p.bench).count(), 5);
    assert!(c.player(&weakest).unwrap().bench, "their weakest sits");
    let n = c.nights.iter().find(|n| n.kind == "match" && n.vs == vs).unwrap().clone();
    let [_, away] = night::lineup(&c, &n);
    assert_eq!((away.len(), bots1(&night::match_ini(&c, &n, "x"))), (5, 5));
    let five: Vec<String> = season::five(&c, &vs).iter().map(|p| p.id.clone()).collect();
    assert!(five.contains(&star) && !five.contains(&weakest), "{five:?}");
}

/// L-02: a player who says yes to your approach leaves his clan five (a stand-in signs), and if you
/// don't sign him, Tryouts reopening sends him back to it, still in the save
#[test]
fn l02_an_approached_player_has_a_stand_in_and_goes_back() {
    let mut c = new_career("c-l02", "cstrike", 1);
    events::set_world(&mut c, "full", &serde_json::Map::new()).unwrap();
    c.week = 2;
    let me = c.clan.id.clone();
    let targets: Vec<(String, String)> = c.players.iter().filter(|p| p.clan != me && world::LEAGUE.iter().any(|s| s.id == p.clan)).map(|p| (p.id.clone(), p.clan.clone())).collect();
    let mut got = None;
    for (t, clan) in targets {
        if let Some(m) = c.extra.get_mut("transfers").and_then(|v| v.as_object_mut()) {
            m.remove("approached");
        }
        c.fund = 100;
        if transfers::approach(&mut c, &t, false).unwrap() == "yes" {
            got = Some((t, clan));
            break;
        }
    }
    let (t, clan) = got.expect("someone said yes");
    assert_eq!(c.players.iter().filter(|p| p.clan == clan).count(), 5, "a stand-in in his place");
    assert_eq!(season::five(&c, &clan).len(), 5);
    tryouts::reopen(&mut c);
    let p = c.player(&t).expect("still in the save");
    assert_eq!(p.clan, clan, "back with his clan");
    assert!(p.bench && !p.extra.contains_key("fromClan"));
    assert_eq!(c.players.iter().filter(|p| p.clan == clan && !p.bench).count(), 5);
}

/// L-03: over a long career's signings, every Tryouts batch has eight different names nobody else
/// in the career has, and reopening never panics
#[test]
fn l03_tryout_names_never_repeat_or_run_out() {
    let own = tryouts::own_clan("Old Crew", "OC", "[tag]", "us", &[]).unwrap();
    let mut c = new_own_career("c-l03", "cstrike", 1, own);
    for k in 0..40 {
        let cands: Vec<String> = c.players.iter().filter(|p| p.clan == tryouts::TRIAL).map(|p| p.name.to_lowercase()).collect();
        let others: Vec<String> = c.players.iter().filter(|p| p.clan != tryouts::TRIAL).map(|p| p.name.to_lowercase()).collect();
        let mut u = cands.clone();
        u.sort();
        u.dedup();
        assert_eq!((u.len(), cands.len()), (8, 8), "batch {k}: {cands:?}");
        assert!(cands.iter().all(|n| !others.contains(n)), "batch {k}: a name someone has");
        // (one signing a batch, who then leaves: his name stays taken)
        let pick = c.players.iter().find(|p| p.clan == tryouts::TRIAL && p.extra.get("cond").and_then(|v| v.as_str()) == Some("")).map(|p| p.id.clone());
        if let Some(id) = pick {
            c.fund = 100;
            tryouts::sign(&mut c, &id).unwrap();
            c.player_mut(&id).unwrap().clan = people::LEFT.into();
        }
        tryouts::reopen(&mut c);
    }
}

fn app_state() -> crate::server::Shared {
    use std::sync::{Arc, Mutex, OnceLock, RwLock};
    Arc::new(crate::server::AppState { current: RwLock::new(None), hosts: RwLock::new(vec![]), lan_hosts: RwLock::new(vec![]), token: RwLock::new(String::new()), app: OnceLock::new(), phone: Mutex::new(crate::app_api::Phone::default()) })
}

/// L-04: a career whose game isn't the one the app is set to never starts its league's matches on
/// the hidden server: they wait, no try counted, nothing settled by the report
#[test]
fn l04_another_games_league_waits() {
    let st = app_state();
    let mut c = new_career("c-l04", "czero", 1);
    c.league.as_mut().unwrap().level = "balanced".into();
    let i = c.league.as_ref().unwrap().fixtures.iter().position(|f| f.a != c.clan.id && f.b != c.clan.id).unwrap();
    c.league.as_mut().unwrap().queue = vec![i];
    for _ in 0..(season::MAX_TRIES + 2) {
        assert!(!tick_season(&st, &mut c));
    }
    let s = c.league.as_ref().unwrap();
    assert_eq!((s.queue.clone(), s.fixtures[i].tries, s.fixtures[i].score), (vec![i], 0, None));
    assert!(s.running.is_none() && !s.extra.contains_key(SIM_PROBLEM));
}

/// L-05: a moved or dead career stops its match on the hidden server (its rounds kept), starts
/// nothing more, and a transfer stops the one running first
#[test]
fn l05_a_closed_career_plays_nothing_here() {
    let mut c = new_career("c-l05", "cstrike", 1);
    c.consequences = "hardcore".into();
    c.league.as_mut().unwrap().running = Some((0, "m1".into()));
    assert!(!stop_closed(&mut c), "an open career's match plays on");
    assert!(c.league.as_ref().unwrap().running.is_some());
    consequences::lock_moved(&mut c, "0123456789abcdef", 5);
    let y0 = YIELDED.with(|y| y.get());
    assert!(stop_closed(&mut c));
    assert!(c.league.as_ref().unwrap().running.is_none());
    assert_eq!(YIELDED.with(|y| y.get()), y0 + 1);
    assert!(!stop_closed(&mut c), "nothing more to stop");
    // a dead clan the same
    let mut d = new_career("c-l05d", "cstrike", 1);
    d.consequences = "hardcore".into();
    d.league.as_mut().unwrap().running = Some((0, "m2".into()));
    consequences::die(&mut d, "walkout", 7);
    assert!(stop_closed(&mut d) && d.league.as_ref().unwrap().running.is_none());
    // a transfer stops the league's match before the file is made
    let mut t = new_career("c-l05t", "cstrike", 1);
    t.consequences = "hardcore".into();
    let dir = save::dir(&t.id);
    let _ = std::fs::remove_dir_all(&dir);
    save::save_to(&dir, &t).unwrap();
    t.league.as_mut().unwrap().running = Some((0, "m3".into()));
    make_transfer(&save::root(), &mut t, 7).unwrap();
    assert!(t.league.as_ref().unwrap().running.is_none());
    assert!(make_transfer(&save::root(), &mut t, 8).is_err(), "moved: no second file");
    let _ = std::fs::remove_dir_all(&dir);
}

/// L-06: a night whose game never started (the launch failed) goes back as it was, and one whose
/// game closed before the match went live (or never came up) isn't "playing" for good
#[test]
fn l06_a_night_that_never_went_live_is_the_next_one_again() {
    let mut c = new_career("c-l06", "cstrike", 1);
    let dir = save::dir(&c.id);
    let _ = std::fs::remove_dir_all(&dir);
    let id = c.nights[0].id.clone();
    let before = c.nights[0].clone();
    let n = ready_to_start(&mut c, &id, "play", false).unwrap();
    n.state = "playing".into();
    save::save_to(&dir, &c).unwrap();
    put_back(&c.id, before.clone(), "Steam isn't running.");
    let back = load(&c.id).unwrap();
    let n = back.night(&id).unwrap();
    assert_eq!((n.state.as_str(), n.starts, n.how.as_str()), ("next", before.starts, before.how.as_str()));
    // never live: seen and gone, or never up in five minutes; not while it's up, live, or played
    let mut p = Night { state: "playing".into(), how: "play".into(), started: 1000, ..Default::default() };
    assert!(!never_live(&p, false, false, 1000 + 60), "still booting");
    assert!(never_live(&p, false, false, 1000 + NEVER_UP + 1), "never came up");
    p.seen = true;
    assert!(never_live(&p, false, false, 1000 + 60), "up, then gone");
    assert!(!never_live(&p, false, true, 1000 + 60) && !never_live(&p, true, false, 1000 + 60));
    p.so_far = Some(Outcome::default());
    assert!(!never_live(&p, false, false, 1000 + 60), "rounds played: that's a stop");
    let _ = std::fs::remove_dir_all(&dir);
}

/// L-07: retirements that leave you short open Tryouts once in the season's turn, and every
/// #findclan post is by someone in the save
#[test]
fn l07_retirements_open_tryouts_once() {
    for k in 0..12 {
        let mut c = new_career(&format!("c-l07-{k}"), "cstrike", 1);
        c.league.as_mut().unwrap().level = "quick".into();
        assert!(play_out(&mut c, &|_, _| None));
        c.season = "winter".into();
        let me = c.clan.id.clone();
        for p in c.players.iter_mut().filter(|p| p.clan == me) {
            p.age = 45;
        }
        // (the season's lines move out at the turn, archive.rs: the turn's own are numbered from here)
        let n0 = c.next_n();
        turn_season(&mut c).unwrap();
        let retired = c.players.iter().filter(|p| p.extra.get("left").is_some_and(|l| l["why"] == "retired")).count();
        if tryouts::signed(&c) < tryouts::NEED && retired >= 2 {
            let reopens = c.messages.iter().filter(|m| m.n >= n0 && m.key.starts_with("tryouts.irc.reopen")).count();
            let orphans = c.messages.iter().filter(|m| m.n >= n0 && m.chan == "#findclan" && c.player(&m.who).is_none()).count();
            assert_eq!((reopens, orphans), (1, 0));
            return;
        }
    }
    panic!("no seed retired enough");
}

/// Real time with your nights, the first match night `match_at`, everything before it played
fn realtime_before_match() -> (Career, String, u64) {
    let mut c = new_career("c-l08", "cstrike", 1);
    pace::set_up(&mut c, "realtime", &[0, 3], pace::DEFAULT_MINUTE).unwrap();
    pace::schedule(&mut c, 1_700_000_000, &|_| 0);
    let m = c.nights.iter().position(|n| n.kind == "match").unwrap();
    for n in c.nights.iter_mut().take(m) {
        n.state = "done".into();
    }
    let id = c.nights[m].id.clone();
    let at = pace::at(&c.nights[m]).unwrap();
    (c, id, at)
}

/// L-08: Real time: a dry run or a tryout you put on and didn't play is called off when the match
/// night after it opens, so the clock acts on the match night (K-03's fix covers the scrim)
#[test]
fn l08_an_unplayed_dry_run_or_tryout_doesnt_stop_the_clock() {
    for kind in ["dryrun", "tryout"] {
        let (mut c, mid, at) = realtime_before_match();
        let pos = c.nights.iter().position(|n| n.id == mid).unwrap();
        let mut extra = serde_json::Map::new();
        extra.insert("practice".into(), json!("dryrun"));
        c.nights.insert(pos, Night { id: format!("x_{kind}"), kind: kind.into(), state: "next".into(), map: "de_dust2".into(), extra, ..Default::default() });
        assert_eq!(pace::due(&mut c, at - 3 * 3600), None);
        assert!(c.night(&format!("x_{kind}")).is_some(), "hours before: still on");
        assert_eq!(pace::due(&mut c, at + pace::GRACE + 1).as_deref(), Some(format!("noshow:{mid}").as_str()), "{kind}");
        assert!(c.night(&format!("x_{kind}")).is_none(), "called off");
        assert_eq!(c.next_night().unwrap().id, mid);
    }
}

/// L-09: champions are never relegated, even last in a four-clan top tier's table
#[test]
fn l09_champions_stay_up() {
    let mut f = lfile(&[3, 3]);
    f.start = 1;
    let mut c = career_in("c-l09", &f);
    c.league.as_mut().unwrap().level = "quick".into();
    assert_eq!(c.league.as_ref().unwrap().division, "main");
    // every league week lost, the semifinal and the final won
    assert!(play_out(&mut c, &|_, n| Some(if n.kind == "match" && n.id.starts_with('w') { [0, 16] } else { [16, 0] })));
    let s = c.league.as_ref().unwrap();
    let t = league::standings(&s.clans, &s.fixtures);
    assert_eq!(s.ended, "champions");
    assert_eq!(t.last().unwrap().clan, c.clan.id, "last in the table");
    assert_eq!(ladder::next_division(&c), "main", "the top tier: they stay");
}

/// L-10: when some clans are scheduled fewer games (a big odd tier cut short), the table ranks by
/// wins per scheduled game; with the same games for all it's by wins, as before
#[test]
fn l10_a_bye_week_isnt_a_loss() {
    use league::Fixture;
    let fx = |a: &str, b: &str, s: Option<[u32; 2]>| Fixture { week: 1, stage: "league".into(), a: a.into(), b: b.into(), score: s, ..Default::default() };
    let clans: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
    // a: 1 game scheduled, won; b: 3 scheduled, won 2 of 3
    let f = vec![fx("a", "c", Some([13, 5])), fx("b", "c", Some([13, 5])), fx("b", "c", Some([13, 9])), fx("c", "b", Some([13, 2]))];
    let t = league::standings(&clans, &f);
    assert_eq!(t[0].clan, "a", "{t:?}");
    // the same games for everyone: by wins
    let even = vec![fx("a", "b", Some([13, 5])), fx("b", "c", Some([13, 5])), fx("c", "a", Some([13, 2]))];
    let t = league::standings(&clans, &even);
    assert_eq!(t.iter().map(|r| r.won).collect::<Vec<_>>(), vec![1, 1, 1]);
    // the audit's case: a 21-clan tier cut to seven weeks
    let c = career_in("c-l10", &lfile(&[20]));
    let s = c.league.as_ref().unwrap();
    let counts: std::collections::BTreeSet<usize> = s.clans.iter().map(|id| s.fixtures.iter().filter(|f| f.stage == "league" && (f.a == *id || f.b == *id)).count()).collect();
    assert!(counts.len() > 1, "uneven, as the circle method gives an odd tier");
}

/// L-11: the Careers card's record is this season's table, and the career's whole record adds the
/// seasons before
#[test]
fn l11_the_record_is_the_tables() {
    let mut c = new_career("c-l11", "cstrike", 1);
    c.league.as_mut().unwrap().level = "quick".into();
    assert!(play_out(&mut c, &|_, _| None));
    let s = c.league.clone().unwrap();
    let me = league::standings(&s.clans, &s.fixtures).into_iter().find(|r| r.clan == c.clan.id).unwrap();
    let sm = summary(&c);
    assert_eq!((sm["wins"].as_u64(), sm["losses"].as_u64()), (Some(me.won as u64), Some(me.lost as u64)));
    turn_season(&mut c).unwrap();
    let sm = summary(&c);
    assert_eq!((sm["wins"].as_u64(), sm["losses"].as_u64()), (Some(0), Some(0)), "a new season's table");
    assert_eq!((sm["careerWins"].as_u64(), sm["careerLosses"].as_u64(), sm["seasons"].as_u64()), (Some(me.won as u64), Some(me.lost as u64), Some(2)));
}

/// L-12: a career file this app couldn't open (no version, a game it doesn't play) is refused at
/// import, never imported and then lost
#[test]
fn l12_an_unopenable_career_file_is_refused() {
    let dir = std::env::temp_dir().join(format!("ls-l12-{}", std::process::id()));
    let c = new_career("c-l12", "cstrike", 1);
    let file = save::export(&dir, &c);
    let mut no_version = file.clone();
    no_version["career"].as_object_mut().unwrap().remove("version");
    assert!(save::import(&no_version.to_string(), "c-l12b").is_err());
    let mut other_game = file.clone();
    other_game["career"]["game"] = json!("valve");
    assert!(save::import(&other_game.to_string(), "c-l12c").is_err());
    let (ok, _) = save::import(&file.to_string(), "c-l12d").unwrap();
    save::save_to(&dir, &ok).unwrap();
    assert!(save::load_from(&dir).is_some(), "a good one loads");
    let _ = std::fs::remove_dir_all(&dir);
}

/// L-13: names and the hostname are cut to the engine's bytes, on a character boundary
#[test]
fn l13_names_fit_in_bytes() {
    let mut c = new_career("c-l13", "cstrike", 1);
    let me = c.clan.id.clone();
    let id = c.players.iter().find(|p| p.clan == me).unwrap().id.clone();
    c.player_mut(&id).unwrap().name = custom::clean_name("猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫", 24);
    c.clan.name = "Ünïcödé Ünïcödé Ünïcödé Ünïcödé Ünïcödé".into();
    let g = clan::game_name(&c, c.player(&id).unwrap());
    assert!(g.len() <= 31 && g.chars().count() > 3, "{g} {}", g.len());
    assert!(night::safe_name(&"ö".repeat(40)).len() <= 31);
    let n = c.nights.iter().find(|n| n.kind == "match").unwrap().clone();
    let ini = night::match_ini(&c, &n, "x");
    let host = ini.lines().find(|l| l.starts_with("hostname=")).unwrap()["hostname=".len()..].len();
    assert!(host <= 60, "{host}");
    // (Latin names as before)
    assert_eq!(night::safe_name("Vex"), "Vex");
}

/// L-14: deleting a career takes its recordings, never one another career still names
#[test]
fn l14_a_deleted_careers_recordings_go_with_it() {
    let base = std::env::temp_dir().join(format!("ls-l14-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (recs, root) = (base.join("recs"), base.join("careers"));
    std::fs::create_dir_all(&recs).unwrap();
    let mut c = new_career("c-1", "cstrike", 1);
    let (named, stray, shared, theirs) = ("career-c_1_w1_1.csv", "career-c_1_f3_1.csv", "career-c_1_w2_1.csv", "career-c_10_w1_1.csv");
    for f in [named, stray, shared, theirs] {
        std::fs::write(recs.join(f), "t\n").unwrap();
    }
    c.nights[0].state = "done".into();
    c.nights[0].result = Some(Outcome { recording: Some(named.into()), ..Default::default() });
    // another career on this computer names one of them (imported here from this one)
    let mut other = new_career("c-2", "cstrike", 1);
    other.nights[0].state = "done".into();
    other.nights[0].result = Some(Outcome { recording: Some(shared.into()), ..Default::default() });
    save::save_to(&root.join("c-2"), &other).unwrap();
    assert_eq!(recordings::release_career(&c, &recs, &root), 2);
    assert!(!recs.join(named).exists() && !recs.join(stray).exists());
    assert!(recs.join(shared).exists(), "another career names it");
    assert!(recs.join(theirs).exists(), "c-10's, not c-1's");
    let _ = std::fs::remove_dir_all(&base);
}

/// L-16: a stopped fixture is judged by its own run only, never another career's run since
#[test]
fn l16_a_fixture_reads_its_own_run() {
    let theirs = json!({"run": {"careerMatch": "c_2_f4_1", "phase": "failed", "error": "their problem"}});
    let mine = json!({"run": {"careerMatch": "c_1_f3_1", "phase": "failed", "error": "mine"}});
    let before = json!({"run": {"phase": "failed", "error": "from before ids"}});
    assert!(own_run(Some(&theirs), "c_1_f3_1").is_none());
    assert_eq!(own_run(Some(&mine), "c_1_f3_1").unwrap()["run"]["error"], "mine");
    assert!(own_run(Some(&before), "c_1_f3_1").is_some(), "a run from before match ids counts");
    assert!(own_run(None, "c_1_f3_1").is_none());
}
