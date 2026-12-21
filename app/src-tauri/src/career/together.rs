//! Growing together (2.0 "smarter bot callers"): each player's calling experience and each pair of
//! teammates' chemistry, what the night file tells the bot brain about them, and the plain words the
//! pages show.
//!
//! - **Calling experience** (player extra `callxp`, 0-100): grows from the rounds a player calls
//!   (your clan's caller on your nights, role.rs; a rival clan's caller, the best of its five by
//!   role::call_score, a season's worth at each season's turn, as its league nights aren't played
//!   here). Closer to 100 it grows slower. A career from before is seeded from age, teamwork and
//!   seasons calling (`seed_xp`).
//! - **Chemistry** (player extra `chem` {other id: 0-100}, stored on both sides): grows from the rounds
//!   two of your players play together on your nights, and for a rival clan a season's worth at
//!   each turn for everyone on its roster. Apart (one left, moved, retired) it fades at each turn
//!   (`APART` a season) and goes once it's tiny. A pair with nothing stored starts from how long the
//!   two have been on the same clan (`clanAt` {clan, seasons}), so a new recruit starts at 0 with
//!   everyone and a rival's new signing does too.
//! - The night file: `callxp=` and the player's average `chem=` with tonight's clanmates go on every
//!   [people] line (night.rs); gm_people hands them to the brain (`ls_bot <i> caller|chem <0-100>`).
//!   The brain keeps every effect modest (a long-time core trades and follows the call a little
//!   better; a much better recruit is still clearly worth it).
//!
//! Rates: a season is about 300 rounds of your own nights, so CHEM_ROUNDS = 700 makes a season
//! together about 35% of the way to 100 (1 - e^(-300/700)), the same as CHEM_SEASON for a rival:
//! about 35 after one season, 58 after two, 73 after three. Calling is slower (XP_ROUNDS = 1500: about
//! 18% of the way a season of calling). The research behind the shape: a player who joins a new
//! team plays worse at first and the team that changed one player has 27% lower odds of winning,
//! narrowing slowly over the following matches (Zhang, Muric & Ferrara, "Individual and Collective
//! Performance Deteriorate in a New Team: A Case Study of CS:GO Tournaments", 2022,
//! https://arxiv.org/abs/2205.09693); in-game leaders and support players stay effective into their
//! thirties (HLTV, "When do Counter-Strike players peak?", 2022,
//! https://www.hltv.org/news/33610/when-do-counter-strike-players-peak).

use super::save::{Career, Outcome, Player};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// player extra: calling experience, 0-100
pub const XP_KEY: &str = "callxp";
/// player extra: chemistry with each other player {id: 0-100}
pub const CHEM_KEY: &str = "chem";
/// player extra: the clan he's on and the seasons he's finished there {clan, seasons}
pub const TENURE_KEY: &str = "clanAt";
/// career extra: the seeding for a career from before has been done (players new after it start at 0)
pub const MARK: &str = "together";

/// Rounds for chemistry to go about 63% of the way to 100 (a season of nights about 35%)
pub const CHEM_ROUNDS: f32 = 700.0;
/// A rival clan's season together, the share of the way to 100 (its nights aren't played here)
pub const CHEM_SEASON: f32 = 0.35;
/// What's kept of chemistry after a season apart
pub const APART: f32 = 0.7;
/// Rounds called for calling experience to go about 63% of the way to 100
pub const XP_ROUNDS: f32 = 1500.0;
/// A rival caller's season of calling, the share of the way to 100
pub const XP_SEASON: f32 = 0.18;

fn real_clan(clan: &str) -> bool {
    !clan.is_empty() && clan != super::people::LEFT && clan != super::tryouts::TRIAL
}

fn hash(s: &str) -> u32 {
    s.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619))
}

/// The seasons the career has finished (your clan's history)
fn seasons_played(c: &Career) -> u32 {
    c.extra.get("history").and_then(|h| h.as_array()).map(|a| a.len() as u32).unwrap_or(0)
}

/// For a career from before (no `clanAt` yet): how long a player has likely been on his clan. Your
/// founders: the seasons the career has played and the one before it (they came as a clan); one who
/// came through tryouts: half that. A rival's: the same, and 0-3 seasons more from before the career.
fn estimate(c: &Career, p: &Player) -> u32 {
    if !real_clan(&p.clan) {
        return 0;
    }
    let h = seasons_played(c);
    if p.clan == c.clan.id {
        if p.extra.contains_key("tryout") {
            h / 2
        } else {
            h + 1
        }
    } else {
        h + 1 + hash(&p.id) % 4
    }
}

/// The seasons a player has finished on his clan (0 for a recruit this season)
pub fn tenure(c: &Career, p: &Player) -> u32 {
    match p.extra.get(TENURE_KEY) {
        Some(t) if t["clan"].as_str() == Some(p.clan.as_str()) => t["seasons"].as_u64().unwrap_or(0) as u32,
        Some(_) => 0,
        None if c.extra.contains_key(MARK) => 0,
        None => estimate(c, p),
    }
}

/// Chemistry after `seasons` together
pub fn chem_after(seasons: u32) -> f32 {
    100.0 * (1.0 - (1.0 - CHEM_SEASON).powi(seasons.min(40) as i32))
}

fn stored_chem(a: &Player, b: &str) -> Option<f32> {
    a.extra.get(CHEM_KEY).and_then(|m| m.get(b)).and_then(|v| v.as_f64()).map(|v| v as f32)
}

/// Chemistry between two players, 0-100: what they've built, else (never stored) from the seasons
/// they've shared a clan; 0 for players on different clans with nothing between them
pub fn chem(c: &Career, a: &Player, b: &Player) -> f32 {
    if let Some(v) = stored_chem(a, &b.id) {
        return v.clamp(0.0, 100.0);
    }
    if a.id != b.id && a.clan == b.clan && real_clan(&a.clan) {
        chem_after(tenure(c, a).min(tenure(c, b)))
    } else {
        0.0
    }
}

fn round1(v: f32) -> f32 {
    (v.clamp(0.0, 100.0) * 10.0).round() / 10.0
}

/// As saved: one decimal, written as that decimal (not an f32's long tail)
fn saved(v: f32) -> Value {
    json!(((v.clamp(0.0, 100.0) as f64) * 10.0).round() / 10.0)
}

fn put_chem(c: &mut Career, a: &str, b: &str, v: f32) {
    for (x, y) in [(a, b), (b, a)] {
        if let Some(p) = c.player_mut(x) {
            let m = p.extra.entry(CHEM_KEY).or_insert_with(|| json!({}));
            if !m.is_object() {
                *m = json!({});
            }
            m[y] = saved(v);
        }
    }
}

/// A player's average chemistry with the others of his clan among `mates` (tonight's lineup); 0
/// with nobody of his clan there
pub fn chem_with(c: &Career, p: &Player, mates: &[&Player]) -> u8 {
    let v: Vec<f32> = mates.iter().filter(|m| m.id != p.id && m.clan == p.clan).map(|m| chem(c, p, m)).collect();
    if v.is_empty() {
        0
    } else {
        (v.iter().sum::<f32>() / v.len() as f32).round().clamp(0.0, 100.0) as u8
    }
}

/// The caller of a clan who isn't yours: the best of its starters by role::call_score
fn rival_caller(c: &Career, clan: &str) -> Option<String> {
    c.players.iter().filter(|p| p.clan == clan && !p.bench).max_by_key(|p| (super::role::call_score(p), std::cmp::Reverse(p.id.clone()))).map(|p| p.id.clone())
}

/// Whether he calls for his clan: your bot caller (role.rs), or a rival's best caller
pub fn calls(c: &Career, p: &Player) -> bool {
    if !real_clan(&p.clan) {
        return false;
    }
    if p.clan == c.clan.id {
        super::role::caller(c) == p.id
    } else {
        rival_caller(c, &p.clan).as_deref() == Some(p.id.as_str())
    }
}

/// A sane start for calling experience in a career from before: some from age (the game sense of
/// years played, more with teamwork), more for one who calls for his clan, by the seasons he's been there
pub fn seed_xp(c: &Career, p: &Player) -> f32 {
    let years = (p.age as f32 - 17.0).clamp(0.0, 14.0);
    let mut xp = years * 2.0 * (0.5 + p.stats.teamwork as f32 / 200.0);
    if calls(c, p) {
        xp += 10.0 + 5.0 * tenure(c, p).min(6) as f32;
    }
    round1(xp.min(90.0))
}

/// A player's calling experience, 0-100
pub fn call_xp(c: &Career, p: &Player) -> f32 {
    p.extra.get(XP_KEY).and_then(|v| v.as_f64()).map(|v| (v as f32).clamp(0.0, 100.0)).unwrap_or_else(|| seed_xp(c, p))
}

/// How much faster a caller learns at his age: the young a little slower, veterans a little faster
/// (in-game leaders average older and stay effective into their thirties: HLTV, above)
fn xp_pace(age: u8) -> f32 {
    match age {
        0..=21 => 0.8,
        22..=27 => 1.0,
        _ => 1.25,
    }
}

/// Calling experience after `rounds` more called
pub fn xp_after(xp: f32, rounds: u32, age: u8) -> f32 {
    round1(xp + (100.0 - xp) * (1.0 - (-(rounds as f32) * xp_pace(age) / XP_ROUNDS).exp()))
}

/// Chemistry after `rounds` more played together
pub fn chem_after_rounds(v: f32, rounds: u32) -> f32 {
    round1(v + (100.0 - v) * (1.0 - (-(rounds as f32) / CHEM_ROUNDS).exp()))
}

/// After one of your nights: your caller's experience from the rounds he called, and the chemistry
/// of every pair of your players who played it, by the rounds they played together
pub fn after_night(c: &mut Career, o: &Outcome) {
    let me = c.clan.id.clone();
    let lines: Vec<(String, u32)> = o.teams[0].iter().filter(|l| !l.id.is_empty() && l.id != "you" && c.player(&l.id).is_some_and(|p| p.clan == me)).map(|l| (l.id.clone(), l.rounds)).collect();
    // the caller: yours if he played; else the best caller of tonight's bots (role::ini_lines)
    let who = super::role::caller(c);
    let caller = if who == "you" {
        None
    } else if lines.iter().any(|(id, _)| *id == who) {
        Some(who)
    } else {
        lines.iter().filter_map(|(id, _)| c.player(id)).filter(|p| !super::coop::is_human(p)).max_by_key(|p| super::role::call_score(p)).map(|p| p.id.clone())
    };
    if let Some(id) = caller {
        let rounds = lines.iter().find(|(x, _)| *x == id).map(|x| x.1).unwrap_or(0);
        if let Some(p) = c.player(&id) {
            let xp = xp_after(call_xp(c, p), rounds, p.age);
            c.player_mut(&id).unwrap().extra.insert(XP_KEY.into(), saved(xp));
        }
    }
    for i in 0..lines.len() {
        for j in i + 1..lines.len() {
            let rounds = lines[i].1.min(lines[j].1);
            let (Some(a), Some(b)) = (c.player(&lines[i].0), c.player(&lines[j].0)) else { continue };
            let v = chem_after_rounds(chem(c, a, b), rounds);
            put_chem(c, &lines[i].0.clone(), &lines[j].0.clone(), v);
        }
    }
}

/// The season turns (mod.rs turn_season, after the ladder): every pair on a clan has what it built
/// kept (a rival's grows by a season), pairs apart fade, a rival's caller gains a season of calling,
/// and everyone's seasons on his clan count one more (a new arrival: his first)
pub fn season_turn(c: &mut Career) {
    let me = c.clan.id.clone();
    let mut clans: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for p in c.players.iter().filter(|p| real_clan(&p.clan)) {
        clans.entry(p.clan.clone()).or_default().push(p.id.clone());
    }
    // a season together
    let mut set: Vec<(String, String, f32)> = Vec::new();
    for (clan, ids) in &clans {
        for i in 0..ids.len() {
            for j in i + 1..ids.len() {
                let (a, b) = (c.player(&ids[i]).unwrap(), c.player(&ids[j]).unwrap());
                let v = chem(c, a, b);
                set.push((ids[i].clone(), ids[j].clone(), if *clan == me { v } else { v + (100.0 - v) * CHEM_SEASON }));
            }
        }
    }
    // apart: fading (a pair that's together again keeps what's left and builds on it)
    let clan_of: BTreeMap<String, String> = c.players.iter().map(|p| (p.id.clone(), p.clan.clone())).collect();
    for p in c.players.iter_mut() {
        let mine = p.clan.clone();
        let Some(m) = p.extra.get_mut(CHEM_KEY).and_then(|m| m.as_object_mut()) else { continue };
        m.retain(|other, v| {
            let together = real_clan(&mine) && clan_of.get(other).is_some_and(|k| *k == mine);
            if together {
                return true;
            }
            let left = v.as_f64().unwrap_or(0.0) as f32 * APART;
            *v = saved(left);
            left >= 3.0
        });
    }
    for (a, b, v) in set {
        put_chem(c, &a, &b, v);
    }
    // a rival's caller: a season of calling (its nights aren't played here)
    for clan in clans.keys().filter(|k| **k != me) {
        if let Some(id) = rival_caller(c, clan) {
            let p = c.player(&id).unwrap();
            let xp = round1(call_xp(c, p) + (100.0 - call_xp(c, p)) * XP_SEASON * xp_pace(p.age));
            c.player_mut(&id).unwrap().extra.insert(XP_KEY.into(), saved(xp));
        }
    }
    // seasons on the clan
    let t: Vec<(String, u32)> = c.players.iter().map(|p| (p.id.clone(), tenure(c, p))).collect();
    for (id, n) in t {
        let p = c.player_mut(&id).unwrap();
        let n = if real_clan(&p.clan) { n + 1 } else { 0 };
        p.extra.insert(TENURE_KEY.into(), json!({"clan": p.clan, "seasons": n}));
    }
    c.extra.insert(MARK.into(), json!(1));
}

/// A career from before (or one just made): everyone gets his seasons on his clan and his calling
/// experience, seeded once; players who appear after that (new talent, a roster file, a tryout
/// candidate) start at 0 on their clan. Whether anything changed
pub fn migrate(c: &mut Career) -> bool {
    let tenures: Vec<(String, u32, f32)> = c.players.iter().filter(|p| p.extra.get(TENURE_KEY).is_none() || p.extra.get(XP_KEY).is_none()).map(|p| (p.id.clone(), tenure(c, p), call_xp(c, p))).collect();
    let changed = !tenures.is_empty() || !c.extra.contains_key(MARK);
    for (id, n, xp) in tenures {
        let p = c.player_mut(&id).unwrap();
        if p.extra.get(TENURE_KEY).is_none() {
            p.extra.insert(TENURE_KEY.into(), json!({"clan": p.clan, "seasons": n}));
        }
        p.extra.entry(XP_KEY).or_insert(saved(xp));
    }
    c.extra.insert(MARK.into(), json!(1));
    changed
}

/// How well a caller reads the game, as the bot brain works it out (ls_bot caller): its read q =
/// 0.5 skill + 0.35 experience + 0.15 teamwork, skill being the bot's Skill on 0-1 as the night's
/// profile gives it before the Rival skill curve (night::profile_skill: aim and reflexes spread
/// around 60) and teamwork the player's own. "sharp" from 0.62, "raw" under 0.42, else "average"
pub fn read_word(skill: u8, xp: f32, teamwork: u8) -> &'static str {
    let q = 0.5 * skill as f32 / 100.0 + 0.35 * xp.clamp(0.0, 100.0) / 100.0 + 0.15 * teamwork as f32 / 100.0;
    if q >= 0.62 {
        "sharp"
    } else if q < 0.42 {
        "raw"
    } else {
        "average"
    }
}

/// How a caller calls, as the brain has it, first that fits: "aggressive" (aggression 65 or more and
/// not a careful playstyle); "creative" (a lurker, ninja, roamer, nader or weirdgun playstyle);
/// "careful" (a careful or camper playstyle); "creative" (a goofy or troll humor leans that way);
/// "careful" (aggression under 50); else "aggressive". The playstyle is the [people] line's style=
/// (a style= trait, else the position's, night::style_for)
pub fn style_word(aggression: u8, style: &str, humor: &str) -> &'static str {
    let careful = matches!(style, "careful" | "camper");
    if aggression >= 65 && !careful {
        "aggressive"
    } else if matches!(style, "lurker" | "ninja" | "roamer" | "nader" | "weirdgun") {
        "creative"
    } else if careful {
        "careful"
    } else if matches!(humor, "goofy" | "troll") {
        "creative"
    } else if aggression < 50 {
        "careful"
    } else {
        "aggressive"
    }
}

fn trait_of<'a>(p: &'a Player, key: &str) -> Option<&'a str> {
    p.traits.split_whitespace().find_map(|t| t.strip_prefix(key).and_then(|r| r.strip_prefix('=')))
}

/// A caller's read for the page: {read, style}, as the brain will play him
pub fn calling(c: &Career, p: &Player) -> Value {
    let skill = super::night::profile_skill(p);
    let style = trait_of(p, "style").unwrap_or(super::night::style_for(&p.pos));
    json!({"read": read_word(skill, call_xp(c, p).round(), p.stats.teamwork), "style": style_word(p.stats.aggression, style, trait_of(p, "humor").unwrap_or(""))})
}

/// For the Team page: each of your players' seasons on the clan and his chemistry with the rest
pub fn view(c: &Career) -> Value {
    let mine: Vec<&Player> = c.players.iter().filter(|p| p.clan == c.clan.id).collect();
    let mut out = serde_json::Map::new();
    for p in &mine {
        out.insert(p.id.clone(), json!({"seasons": tenure(c, p), "chem": chem_with(c, p, &mine)}));
    }
    Value::Object(out)
}

#[cfg(test)]
mod tests {
    use super::super::save::Line;
    use super::*;

    fn career() -> Career {
        super::super::new_career("c-together", "cstrike", 1)
    }

    fn five(c: &Career) -> Vec<String> {
        c.players.iter().filter(|p| p.clan == c.clan.id && !p.bench).map(|p| p.id.clone()).collect()
    }

    fn night(ids: &[String], rounds: u32) -> Outcome {
        let mut o = Outcome { score: [16, 10], rounds, ..Default::default() };
        o.teams[0] = ids.iter().map(|id| Line { id: id.clone(), name: id.clone(), rounds, ..Default::default() }).collect();
        o
    }

    #[test]
    fn chemistry_grows_from_rounds_together() {
        let mut c = career();
        migrate(&mut c);
        let ids = five(&c);
        let (a, b) = (c.player(&ids[0]).unwrap().clone(), c.player(&ids[1]).unwrap().clone());
        let before = chem(&c, &a, &b);
        // a new career's founders: a season together before it (they came as a clan)
        assert!((before - chem_after(1)).abs() < 0.2, "{before}");
        after_night(&mut c, &night(&ids, 26));
        let after = chem(&c, c.player(&ids[0]).unwrap(), c.player(&ids[1]).unwrap());
        assert!(after > before && after < before + 3.0, "{before} -> {after}: a night is a small step");
        // stored on both sides
        assert_eq!(stored_chem(c.player(&ids[1]).unwrap(), &ids[0]), Some(after));
        // a season of nights (about 300 rounds) takes it about a third of the rest of the way
        for _ in 0..11 {
            after_night(&mut c, &night(&ids, 26));
        }
        let season = chem(&c, c.player(&ids[0]).unwrap(), c.player(&ids[1]).unwrap());
        let want = before + (100.0 - before) * 0.35;
        assert!((season - want).abs() < 3.0, "{season} vs {want}");
        // the first one who sat out builds nothing tonight
        let three: Vec<String> = ids[..3].to_vec();
        let d0 = chem(&c, c.player(&ids[0]).unwrap(), c.player(&ids[3]).unwrap());
        after_night(&mut c, &night(&three, 26));
        assert_eq!(chem(&c, c.player(&ids[0]).unwrap(), c.player(&ids[3]).unwrap()), d0);
    }

    #[test]
    fn a_new_recruit_starts_at_zero_with_everyone() {
        let mut c = career();
        migrate(&mut c);
        let ids = five(&c);
        let mut new = c.player(&ids[0]).unwrap().clone();
        new.id = "recruit".into();
        new.extra.clear();
        new.clan = super::super::tryouts::TRIAL.into();
        c.players.push(new);
        // a candidate: on no clan, and signed (any time after the career was seeded): nothing yet
        assert_eq!(chem(&c, c.player("recruit").unwrap(), c.player(&ids[1]).unwrap()), 0.0);
        c.player_mut("recruit").unwrap().clan = c.clan.id.clone();
        for id in &ids {
            assert_eq!(chem(&c, c.player("recruit").unwrap(), c.player(id).unwrap()), 0.0, "{id}");
        }
        assert_eq!(tenure(&c, c.player("recruit").unwrap()), 0);
        let mut lineup: Vec<String> = ids[..4].to_vec();
        lineup.push("recruit".into());
        let all: Vec<&Player> = lineup.iter().map(|id| c.player(id).unwrap()).collect();
        assert_eq!(chem_with(&c, c.player("recruit").unwrap(), &all), 0);
        assert!(chem_with(&c, c.player(&ids[0]).unwrap(), &all) > 0);
        // and he builds it night by night
        after_night(&mut c, &night(&lineup, 26));
        assert!(chem(&c, c.player("recruit").unwrap(), c.player(&ids[0]).unwrap()) > 0.0);
        // the season counts as his first
        season_turn(&mut c);
        assert_eq!(tenure(&c, c.player("recruit").unwrap()), 1);
    }

    #[test]
    fn apart_it_fades_slowly() {
        let mut c = career();
        migrate(&mut c);
        let ids = five(&c);
        for _ in 0..12 {
            after_night(&mut c, &night(&ids, 26));
        }
        let v = chem(&c, c.player(&ids[0]).unwrap(), c.player(&ids[1]).unwrap());
        let rival = c.others[0].id.clone();
        c.player_mut(&ids[1]).unwrap().clan = rival.clone();
        season_turn(&mut c);
        let one = stored_chem(c.player(&ids[0]).unwrap(), &ids[1]).unwrap();
        assert!((one - v * APART).abs() < 0.2, "{v} -> {one}: a season apart keeps most of it");
        assert_eq!(chem(&c, c.player(&ids[0]).unwrap(), c.player(&ids[1]).unwrap()), one);
        // still together: kept
        let kept = chem(&c, c.player(&ids[0]).unwrap(), c.player(&ids[2]).unwrap());
        assert!(kept >= v - 0.5);
        // long apart: gone from the save
        for _ in 0..12 {
            season_turn(&mut c);
        }
        assert_eq!(stored_chem(c.player(&ids[0]).unwrap(), &ids[1]), None);
        // a retired player's fade too
        c.player_mut(&ids[2]).unwrap().clan = super::super::people::LEFT.into();
        season_turn(&mut c);
        let r = stored_chem(c.player(&ids[0]).unwrap(), &ids[2]).unwrap();
        assert!(r < kept);
    }

    #[test]
    fn a_rivals_chemistry_follows_its_roster() {
        let mut c = career();
        migrate(&mut c);
        let rival = c.others[0].id.clone();
        let theirs: Vec<String> = c.players.iter().filter(|p| p.clan == rival).map(|p| p.id.clone()).collect();
        assert!(theirs.len() >= 2);
        let pair = |c: &Career| chem(c, c.player(&theirs[0]).unwrap(), c.player(&theirs[1]).unwrap());
        let start = pair(&c);
        assert!(start >= chem_after(1) - 0.1, "together since before the career: {start}");
        season_turn(&mut c);
        let next = pair(&c);
        assert!((next - (start + (100.0 - start) * CHEM_SEASON)).abs() < 0.2, "a season together: {start} -> {next}");
        // a new signing there (era::new_talent, a transfer): 0 with them, then a season's worth
        let mut new = c.player(&theirs[0]).unwrap().clone();
        new.id = "talent".into();
        new.extra.clear();
        c.players.push(new);
        assert_eq!(chem(&c, c.player("talent").unwrap(), c.player(&theirs[1]).unwrap()), 0.0);
        season_turn(&mut c);
        let first = chem(&c, c.player("talent").unwrap(), c.player(&theirs[1]).unwrap());
        assert!((first - 35.0).abs() < 0.2, "{first}");
        // one who leaves for another clan: fades with them, nothing with his new mates yet
        let other = c.others[1].id.clone();
        c.player_mut(&theirs[1]).unwrap().clan = other.clone();
        let mate = c.players.iter().find(|p| p.clan == other && p.id != theirs[1]).unwrap().id.clone();
        assert_eq!(chem(&c, c.player(&theirs[1]).unwrap(), c.player(&mate).unwrap()), 0.0);
        let before = pair(&c);
        season_turn(&mut c);
        assert!((pair(&c) - before * APART).abs() < 0.2);
        assert!((chem(&c, c.player(&theirs[1]).unwrap(), c.player(&mate).unwrap()) - 35.0).abs() < 0.2);
    }

    #[test]
    fn an_old_save_is_seeded_from_its_seasons() {
        let mut c = career();
        // three seasons played; one of yours came through tryouts
        c.extra.insert("history".into(), json!([{}, {}, {}]));
        let ids = five(&c);
        let late = ids.last().unwrap().clone();
        c.player_mut(&late).unwrap().extra.insert("tryout".into(), json!({"k": 10}));
        let rival = c.others[0].id.clone();
        let r: Vec<String> = c.players.iter().filter(|p| p.clan == rival).map(|p| p.id.clone()).collect();
        assert!(migrate(&mut c));
        assert!(!migrate(&mut c), "once");
        let t = |id: &str| tenure(&c, c.player(id).unwrap());
        assert_eq!(t(&ids[0]), 4, "founders: the career's three seasons and one before");
        assert_eq!(t(&late), 1, "a tryout signing: half of them");
        assert!((4..=7).contains(&t(&r[0])), "a rival: from before the career too");
        let founders = chem(&c, c.player(&ids[0]).unwrap(), c.player(&ids[1]).unwrap());
        assert!((founders - chem_after(4)).abs() < 0.1 && founders > 75.0, "{founders}");
        let with_late = chem(&c, c.player(&ids[0]).unwrap(), c.player(&late).unwrap());
        assert!((with_late - chem_after(1)).abs() < 0.1, "{with_late}");
        // calling experience: everyone has a start; your caller more
        assert!(c.players.iter().all(|p| p.extra.get(XP_KEY).is_some()));
        // (seeded from age and teamwork: an older one more)
        let mut kid = c.player(&ids[0]).unwrap().clone();
        kid.age = 17;
        kid.extra.remove(XP_KEY);
        assert_eq!(seed_xp(&c, &kid), 0.0);
        let mut vet = kid.clone();
        vet.age = 30;
        vet.stats.teamwork = 80;
        assert!(seed_xp(&c, &vet) > 20.0 && seed_xp(&c, &vet) < 40.0, "{}", seed_xp(&c, &vet));
        // players after the seeding: 0 on their clan
        let mut new = c.player(&r[0]).unwrap().clone();
        new.id = "later".into();
        new.extra.clear();
        c.players.push(new);
        assert_eq!(tenure(&c, c.player("later").unwrap()), 0);
        assert!(migrate(&mut c));
        assert_eq!(c.player("later").unwrap().extra[TENURE_KEY]["seasons"], 0);
    }

    #[test]
    fn the_caller_gains_from_the_rounds_he_calls() {
        let mut c = career();
        migrate(&mut c);
        let ids = five(&c);
        super::super::role::set(&mut c, None, None, Some(ids[2].as_str())).unwrap();
        let caller = |c: &Career| call_xp(c, c.player(&ids[2]).unwrap());
        let other = |c: &Career| call_xp(c, c.player(&ids[0]).unwrap());
        let (x0, o0) = (caller(&c), other(&c));
        after_night(&mut c, &night(&ids, 26));
        assert!(caller(&c) > x0 && caller(&c) < x0 + 2.0, "{x0} -> {}", caller(&c));
        assert_eq!(other(&c), o0, "only the caller");
        // a season and more of calling: closer to 100 it slows
        let mut last = caller(&c);
        let mut gains = Vec::new();
        for _ in 0..60 {
            after_night(&mut c, &night(&ids, 26));
            gains.push(caller(&c) - last);
            last = caller(&c);
        }
        assert!(gains[0] > gains[59] && last < 100.0);
        // you call: nobody's experience moves
        super::super::role::set(&mut c, None, None, Some("you")).unwrap();
        let x = caller(&c);
        after_night(&mut c, &night(&ids, 26));
        assert_eq!(caller(&c), x);
        // a veteran learns it a little faster than a kid
        assert!(xp_after(20.0, 300, 30) > xp_after(20.0, 300, 24) && xp_after(20.0, 300, 24) > xp_after(20.0, 300, 19));
        // a rival's caller: a season of calling at the turn
        let rival = c.others[0].id.clone();
        let rc = rival_caller(&c, &rival).unwrap();
        let before = call_xp(&c, c.player(&rc).unwrap());
        season_turn(&mut c);
        assert!(call_xp(&c, c.player(&rc).unwrap()) > before);
    }

    #[test]
    fn the_read_and_the_style_match_the_brain() {
        // q = 0.5 skill + 0.35 xp + 0.15 teamwork: sharp from 0.62, raw under 0.42
        assert_eq!(read_word(80, 60.0, 70), "sharp"); // 0.4 + 0.21 + 0.105 = 0.715
        assert_eq!(read_word(60, 20.0, 60), "average"); // 0.3 + 0.07 + 0.09 = 0.46
        assert_eq!(read_word(50, 0.0, 50), "raw"); // 0.25 + 0 + 0.075 = 0.325
        assert_eq!(read_word(70, 40.0, 50), "average"); // 0.35 + 0.14 + 0.075 = 0.565
        assert_eq!(read_word(70, 80.0, 60), "sharp"); // experience makes the difference: 0.35 + 0.28 + 0.09 = 0.72
        assert_eq!(style_word(80, "rusher", ""), "aggressive");
        assert_eq!(style_word(80, "careful", ""), "careful");
        assert_eq!(style_word(40, "lurker", ""), "creative");
        assert_eq!(style_word(55, "awper", "goofy"), "creative");
        assert_eq!(style_word(55, "awper", "dry"), "aggressive");
        assert_eq!(style_word(45, "awper", ""), "careful");
        assert_eq!(style_word(60, "camper", "troll"), "careful", "the playstyle over the humor");
        assert_eq!(style_word(45, "awper", "troll"), "creative");
        // the page's words come from the same fn the night file's numbers do
        let c = career();
        let p = c.player(&five(&c)[0]).unwrap();
        let v = calling(&c, p);
        assert!(["sharp", "average", "raw"].contains(&v["read"].as_str().unwrap()));
        assert!(["aggressive", "careful", "creative"].contains(&v["style"].as_str().unwrap()));
    }
}
