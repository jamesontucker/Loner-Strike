//! A season (CAREER-PLAN.md 2.5 and 3, Slice 3): the CXL's eight clans, seven
//! round-robin weeks and a positional week 8, then the top four's semifinals and a final (short
//! seasons, length.rs: six clans, five weeks and a positional week 6, the same playoffs). Your
//! nights are your fixtures; the week's other matches are played after yours, by the player's
//! Match simulation level (plan part 3):
//! - Quick: none on a server: the quick model for every one (yours you still play, watch or skip)
//! - Light: also quick (your own skipped nights are the only real ones, and those are yours)
//! - Balanced (the default): the matches of your rival and your next opponent really played by
//!   bots on the hidden server, one at a time; the rest from the quick model
//! - Full: every match really played by bots
//! A real one waits in the queue and runs when nothing else does (never while you play: the
//! hidden server stops when the game starts, and goes on from its last round later).
//! The news page is made from the week's real results.

use super::league::{self, Fixture};
use super::save::{Career, Night, Outcome};
use super::{night, quick};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

pub const LEVELS: &[&str] = &["quick", "light", "balanced", "full"];

/// A news item (keys and values: the panel's career namespace, news.*)
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct News {
    pub week: u32,
    pub key: String,
    pub args: Map<String, Value>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Season {
    pub name: String,
    /// the clans, yours first
    pub clans: Vec<String>,
    pub fixtures: Vec<Fixture>,
    /// the Match simulation level (LEVELS)
    pub level: String,
    /// the season's rival (seeded: Rampage Gaming)
    pub rival: String,
    /// rivals made by results: a clan that beat you by three rounds or fewer, or that you beat by
    /// two or fewer (the newest last, two at most)
    pub rivals: Vec<String>,
    /// fixtures waiting to be played by bots on the hidden server (their indexes), first first
    pub queue: Vec<usize>,
    /// the one being played now, and the match id it was started with
    pub running: Option<(usize, String)>,
    pub news: Vec<News>,
    /// how the season ended for you: "champions", "final", "semi", "missed" (empty while it runs)
    pub ended: String,
    /// the ladder (ladder.rs): "open", "main", "premier", "invite" ("" an older save: open)
    pub division: String,
    /// the league's real matches paused by you (the page's Pause): none starts until resumed
    pub paused: bool,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A fixture's night id for your clan ("w3", "semi", "final")
pub fn night_id(f: &Fixture) -> String {
    match f.stage.as_str() {
        "league" => format!("w{}", f.week),
        s => s.to_string(),
    }
}

fn args(v: Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}

/// The season for a new career: the clans, the round-robin weeks, and your nights for them
pub fn start(c: &mut Career, map_for: &dyn Fn(&str) -> String) {
    let others = super::ladder::clans_for(c, "open");
    // (your region's Open: the CXL Open and Rampage Gaming in North America, regions.rs)
    let name = super::ladder::league_name_in(c, "open");
    let rival = super::regions::open_rival(c);
    start_with(c, others, &name, "open", &rival, map_for);
}

/// A season in a division: you and these seven (five in a short season), the round-robin weeks
/// and your nights for them
pub fn start_with(c: &mut Career, others: Vec<String>, name: &str, division: &str, rival: &str, map_for: &dyn Fn(&str) -> String) {
    let mut clans = vec![c.clan.id.clone()];
    clans.extend(others);
    let mut fixtures = Vec::new();
    // (every calendar after a career's first draws its own schedule: seeded by the
    // career and the calendar's number, so a save gives the same season again)
    let draw = Draw::of(c);
    // (a custom league's tier bigger than the season: the round robin's first weeks, every clan
    // the same count; custom.rs)
    let mut rr_weeks = league::round_robin(&draw.order(&clans));
    if let Some(cap) = super::custom::rr_cap(c) {
        rr_weeks.truncate(cap as usize);
    }
    // (fair at home and away: every clan within one home week of every other)
    league::balance_home(&mut rr_weeks);
    let rr = rr_weeks.len() as u32;
    let weeks = rr + 1;
    let pool = super::era::pool_of(c);
    let maps = draw.maps(pool.len(), super::length::short(c));
    for (w, games) in rr_weeks.into_iter().enumerate() {
        let map = map_for(&pool[maps[super::length::map_slot(&c.season, w, weeks) % pool.len()]]);
        for (a, b) in games {
            // (home and away still alternate week to week; a drawn season may turn them all round)
            let (a, b) = if draw.flip { (b, a) } else { (a, b) };
            fixtures.push(Fixture { week: w as u32 + 1, stage: "league".into(), a, b, map: map.clone(), ..Default::default() });
        }
    }
    let level = c.league.as_ref().map(|s| s.level.clone()).filter(|l| !l.is_empty()).unwrap_or_else(|| "balanced".into());
    let mut season = Season { name: name.into(), clans, fixtures, level, rival: rival.into(), division: division.into(), ..Default::default() };
    // (the year's rules: MR12 or MR15, era.rs)
    season.extra.insert("maxrounds".into(), json!(super::era::maxrounds(c.year, &c.season)));
    season.extra.insert("rr".into(), json!(rr));
    c.league = Some(season);
    add_my_nights(c);
    // (the league forum: the admins' schedule thread and the first week's, scene.rs)
    super::scene::season_start(c);
}

/// A season's draw: the order the clans go into the round robin (who meets whom which week),
/// the order of the map pool's weeks, and whether home and away turn round. A career's first
/// calendar keeps the authored season (you first, the pool in order: the first week's guide and
/// the opening weeks are written for it); every later one is shuffled from the career's seed and
/// the calendar's number, so no two seasons play the same weeks on the same maps.
pub struct Draw {
    seed: Option<u64>,
    pub flip: bool,
}

impl Draw {
    pub fn of(c: &Career) -> Draw {
        let cal = super::calendar::calendar(c);
        if cal <= 1 {
            return Draw { seed: None, flip: false };
        }
        let mut h: u64 = 1469598103934665603;
        for b in c.seed().bytes().chain(b"/draw/".iter().copied()).chain(cal.to_le_bytes()) {
            h = (h ^ b as u64).wrapping_mul(1099511628211);
        }
        Draw { seed: Some(h), flip: (h >> 61) & 1 == 1 }
    }

    /// A seeded shuffle (Fisher-Yates on a splitmix64 stream)
    fn shuffle<T>(&self, salt: u64, v: &mut [T]) {
        let Some(seed) = self.seed else { return };
        let mut x = seed ^ salt.wrapping_mul(0x9E3779B97F4A7C15);
        let mut next = || {
            x = x.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            z ^ (z >> 31)
        };
        for i in (1..v.len()).rev() {
            let j = (next() % (i as u64 + 1)) as usize;
            v.swap(i, j);
        }
    }

    /// The clans in round-robin order: yours stays first (your home and away alternate week to
    /// week), the others drawn
    pub fn order(&self, clans: &[String]) -> Vec<String> {
        let mut v = clans.to_vec();
        if v.len() > 2 {
            self.shuffle(1, &mut v[1..]);
        }
        v
    }

    /// The pool slots in the order the season's weeks take them. A normal season plays the whole
    /// pool, drawn; a short one keeps the pool's order, since its seasons already start at
    /// different slots so a year goes through every map (length.rs map_slot)
    pub fn maps(&self, pool: usize, short: bool) -> Vec<usize> {
        let mut v: Vec<usize> = (0..pool.max(1)).collect();
        if !short {
            self.shuffle(2, &mut v);
        }
        v
    }
}

/// Your nights for fixtures that don't have one yet; each league week from the second also gets a
/// scrim night before its match (plan 2.8b: practice on the week's map against a partner who isn't
/// that week's opponent: you can play it, watch it, skip it or turn it down)
pub fn add_my_nights(c: &mut Career) {
    let Some(s) = c.league.clone() else { return };
    let me = c.clan.id.clone();
    for f in s.fixtures.iter().filter(|f| f.a == me || f.b == me) {
        let id = night_id(f);
        if c.night(&id).is_some() {
            continue;
        }
        let vs = if f.a == me { f.b.clone() } else { f.a.clone() };
        if f.stage == "league" && f.week >= 2 {
            let partner = scrim_partner(c, f.week, &vs);
            // (a rest night before the week's scrim: passed with a click or by itself, never a wait)
            if super::events::feature(c, "burnout") && c.night(&format!("r{}", f.week)).is_none() {
                c.nights.push(super::rest::night_for(f.week));
            }
            c.nights.push(Night { id: format!("s{}", f.week), kind: "scrim".into(), vs: partner, map: f.map.clone(), maxrounds: 12, playall: true, state: "next".into(), ..Default::default() });
        }
        c.nights.push(Night { id, kind: "match".into(), vs, map: f.map.clone(), maxrounds: rounds(&s), knife: true, overtime: true, state: "next".into(), ..Default::default() });
    }
}

/// A season's round-robin weeks (a custom league's may be fewer than its clans need; an older
/// save: the whole round robin)
pub fn rr(s: &Season) -> u32 {
    s.extra.get("rr").and_then(|v| v.as_u64()).map(|v| v as u32).unwrap_or_else(|| super::length::round_robin_weeks(s.clans.len()))
}

/// A season's match length: its year's rules (an older save: MR15)
pub fn rounds(s: &Season) -> u32 {
    s.extra.get("maxrounds").and_then(|v| v.as_u64()).map(|v| v as u32).unwrap_or(30)
}

/// A scrim partner for a week: the sparring clan or a league clan, turning week to week, never the
/// week's opponent, lightly shaped by your reputation (rep.rs).
///
/// The turn picks a clan from the pool in a fixed order (week x 3, as before); your reputation
/// then moves that pick one place along the pool sorted by strength (quick::strength of its five):
///
/// | reputation (rep.rs word) | the week's partner              |
/// |--------------------------|---------------------------------|
/// | 0-19 (shady)             | the next weaker clan            |
/// | 20-44 (unknown, a start) | the turn's pick, as it is       |
/// | 45-100 (respected, famous)| the next stronger clan         |
///
/// Only one place, and never past the strongest or the weakest, so it's a lean, not a ladder: the
/// rotation still goes through the pool. Nothing random: the same career (seed, rosters) and
/// reputation always give the same partner. A shift that would give last week's partner again
/// keeps the turn's pick. The season's scrims are drawn with its fixtures (add_my_nights), so the
/// reputation they see is the one you start the season with.
pub fn scrim_partner(c: &Career, week: u32, opponent: &str) -> String {
    // (never another region's best: regions.rs)
    let mut pool: Vec<String> = c.others.iter().filter(|o| !super::regions::abroad(o)).map(|o| o.id.clone()).filter(|o| o != opponent).collect();
    pool.sort();
    if pool.is_empty() {
        return String::new();
    }
    let pick = pool[(week as usize * 3) % pool.len()].clone();
    let lean = scrim_lean(super::rep::word(c));
    if lean == 0 {
        return pick;
    }
    // (weakest first; a tie by id, so the order is fixed)
    let mut by_strength: Vec<(f32, String)> = pool.iter().map(|id| (super::quick::strength(&five(c, id)), id.clone())).collect();
    by_strength.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let at = by_strength.iter().position(|(_, id)| *id == pick).unwrap_or(0) as i64;
    let to = (at + lean).clamp(0, by_strength.len() as i64 - 1) as usize;
    let moved = by_strength[to].1.clone();
    // (not the same partner two weeks running)
    let last = week.checked_sub(1).and_then(|w| c.night(&format!("s{w}"))).map(|n| n.vs.clone());
    if last.as_deref() == Some(moved.as_str()) {
        return pick;
    }
    moved
}

/// How far your reputation moves the week's scrim partner along the pool by strength: -1 shady,
/// 0 unknown, +1 respected or famous (rep.rs words; the table on scrim_partner)
pub fn scrim_lean(word: &str) -> i64 {
    match word {
        "shady" => -1,
        "unknown" => 0,
        _ => 1,
    }
}

/// The players of a clan, in the night's order: its starters, then the bench to make five (your
/// clan has four starters and you: with you not there, the bench stands in, as on a skipped night)
/// A clan with more than five starters (a player joined it: your star let go, someone you kicked)
/// benches its weakest, by the same measure a kick's new clan uses (L-01, L-15: the sixth came to
/// your night, and its fixtures dropped whoever was listed last). `keep` stays a starter.
pub fn bench_extra(c: &mut Career, clan: &str, keep: &str) {
    loop {
        let starters: Vec<&super::save::Player> = c.players.iter().filter(|p| p.clan == clan && !p.bench).collect();
        if starters.len() <= 5 {
            return;
        }
        let Some(weakest) = starters.iter().filter(|p| p.id != keep).min_by_key(|q| (super::people::tonight(q).stats.aim as u32 * 2 + q.stats.reflexes as u32, q.id.clone())).map(|q| q.id.clone()) else { return };
        if let Some(q) = c.player_mut(&weakest) {
            q.bench = true;
        }
    }
}

pub fn five<'a>(c: &'a Career, clan: &str) -> Vec<&'a super::save::Player> {
    // (a banned player sits the season out, in whatever clan he's in: accuse.rs)
    let of = |bench: bool| c.players.iter().filter(move |p| p.clan == clan && p.bench == bench && !super::accuse::banned(p));
    of(false).chain(of(true)).take(5).collect()
}

/// A seed for a fixture's quick match: the same every time for that career and fixture
pub fn seed(c: &Career, i: usize) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for b in c.id.bytes().chain((i as u64).to_le_bytes()) {
        h = (h ^ b as u64).wrapping_mul(1099511628211);
    }
    h
}

/// Whether a fixture is really played by bots at this level (else the quick model)
pub fn real(level: &str, s: &Season, f: &Fixture, next_opponent: Option<&str>) -> bool {
    match level {
        "full" => true,
        "balanced" => rivals(s).iter().any(|r| f.a == *r || f.b == *r) || next_opponent.is_some_and(|o| f.a == o || f.b == o),
        _ => false,
    }
}

/// Your next opponent (the next night not played), if any
pub fn next_opponent(c: &Career) -> Option<String> {
    c.nights.iter().find(|n| n.state != "done" && n.kind == "match").map(|n| n.vs.clone())
}

/// After one of your nights: its score in the calendar, the week's other matches played or queued,
/// and the next stage when a week is done
pub fn after_my_night(c: &mut Career, night: &Night, o: &Outcome) {
    let Some(s) = c.league.as_mut() else { return };
    let me = c.clan.id.clone();
    // (your fixture that week: every one of the week's fixtures has the same night id)
    let Some(i) = s.fixtures.iter().position(|f| night_id(f) == night.id && (f.a == me || f.b == me)) else { return };
    let f = &mut s.fixtures[i];
    f.score = Some(if f.a == me { o.score } else { [o.score[1], o.score[0]] });
    f.how = o.how.clone();
    let week = f.week;
    let stage = f.stage.clone();
    let vs = night.vs.clone();
    let (us, them) = (o.score[0] as i64, o.score[1] as i64);
    // (a close one makes a rival: a forfeit's or a no-show's score was never played out)
    let given = matches!(o.how.as_str(), "forfeit" | "noshow");
    if !given && vs != s.rival && !s.rivals.contains(&vs) && ((them > us && them - us <= 3) || (us > them && us - them <= 2)) {
        s.rivals.push(vs.clone());
        if s.rivals.len() > 2 {
            s.rivals.remove(0);
        }
        let name = c.clan_name(&vs);
        let s = c.league.as_mut().expect("the season");
        s.news.push(News { week, key: if them > us { "news.rivalLoss" } else { "news.rivalWin" }.into(), args: args(json!({"clan": name, "us": us, "them": them})) });
    }
    play_week(c, week, &stage);
}

/// Your rivals: the seeded one and the ones made by results
pub fn rivals(s: &Season) -> Vec<&str> {
    std::iter::once(s.rival.as_str()).chain(s.rivals.iter().map(String::as_str)).collect()
}

/// The week's other matches: the quick ones now, the real ones into the queue
pub fn play_week(c: &mut Career, week: u32, stage: &str) {
    let next = next_opponent(c);
    let Some(s) = c.league.clone() else { return };
    let mut queue = s.queue.clone();
    let mut quick_done = Vec::new();
    // (an odd count's bye: a league week you sit out is played with the week before it, or the
    // first one with the week after it)
    let me = c.clan.id.clone();
    let mine = |w: u32| s.fixtures.iter().any(|f| f.stage == "league" && f.week == w && (f.a == me || f.b == me));
    let upto = if stage == "league" { s.fixtures.iter().filter(|f| f.stage == "league" && f.week > week).map(|f| f.week).filter(|&w| mine(w)).min().map_or(rr(&s), |w| w - 1) } else { week };
    let with = |w: u32| w == week || (stage == "league" && w <= upto.max(week) && !mine(w));
    for (i, f) in s.fixtures.iter().enumerate() {
        if !with(f.week) || f.stage != stage || f.score.is_some() || f.a == c.clan.id || f.b == c.clan.id || queue.contains(&i) || s.running.as_ref().is_some_and(|r| r.0 == i) {
            continue;
        }
        if real(&s.level, &s, f, next.as_deref()) {
            queue.push(i);
        } else {
            let o = quick::play(&five(c, &f.a), &five(c, &f.b), rounds(c.league.as_ref().expect("the season")), true, seed(c, i));
            quick_done.push((i, o.score));
        }
    }
    let s = c.league.as_mut().expect("the season");
    s.queue = queue;
    for (i, score) in quick_done {
        s.fixtures[i].score = Some(score);
        s.fixtures[i].how = "quick".into();
    }
    advance(c);
}

/// A real match of the queue is in: its score
pub fn real_done(c: &mut Career, i: usize, o: &Outcome) {
    // (a regional cup's or the World Cyber Gathering's game: regions.rs)
    if !matches!(super::regions::at(i), super::regions::At::League(_)) {
        super::regions::result_in(c, i, o, "skip");
        return;
    }
    let Some(s) = c.league.as_mut() else { return };
    if let Some(f) = s.fixtures.get_mut(i) {
        f.score = Some(o.score);
        f.how = "skip".into();
        // (a match that went on from a stop: the rounds before it, then this try's)
        let mut log: Vec<super::save::Round> = f.so_far.iter().take(f.from as usize).cloned().collect();
        log.extend(o.log.iter().cloned());
        f.log = log;
        f.so_far.clear();
        f.from = 0;
        // (its recording, for Replay: the try that finished it)
        f.recording = o.recording.clone();
    }
    s.queue.retain(|&q| q != i);
    s.running = None;
    advance(c);
}

/// Tries on the hidden server before a fixture between two other clans is settled by the quick
/// model instead (tick_season): the season never waits on a match that can't be played (R-004)
pub const MAX_TRIES: u32 = 4;

/// A fixture between two other clans settled by the quick model (the league report): its score,
/// out of the queue. The caller calls advance.
pub fn settle_quick(c: &mut Career, i: usize) {
    if !matches!(super::regions::at(i), super::regions::At::League(_)) {
        super::regions::settle(c, i);
        return;
    }
    let Some(f) = c.league.as_ref().and_then(|s| s.fixtures.get(i)).cloned() else { return };
    let o = quick::play(&five(c, &f.a), &five(c, &f.b), c.league.as_ref().map_or(30, rounds), true, seed(c, i));
    let s = c.league.as_mut().expect("the season");
    let fx = &mut s.fixtures[i];
    fx.score = Some(o.score);
    fx.how = "quick".into();
    fx.so_far.clear();
    fx.from = 0;
    s.queue.retain(|&q| q != i);
    if s.running.as_ref().is_some_and(|r| r.0 == i) {
        s.running = None;
    }
}

/// Fixtures between two other clans with no score that nothing will play: out of the queue and
/// not running, in a week the season already reached (a week with a score in it). Before R-004,
/// four failed tries on the hidden server dropped a fixture like that and the season could never
/// end. `failed_only`: just the ones dropped that way (tries).
pub fn orphans(c: &Career, failed_only: bool) -> Vec<usize> {
    let Some(s) = c.league.as_ref() else { return vec![] };
    let me = &c.clan.id;
    // (the world's games that failed their tries too: regions.rs)
    let world = super::regions::stuck(c);
    let Some(reached) = s.fixtures.iter().filter(|f| f.score.is_some()).map(|f| f.week).max() else { return world };
    s.fixtures
        .iter()
        .enumerate()
        .filter(|(i, f)| f.score.is_none() && &f.a != me && &f.b != me && f.week <= reached && !s.queue.contains(i) && s.running.as_ref().is_none_or(|r| r.0 != *i))
        .filter(|(_, f)| !failed_only || f.tries >= MAX_TRIES)
        .map(|(i, _)| i)
        .chain(world)
        .collect()
}

/// A week (or stage) all played: the news, then what comes next (the positional week by the
/// table, the semifinals, the final, the end)
pub fn advance(c: &mut Career) {
    advance_league(c);
    // (the regional cups and the World Cyber Gathering move with the league: regions.rs)
    super::regions::tick(c);
}

fn advance_league(c: &mut Career) {
    loop {
        let Some(s) = c.league.clone() else { return };
        if !s.ended.is_empty() {
            return;
        }
        // the latest stage with fixtures, and whether it's all played
        let Some(last) = s.fixtures.iter().max_by_key(|f| (f.week, f.stage == "final")).cloned() else { return };
        let all_done = s.fixtures.iter().filter(|f| f.week == last.week && f.stage == last.stage).all(|f| f.score.is_some());
        if !all_done {
            news_for_played_weeks(c);
            return;
        }
        news_for_played_weeks(c);
        let s = c.league.clone().expect("the season");
        let table = league::standings(&s.clans, &s.fixtures);
        let me = c.clan.id.clone();
        // (the season's own round robin: seven weeks for eight clans, five for six, length.rs)
        let rr = rr(&s);
        // (the playoffs' maps: dust2 and inferno, or a custom pool's first two: custom.rs)
        let pool = super::era::pool_of(c);
        let custom_pool = super::custom::maps(c);
        let (semi_map, final_map) = match &custom_pool {
            Some(m) => (m[0].clone(), m[1 % m.len()].clone()),
            None => ("de_dust2".to_string(), "de_inferno".to_string()),
        };
        let made: Vec<Fixture> = match (last.stage.as_str(), last.week) {
            ("league", w) if w == rr => {
                // (the week the season's draw left for it: start_with's Draw)
                let maps = Draw::of(c).maps(pool.len(), super::length::short(c));
                let map = super::map_for(&c.game, &pool[maps[super::length::map_slot(&c.season, rr as usize, rr + 1) % pool.len()]]);
                league::positional(&table).into_iter().map(|(a, b)| Fixture { week: rr + 1, stage: "league".into(), a, b, map: map.clone(), ..Default::default() }).collect()
            }
            // (three clans: no semifinals, the top two play the final)
            ("league", w) if w == rr + 1 && table.len() < 4 && table.len() >= 2 => {
                vec![Fixture { week: rr + 2, stage: "final".into(), a: table[0].clan.clone(), b: table[1].clan.clone(), map: super::map_for(&c.game, &final_map), ..Default::default() }]
            }
            ("league", w) if w == rr + 1 => {
                let map = super::map_for(&c.game, &semi_map);
                league::semifinals(&table).into_iter().map(|(a, b)| Fixture { week: rr + 2, stage: "semi".into(), a, b, map: map.clone(), ..Default::default() }).collect()
            }
            ("semi", _) => {
                let winners: Vec<String> = s.fixtures.iter().filter(|f| f.stage == "semi").map(league::winner).filter(|w| !w.is_empty()).collect();
                if winners.len() == 2 {
                    vec![Fixture { week: rr + 3, stage: "final".into(), a: winners[0].clone(), b: winners[1].clone(), map: super::map_for(&c.game, &final_map), ..Default::default() }]
                } else {
                    vec![]
                }
            }
            _ => vec![],
        };
        let sm = c.league.as_mut().expect("the season");
        if made.is_empty() {
            if last.stage == "final" || (last.stage == "semi" && !sm.fixtures.iter().any(|f| f.stage == "final")) {
                let champion = league::winner(&last);
                sm.ended = if champion == me {
                    "champions".into()
                } else if last.a == me || last.b == me {
                    "final".into()
                } else if sm.fixtures.iter().any(|f| f.stage == "semi" && (f.a == me || f.b == me)) {
                    "semi".into()
                } else {
                    "missed".into()
                };
                let name = c.clan_name(&champion);
                let sm = c.league.as_mut().expect("the season");
                sm.news.push(News { week: last.week, key: "news.champions".into(), args: args(json!({"clan": name})) });
            }
            return;
        }
        let week = made[0].week;
        let stage = made[0].stage.clone();
        sm.fixtures.extend(made);
        // (missed the playoffs: you watch them happen)
        add_my_nights(c);
        play_week(c, week, &stage);
        // (play_week calls advance again: the loop ends there)
        return;
    }
}

/// The news for every week that's all played and has none yet, in calendar order (a week can be
/// done before the one before it: a real match of that one may still be waiting)
fn news_for_played_weeks(c: &mut Career) {
    let Some(s) = c.league.clone() else { return };
    let mut weeks: Vec<(u32, String)> = Vec::new();
    for f in &s.fixtures {
        if !weeks.iter().any(|(w, st)| *w == f.week && *st == f.stage) {
            weeks.push((f.week, f.stage.clone()));
        }
    }
    for (w, st) in weeks {
        let done = s.fixtures.iter().filter(|f| f.week == w && f.stage == st).all(|f| f.score.is_some());
        let written = s.news.iter().any(|n| n.week == w && n.key == "news.week");
        if done && !written {
            write_news(c, w, &st);
        }
    }
}

/// The week's news from its results (plan 2.5: "a news page with predictions and comment trolls")
fn write_news(c: &mut Career, week: u32, stage: &str) {
    let Some(s) = c.league.clone() else { return };
    let table = league::standings(&s.clans, &s.fixtures);
    let rank = |clan: &str| table.iter().position(|r| r.clan == clan).unwrap_or(0);
    let mut items = Vec::new();
    let played: Vec<&Fixture> = s.fixtures.iter().filter(|f| f.week == week && f.stage == stage && f.score.is_some()).collect();
    for f in &played {
        let [x, y] = f.score.unwrap();
        let (w, l, ws, ls) = if x >= y { (&f.a, &f.b, x, y) } else { (&f.b, &f.a, y, x) };
        // (a forfeit or a no-show isn't a game won on the server: never a rout or an edge)
        let fin = stage == "final";
        let key = if f.how == "forfeit" {
            if fin { "news.forfeitFinal" } else { "news.forfeit" }
        } else if f.how == "noshow" {
            if fin { "news.noShowFinal" } else { "news.noShow" }
        } else if ws == ls {
            "news.draw"
        } else if ws - ls >= 10 {
            "news.rout"
        } else if ws - ls <= 2 {
            "news.close"
        } else if rank(w) > rank(l) + 2 {
            "news.upset"
        } else {
            "news.win"
        };
        items.push(News { week, key: key.into(), args: args(json!({"w": c.clan_name(w), "l": c.clan_name(l), "ws": ws, "ls": ls, "map": f.map, "quick": f.how == "quick"})) });
    }
    // the table's top, and anyone unbeaten
    if stage == "league" {
        if let Some(top) = table.first() {
            items.push(News { week, key: "news.top".into(), args: args(json!({"clan": c.clan_name(&top.clan), "won": top.won, "lost": top.lost})) });
        }
        for r in table.iter().filter(|r| r.lost == 0 && r.played >= 3) {
            items.push(News { week, key: "news.unbeaten".into(), args: args(json!({"clan": c.clan_name(&r.clan), "played": r.played})) });
        }
    }
    items.push(News { week, key: "news.week".into(), args: args(json!({"week": week, "stage": stage})) });
    c.league.as_mut().expect("the season").news.extend(items);
}

/// The next real match to start, when nothing is running: its index and its night's files
pub fn next_real(c: &Career) -> Option<usize> {
    let s = c.league.as_ref()?;
    if s.running.is_some() || s.paused {
        return None;
    }
    s.queue.first().copied()
}

/// The files for a real league match between two other clans (nobody of yours: both fives are bots)
pub fn fixture_files(c: &Career, i: usize, match_id: &str, personality: u32) -> Option<Vec<(String, String)>> {
    // (a league fixture, or a regional cup's or the World Cyber Gathering's game: regions.rs)
    let f = super::regions::fixture(c, i)?;
    let f = &f;
    let maxrounds = super::regions::rounds_for(c, i);
    let (a, b) = (five(c, &f.a), five(c, &f.b));
    let all: Vec<&super::save::Player> = a.iter().chain(b.iter()).copied().collect();
    let names = |v: &[&super::save::Player]| v.iter().map(|p| super::clan::game_name(c, p)).collect::<Vec<_>>().join(",");
    let resume = fixture_resume(f, maxrounds);
    let mut ini = vec![
        "; Written by Loner-Strike for a league match of a Career season.".to_string(),
        format!("id={match_id}"),
        "kind=match".into(),
        format!("maxrounds={maxrounds}"),
        "playall=0".into(),
        format!("knife={}", resume.is_none() as u8),
        "overtime=1".into(),
        format!("side0={}", resume.map_or("CT", |r| r.3)),
        "human=-1".into(),
        format!("team0={}", night::safe_name(&c.clan_name(&f.a))),
        format!("team1={}", night::safe_name(&c.clan_name(&f.b))),
        format!("bots0={}", names(&a)),
        format!("bots1={}", names(&b)),
    ];
    if let Some((x, y, r, _)) = resume {
        ini.push(format!("resume={x},{y},{r}"));
    }
    let ini = ini.join("\r\n") + "\r\n";
    let data = "addons/amxmodx/data/gamemodes";
    Some(vec![
        (night::PROFILE.to_string(), night::profile_db(c, &all, personality)),
        (format!("{data}/{}", night::PEOPLE_FILE), night::people_ini(c, &all)),
        (format!("{data}/{}", night::MATCH_FILE), ini),
    ])
}

/// Where a stopped league match goes on from (the fixture's a as team 0): the night's crash rule
pub fn fixture_resume(f: &Fixture, maxrounds: u32) -> Option<(u32, u32, u32, &'static str)> {
    if f.so_far.is_empty() {
        return None;
    }
    let n = super::save::Night { maxrounds, overtime: true, so_far: Some(Outcome { log: f.so_far.clone(), ..Default::default() }), ..Default::default() };
    night::resume_point(&n)
}

/// The rounds a stopped league match got to, from the live file (the fixture's a as team 0)
pub fn parse_fixture_so_far(text: &str, match_id: &str) -> Vec<super::save::Round> {
    let Ok(v) = serde_json::from_str::<Value>(text.trim()) else { return vec![] };
    if v["id"].as_str() != Some(match_id) {
        return vec![];
    }
    rounds_of(&v)
}

fn rounds_of(v: &Value) -> Vec<super::save::Round> {
    v["log"]
        .as_array()
        .map(|l| {
            l.iter()
                .take(80)
                .map(|r| super::save::Round {
                    w: r["w"].as_i64().unwrap_or(-1).clamp(-1, 1) as i8,
                    side: r["side"].as_str().unwrap_or("").chars().take(2).collect(),
                    why: r["why"].as_str().unwrap_or("").chars().take(8).collect(),
                    plans: r["plans"].as_array().map(|a| a.iter().take(2).map(|p| p.as_str().unwrap_or("").chars().take(40).collect()).collect()).unwrap_or_default(),
                    ..Default::default()
                })
                .collect()
        })
        .unwrap_or_default()
}

/// A real league match's id: the career, the fixture and how many times it was started
pub fn fixture_match_id(c: &Career, i: usize, tries: u32) -> String {
    format!("{}_f{i}_{tries}", c.id).chars().map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' }).collect()
}

/// A real league match's result from career_result.json: the score (team0 is the fixture's a)
pub fn parse_fixture_score(text: &str, match_id: &str) -> Option<Outcome> {
    let v: Value = serde_json::from_str(text.trim()).ok()?;
    if v["id"].as_str()? != match_id || v["complete"].as_i64() != Some(1) {
        return None;
    }
    // (the round log, for scouting: who won each round, on which side, with which plans)
    let log = rounds_of(&v);
    Some(Outcome { score: [v["score"][0].as_u64()? as u32, v["score"][1].as_u64()? as u32], rounds: v["rounds"].as_u64().unwrap_or(0) as u32, map: v["map"].as_str().unwrap_or("").into(), how: "skip".into(), log, ..Default::default() })
}

#[cfg(test)]
mod tests {
    use super::super::new_career;
    use super::*;

    fn play_mine(c: &mut Career, us: u32, them: u32) {
        let n = c.nights.iter().find(|n| n.state != "done" && n.kind == "match").cloned().unwrap();
        let o = Outcome { score: [us, them], how: "play".into(), ..Default::default() };
        c.night_mut(&n.id).unwrap().state = "done".into();
        after_my_night(c, &n, &o);
    }

    /// Reputation lightly shapes scrim partners: shady leans a place weaker, respected or famous a
    /// place stronger, unknown (a new career) as the turn picks; never the week's opponent; the
    /// same every time
    #[test]
    fn reputation_leans_the_scrim_partner() {
        let mut c = new_career("c-season-lean", "cstrike", 1);
        let strength = |c: &Career, id: &str| quick::strength(&five(c, id));
        let with = |c: &Career, rep: i64| {
            let mut c = c.clone();
            c.extra.insert("rep".into(), json!(rep));
            c
        };
        assert_eq!((scrim_lean("shady"), scrim_lean("unknown"), scrim_lean("respected"), scrim_lean("famous")), (-1, 0, 1, 1));
        // (no scrims drawn yet: last week's partner doesn't come into it here)
        c.nights.retain(|n| !n.id.starts_with('s'));
        let (mut weaker, mut stronger) = (0, 0);
        for week in 2..=8 {
            let opp = "ns";
            let plain = scrim_partner(&with(&c, 30), week, opp);
            let shady = scrim_partner(&with(&c, 10), week, opp);
            let famous = scrim_partner(&with(&c, 80), week, opp);
            assert_eq!(scrim_partner(&with(&c, 30), week, opp), plain, "the same every time");
            assert_eq!(scrim_partner(&with(&c, 50), week, opp), famous, "respected leans as famous does");
            for p in [&plain, &shady, &famous] {
                assert!(!p.is_empty() && p != opp, "week {week}: {p}");
            }
            assert!(strength(&c, &shady) <= strength(&c, &plain), "week {week}: shady {shady} vs {plain}");
            assert!(strength(&c, &famous) >= strength(&c, &plain), "week {week}: famous {famous} vs {plain}");
            weaker += (shady != plain) as u32;
            stronger += (famous != plain) as u32;
        }
        assert!(weaker > 0 && stronger > 0, "it leans some weeks: {weaker} {stronger}");
    }

    /// A forfeit or a no-show in the news: its own words, never "ran over" or a rivalry born of it
    #[test]
    fn a_forfeit_or_no_show_reads_as_one_in_the_news() {
        let mut c = new_career("c-season-ff", "cstrike", 1);
        c.league.as_mut().unwrap().level = "quick".into();
        let me = c.clan.id.clone();
        let given = |c: &mut Career, how: &str, score: [u32; 2]| {
            let n = c.nights.iter().find(|n| n.state != "done" && n.kind == "match").cloned().unwrap();
            c.night_mut(&n.id).unwrap().state = "done".into();
            after_my_night(c, &n, &Outcome { score, how: how.into(), ..Default::default() });
            n
        };
        // week 1 forfeited 11-13 (close: would make a rival), week 2 a no-show 0-13 (would be a rout)
        let n1 = given(&mut c, "forfeit", [11, 13]);
        let n2 = given(&mut c, "noshow", [0, 13]);
        let s = c.league.clone().unwrap();
        let line = |week: u32, vs: &str| s.news.iter().find(|x| x.week == week && x.args.get("l").and_then(|v| v.as_str()) == Some(c.clan_name(&me).as_str()) && x.args.get("w").and_then(|v| v.as_str()) == Some(c.clan_name(vs).as_str())).map(|x| x.key.clone());
        assert_eq!(line(1, &n1.vs).as_deref(), Some("news.forfeit"), "{:?}", s.news);
        assert_eq!(line(2, &n2.vs).as_deref(), Some("news.noShow"), "{:?}", s.news);
        assert!(!s.news.iter().any(|x| x.key == "news.rivalLoss" || x.key == "news.rivalWin"), "no rivalry from a forfeit");
        assert!(!s.rivals.contains(&n1.vs));
        // the other clans' games that week still read as played
        assert!(s.news.iter().any(|x| x.week == 1 && matches!(x.key.as_str(), "news.win" | "news.rout" | "news.close" | "news.upset" | "news.draw")));
    }

    #[test]
    fn a_season_from_start_to_the_end() {
        let mut c = new_career("c-season", "cstrike", 1);
        let s = c.league.clone().unwrap();
        assert_eq!(s.clans.len(), 8);
        assert_eq!(s.fixtures.len(), 28);
        assert_eq!(s.level, "balanced");
        // week 1: Rampage Gaming (the first plays the last in the circle)
        let w1 = c.night("w1").unwrap();
        assert_eq!((w1.vs.as_str(), w1.map.as_str()), ("ns", "de_dust2"));
        assert_eq!(c.nights.iter().filter(|n| n.id.starts_with('w')).count(), 7);
        // a scrim before each league week's match from the second, never against that week's opponent
        let ids: Vec<&str> = c.nights.iter().map(|n| n.id.as_str()).collect();
        // (a rest night before each week's scrim: Standard has burnout on)
        assert_eq!(&ids[..6], ["scrim1", "w1", "r2", "s2", "w2", "r3"]);
        for w in 2..=7 {
            let (s, m) = (c.night(&format!("s{w}")).unwrap(), c.night(&format!("w{w}")).unwrap());
            assert!(s.vs != m.vs && s.playall && s.maxrounds == 12 && s.map == m.map, "week {w}");
        }
        // all quick: the week's others are played at once, and the season moves on by itself
        c.league.as_mut().unwrap().level = "quick".into();
        for _ in 0..7 {
            play_mine(&mut c, 16, 10);
        }
        let s = c.league.clone().unwrap();
        assert!(s.fixtures.iter().filter(|f| f.week <= 7).all(|f| f.score.is_some()));
        assert!(s.fixtures.iter().filter(|f| f.week <= 7 && f.a != "bh" && f.b != "bh").all(|f| f.how == "quick"));
        // the news for every week, in order
        let weeks: Vec<u32> = s.news.iter().filter(|n| n.key == "news.week").map(|n| n.week).collect();
        assert_eq!(weeks, (1..=7).collect::<Vec<_>>());
        // week 8: first against second, made from the table, with a night for you
        assert_eq!(s.fixtures.iter().filter(|f| f.week == 8).count(), 4);
        // (the table after week 7: week 8's others are already played by now)
        let seven: Vec<Fixture> = s.fixtures.iter().filter(|f| f.week <= 7).cloned().collect();
        let table = league::standings(&s.clans, &seven);
        assert_eq!(table[0].clan, "bh", "seven wins");
        let w8 = c.night("w8").unwrap().clone();
        assert_eq!(w8.vs, table[1].clan);
        assert!(s.news.iter().any(|n| n.key == "news.unbeaten" && n.args["clan"] == "Ascension"));
        play_mine(&mut c, 16, 14);
        // a close win makes a rival, with a line in the news
        let s8 = c.league.clone().unwrap();
        if w8.vs != "ns" {
            assert_eq!(s8.rivals, [w8.vs.clone()]);
            assert!(s8.news.iter().any(|n| n.key == "news.rivalWin"));
        }
        // the semifinal: 1 v 4
        let semi = c.night("semi").unwrap().clone();
        let t = league::standings(&s.clans, &c.league.as_ref().unwrap().fixtures);
        assert_eq!(semi.vs, t[3].clan);
        play_mine(&mut c, 16, 3);
        assert!(c.night("final").is_some());
        play_mine(&mut c, 16, 14);
        assert_eq!(c.league.as_ref().unwrap().ended, "champions");
        assert!(c.league.as_ref().unwrap().news.iter().any(|n| n.key == "news.champions"));
        assert!(c.nights.iter().filter(|n| n.state != "done").all(|n| n.kind == "scrim" || n.kind == super::super::rest::KIND), "only the scrims (and their rest nights) never played here");
    }

    /// The quick model's calibration: league matches between clans of known strength gaps, as
    /// the hidden server plays them. `LS_CAREER_OUT=<dir> cargo test career_calibration_files --
    /// --ignored` writes one folder per match (BotProfile_Career.db and data/*.ini, match id
    /// cal_<a>_<b>) and strengths.tsv (a, b, strength a, strength b)
    #[test]
    #[ignore]
    fn career_calibration_files() {
        let out = std::path::PathBuf::from(std::env::var("LS_CAREER_OUT").expect("LS_CAREER_OUT"));
        let c = new_career("cal", "cstrike", 1);
        let pairs = [("ns", "56k"), ("lb", "duh"), ("pr", "nsn"), ("cad", "56k"), ("ns", "lb"), ("bh", "ns"), ("nsn", "duh"), ("pr", "cad")];
        let mut tsv = String::from("a\tb\tsa\tsb\n");
        let mut c2 = c.clone();
        for (a, b) in pairs {
            let s = c2.league.as_mut().unwrap();
            s.fixtures.push(Fixture { week: 99, stage: "cal".into(), a: a.into(), b: b.into(), map: "de_dust2".into(), ..Default::default() });
            let i = s.fixtures.len() - 1;
            let id = format!("cal_{a}_{b}");
            let dir = out.join(&id);
            for (path, text) in fixture_files(&c2, i, &id, 100).unwrap() {
                let rel = path.replace("addons/amxmodx/data/gamemodes/", "data/");
                let f = dir.join(rel);
                std::fs::create_dir_all(f.parent().unwrap()).unwrap();
                std::fs::write(f, text).unwrap();
            }
            // (with LS_SIM_HL, a Half-Life folder with the map: both clans' plans too)
            if let Ok(hl) = std::env::var("LS_SIM_HL") {
                let g = crate::game::Game::new(std::path::Path::new(&hl), "cstrike");
                let plans = super::super::plan_files(&g, &c2, "de_dust2", a, b, "match");
                if !plans.is_empty() {
                    let ini = dir.join("data").join(super::super::night::MATCH_FILE);
                    let text = std::fs::read_to_string(&ini).unwrap() + "plans=1\r\n";
                    std::fs::write(&ini, text).unwrap();
                }
                for (rel, text) in plans {
                    let p = dir.join(rel);
                    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                    std::fs::write(p, text).unwrap();
                }
            }
            tsv += &format!("{a}\t{b}\t{:.1}\t{:.1}\n", quick::strength(&five(&c2, a)), quick::strength(&five(&c2, b)));
        }
        std::fs::write(out.join("strengths.tsv"), tsv).unwrap();
    }

    #[test]
    fn balanced_queues_the_rivals_and_the_next_opponents_matches() {
        let mut c = new_career("c-bal", "cstrike", 1);
        play_mine(&mut c, 9, 16);
        let s = c.league.clone().unwrap();
        // a 9-16 loss isn't close: no new rival
        assert!(s.rivals.is_empty());
        // week 1's three others: the ones with Rampage Gaming (the rival) or week 2's opponent are queued
        let w2 = c.night("w2").unwrap().vs.clone();
        let others: Vec<(usize, &Fixture)> = s.fixtures.iter().enumerate().filter(|(_, f)| f.week == 1 && f.a != "bh" && f.b != "bh").collect();
        for (i, f) in &others {
            let wanted = f.a == "ns" || f.b == "ns" || f.a == w2 || f.b == w2;
            assert_eq!(s.queue.contains(i), wanted, "{f:?}");
            assert_eq!(f.score.is_some(), !wanted);
        }
        // a real one comes in: its score, out of the queue
        let i = s.queue[0];
        real_done(&mut c, i, &Outcome { score: [16, 8], ..Default::default() });
        let s = c.league.clone().unwrap();
        assert_eq!((s.fixtures[i].score, s.fixtures[i].how.as_str()), (Some([16, 8]), "skip"));
        assert!(!s.queue.contains(&i));
        // the files for it: both fives are bots, nobody watches
        let files = fixture_files(&c, s.queue.first().copied().unwrap_or(i), "c_bal_f3_1", 100).unwrap();
        let ini = &files[2].1;
        assert!(ini.contains("human=-1\r\n") && ini.contains("id=c_bal_f3_1\r\n"), "{ini}");
        assert_eq!(fixture_match_id(&c, 3, 1), "c_bal_f3_1");
        assert!(parse_fixture_score(r#"{"id":"c_bal_f3_1","complete":1,"score":[16,11],"rounds":27}"#, "c_bal_f3_1").is_some_and(|o| o.score == [16, 11]));
        assert!(parse_fixture_score(r#"{"id":"c_bal_f3_1","complete":0,"score":[6,1]}"#, "c_bal_f3_1").is_none());
    }

    /// R-004: a league match of the last week the hidden server failed four times used to leave
    /// the queue unscored, and the season could never end. It's settled by the league report.
    #[test]
    fn a_league_match_the_bots_server_cant_play_is_settled() {
        let mut c = new_career("c-stuck", "cstrike", 1);
        c.league.as_mut().unwrap().level = "full".into();
        let rr = rr(c.league.as_ref().unwrap());
        let mut dropped = None;
        for _ in 0..rr {
            play_mine(&mut c, 16, 10);
            while let Some(i) = c.league.as_ref().unwrap().queue.first().copied() {
                // (a regional cup's game in the queue too since regions: played like the league's)
                if !matches!(super::super::regions::at(i), super::super::regions::At::League(_)) {
                    real_done(&mut c, i, &Outcome { score: [16, 12], ..Default::default() });
                    continue;
                }
                let s = c.league.as_mut().unwrap();
                if dropped.is_none() && s.fixtures[i].week == rr {
                    // (as a save from before the fix: four failures dropped it from the queue)
                    s.fixtures[i].tries = MAX_TRIES;
                    s.queue.retain(|&q| q != i);
                    dropped = Some(i);
                    continue;
                }
                real_done(&mut c, i, &Outcome { score: [16, 12], ..Default::default() });
            }
        }
        let i = dropped.expect("a real match in the last league week");
        let last_week = |c: &Career| c.league.as_ref().unwrap().fixtures.iter().map(|f| f.week).max().unwrap();
        assert_eq!(last_week(&c), rr, "stuck: the positional week never comes");
        assert_eq!(orphans(&c, true), vec![i]);
        assert_eq!(orphans(&c, false), vec![i]);
        settle_quick(&mut c, i);
        advance(&mut c);
        let f = &c.league.as_ref().unwrap().fixtures[i];
        assert!(f.score.is_some() && f.how == "quick" && f.tries == MAX_TRIES, "{f:?}");
        assert_eq!(last_week(&c), rr + 1, "the season goes on");
        assert!(orphans(&c, false).is_empty());
        // a fixture still waiting in the queue, or one of yours, is never an orphan
        assert!(orphans(&new_career("c-fresh", "cstrike", 1), false).is_empty());
    }

    #[test]
    fn a_stopped_league_match_goes_on_from_its_last_good_round() {
        let mut c = new_career("c-1", "cstrike", 1);
        let i = c.league.as_ref().unwrap().fixtures.iter().position(|f| f.a != c.clan.id && f.b != c.clan.id).unwrap();
        // seven rounds in (a won 5 on CT), then it stopped
        let live = json!({"id": "m1", "log": (0..7).map(|k| json!({"w": if k < 5 { 0 } else { 1 }, "side": if k < 5 { "CT" } else { "T" }, "why": "elim", "plans": ["Rush B", "3-1-1 A"]})).collect::<Vec<_>>()}).to_string();
        let rounds = parse_fixture_so_far(&live, "m1");
        assert_eq!(rounds.len(), 7);
        assert!(parse_fixture_so_far(&live, "other").is_empty(), "another try's file");
        let f = &mut c.league.as_mut().unwrap().fixtures[i];
        f.so_far = rounds;
        assert_eq!(fixture_resume(f, 30).map(|r| (r.0, r.1, r.2)), Some((5, 2, 7)));
        let files = fixture_files(&c, i, "m2", 100).unwrap();
        let ini = &files.iter().find(|(p, _)| p.ends_with(night::MATCH_FILE)).unwrap().1;
        assert!(ini.contains("resume=5,2,7") && ini.contains("knife=0"), "{ini}");
        // the rest comes in: the log is the rounds before and after
        c.league.as_mut().unwrap().fixtures[i].from = 7;
        let rest = Outcome { score: [16, 9], log: vec![Default::default(); 18], ..Default::default() };
        real_done(&mut c, i, &rest);
        let f = &c.league.as_ref().unwrap().fixtures[i];
        assert_eq!(f.log.len(), 25);
        assert!(f.so_far.is_empty());
        assert_eq!(f.score, Some([16, 9]));
        // paused: nothing starts
        let s = c.league.as_mut().unwrap();
        s.queue = vec![i];
        s.paused = true;
        assert_eq!(next_real(&c), None);
        c.league.as_mut().unwrap().paused = false;
        assert_eq!(next_real(&c), Some(i));
    }
}
