//! People between nights (CAREER-PLAN.md 2.3, Slice 4): form, morale from results and minutes,
//! growth, and what they change on the night.
//!
//! - **Form**: the last three nights' real rating (kills, deaths, opening duels, clutches per round,
//!   from the result), about +-3% on aim.
//! - **Morale** (-5..5): Locker room choices already move it; a night moves it too (a win +1, a
//!   loss -1, sitting out a match -1 unless asked for, a big night +1). Effect: nerve (tilt and
//!   clutches) and a little aim.
//! - The two together are capped at +-8% (`CAP`), so skill and tactics decide most rounds.
//! - **Growth**: slow, from rounds played, by age, toward a talent ceiling (`ceiling`): a few points
//!   a season for a young player, none from 28, reflexes slip from 33.
//!
//! The night is played with `tonight(p)`: the profile, the [people] line and the quick model all
//! read it, so the page's numbers and the bots' agree.

use super::save::{Career, Line, Outcome, Player, Stats};

/// The most form and morale together can move a stat (a fraction)
pub const CAP: f32 = 0.08;
/// Rounds played for one growth step (about two match nights)
pub const ROUNDS_PER_STEP: u32 = 50;

/// A night's rating for one line, about 1.0 for an even night (0.0-2.5)
pub fn rating(l: &Line) -> f32 {
    if l.rounds == 0 {
        return 1.0;
    }
    let r = l.rounds as f32;
    // (kills and survival per round, opening duels and clutches as extras: an HLTV-1.0-like mix)
    let kpr = l.k as f32 / r;
    let spr = (r - l.d.min(l.rounds) as f32) / r;
    let x = (kpr / 0.68 + 0.7 * spr / 0.32 + 0.1 * (l.ok as f32 - l.od as f32) + 0.15 * l.clutch as f32) / 1.7;
    x.clamp(0.0, 2.5)
}

/// Form: the last three ratings' average, 1.0 with none
pub fn form(p: &Player) -> f32 {
    let f: Vec<f32> = p.extra.get("form").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_f64()).map(|x| x as f32).collect()).unwrap_or_default();
    if f.is_empty() {
        1.0
    } else {
        f.iter().sum::<f32>() / f.len() as f32
    }
}

/// "hot", "steady" or "cold" (the page's word for it)
pub fn form_word(p: &Player) -> &'static str {
    match form(p) {
        f if f >= 1.15 => "hot",
        f if f <= 0.85 => "cold",
        _ => "steady",
    }
}

/// The player as they play tonight: aim and nerve moved by form and morale (capped), the rest as is
pub fn tonight(p: &Player) -> Player {
    let mut q = p.clone();
    q.stats = tonight_stats(p);
    q
}

pub fn tonight_stats(p: &Player) -> Stats {
    let mut s = p.stats.clone();
    // form: +-3% on aim at a rating 0.5 away from even; morale: +-1% aim and +-6% nerve a step at the ends
    let f = ((form(p) - 1.0) * 0.06).clamp(-0.03, 0.03);
    let m = p.morale as f32 / 5.0;
    // (tired or on a borrowed laptop tonight: a small dip on top, rest.rs and gear.rs)
    let (ta, tn) = super::rest::dip(p);
    let (la, ln) = super::gear::dip(p);
    let aim = (f + 0.01 * m).clamp(-CAP, CAP) + ta + la;
    let nerve = (0.06 * m).clamp(-CAP, CAP) + tn + ln;
    let scale = |v: u8, by: f32| ((v as f32) * (1.0 + by)).round().clamp(1.0, 100.0) as u8;
    s.aim = scale(s.aim, aim);
    s.nerve = scale(s.nerve, nerve);
    s
}

/// How far a player can grow: set the first time from their best stat and age (seeded per player),
/// then kept (growing doesn't raise it)
pub fn ceiling(p: &Player) -> u8 {
    if let Some(c) = p.extra.get("ceiling").and_then(|v| v.as_u64()) {
        return c as u8;
    }
    let best = p.stats.aim.max(p.stats.reflexes);
    let room = match p.age {
        0..=17 => 16,
        18..=20 => 12,
        21..=23 => 7,
        24..=27 => 3,
        _ => 0,
    };
    // a seeded talent: up to 6 more for some
    let h = p.id.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    (best as u32 + room + h % 7).min(95) as u8
}

/// After one of your nights: form, morale and growth for everyone in it (both clans), and morale
/// for your own players who sat out. What changed, for the Locker room (id, what, by).
pub fn after_night(c: &mut Career, night_kind: &str, o: &Outcome, asked_to_sit: &[String]) -> Vec<(String, &'static str, i32)> {
    let mut changes = Vec::new();
    let won = o.score[0] > o.score[1];
    let lost = o.score[0] < o.score[1];
    let me = c.clan.id.clone();
    for (t, team) in o.teams.iter().enumerate() {
        for l in team {
            if l.id == "you" && t == 0 {
                // the person's own form (their off-nights from Practice build on it)
                let r = rating(l);
                let mut you = c.extra.get("you").cloned().unwrap_or_else(|| serde_json::json!({}));
                let mut f: Vec<f32> = you["form"].as_array().map(|a| a.iter().filter_map(|x| x.as_f64()).map(|x| x as f32).collect()).unwrap_or_default();
                f.push((r * 100.0).round() / 100.0);
                if f.len() > 3 {
                    f.remove(0);
                }
                you["form"] = serde_json::json!(f);
                c.extra.insert("you".into(), you);
            }
            if l.id.is_empty() || l.id == "you" {
                continue;
            }
            let Some(p) = c.player_mut(&l.id) else { continue };
            let r = rating(l);
            // form: the last three
            let mut f: Vec<f32> = p.extra.get("form").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_f64()).map(|x| x as f32).collect()).unwrap_or_default();
            f.push((r * 100.0).round() / 100.0);
            if f.len() > 3 {
                f.remove(0);
            }
            p.extra.insert("form".into(), serde_json::json!(f));
            // morale: your clan's players, from the result and their own night (a scrim counts half:
            // only a big night moves it)
            if p.clan == me && t == 0 {
                let mut m = 0i8;
                if night_kind == "match" {
                    m += if won { 1 } else if lost { -1 } else { 0 };
                }
                if r >= 1.35 {
                    m += 1;
                } else if r <= 0.6 && night_kind == "match" {
                    m -= 1;
                }
                if m != 0 {
                    p.morale = (p.morale + m).clamp(-5, 5);
                    changes.push((p.id.clone(), "morale", m as i32));
                }
            }
            // growth: rounds toward the next step
            let played = p.extra.get("rounds").and_then(|v| v.as_u64()).unwrap_or(0) as u32 + l.rounds;
            let steps = played / ROUNDS_PER_STEP;
            p.extra.insert("rounds".into(), serde_json::json!(played % ROUNDS_PER_STEP));
            for _ in 0..steps {
                if let Some(what) = grow(p) {
                    changes.push((p.id.clone(), what, 1));
                }
            }
        }
    }
    // sat out a match without asking: -1 every second one (a sixth man expects some nights off,
    // not all of them)
    if night_kind == "match" {
        let played: Vec<String> = o.teams[0].iter().map(|l| l.id.clone()).collect();
        for p in c.players.iter_mut().filter(|p| p.clan == me) {
            if played.contains(&p.id) || asked_to_sit.contains(&p.id) {
                p.extra.remove("satOut");
                continue;
            }
            let n = p.extra.get("satOut").and_then(|v| v.as_u64()).unwrap_or(0) + 1;
            if n >= 2 {
                p.morale = (p.morale - 1).clamp(-5, 5);
                changes.push((p.id.clone(), "satOut", -1));
                p.extra.remove("satOut");
            } else {
                p.extra.insert("satOut".into(), serde_json::json!(n));
            }
        }
    }
    changes
}

/// One growth step: a young player gets better at what their position uses most, until their
/// ceiling; past thirty reflexes slip instead. Which stat moved ("aim", "reflexes"...), if any.
fn grow(p: &mut Player) -> Option<&'static str> {
    if p.age >= 28 {
        if p.stats.reflexes > 30 && p.age >= 33 {
            p.stats.reflexes -= 1;
            return Some("slower");
        }
        return None;
    }
    let cap = ceiling(p);
    p.extra.insert("ceiling".into(), serde_json::json!(cap));
    // what the position uses most
    let order: &[&str] = match p.pos.as_str() {
        "awp" | "entry" => &["aim", "reflexes", "nerve"],
        "support" => &["teamwork", "utility", "aim"],
        "anchor" => &["nerve", "aim", "teamwork"],
        _ => &["aim", "nerve", "reflexes"],
    };
    let at = |s: &Stats, w: &str| match w {
        "aim" => s.aim,
        "reflexes" => s.reflexes,
        "nerve" => s.nerve,
        "teamwork" => s.teamwork,
        _ => s.utility,
    };
    // (the lower of the position's two main stats, then the third once both are at the ceiling)
    let w = order[..2].iter().copied().filter(|w| at(&p.stats, w) < cap).min_by_key(|w| at(&p.stats, w)).or_else(|| order[2..].iter().copied().find(|w| at(&p.stats, w) < cap))?;
    let s = &mut p.stats;
    match w {
        "aim" => s.aim += 1,
        "reflexes" => s.reflexes += 1,
        "nerve" => s.nerve += 1,
        "teamwork" => s.teamwork += 1,
        _ => s.utility += 1,
    }
    Some(match w {
        "aim" => "aim",
        "reflexes" => "reflexes",
        "nerve" => "nerve",
        "teamwork" => "teamwork",
        _ => "utility",
    })
}

/// The share of women among the players the world makes (the Men <-> Women slider), percent
pub const DEFAULT_WOMEN: u8 = 10;

pub fn women_share(c: &Career) -> u8 {
    c.extra.get("women").and_then(|v| v.as_u64()).map(|v| v.min(100) as u8).unwrap_or(DEFAULT_WOMEN)
}

/// "f" or "m" (players from before the slider: "m")
pub fn gender(p: &Player) -> &str {
    match p.extra.get("g").and_then(|v| v.as_str()) {
        Some("f") => "f",
        _ => "m",
    }
}

/// Men to women from now on (Career settings): the share for the players made after this. Everyone
/// already in the career has a gender for good (assign_genders gives one only to those without), so
/// your team and everyone you've met keep who they are
pub fn set_women_share(c: &mut Career, share: u8) {
    assign_genders(c);
    c.extra.insert("women".into(), serde_json::json!(share.min(100)));
}

/// Gives everyone without one a gender: the written people as written (world.rs), everyone else
/// by the career's share, seeded per player (so it never changes once given)
pub fn assign_genders(c: &mut Career) {
    let share = women_share(c) as u32;
    let id = c.seed().to_string();
    for p in c.players.iter_mut().filter(|p| p.extra.get("g").is_none()) {
        let g = match super::world::WRITTEN.iter().find(|(w, _)| *w == p.id) {
            Some((_, g)) => *g,
            None => {
                let mut h: u32 = 2166136261;
                for b in id.bytes().chain(b"/g/".iter().copied()).chain(p.id.bytes()) {
                    h = (h ^ b as u32).wrapping_mul(16777619);
                }
                if (h ^ (h >> 16)) % 100 < share {
                    "f"
                } else {
                    "m"
                }
            }
        };
        p.extra.insert("g".into(), serde_json::json!(g));
    }
}

/// A player's extra flag: his gender ("g") came from a roster or league file (rosters.rs
/// player_from_as), so a new career's slider leaves it as the file's maker set it (R-033)
pub const GENDER_FROM_FILE: &str = "gfile";

/// A new career's genders, once its world and past are made (mod.rs api_new): the pre-made
/// world's people get theirs again by the career's slider; one set in a file keeps it
pub fn genders_for_new(c: &mut Career) {
    for p in c.players.iter_mut().filter(|p| p.extra.get(GENDER_FROM_FILE).and_then(|v| v.as_bool()) != Some(true)) {
        p.extra.remove("g");
    }
    assign_genders(c);
}

/// The clan id of players who left yours (they stay in the save: what they remember stays)
pub const LEFT: &str = "left";

/// Your players who want out (plan 2.3: low morale and cold toward you, or very cold): they go in
/// the off-season unless something changes before then. On Hardcore a losing clan loses its people
/// too: while it's losing, anyone miserable enough (consequences.rs `Hard::quit_morale`) but a
/// friend in co-op wants out whatever they think of you (S-06).
pub fn wants_out(c: &Career) -> Vec<String> {
    let quit = super::consequences::quit_morale(c);
    c.players
        .iter()
        .filter(|p| p.clan == c.clan.id && ((p.morale <= -3 && p.feel <= -2) || p.feel <= -4 || quit.is_some_and(|q| p.morale <= q && !super::coop::is_human(p))))
        .map(|p| p.id.clone())
        .collect()
}

/// The off-season: those who want out leave (a last line in #clan, the name greyed out). The bench
/// fills the starting four. `going` is `wants_out` as the season ended, worked out before the new
/// league's 0-0 table (a Hardcore clan's losing no longer shows there: HC-1); whoever isn't in the
/// clan by now (retired) stays where he is. Returns who left.
pub fn leave(c: &mut Career, going: &[String]) -> Vec<String> {
    let going: Vec<String> = going.iter().filter(|id| c.player(id).is_some_and(|p| p.clan == c.clan.id)).cloned().collect();
    let (season, year) = (c.season.clone(), c.year);
    for id in &going {
        if let Some(p) = c.player_mut(id) {
            p.clan = LEFT.into();
            p.bench = false;
            p.extra.insert("left".into(), serde_json::json!({"season": season, "year": year, "why": "wantedOut"}));
        }
        super::story::say(c, "#clan", id, "irc.leaving", serde_json::json!({}), "");
    }
    super::tryouts::fill_starters(c);
    going
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(id: &str, k: u32, d: u32, rounds: u32) -> Line {
        Line { id: id.into(), name: id.into(), k, d, rounds, bot: 1, ..Default::default() }
    }

    #[test]
    fn rating_form_and_tonight() {
        // an even night is about 1.0; a carry is well above; a bad one below
        let even = rating(&line("a", 17, 17, 25));
        assert!((0.85..1.15).contains(&even), "{even}");
        assert!(rating(&line("a", 30, 10, 25)) > 1.4);
        assert!(rating(&line("a", 6, 22, 25)) < 0.6);
        // hot form and high morale: aim up, at most CAP; nerve up
        let mut p = Player { id: "x".into(), stats: Stats { aim: 70, reflexes: 70, nerve: 60, teamwork: 60, aggression: 50, utility: 50 }, morale: 5, ..Default::default() };
        p.extra.insert("form".into(), serde_json::json!([1.6, 1.5, 1.7]));
        assert_eq!(form_word(&p), "hot");
        let s = tonight_stats(&p);
        assert_eq!((s.aim, s.nerve, s.reflexes), (73, 64, 70));
        // cold and miserable: down, the same caps
        p.extra.insert("form".into(), serde_json::json!([0.4, 0.5, 0.3]));
        p.morale = -5;
        let s = tonight_stats(&p);
        assert_eq!((s.aim, s.nerve), (67, 56));
        assert!(s.aim as f32 >= 70.0 * (1.0 - CAP));
    }

    #[test]
    fn a_night_moves_form_morale_and_growth() {
        let mut c = super::super::new_career("c-people", "cstrike", 1);
        let leek = c.player("leek").unwrap().clone();
        let nap_before = c.player("nap").unwrap().morale;
        // a won match: Leek carried; Nap had a shocker; Ethan sat out (not asked), Squishy asked
        let mut o = Outcome { score: [16, 10], rounds: 26, ..Default::default() };
        o.teams[0] = vec![line("leek", 30, 12, 26), line("nap", 5, 22, 26), line("celery", 18, 17, 26), line("you", 20, 15, 26)];
        o.teams[1] = vec![line("lawnchair", 20, 20, 26)];
        c.player_mut("leek").unwrap().extra.insert("rounds".into(), serde_json::json!(40));
        let ch = after_night(&mut c, "match", &o, &["squishy".to_string()]);
        let p = c.player("leek").unwrap();
        assert_eq!(p.morale, (leek.morale + 2).clamp(-5, 5), "a win and a big night");
        assert!(form(p) > 1.4);
        // 40 + 26 rounds: one growth step for a 19-year-old entry (aim or reflexes, whichever is lower)
        assert_eq!(p.stats.aim as u32 + p.stats.reflexes as u32, leek.stats.aim as u32 + leek.stats.reflexes as u32 + 1);
        assert_eq!(p.extra["rounds"], 16);
        // Nap: the win (+1) and a shocker (-1)
        assert_eq!(c.player("nap").unwrap().morale, nap_before);
        // Ethan sat out (not asked): nothing the first time, -1 the second
        assert!(!ch.iter().any(|(id, _, _)| id == "ethan"));
        let ethan = c.player("ethan").unwrap().morale;
        let ch = after_night(&mut c, "match", &o, &["squishy".to_string()]);
        assert!(ch.iter().any(|(id, w, by)| id == "ethan" && *w == "satOut" && *by == -1));
        assert_eq!(c.player("ethan").unwrap().morale, (ethan - 1).clamp(-5, 5));
        assert!(!ch.iter().any(|(id, w, _)| id == "squishy" && *w == "satOut"));
        // the other clan's players get form too (they're in the league), not morale from us
        assert!(c.player("lawnchair").unwrap().extra.contains_key("form"));
        // form keeps the last three
        for _ in 0..4 {
            after_night(&mut c, "scrim", &o, &[]);
        }
        assert_eq!(c.player("leek").unwrap().extra["form"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn growth_has_a_ceiling_and_age_takes_reflexes() {
        let mut kid = Player { id: "k".into(), pos: "entry".into(), age: 16, stats: Stats { aim: 60, reflexes: 60, nerve: 50, teamwork: 50, aggression: 50, utility: 50 }, ..Default::default() };
        let cap = ceiling(&kid);
        assert!(cap >= 76);
        for _ in 0..200 {
            grow(&mut kid);
        }
        assert!(kid.stats.aim <= cap && kid.stats.reflexes <= cap && kid.stats.aim >= cap - 1);
        let mut old = Player { id: "o".into(), age: 43, stats: Stats { reflexes: 58, ..Default::default() }, ..Default::default() };
        assert_eq!(grow(&mut old), Some("slower"));
        assert_eq!(old.stats.reflexes, 57);
        let mut prime = Player { id: "p".into(), age: 28, ..Default::default() };
        assert_eq!(grow(&mut prime), None);
    }

    #[test]
    fn the_cold_and_unhappy_leave_in_the_off_season() {
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        let me = c.clan.id.clone();
        let mine: Vec<String> = c.players.iter().filter(|p| p.clan == me && !p.bench).map(|p| p.id.clone()).collect();
        assert!(wants_out(&c).is_empty());
        c.player_mut(&mine[0]).unwrap().morale = -3;
        c.player_mut(&mine[0]).unwrap().feel = -2;
        c.player_mut(&mine[1]).unwrap().feel = -4;
        c.player_mut(&mine[2]).unwrap().morale = -5;
        assert_eq!(wants_out(&c), vec![mine[0].clone(), mine[1].clone()], "low morale alone isn't enough");
        let going = wants_out(&c);
        let gone = leave(&mut c, &going);
        assert_eq!(gone.len(), 2);
        assert_eq!(c.player(&mine[0]).unwrap().clan, LEFT);
        assert!(c.messages.iter().any(|m| m.who == mine[1] && m.key == "irc.leaving"));
        // the bench steps in: four start if there are four
        let starters = c.players.iter().filter(|p| p.clan == me && !p.bench).count();
        let all = c.players.iter().filter(|p| p.clan == me).count();
        assert_eq!(starters, all.min(super::super::tryouts::NEED));
    }

    #[test]
    fn the_slider_gives_genders_and_the_written_keep_theirs() {
        for (share, want) in [(0u8, "m"), (100u8, "f")] {
            let mut c = super::super::new_career("c-1", "cstrike", 1);
            c.extra.insert("women".into(), serde_json::json!(share));
            assign_genders(&mut c);
            assert_eq!(gender(c.player("celery").unwrap()), "f", "written as she is");
            assert_eq!(gender(c.player("leek").unwrap()), "m");
            let made: Vec<&str> = c.players.iter().filter(|p| !super::super::world::WRITTEN.iter().any(|(w, _)| *w == p.id)).map(gender).collect();
            assert!(!made.is_empty() && made.iter().all(|g| *g == want), "share {share}");
        }
        // about the share, and never changing once given
        let mut c = super::super::new_career("c-2", "cstrike", 1);
        c.extra.insert("women".into(), serde_json::json!(50));
        assign_genders(&mut c);
        let first: Vec<String> = c.players.iter().map(|p| gender(p).to_string()).collect();
        let women = first.iter().filter(|g| *g == "f").count();
        assert!(women > 5 && women < c.players.len() - 5, "{women} of {}", c.players.len());
        c.extra.insert("women".into(), serde_json::json!(0));
        assign_genders(&mut c);
        assert_eq!(c.players.iter().map(|p| gender(p).to_string()).collect::<Vec<_>>(), first);
        // changed mid-career (Career settings): everyone there keeps who they are; only new players follow it
        set_women_share(&mut c, 100);
        assert_eq!(women_share(&c), 100);
        assert_eq!(c.players.iter().map(|p| gender(p).to_string()).collect::<Vec<_>>(), first);
        let mut fresh = c.players[0].clone();
        fresh.id = "fresh-one".into();
        fresh.extra.remove("g");
        c.players.push(fresh);
        assign_genders(&mut c);
        assert_eq!(gender(c.player("fresh-one").unwrap()), "f");
        set_women_share(&mut c, 250);
        assert_eq!(women_share(&c), 100);
    }
}
