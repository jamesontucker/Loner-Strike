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
//!   a season for a young player; from 28 a slow gain in game sense (nerve, utility, teamwork) while
//!   reflexes start slipping from 30 (`vet_rates`, from real CS and esports data).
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
                for what in grow(p) {
                    changes.push((p.id.clone(), what, 1));
                }
            }
        }
    }
    // calling experience and chemistry from tonight's rounds (together.rs)
    super::together::after_night(c, o);
    // the bench: one rule (bench_after_match)
    if night_kind == "match" {
        bench_after_match(c, o, asked_to_sit, &mut changes);
    }
    changes
}

/// Matches in a row on the bench that cost a player 1 morale, each time his run reaches a multiple
/// of it (a sixth man expects some nights off, not all of them)
pub const BENCH_EVERY: u64 = 2;
/// From this long a run, his line in #clan is the louder one
pub const BENCH_LOUD: u64 = 4;

/// The bench's one rule (review item 10: before, this one, -1 every second match sat out, and
/// more.rs's, -1 every third league match, both hit the same player). A player of yours who sits
/// out a match (league, cup or LAN) without asking adds one to his run (player extra "benchRun",
/// which the Locker room deck reads too); every second match of the run costs him 1 morale, said in
/// #clan (change "satOut", "benchRestless" from four on). Playing ends the run, and so does sitting
/// out excused: asked to sit, away for real life, banned, or a co-op friend's player.
fn bench_after_match(c: &mut Career, o: &Outcome, asked: &[String], changes: &mut Vec<(String, &'static str, i32)>) {
    let me = c.clan.id.clone();
    let played: Vec<String> = o.teams[0].iter().map(|l| l.id.clone()).collect();
    let excused: Vec<String> = c
        .players
        .iter()
        .filter(|p| p.clan == me)
        .filter(|p| asked.contains(&p.id) || p.extra.contains_key("askedToSit") || super::life::away(c, p, "match") || super::accuse::banned(p) || super::coop::is_human(p))
        .map(|p| p.id.clone())
        .collect();
    for p in c.players.iter_mut().filter(|p| p.clan == me) {
        // (an older save's count from before is a number; a ringer's "satOut" is who he stood in
        // for and stays: friends.rs)
        if p.extra.get("satOut").is_some_and(|v| v.is_u64()) {
            p.extra.remove("satOut");
        }
        if played.contains(&p.id) || excused.contains(&p.id) {
            p.extra.remove("benchRun");
            continue;
        }
        let run = p.extra.get("benchRun").and_then(|v| v.as_u64()).unwrap_or(0) + 1;
        p.extra.insert("benchRun".into(), serde_json::json!(run));
        if run % BENCH_EVERY == 0 {
            p.morale = (p.morale - 1).clamp(-5, 5);
            changes.push((p.id.clone(), if run >= BENCH_LOUD { "benchRestless" } else { "satOut" }, -1));
        }
    }
}

/// Growth steps a year for a player who plays every night (a season of nights is about 300 rounds,
/// `ROUNDS_PER_STEP` a step, four seasons a year)
pub const STEPS_PER_YEAR: f32 = 24.0;

/// A veteran's year, in stat points: (game sense gained, reflexes lost) at `age`.
///
/// The curve, from real data:
/// - Mechanics peak young and fade from the mid twenties: HLTV's top-20 players averaged the most kills
///   a round at 20 (0.74 against top-20 teams) and the fewest at 29 (0.65), a "gradual but steady"
///   decline, about 1.3% a year; nobody made the top 20 after 29 (NER0cs, "When do Counter-Strike
///   players peak?", HLTV.org, 2022-04-16, https://www.hltv.org/news/33610/when-do-counter-strike-players-peak).
///   In 3,305 StarCraft 2 players aged 16-44, in-game response times start slowing at 24, about 150 ms
///   slower at 39 than at 24 (some 10 ms a year), and skill doesn't stop it (Thompson, Blair & Henrey,
///   "Over the Hill at 24: Persistent Age-Related Cognitive-Motor Decline in Reaction Times in an
///   Ecologically Valid Video Game Task Begins in Early Adulthood", PLOS ONE 9(4) e94215, 2014,
///   https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0094215). On a reflexes stat
///   around 75 that's about a point a year; the young still grow toward their ceiling until 28 here
///   (practice outweighs it), so the slip shows from 30: 1 a year at 30-32, then steeper, 2 at 33-35
///   and 3 from 36 (a game choice so the thirties end careers the way era.rs retires them; the
///   sources give a straight slope).
/// - Game sense keeps coming: in-game leaders and support players average older and stay effective
///   into their thirties (HLTV, above), and the older StarCraft players made up for slower hands with
///   the interface and simpler strategies (Thompson et al., above). So from 28: 1.5 points a year in
///   nerve, utility or teamwork (the lowest of them), 1 a year from 32, up to `VET_TOP`.
pub fn vet_rates(age: u8) -> (f32, f32) {
    let gain = match age {
        0..=27 => 0.0,
        28..=31 => 1.5,
        _ => 1.0,
    };
    let slip = match age {
        0..=29 => 0.0,
        30..=32 => 1.0,
        33..=35 => 2.0,
        _ => 3.0,
    };
    (gain, slip)
}

/// The most a veteran's game sense grows to
pub const VET_TOP: u8 = 90;

/// One growth step: a young player gets better at what their position uses most, until their
/// ceiling; from 28 a veteran gains game sense slowly and from 30 his reflexes slip (`vet_rates`,
/// in parts of a point kept in the player's extra "vet" {g, r}, 48 parts a point; a caller's calling experience grows
/// a little faster with age too, together.rs). Which stats moved ("aim", "slower"...)
fn grow(p: &mut Player) -> Vec<&'static str> {
    if p.age >= 28 {
        let mut out = Vec::new();
        let (gain, slip) = vet_rates(p.age);
        // (parts of a point counted whole: a point is 2 x STEPS_PER_YEAR parts, and a year's rate in
        // points adds 2 x rate parts a step, so a year of steps adds exactly the rate)
        let whole = (2.0 * STEPS_PER_YEAR) as u64;
        let part = |key: &str| p.extra.get("vet").and_then(|v| v[key].as_u64()).unwrap_or(0);
        let mut g = part("g") + (2.0 * gain).round() as u64;
        let mut r = part("r") + (2.0 * slip).round() as u64;
        if g >= whole {
            g -= whole;
            let s = &mut p.stats;
            let pick = [("nerve", s.nerve), ("utility", s.utility), ("teamwork", s.teamwork)].into_iter().filter(|(_, v)| *v < VET_TOP).min_by_key(|(_, v)| *v).map(|(w, _)| w);
            match pick {
                Some("nerve") => s.nerve += 1,
                Some("utility") => s.utility += 1,
                Some(_) => s.teamwork += 1,
                None => {}
            }
            out.extend(pick);
        }
        if r >= whole {
            r -= whole;
            if p.stats.reflexes > 30 {
                p.stats.reflexes -= 1;
                out.push("slower");
            }
        }
        p.extra.insert("vet".into(), serde_json::json!({"g": g, "r": r}));
        return out;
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
    let Some(w) = order[..2].iter().copied().filter(|w| at(&p.stats, w) < cap).min_by_key(|w| at(&p.stats, w)).or_else(|| order[2..].iter().copied().find(|w| at(&p.stats, w) < cap)) else { return vec![] };
    let s = &mut p.stats;
    match w {
        "aim" => s.aim += 1,
        "reflexes" => s.reflexes += 1,
        "nerve" => s.nerve += 1,
        "teamwork" => s.teamwork += 1,
        _ => s.utility += 1,
    }
    vec![match w {
        "aim" => "aim",
        "reflexes" => "reflexes",
        "nerve" => "nerve",
        "teamwork" => "teamwork",
        _ => "utility",
    }]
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

    /// Review item 10: the bench's one rule. Six matches in a row sat out without asking cost 3
    /// morale (every second one), not the 5 the two stacked rules took; the run is kept for the
    /// deck; excused sitting ends it; a ringer's note of who he stood in for stays
    #[test]
    fn the_bench_has_one_rule() {
        let mut c = super::super::new_career("c-bench", "cstrike", 1);
        let mut o = Outcome { score: [16, 10], rounds: 26, ..Default::default() };
        o.teams[0] = vec![line("leek", 18, 17, 26), line("nap", 18, 17, 26), line("celery", 18, 17, 26), line("squishy", 18, 17, 26), line("you", 20, 15, 26)];
        c.player_mut("ethan").unwrap().morale = 0;
        c.player_mut("leek").unwrap().extra.insert("satOut".into(), serde_json::json!("ethan"));
        let mut said = vec![];
        for _ in 0..6 {
            let ch = after_night(&mut c, "match", &o, &[]);
            said.extend(ch.into_iter().filter(|(id, _, _)| id == "ethan").map(|(_, w, by)| (w, by)));
        }
        assert_eq!(c.player("ethan").unwrap().morale, -3);
        assert_eq!(said, vec![("satOut", -1), ("benchRestless", -1), ("benchRestless", -1)]);
        assert_eq!(c.player("ethan").unwrap().extra["benchRun"], 6);
        // a scrim doesn't count
        after_night(&mut c, "scrim", &o, &[]);
        assert_eq!(c.player("ethan").unwrap().extra["benchRun"], 6);
        // asked to sit: the run ends, no cost
        let ch = after_night(&mut c, "match", &o, &["ethan".to_string()]);
        assert!(!ch.iter().any(|(id, _, _)| id == "ethan") && c.player("ethan").unwrap().extra.get("benchRun").is_none());
        // banned: excused too
        let ban = serde_json::json!({"season": c.season, "year": c.year});
        c.player_mut("ethan").unwrap().extra.insert("banned".into(), ban);
        after_night(&mut c, "match", &o, &[]);
        after_night(&mut c, "match", &o, &[]);
        assert_eq!(c.player("ethan").unwrap().morale, -3);
        // an older save's numeric count goes; the ringer's note stays
        assert_eq!(c.player("leek").unwrap().extra["satOut"], "ethan");
        c.player_mut("ethan").unwrap().extra.remove("banned");
        c.player_mut("ethan").unwrap().extra.insert("satOut".into(), serde_json::json!(1));
        after_night(&mut c, "match", &o, &[]);
        assert!(c.player("ethan").unwrap().extra.get("satOut").is_none());
        assert_eq!(c.player("ethan").unwrap().extra["benchRun"], 1);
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
        // a won match: Vex carried; Sable had a shocker; Ethan sat out (not asked), Jace asked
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
        // Sable: the win (+1) and a shocker (-1)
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
        // (3 a year at 43: a point every eight steps)
        let slips = (0..8).flat_map(|_| grow(&mut old)).filter(|w| *w == "slower").count();
        assert_eq!((slips, old.stats.reflexes), (1, 57));
        let mut prime = Player { id: "p".into(), age: 28, ..Default::default() };
        assert!(grow(&mut prime).is_empty(), "a part of a point at a time");
    }

    fn year(p: &mut Player) -> Vec<&'static str> {
        (0..STEPS_PER_YEAR as usize).flat_map(|_| grow(p)).collect()
    }

    #[test]
    fn veterans_gain_game_sense_slowly_and_lose_reflexes_slowly() {
        let stats = Stats { aim: 70, reflexes: 70, nerve: 60, teamwork: 55, aggression: 50, utility: 58 };
        // a 30-year-old's year: a point or two of game sense (the lowest first), a point of reflexes
        let mut vet = Player { id: "v".into(), pos: "support".into(), age: 30, stats: stats.clone(), ..Default::default() };
        let moved = year(&mut vet);
        let sense = vet.stats.nerve as i32 + vet.stats.teamwork as i32 + vet.stats.utility as i32 - (60 + 55 + 58);
        assert!((1..=2).contains(&sense), "{moved:?}");
        assert_eq!(vet.stats.teamwork, 56, "teamwork was the lowest");
        assert_eq!(vet.stats.reflexes, 69);
        assert_eq!(vet.stats.aim, 70, "aim holds");
        // a 22-year-old still grows fastest mechanically: many points in a year (to his ceiling), no slip
        let mut kid = Player { id: "k".into(), pos: "entry".into(), age: 22, stats: stats.clone(), ..Default::default() };
        let cap = ceiling(&kid);
        year(&mut kid);
        let mech = kid.stats.aim as i32 + kid.stats.reflexes as i32 - 140;
        assert!(mech >= 5 && kid.stats.aim <= cap && kid.stats.reflexes <= cap, "{mech} to {cap}");
        assert!(mech > sense && kid.stats.reflexes > vet.stats.reflexes);
        // older: the slip steepens (31 < 34 < 37), game sense slows after 31
        let lost = |age: u8| {
            let mut p = Player { id: "x".into(), age, stats: stats.clone(), ..Default::default() };
            for _ in 0..3 {
                year(&mut p);
            }
            70 - p.stats.reflexes as i32
        };
        assert_eq!((lost(28), lost(31), lost(34), lost(37)), (0, 3, 6, 9));
        assert!(vet_rates(29).0 > vet_rates(33).0);
        // game sense stops at VET_TOP
        let mut top = Player { id: "t".into(), age: 29, stats: Stats { nerve: VET_TOP, teamwork: VET_TOP, utility: VET_TOP, reflexes: 70, ..Default::default() }, ..Default::default() };
        for _ in 0..5 {
            year(&mut top);
        }
        assert_eq!((top.stats.nerve, top.stats.teamwork, top.stats.utility), (VET_TOP, VET_TOP, VET_TOP));
        // never under 30 reflexes
        let mut done = Player { id: "d".into(), age: 40, stats: Stats { reflexes: 31, ..Default::default() }, ..Default::default() };
        for _ in 0..3 {
            year(&mut done);
        }
        assert_eq!(done.stats.reflexes, 30);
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
