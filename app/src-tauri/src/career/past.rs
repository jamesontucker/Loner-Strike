//! The world's past (length.rs, the user's decision 2026-12-10): a career that starts after
//! spring 2003 finds the Dial Tone League already going, and the league's history goes on with it.
//!
//! - **The seasons before**: the league began in spring 2003. Each season before the career's
//!   start is played out by the quick model between the league's clans as they were (a round robin,
//!   then the top four's semifinals and a final), so every clan has real past results: its
//!   titles, finals and places. Seeded by the world code: the same world has the same past.
//! - **The years before**: the people were written for 2004. A 2003 start makes everyone a year
//!   younger; a later one ages them a year at each turn of the year, veterans retiring the way
//!   they do in the career (era.rs: from 30, more likely with age) and their clans signing new
//!   talent. Your own clan's people age but don't retire (they're your starting five).
//! - **Rivalries**: two clans that met in two finals or more are a known rivalry (the news says
//!   so); a clan you took over remembers who knocked it out (rivalry.rs heat, "from the seasons
//!   before").
//! - **The news remembers**: last season's final, a dynasty, a veteran who retired, and the
//!   year's rules and maps, as the first news of your first week, and a line on fragwire.
//! - **After the start**: each season's champion of your division goes into the same history
//!   (`record`), for the League page and the clan sites.
//!
//! State: career extra "past" {seasons: [{season, year, division, champion, runnerUp, final:
//! [a's rounds, b's], table: [[clan, won, lost]], before: true while it's from before the start}]}.

use super::save::Career;
use super::league;
use serde_json::{json, Value};

/// The league's first season
pub const FOUNDED: u32 = 2003;
/// Seasons kept in the history (oldest dropped first)
const KEEP: usize = 40;

fn roll(c: &Career, key: &str) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for b in c.seed().bytes().chain(b"/past/".iter().copied()).chain(key.bytes()) {
        h = (h ^ b as u64).wrapping_mul(1099511628211);
    }
    h ^ (h >> 29)
}

fn seasons_mut(c: &mut Career) -> &mut Vec<Value> {
    let v = c.extra.entry("past").or_insert_with(|| json!({}));
    if !v.is_object() {
        *v = json!({});
    }
    let s = v.as_object_mut().expect("an object").entry("seasons").or_insert_with(|| json!([]));
    if !s.is_array() {
        *s = json!([]);
    }
    s.as_array_mut().expect("an array")
}

/// The league's seasons so far (oldest first)
pub fn seasons(c: &Career) -> Vec<Value> {
    c.extra.get("past").and_then(|p| p.get("seasons")).and_then(|s| s.as_array()).cloned().unwrap_or_default()
}

/// A clan's titles and finals in the history
pub fn record_of(c: &Career, clan: &str) -> (usize, usize) {
    let all = seasons(c);
    let titles = all.iter().filter(|s| s["champion"] == json!(clan)).count();
    let finals = all.iter().filter(|s| s["champion"] == json!(clan) || s["runnerUp"] == json!(clan)).count();
    (titles, finals)
}

/// One past season of the league, played out by the quick model between `clans`
fn play_season(c: &Career, clans: &[String], season: &str, year: u32) -> Value {
    let rounds = super::era::maxrounds(year, season);
    let mut fixtures: Vec<league::Fixture> = Vec::new();
    let five = |id: &str| super::season::five(c, id);
    for (w, games) in league::round_robin(clans).into_iter().enumerate() {
        for (a, b) in games {
            let seed = roll(c, &format!("{season}{year}/{w}/{a}/{b}"));
            let o = super::quick::play(&five(&a), &five(&b), rounds, true, seed);
            fixtures.push(league::Fixture { week: w as u32 + 1, stage: "league".into(), a, b, score: Some(o.score), ..Default::default() });
        }
    }
    let table = league::standings(clans, &fixtures);
    let play = |a: &str, b: &str, k: &str| -> (String, [u32; 2]) {
        let o = super::quick::play(&five(a), &five(b), rounds, true, roll(c, &format!("{season}{year}/{k}/{a}/{b}")));
        (if o.score[0] >= o.score[1] { a.to_string() } else { b.to_string() }, o.score)
    };
    let semis = league::semifinals(&table);
    let (w1, _) = play(&semis[0].0, &semis[0].1, "semi");
    let (w2, _) = play(&semis[1].0, &semis[1].1, "semi");
    let (champ, score) = play(&w1, &w2, "final");
    let runner = if champ == w1 { w2.clone() } else { w1.clone() };
    let fin = if champ == w1 { score } else { [score[1], score[0]] };
    json!({
        "season": season, "year": year, "division": "open", "champion": champ, "runnerUp": runner, "final": fin,
        "semis": [[semis[0].0, semis[0].1], [semis[1].0, semis[1].1]],
        "table": table.iter().map(|r| json!([r.clan, r.won, r.lost])).collect::<Vec<_>>(), "before": true,
    })
}

/// The turn into `year` before the career: everyone a year older; other clans' veterans may retire
/// (new talent signed in their place). Returns the retired (id, name, clan).
fn turn_year(c: &mut Career, year: u32) -> Vec<(String, String, String)> {
    let at = c.year;
    c.year = year;
    for p in c.players.iter_mut() {
        p.age = p.age.saturating_add(1);
    }
    let me = c.clan.id.clone();
    let cands: Vec<(String, String, u8)> = c
        .players
        .iter()
        .filter(|p| p.clan != me && p.clan != super::people::LEFT && p.clan != super::tryouts::TRIAL && c.others.iter().any(|o| o.id == p.clan))
        .map(|p| (p.id.clone(), p.clan.clone(), p.age))
        .collect();
    let mut gone = Vec::new();
    for (id, clan, age) in cands {
        if roll(c, &format!("retire/{year}/{id}")) % 100 >= super::era::retire_chance(age) as u64 {
            continue;
        }
        let name = c.player(&id).map(|p| p.name.clone()).unwrap_or_default();
        if let Some(p) = c.player_mut(&id) {
            p.clan = super::people::LEFT.into();
            p.bench = false;
            p.extra.insert("left".into(), json!({"season": "spring", "year": year, "why": "retired", "before": true}));
        }
        super::era::new_talent(c, &clan, &id);
        gone.push((id, name, clan));
    }
    c.year = at;
    gone
}

/// The world's past before the career's start (once, at the start; after the world code is set,
/// before the Rival skill shift)
pub fn write(c: &mut Career) {
    // (a custom league starts with no past: its people as the player made them, custom.rs)
    if c.extra.get("past").is_some() || super::custom::on(c) {
        return;
    }
    let start = super::length::start_year(c);
    seasons_mut(c);
    if start < 2004 {
        // (the people were written for 2004)
        for p in c.players.iter_mut() {
            p.age = p.age.saturating_sub((2004 - start) as u8).max(15);
        }
    }
    // the league as it was: its clans (a clan you took over among them, Basement Heroes not yet; in
    // another region, its Open's clans: regions.rs)
    let clans: Vec<String> = super::regions::open_known(c).into_iter().filter(|id| *id == c.clan.id || c.others.iter().any(|o| o.id == *id)).collect();
    if clans.len() < 4 {
        return;
    }
    let mut retired: Vec<(String, String, String, u32)> = Vec::new();
    for year in FOUNDED..start {
        if year >= 2005 {
            retired.extend(turn_year(c, year).into_iter().map(|(i, n, k)| (i, n, k, year)));
        }
        for season in super::ladder::SEASONS {
            let s = play_season(c, &clans, season, year);
            seasons_mut(c).push(s);
        }
    }
    if start >= 2005 {
        retired.extend(turn_year(c, start).into_iter().map(|(i, n, k)| (i, n, k, start)));
    }
    rivals_from_before(c);
    news(c, &retired);
}

/// A clan you took over remembers who knocked it out in the seasons before
fn rivals_from_before(c: &mut Career) {
    let me = c.clan.id.clone();
    let mut heat: std::collections::BTreeMap<String, i64> = Default::default();
    for s in seasons(c) {
        if s["runnerUp"] == json!(me) {
            *heat.entry(s["champion"].as_str().unwrap_or("").to_string()).or_default() += 12;
        }
        for pair in s["semis"].as_array().into_iter().flatten() {
            let (a, b) = (pair[0].as_str().unwrap_or(""), pair[1].as_str().unwrap_or(""));
            let other = if a == me { b } else if b == me { a } else { continue };
            // (they went on to the final: they knocked you out)
            if s["champion"] == json!(other) || s["runnerUp"] == json!(other) {
                *heat.entry(other.to_string()).or_default() += 6;
            }
        }
    }
    for (clan, h) in heat {
        if c.others.iter().any(|o| o.id == clan) {
            super::rivalry::add(c, &clan, h.min(40), "more.rivalry.why.past");
        }
    }
}

/// The two clans that met in the most finals (two or more)
pub fn rivalry(c: &Career) -> Option<(String, String, usize)> {
    let mut met: std::collections::BTreeMap<(String, String), usize> = Default::default();
    for s in seasons(c) {
        let (a, b) = (s["champion"].as_str().unwrap_or("").to_string(), s["runnerUp"].as_str().unwrap_or("").to_string());
        if a.is_empty() || b.is_empty() {
            continue;
        }
        let k = if a < b { (a, b) } else { (b, a) };
        *met.entry(k).or_default() += 1;
    }
    met.into_iter().filter(|(_, n)| *n >= 2).max_by_key(|(k, n)| (*n, std::cmp::Reverse(k.clone()))).map(|((a, b), n)| (a, b, n))
}

/// The first week's news about the past, and a line on fragwire
fn news(c: &mut Career, retired: &[(String, String, String, u32)]) {
    let all = seasons(c);
    let mut items: Vec<(&str, Value)> = Vec::new();
    if let Some(last) = all.last() {
        let (a, b) = (last["champion"].as_str().unwrap_or(""), last["runnerUp"].as_str().unwrap_or(""));
        items.push(("news.past.lastFinal", json!({"w": c.clan_name(a), "l": c.clan_name(b), "ws": last["final"][0], "ls": last["final"][1], "season": last["season"], "year": last["year"]})));
        // a dynasty: the most titles, two or more
        let mut best: Option<(String, usize)> = None;
        for o in super::regions::open_known(c) {
            let (t, _) = record_of(c, &o);
            if t >= 2 && best.as_ref().is_none_or(|b| t > b.1) {
                best = Some((o, t));
            }
        }
        if let Some((clan, t)) = best {
            items.push(("news.past.dynasty", json!({"clan": c.clan_name(&clan), "titles": t, "seasons": all.len()})));
        }
        if let Some((a, b, n)) = rivalry(c) {
            items.push(("news.past.rivalry", json!({"a": c.clan_name(&a), "b": c.clan_name(&b), "finals": n})));
        }
        let site_args = json!({"w": c.clan_name(a), "l": c.clan_name(b), "season": last["season"], "year": last["year"]});
        super::site::news(c, "more.news.pastChampion", site_args);
    }
    // the best of the veterans who retired before you came
    if let Some((_, name, clan, year)) = retired.iter().filter_map(|r| c.player(&r.0).map(|p| (p.stats.aim, r))).max_by_key(|(aim, _)| *aim).map(|(_, r)| r.clone()) {
        items.push(("news.past.retired", json!({"name": name, "clan": c.clan_name(&clan), "year": year})));
    }
    let start = super::length::start_year(c);
    if start > 2004 {
        items.push(("news.past.rules", json!({"year": start, "rounds": super::era::maxrounds(start, "spring") / 2, "maps": super::era::pool(start).iter().map(|m| m.trim_start_matches("de_")).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(", ")})));
    }
    if let Some(s) = c.league.as_mut() {
        for (key, args) in items {
            s.news.push(super::season::News { week: 0, key: key.into(), args: args.as_object().cloned().unwrap_or_default() });
        }
    }
}

/// A season of the career ended: its champion into the league's history (the division you played)
pub fn record(c: &mut Career, s: &super::season::Season) {
    let Some(fin) = s.fixtures.iter().find(|f| f.stage == "final" && f.score.is_some()) else { return };
    let champ = league::winner(fin);
    if champ.is_empty() {
        return;
    }
    let runner = if champ == fin.a { fin.b.clone() } else { fin.a.clone() };
    let score = fin.score.map(|[x, y]| if champ == fin.a { [x, y] } else { [y, x] }).unwrap_or_default();
    let table = league::standings(&s.clans, &s.fixtures);
    let entry = json!({
        "season": c.season, "year": c.year, "division": if s.division.is_empty() { "open" } else { s.division.as_str() }, "league": s.name,
        "champion": champ, "runnerUp": runner, "final": score, "table": table.iter().map(|r| json!([r.clan, r.won, r.lost])).collect::<Vec<_>>(),
    });
    let all = seasons_mut(c);
    all.push(entry);
    let n = all.len();
    if n > KEEP {
        all.drain(..n - KEEP);
    }
}

/// For the League page and the clan sites: the champions, newest first, with names
pub fn view(c: &Career) -> Value {
    let all = seasons(c);
    let list: Vec<Value> = all
        .iter()
        .rev()
        .map(|s| {
            let ch = s["champion"].as_str().unwrap_or("");
            let ru = s["runnerUp"].as_str().unwrap_or("");
            json!({"season": s["season"], "year": s["year"], "division": s["division"], "league": s["league"], "champion": ch, "championName": c.clan_name(ch), "runnerUp": ru, "runnerUpName": c.clan_name(ru), "final": s["final"], "before": s["before"].as_bool().unwrap_or(false)})
        })
        .collect();
    json!({"seasons": list, "founded": FOUNDED, "league": super::ladder::league_name_in(c, "open"), "rivalry": rivalry(c).map(|(a, b, n)| json!({"a": a, "b": b, "aName": c.clan_name(&a), "bName": c.clan_name(&b), "finals": n}))})
}

#[cfg(test)]
mod tests {
    use super::super::{new_career_with, world, Start};
    use super::*;

    fn at(year: u32, id: &str) -> Career {
        let mut c = new_career_with(id, "cstrike", 1, &Start { year, short: false });
        write(&mut c);
        c
    }

    #[test]
    fn a_later_start_finds_a_league_with_a_past() {
        let base = at(2004, "c-past");
        // 2003's four seasons before a 2004 start; none before 2003
        assert_eq!(seasons(&base).len(), 4);
        assert!(seasons(&at(2003, "c-past")).is_empty());
        let c = at(2006, "c-past");
        let all = seasons(&c);
        assert_eq!(all.len(), 12);
        assert_eq!((all[0]["season"].as_str(), all[0]["year"].as_u64()), (Some("spring"), Some(2003)));
        assert_eq!((all[11]["season"].as_str(), all[11]["year"].as_u64()), (Some("winter"), Some(2005)));
        for s in &all {
            let ch = s["champion"].as_str().unwrap();
            assert!(world::LEAGUE.iter().any(|o| o.id == ch), "a league clan: {ch}");
            assert_ne!(s["champion"], s["runnerUp"]);
            assert_eq!(s["table"].as_array().unwrap().len(), 7);
            // every clan played the same count that season
            let played: Vec<u64> = s["table"].as_array().unwrap().iter().map(|r| r[1].as_u64().unwrap() + r[2].as_u64().unwrap()).collect();
            assert!(played.iter().all(|&p| p == played[0]), "{played:?}");
        }
        // Basement Heroes (a new clan) has no past; the titles add up
        assert_eq!(record_of(&c, "bh"), (0, 0));
        let titles: usize = world::LEAGUE.iter().map(|o| record_of(&c, o.id).0).sum();
        assert_eq!(titles, 12);
        // the same world, the same past
        assert_eq!(seasons(&at(2006, "c-past")), all);
        // the news remembers
        let news: Vec<&str> = c.league.as_ref().unwrap().news.iter().map(|n| n.key.as_str()).collect();
        assert!(news.contains(&"news.past.lastFinal") && news.contains(&"news.past.rules"), "{news:?}");
        assert!(c.extra["news"].as_array().unwrap().iter().any(|n| n["key"] == "more.news.pastChampion"));
        // once
        let mut again = c.clone();
        write(&mut again);
        assert_eq!(seasons(&again).len(), 12);
    }

    #[test]
    fn veterans_age_with_the_years_and_some_retire() {
        let y4 = at(2004, "c-age");
        let y7 = at(2007, "c-age");
        let y3 = at(2003, "c-age");
        let age = |c: &Career, id: &str| c.player(id).map(|p| p.age);
        let me = y4.clan.id.clone();
        // your own people: three years older in 2007, a year younger in 2003, none retired
        for p in y4.players.iter().filter(|p| p.clan == me) {
            assert_eq!(age(&y7, &p.id), Some(p.age + 3), "{}", p.id);
            assert_eq!(age(&y3, &p.id), Some((p.age - 1).max(15)));
            assert_eq!(y7.player(&p.id).unwrap().clan, me);
        }
        // the others: older, and the veterans (30+ by then) partly gone, new talent in their place
        let gone: Vec<&super::super::save::Player> = y7.players.iter().filter(|p| p.extra.get("left").is_some_and(|l| l["before"] == json!(true))).collect();
        assert!(!gone.is_empty(), "three turns of the year: someone retired");
        for p in &gone {
            assert!(p.age >= 30, "only veterans retire: {} at {}", p.name, p.age);
            let clan = &y4.player(&p.id).unwrap().clan;
            assert_eq!(super::super::season::five(&y7, clan).len(), 5, "{clan} still has five");
        }
        assert!(news_has(&y7, "news.past.retired"));
    }

    fn news_has(c: &Career, key: &str) -> bool {
        c.league.as_ref().unwrap().news.iter().any(|n| n.key == key)
    }

    #[test]
    fn a_taken_over_clan_remembers_and_the_history_goes_on() {
        let mut c = new_career_with("c-tk", "cstrike", 1, &Start { year: 2007, short: false });
        // (the clan that lost the most finals before: it remembers who beat it)
        let probe = at(2007, "c-tk");
        let loser = world::LEAGUE.iter().map(|o| o.id).max_by_key(|id| {
            let (t, f) = record_of(&probe, id);
            f - t
        }).unwrap();
        super::super::takeover::take_over(&mut c, loser, &|m| m.to_string()).unwrap();
        write(&mut c);
        let (t, f) = record_of(&c, loser);
        if f > t {
            assert!(super::super::rivalry::view(&c)["rivals"].as_array().unwrap().iter().any(|r| r["why"].as_array().is_some_and(|w| w.contains(&json!("more.rivalry.why.past")))));
        }
        // the career's own seasons go into the same history
        let before = seasons(&c).len();
        c.league.as_mut().unwrap().level = "quick".into();
        for _ in 0..12 {
            let Some(n) = c.nights.iter().find(|n| n.state != "done" && n.kind == "match").cloned() else { break };
            let o = super::super::save::Outcome { score: [16, 4], how: "play".into(), ..Default::default() };
            c.night_mut(&n.id).unwrap().state = "done".into();
            super::super::season::after_my_night(&mut c, &n, &o);
        }
        super::super::ladder::next_season(&mut c, &|m| m.to_string()).unwrap();
        let all = seasons(&c);
        assert_eq!(all.len(), before + 1);
        assert_eq!(all.last().unwrap()["champion"], json!(loser));
        assert_eq!(all.last().unwrap()["year"], json!(2007));
        assert_eq!(view(&c)["seasons"][0]["championName"], json!(c.clan.name));
    }
}
