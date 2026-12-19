//! A season (CAREER-PLAN.md 2.5, Slice 3): eight clans in a league, seven round-robin weeks and a
//! positional week 8 (1st plays 2nd, 3rd 4th...), then the top four's semifinals (1 v 4, 2 v 3) and
//! a final. Standings: wins, then round difference, then rounds won, then head to head.

use serde::{Deserialize, Serialize};

/// One league match: who, which week (1-8, then 9 the semifinals and 10 the final), the map, and
/// its result when played
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Fixture {
    pub week: u32,
    /// "league", "semi" or "final"
    pub stage: String,
    pub a: String,
    pub b: String,
    pub map: String,
    /// [a's rounds, b's rounds] once played
    pub score: Option<[u32; 2]>,
    /// "play", "watch", "skip" (real, on the hidden server) or "quick" (the quick model)
    pub how: String,
    /// tries on the hidden server that failed (three: it waits, with a note)
    pub tries: u32,
    pub note: String,
    /// a real match's round log (who won each round, on which side, the plans): scouting
    pub log: Vec<super::save::Round>,
    /// the rounds played when a real match stopped before the end: it goes on from the last good
    /// round (season.rs), with `from` the rounds the try going on now started from
    pub so_far: Vec<super::save::Round>,
    pub from: u32,
    /// a real match's recording in the recordings folder (career-<match id>_....csv) for Replay,
    /// and whether someone asked to keep it ("Replay later" on the Week page: recordings.rs)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub keep: bool,
}

/// The weeks of the round robin: every clan plays every other once (the circle method: the first
/// stays, the rest turn). `clans` in seeding order; an odd count gets a bye.
pub fn round_robin(clans: &[String]) -> Vec<Vec<(String, String)>> {
    let mut c: Vec<Option<&String>> = clans.iter().map(Some).collect();
    if c.len() % 2 == 1 {
        c.push(None);
    }
    let n = c.len();
    let mut weeks = Vec::new();
    for w in 0..n.saturating_sub(1) {
        let mut games = Vec::new();
        for i in 0..n / 2 {
            if let (Some(a), Some(b)) = (c[i], c[n - 1 - i]) {
                // (home and away alternate week to week)
                games.push(if (w + i) % 2 == 0 { (a.clone(), b.clone()) } else { (b.clone(), a.clone()) });
            }
        }
        weeks.push(games);
        // turn all but the first
        let last = c.pop().unwrap();
        c.insert(1, last);
    }
    weeks
}

/// Home and away made fair over the round robin (`round_robin` alternates by week and slot, which
/// leaves a clan with six home weeks and another with none): week by week, each game's home goes
/// to the clan with fewer home weeks so far, else to the one that was away last week. Every clan
/// ends within one home week of every other; the pairings stay as they were.
pub fn balance_home(weeks: &mut [Vec<(String, String)>]) {
    use std::collections::HashMap;
    let mut home: HashMap<String, u32> = HashMap::new();
    let mut last_home: HashMap<String, bool> = HashMap::new();
    for games in weeks.iter_mut() {
        for g in games.iter_mut() {
            let (ha, hb) = (home.get(&g.0).copied().unwrap_or(0), home.get(&g.1).copied().unwrap_or(0));
            let (la, lb) = (last_home.get(&g.0).copied().unwrap_or(false), last_home.get(&g.1).copied().unwrap_or(false));
            if hb < ha || (ha == hb && la && !lb) {
                std::mem::swap(&mut g.0, &mut g.1);
            }
            *home.entry(g.0.clone()).or_default() += 1;
            last_home.insert(g.0.clone(), true);
            last_home.insert(g.1.clone(), false);
        }
    }
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct Row {
    pub clan: String,
    pub played: u32,
    pub won: u32,
    pub lost: u32,
    pub drawn: u32,
    pub rounds_for: u32,
    pub rounds_against: u32,
}

impl Row {
    pub fn diff(&self) -> i64 {
        self.rounds_for as i64 - self.rounds_against as i64
    }
}

/// The table from the league weeks played (not the playoffs)
pub fn standings(clans: &[String], fixtures: &[Fixture]) -> Vec<Row> {
    let mut rows: Vec<Row> = clans.iter().map(|c| Row { clan: c.clone(), ..Default::default() }).collect();
    let league: Vec<&Fixture> = fixtures.iter().filter(|f| f.stage == "league" && f.score.is_some()).collect();
    for f in &league {
        let [x, y] = f.score.unwrap();
        for (me, mine, theirs) in [(&f.a, x, y), (&f.b, y, x)] {
            if let Some(r) = rows.iter_mut().find(|r| &r.clan == me) {
                r.played += 1;
                r.rounds_for += mine;
                r.rounds_against += theirs;
                match mine.cmp(&theirs) {
                    std::cmp::Ordering::Greater => r.won += 1,
                    std::cmp::Ordering::Less => r.lost += 1,
                    std::cmp::Ordering::Equal => r.drawn += 1,
                }
            }
        }
    }
    let h2h = |a: &str, b: &str| -> i64 {
        league
            .iter()
            .filter_map(|f| {
                let [x, y] = f.score?;
                if f.a == a && f.b == b {
                    Some(x as i64 - y as i64)
                } else if f.a == b && f.b == a {
                    Some(y as i64 - x as i64)
                } else {
                    None
                }
            })
            .sum()
    };
    let order = clans.to_vec();
    // (a big odd custom tier cut to fewer weeks than a full round robin gives some clans one game
    // fewer: there the table ranks by wins per game, so a bye week isn't a loss; L-10.
    // Everywhere else every clan has the same games, and that's the same as by wins.)
    let scheduled = |id: &str| fixtures.iter().filter(|f| f.stage == "league" && (f.a == id || f.b == id)).count() as u64;
    let uneven = clans.iter().map(|c| scheduled(c.as_str())).collect::<std::collections::BTreeSet<_>>().len() > 1;
    // (per game played: at the season's end that's per scheduled game; mid-season a week not in yet
    // counts against nobody)
    let share = |r: &Row| if uneven { r.won as u64 * 1_000_000 / (r.played as u64).max(1) } else { r.won as u64 };
    rows.sort_by(|p, q| {
        share(q)
            .cmp(&share(p))
            .then(q.won.cmp(&p.won))
            .then(q.diff().cmp(&p.diff()))
            .then(q.rounds_for.cmp(&p.rounds_for))
            .then(h2h(&q.clan, &p.clan).cmp(&0))
            .then(order.iter().position(|c| *c == p.clan).cmp(&order.iter().position(|c| *c == q.clan)))
    });
    rows
}

/// Week 8: first plays second, third plays fourth... by the table after week 7
pub fn positional(table: &[Row]) -> Vec<(String, String)> {
    table.chunks(2).filter(|p| p.len() == 2).map(|p| (p[0].clan.clone(), p[1].clan.clone())).collect()
}

/// The semifinals: 1 v 4 and 2 v 3, the higher seed first
pub fn semifinals(table: &[Row]) -> Vec<(String, String)> {
    if table.len() < 4 {
        return vec![];
    }
    vec![(table[0].clan.clone(), table[3].clan.clone()), (table[1].clan.clone(), table[2].clan.clone())]
}

/// Who won a played fixture ("" a draw or not played)
pub fn winner(f: &Fixture) -> String {
    match f.score {
        Some([x, y]) if x > y => f.a.clone(),
        Some([x, y]) if y > x => f.b.clone(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clans() -> Vec<String> {
        ["us", "a", "b", "c", "d", "e", "f", "g"].iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn everyone_plays_everyone_once() {
        let w = round_robin(&clans());
        assert_eq!(w.len(), 7);
        let mut pairs = std::collections::BTreeSet::new();
        for week in &w {
            assert_eq!(week.len(), 4);
            let mut seen = std::collections::BTreeSet::new();
            for (a, b) in week {
                assert!(seen.insert(a.clone()) && seen.insert(b.clone()), "nobody twice in a week");
                let key = if a < b { (a.clone(), b.clone()) } else { (b.clone(), a.clone()) };
                assert!(pairs.insert(key), "a pair only once");
            }
        }
        assert_eq!(pairs.len(), 28);
        // an odd count: a bye a week
        let five: Vec<String> = clans()[..5].to_vec();
        let w = round_robin(&five);
        assert_eq!(w.len(), 5);
        assert!(w.iter().all(|wk| wk.len() == 2));
    }

    #[test]
    fn the_table_the_last_week_and_the_playoffs() {
        let f = |a: &str, b: &str, x: u32, y: u32| Fixture { week: 1, stage: "league".into(), a: a.into(), b: b.into(), score: Some([x, y]), ..Default::default() };
        let cl: Vec<String> = ["us", "a", "b", "c"].iter().map(|s| s.to_string()).collect();
        let fx = vec![f("us", "a", 16, 10), f("b", "c", 16, 14), f("us", "b", 12, 16), f("a", "c", 16, 2), f("us", "c", 16, 0), f("a", "b", 16, 8), Fixture { stage: "league".into(), a: "a".into(), b: "us".into(), ..Default::default() }];
        let t = standings(&cl, &fx);
        assert_eq!(t.iter().map(|r| (r.clan.as_str(), r.won, r.lost)).collect::<Vec<_>>(), [("us", 2, 1), ("a", 2, 1), ("b", 2, 1), ("c", 0, 3)]);
        // us +18, a +16, b -2: round difference
        assert_eq!((t[0].diff(), t[1].diff(), t[2].diff()), (18, 16, -2));
        assert_eq!(positional(&t), [("us".to_string(), "a".to_string()), ("b".to_string(), "c".to_string())]);
        assert_eq!(semifinals(&t), [("us".to_string(), "c".to_string()), ("a".to_string(), "b".to_string())]);
        assert_eq!(winner(&fx[2]), "b");
        assert_eq!(winner(&fx[6]), "");
        // a tie on everything: head to head
        let fx = vec![f("x", "y", 16, 14), f("y", "z", 16, 14), f("z", "x", 16, 14)];
        let t = standings(&["z".into(), "y".into(), "x".into()], &fx);
        assert!(t.iter().all(|r| r.won == 1 && r.diff() == 0 && r.rounds_for == 30));
    }
}
