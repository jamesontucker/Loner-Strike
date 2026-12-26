//! Career stats export (2.0.0): a career's numbers as spreadsheet files (CSV) or one JSON file.
//!
//! Tables (every column has a plain header and a line saying what it is, in `tables`; the same
//! words go into "About these files.txt" and the JSON's `columns`):
//! - players: each player's totals over every match kept (your clan and the clans you played),
//!   with your clan's current player cards
//! - matches: every night with a result (league weeks, playoffs, scrims, tryouts, LANs)
//! - player_matches: one row per player per match (the scoreboard)
//! - rounds: every round (who won it, how, your side, the buys and the plans)
//! - seasons: each season's finish (ladder history) and the one being played now
//! - league_table: the current season's standings
//! - cups: cup results
//!
//! What's kept: a season's nights stay in the save until the next season starts (ladder.rs clears
//! them). From 2.0.0 `keep_season` keeps a compact copy of them first (the scoreboards, the round
//! log without the kill-by-kill list) in stats.json beside the career (archive.rs; the routes put
//! them in `extra["statsSeasons"]` in memory before reading), so later exports still have
//! them. Seasons that ended before that only have their finish (seasons table).
//!
//! CSV: UTF-8 with a byte order mark (so spreadsheet apps read accented names), commas, CRLF,
//! quoted when needed; a text cell that starts with = + - @ gets a ' in front so a name can't
//! run as a formula. Numbers are plain (a dot for decimals).

use super::save::{Career, Line, Night, Outcome, Round};
use serde_json::{json, Map, Value};

/// A season's nights kept past the season (ladder.rs next_season, before the calendar is cleared)
pub fn keep_season(c: &mut Career) {
    let matches: Vec<Value> = c.nights.iter().filter_map(|n| n.result.as_ref().map(|o| (n, o))).map(|(n, o)| compact(c, n, o)).collect();
    let table: Vec<Value> = c
        .league
        .as_ref()
        .map(|s| super::league::standings(&s.clans, &s.fixtures).iter().map(|r| json!({"clan": c.clan_name(&r.clan), "played": r.played, "won": r.won, "lost": r.lost, "drawn": r.drawn, "for": r.rounds_for, "against": r.rounds_against})).collect())
        .unwrap_or_default();
    if matches.is_empty() && table.is_empty() {
        return;
    }
    let entry = json!({"season": c.season, "year": c.year, "league": c.league.as_ref().map(|s| s.name.clone()).unwrap_or_default(), "matches": matches, "table": table});
    // (written to stats.json beside the career by save_to: archive.rs)
    c.moved.stats.push(entry);
}

fn compact(c: &Career, n: &Night, o: &Outcome) -> Value {
    let log: Vec<Value> = o.log.iter().map(|r| json!({"w": r.w, "side": r.side, "why": r.why, "clutch": r.clutch, "vs": r.vs, "buy": r.buy, "plans": r.plans})).collect();
    json!({
        "night": n.id, "kind": n.kind, "vs": c.clan_name(&n.vs).if_empty(&n.vs), "map": if o.map.is_empty() { &n.map } else { &o.map },
        "date": o.date, "score": o.score, "rounds": o.rounds, "overtime": o.overtime, "how": o.how,
        "teams": o.teams, "log": log,
    })
}

trait IfEmpty {
    fn if_empty(self, other: &str) -> String;
}
impl IfEmpty for String {
    fn if_empty(self, other: &str) -> String {
        if self.is_empty() {
            other.to_string()
        } else {
            self
        }
    }
}

/// A match as the tables need it, from the save's nights or a kept season
struct Rec {
    season: String,
    year: u32,
    night: String,
    kind: String,
    vs: String,
    map: String,
    date: String,
    score: [u32; 2],
    rounds: u32,
    overtime: bool,
    how: String,
    teams: [Vec<Line>; 2],
    log: Vec<Round>,
}

fn records(c: &Career) -> Vec<Rec> {
    let mut out = vec![];
    for s in c.extra.get("statsSeasons").and_then(Value::as_array).into_iter().flatten() {
        let season = s["season"].as_str().unwrap_or("").to_string();
        let year = s["year"].as_u64().unwrap_or(0) as u32;
        for m in s["matches"].as_array().into_iter().flatten() {
            let teams: [Vec<Line>; 2] = serde_json::from_value(m["teams"].clone()).unwrap_or_default();
            let log: Vec<Round> = serde_json::from_value(m["log"].clone()).unwrap_or_default();
            let score: [u32; 2] = serde_json::from_value(m["score"].clone()).unwrap_or_default();
            out.push(Rec {
                season: season.clone(),
                year,
                night: m["night"].as_str().unwrap_or("").into(),
                kind: m["kind"].as_str().unwrap_or("").into(),
                vs: m["vs"].as_str().unwrap_or("").into(),
                map: m["map"].as_str().unwrap_or("").into(),
                date: m["date"].as_str().unwrap_or("").into(),
                score,
                rounds: m["rounds"].as_u64().unwrap_or(0) as u32,
                overtime: m["overtime"].as_bool().unwrap_or(false),
                how: m["how"].as_str().unwrap_or("").into(),
                teams,
                log,
            });
        }
    }
    for n in &c.nights {
        let Some(o) = n.result.as_ref() else { continue };
        out.push(Rec {
            season: c.season.clone(),
            year: c.year,
            night: n.id.clone(),
            kind: n.kind.clone(),
            vs: c.clan_name(&n.vs).if_empty(&n.vs),
            map: if o.map.is_empty() { n.map.clone() } else { o.map.clone() },
            date: o.date.clone(),
            score: o.score,
            rounds: o.rounds,
            overtime: o.overtime,
            how: o.how.clone(),
            teams: o.teams.clone(),
            log: o.log.clone(),
        });
    }
    out
}

#[derive(Clone)]
pub struct Col {
    pub key: &'static str,
    pub header: &'static str,
    pub about: &'static str,
}

pub struct Table {
    pub key: &'static str,
    pub file: &'static str,
    pub about: &'static str,
    pub cols: Vec<Col>,
    pub rows: Vec<Vec<Value>>,
}

fn col(key: &'static str, header: &'static str, about: &'static str) -> Col {
    Col { key, header, about }
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

fn season_label(season: &str, year: u32) -> String {
    if year == 0 {
        cap(season)
    } else {
        format!("{} {year}", cap(season))
    }
}

/// "w3" Week 3, "semi" Semifinal, "final" Final, "scrim1" Scrim, a LAN's nights the LAN's name
/// (`lan`: world.rs lan_name)
fn stage(night: &str, kind: &str, lan: &str) -> String {
    if let Some(w) = night.strip_prefix('w').filter(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_digit())) {
        return format!("Week {w}");
    }
    match night {
        "semi" => "Semifinal".into(),
        "final" => "Final".into(),
        _ if night.starts_with("lan_") => lan.into(),
        _ if night.starts_with("cup") => "Cup".into(),
        _ => match kind {
            "scrim" => "Scrim".into(),
            "tryout" => "Tryout".into(),
            "match" => "Match".into(),
            k => cap(k),
        },
    }
}

fn kind_word(kind: &str) -> String {
    match kind {
        "match" => "Match".into(),
        "scrim" => "Scrim".into(),
        "tryout" => "Tryout".into(),
        k => cap(k),
    }
}

fn how_word(how: &str) -> &'static str {
    match how {
        "play" => "You played",
        "watch" => "You watched",
        "skip" => "Bots played it",
        _ => "",
    }
}

fn why_word(why: &str) -> String {
    match why {
        "elim" => "Team eliminated".into(),
        "bomb" => "Bomb exploded".into(),
        "defuse" => "Bomb defused".into(),
        "time" => "Time ran out".into(),
        "rescue" => "Hostages rescued".into(),
        "draw" => "Draw".into(),
        w => w.to_string(),
    }
}

fn buy_word(b: u8) -> &'static str {
    match b {
        0 => "Full buy",
        1 => "Save",
        2 => "Force buy",
        _ => "",
    }
}

fn round2(x: f64) -> Value {
    json!((x * 100.0).round() / 100.0)
}

fn ratio(a: u32, b: u32) -> Value {
    if b == 0 {
        json!(null)
    } else {
        round2(a as f64 / b as f64)
    }
}

fn pct(a: u32, b: u32) -> Value {
    if b == 0 {
        json!(null)
    } else {
        json!((a as f64 * 1000.0 / b as f64).round() / 10.0)
    }
}

fn add(t: &mut Line, l: &Line) {
    t.k += l.k;
    t.d += l.d;
    t.hs += l.hs;
    t.dmg += l.dmg;
    t.ok += l.ok;
    t.od += l.od;
    t.clutch += l.clutch;
    t.k3 += l.k3;
    t.k4 += l.k4;
    t.k5 += l.k5;
    t.plant += l.plant;
    t.defuse += l.defuse;
    t.tk += l.tk;
    t.rounds += l.rounds;
}

const LINE_COLS: [(&str, &str, &str); 17] = [
    ("kills", "Kills", "Kills (team kills not counted)"),
    ("deaths", "Deaths", "Times killed"),
    ("kd", "K/D", "Kills divided by deaths"),
    ("headshots", "Headshots", "Kills that were headshots"),
    ("headshotPct", "Headshot %", "Headshots as a percent of kills"),
    ("damage", "Damage", "Damage dealt to the other clan"),
    ("adr", "ADR", "Average damage per round"),
    ("openingKills", "Opening kills", "Rounds where this player got the round's first kill"),
    ("openingDeaths", "Opening deaths", "Rounds where this player was the round's first death"),
    ("clutches", "Clutches won", "Rounds won as the last one alive on their side against one or more"),
    ("rounds3k", "3-kill rounds", "Rounds with three kills"),
    ("rounds4k", "4-kill rounds", "Rounds with four kills"),
    ("aces", "Aces", "Rounds with five kills"),
    ("plants", "Bomb plants", "Bombs planted"),
    ("defuses", "Defuses", "Bombs defused"),
    ("teamKills", "Team kills", "Teammates killed"),
    ("rating", "Rating", "Loner-Strike's match rating (like HLTV's 1.0: kills and survival per round, opening duels and clutches); 1.00 is about average, 0 to 2.50"),
];

fn line_cells(l: &Line) -> Vec<Value> {
    vec![
        json!(l.k),
        json!(l.d),
        ratio(l.k, l.d),
        json!(l.hs),
        pct(l.hs, l.k),
        json!(l.dmg),
        if l.rounds == 0 { json!(null) } else { json!((l.dmg as f64 / l.rounds as f64).round()) },
        json!(l.ok),
        json!(l.od),
        json!(l.clutch),
        json!(l.k3),
        json!(l.k4),
        json!(l.k5),
        json!(l.plant),
        json!(l.defuse),
        json!(l.tk),
        round2(super::people::rating(l) as f64),
    ]
}

fn line_cols() -> Vec<Col> {
    LINE_COLS.iter().map(|&(k, h, a)| col(k, h, a)).collect()
}

fn result_word(s: [u32; 2]) -> &'static str {
    match s[0].cmp(&s[1]) {
        std::cmp::Ordering::Greater => "Win",
        std::cmp::Ordering::Less => "Loss",
        _ => "Draw",
    }
}

fn yes(b: bool) -> Value {
    json!(if b { "Yes" } else { "No" })
}

/// Every table, worked out from the save
pub fn tables(c: &Career) -> Vec<Table> {
    let recs = records(c);
    let match_cols = || vec![col("season", "Season", "The season it was played in"), col("night", "Night", "Which night of the season (Week 3, Semifinal, Scrim...)"), col("opponent", "Opponent", "The other clan")];

    // ---- matches
    let mut matches = Table {
        key: "matches",
        file: "matches.csv",
        about: "Every night with a result: league weeks, playoffs, scrims, tryouts and LAN matches.",
        cols: [
            match_cols(),
            vec![
                col("kind", "Kind", "Match (counts for the league or a cup), Scrim (practice) or Tryout"),
                col("map", "Map", "The map"),
                col("date", "Date played", "When it was played on this computer"),
                col("yourScore", "Your score", "Rounds your clan won"),
                col("theirScore", "Their score", "Rounds the other clan won"),
                col("result", "Result", "Win, Loss or Draw for your clan"),
                col("rounds", "Rounds", "Rounds played"),
                col("overtime", "Overtime", "Yes when it went to overtime"),
                col("how", "How it was played", "You played, You watched, or Bots played it (simulated)"),
                col("yourRating", "Your rating", "Your own rating that night (empty when you didn't play)"),
                col("bestPlayer", "Best player", "Your clan's best rating that night"),
                col("bestRating", "Best rating", "That player's rating"),
            ],
        ]
        .concat(),
        rows: vec![],
    };
    for r in &recs {
        let you = r.teams[0].iter().find(|l| l.id == "you");
        let best = r.teams[0].iter().max_by(|a, b| super::people::rating(a).total_cmp(&super::people::rating(b)));
        matches.rows.push(vec![
            json!(season_label(&r.season, r.year)),
            json!(stage(&r.night, &r.kind, super::world::lan_name(c))),
            json!(r.vs),
            json!(kind_word(&r.kind)),
            json!(r.map),
            json!(r.date),
            json!(r.score[0]),
            json!(r.score[1]),
            json!(result_word(r.score)),
            json!(r.rounds),
            yes(r.overtime),
            json!(how_word(&r.how)),
            you.map(|l| round2(super::people::rating(l) as f64)).unwrap_or(json!(null)),
            json!(best.map(|l| l.name.clone()).unwrap_or_default()),
            best.map(|l| round2(super::people::rating(l) as f64)).unwrap_or(json!(null)),
        ]);
    }

    // ---- player_matches and the totals
    let who_cols = || vec![col("player", "Player", "The name in the game"), col("playerId", "Player ID", "The player's id in this career (\"you\" is you; empty for someone the career doesn't know)"), col("clan", "Clan", "The clan they played for"), col("yourClan", "Your clan", "Yes for your clan's players")];
    let mut per = Table {
        key: "player_matches",
        file: "player_matches.csv",
        about: "One row per player per match: the scoreboard of every night.",
        cols: [match_cols(), vec![col("map", "Map", "The map")], who_cols(), vec![col("rounds", "Rounds", "Rounds this player played")], line_cols()].concat(),
        rows: vec![],
    };
    // (id or name, clan) -> (name, your clan, bot, matches, totals)
    let mut totals: Vec<((String, String), (String, bool, bool, u32, Line))> = vec![];
    for r in &recs {
        for (side, lines) in r.teams.iter().enumerate() {
            let clan = if side == 0 { c.clan.name.clone() } else { r.vs.clone() };
            for l in lines {
                let mut row = vec![json!(season_label(&r.season, r.year)), json!(stage(&r.night, &r.kind, super::world::lan_name(c))), json!(r.vs), json!(r.map), json!(l.name), json!(l.id), json!(clan), yes(side == 0), json!(l.rounds)];
                row.extend(line_cells(l));
                per.rows.push(row);
                let key = (if l.id.is_empty() { format!("name:{}", l.name) } else { l.id.clone() }, clan.clone());
                match totals.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, t)) => {
                        t.0 = l.name.clone();
                        t.3 += 1;
                        add(&mut t.4, l);
                    }
                    None => {
                        let mut t = Line::default();
                        add(&mut t, l);
                        totals.push((key, (l.name.clone(), side == 0, l.bot != 0, 1, t)));
                    }
                }
            }
        }
    }
    let mut players = Table {
        key: "players",
        file: "players.csv",
        about: "Each player's totals over every match in this file, your clan first; your clan's players also have their current card.",
        cols: [
            who_cols(),
            vec![col("bot", "Bot", "No for you (and co-op friends), Yes for a bot"), col("matches", "Matches", "Matches played"), col("rounds", "Rounds", "Rounds played")],
            line_cols(),
            vec![
                col("position", "Position", "Their position now (entry, AWP, support, lurk, anchor)"),
                col("gun", "Main gun", "The gun they like best"),
                col("age", "Age", "Their age now"),
                col("aim", "Aim", "Card stat, 0-100: how well they aim"),
                col("reflexes", "Reflexes", "Card stat, 0-100: how quickly they react"),
                col("nerve", "Nerve", "Card stat, 0-100: how steady they are under pressure"),
                col("teamwork", "Teamwork", "Card stat, 0-100: how well they play with the others"),
                col("aggression", "Aggression", "Card stat, 0-100: how much they push"),
                col("utility", "Utility", "Card stat, 0-100: grenades and the rest"),
                col("morale", "Morale", "How they feel about the clan now, -5 to 5"),
            ],
        ]
        .concat(),
        rows: vec![],
    };
    totals.sort_by_key(|(_, t)| !t.1);
    for ((id, clan), (name, ours, bot, n, t)) in &totals {
        let id = if id.starts_with("name:") { "" } else { id.as_str() };
        let mut row = vec![json!(name), json!(id), json!(clan), yes(*ours), yes(*bot && id != "you"), json!(n), json!(t.rounds)];
        row.extend(line_cells(t));
        match c.players.iter().find(|p| !id.is_empty() && p.id == id).filter(|_| *ours) {
            Some(p) => row.extend([json!(p.pos), json!(p.gun), json!(p.age), json!(p.stats.aim), json!(p.stats.reflexes), json!(p.stats.nerve), json!(p.stats.teamwork), json!(p.stats.aggression), json!(p.stats.utility), json!(p.morale)]),
            None => row.extend(std::iter::repeat_n(json!(null), 10)),
        }
        players.rows.push(row);
    }

    // ---- rounds
    let mut rounds = Table {
        key: "rounds",
        file: "rounds.csv",
        about: "Every round of every match: who won it and how, the side you were on, each side's buy and plan.",
        cols: [
            match_cols(),
            vec![
                col("map", "Map", "The map"),
                col("round", "Round", "The round's number in the match, from 1"),
                col("winner", "Winner", "Your clan, Them or Draw"),
                col("yourSide", "Your side", "The side your clan played that round (T or CT)"),
                col("ended", "How it ended", "Team eliminated, Bomb exploded, Bomb defused, Time ran out, Hostages rescued"),
                col("clutchBy", "Clutch by", "Who won it as the last one alive (empty: no clutch)"),
                col("clutchVs", "Clutch vs", "How many they were against"),
                col("tBuy", "T buy", "The Terrorists' buy: Full buy, Save or Force buy"),
                col("ctBuy", "CT buy", "The Counter-Terrorists' buy"),
                col("tPlan", "T plan", "The plan the Terrorists started the round with (empty: none)"),
                col("ctPlan", "CT plan", "The plan the Counter-Terrorists started with"),
            ],
        ]
        .concat(),
        rows: vec![],
    };
    for r in &recs {
        for (i, x) in r.log.iter().enumerate() {
            let ours = match (x.w, x.side.as_str()) {
                (0, "T") | (1, "CT") => "T",
                (0, "CT") | (1, "T") => "CT",
                _ => "",
            };
            let has_buy = x.buy != [0, 0] || r.log.iter().any(|y| y.buy != [0, 0]);
            rounds.rows.push(vec![
                json!(season_label(&r.season, r.year)),
                json!(stage(&r.night, &r.kind, super::world::lan_name(c))),
                json!(r.vs),
                json!(r.map),
                json!(i + 1),
                json!(match x.w {
                    0 => "Your clan",
                    1 => "Them",
                    _ => "Draw",
                }),
                json!(ours),
                json!(why_word(&x.why)),
                json!(x.clutch),
                if x.clutch.is_empty() { json!(null) } else { json!(x.vs) },
                json!(if has_buy { buy_word(x.buy[0]) } else { "" }),
                json!(if has_buy { buy_word(x.buy[1]) } else { "" }),
                json!(x.plans.first().cloned().unwrap_or_default()),
                json!(x.plans.get(1).cloned().unwrap_or_default()),
            ]);
        }
    }

    // ---- seasons
    let mut seasons = Table {
        key: "seasons",
        file: "seasons.csv",
        about: "How each season ended, and the one being played now.",
        cols: vec![
            col("season", "Season", "The season"),
            col("league", "League", "The league's name"),
            col("division", "Division", "The ladder's division (open, main, premier, invite)"),
            col("place", "Place", "Your place in the league table"),
            col("clans", "Clans", "How many clans were in it"),
            col("won", "Won", "League matches won"),
            col("lost", "Lost", "League matches lost"),
            col("finish", "Finish", "Champions, Final, Semifinal, Missed the playoffs, or In progress"),
            col("prize", "Prize", "Prize money won"),
            if super::world::new_names(c) { col("worldFinals", "World Cyber Gathering", "Yes when the clan went to the World Cyber Gathering (LAN)") } else { col("worldFinals", "World Finals", "Yes when the clan went to the World Finals (LAN)") },
        ],
        rows: vec![],
    };
    let finish = |e: &str| match e {
        "champions" => "Champions".to_string(),
        "final" => "Final".into(),
        "semi" => "Semifinal".into(),
        "missed" => "Missed the playoffs".into(),
        "" => "In progress".into(),
        x => cap(x),
    };
    for h in super::ladder::history(c) {
        seasons.rows.push(vec![
            json!(season_label(h["season"].as_str().unwrap_or(""), h["year"].as_u64().unwrap_or(0) as u32)),
            h["league"].clone(),
            h["division"].clone(),
            h["place"].clone(),
            h["clans"].clone(),
            h["won"].clone(),
            h["lost"].clone(),
            json!(finish(h["ended"].as_str().unwrap_or("?"))),
            h["prize"].clone(),
            yes(h["worlds"].as_bool().unwrap_or(false) || h["worlds"].is_object()),
        ]);
    }
    let mut table = Table {
        key: "league_table",
        file: "league_table.csv",
        about: "The current season's league table, as it stands.",
        cols: vec![
            col("place", "Place", "Place in the table"),
            col("clan", "Clan", "The clan"),
            col("yourClan", "Your clan", "Yes for your clan"),
            col("played", "Played", "League matches played"),
            col("won", "Won", "Won"),
            col("lost", "Lost", "Lost"),
            col("drawn", "Drawn", "Drawn"),
            col("roundsFor", "Rounds for", "Rounds won"),
            col("roundsAgainst", "Rounds against", "Rounds lost"),
            col("roundDiff", "Round difference", "Rounds for minus rounds against"),
        ],
        rows: vec![],
    };
    if let Some(s) = &c.league {
        let rows = super::league::standings(&s.clans, &s.fixtures);
        let me = rows.iter().find(|r| r.clan == c.clan.id).cloned().unwrap_or_default();
        seasons.rows.push(vec![
            json!(season_label(&c.season, c.year)),
            json!(s.name),
            json!(if s.division.is_empty() { "open" } else { s.division.as_str() }),
            json!(rows.iter().position(|r| r.clan == c.clan.id).map(|p| p + 1)),
            json!(rows.len()),
            json!(me.won),
            json!(me.lost),
            json!(finish(&s.ended)),
            json!(null),
            yes(false),
        ]);
        for (i, r) in rows.iter().enumerate() {
            table.rows.push(vec![json!(i + 1), json!(c.clan_name(&r.clan).if_empty(&r.clan)), yes(r.clan == c.clan.id), json!(r.played), json!(r.won), json!(r.lost), json!(r.drawn), json!(r.rounds_for), json!(r.rounds_against), json!(r.diff())]);
        }
    }

    // ---- cups
    let mut cups = Table {
        key: "cups",
        file: "cups.csv",
        about: "Cup results.",
        cols: vec![col("cup", "Cup", "The cup's name"), col("place", "Place", "How far your clan got (1 is the winner)"), col("season", "Season", "When")],
        rows: vec![],
    };
    for h in c.extra.get("cupHistory").and_then(Value::as_array).into_iter().flatten() {
        cups.rows.push(vec![h["name"].clone(), h["place"].clone(), json!(season_label(h["season"].as_str().unwrap_or(""), h["year"].as_u64().unwrap_or(0) as u32))]);
    }
    vec![players, matches, per, rounds, seasons, table, cups]
}

/// A cell as CSV text
fn cell(v: &Value) -> String {
    let s = match v {
        Value::Null => return String::new(),
        Value::String(s) => {
            // (a name that starts like a formula stays text in a spreadsheet)
            if s.starts_with(['=', '+', '-', '@', '\t', '\r']) {
                format!("'{s}")
            } else {
                s.clone()
            }
        }
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => if *b { "Yes" } else { "No" }.into(),
        other => other.to_string(),
    };
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

pub fn csv(t: &Table) -> String {
    let mut out = String::from("\u{feff}");
    out.push_str(&t.cols.iter().map(|c| cell(&json!(c.header))).collect::<Vec<_>>().join(","));
    out.push_str("\r\n");
    for r in &t.rows {
        out.push_str(&r.iter().map(cell).collect::<Vec<_>>().join(","));
        out.push_str("\r\n");
    }
    out
}

fn kept_note(c: &Career) -> String {
    let kept = c.extra.get("statsSeasons").and_then(Value::as_array).map_or(0, Vec::len);
    let earlier = super::ladder::history(c).len().saturating_sub(kept);
    if earlier == 0 {
        "Every match this career has played is in these files.".into()
    } else {
        format!("The {earlier} season(s) that ended before Loner-Strike 2.0.0 kept only their finish (seasons), not their matches: Loner-Strike didn't keep a season's matches after it ended until then. Every match since is here.")
    }
}

/// "About these files.txt": what each file and column is
pub fn readme(c: &Career, tables: &[Table]) -> String {
    let mut s = format!(
        "{} - Career stats from Loner-Strike\r\nClan: {}  |  Now: {}, week {}\r\n\r\nOpen any of these in a spreadsheet (Excel, LibreOffice Calc, Google Sheets, Numbers). Each file is one table; the first row names the columns.\r\n{}\r\nEmpty cells mean there's no number (no deaths for a K/D, a night you didn't play).\r\n",
        c.name,
        c.clan.name,
        season_label(&c.season, c.year),
        c.week,
        kept_note(c)
    );
    for t in tables {
        s.push_str(&format!("\r\n{} ({} rows)\r\n{}\r\n", t.file, t.rows.len(), t.about));
        for col in &t.cols {
            s.push_str(&format!("  {}: {}\r\n", col.header, col.about));
        }
    }
    s
}

/// Everything as one JSON value (the file the JSON export writes, and GET .../stats)
pub fn json_all(c: &Career, tables: &[Table]) -> Value {
    let mut out = Map::new();
    out.insert("format".into(), json!("lscareer-stats"));
    out.insert("version".into(), json!(1));
    out.insert("career".into(), json!({"name": c.name, "game": c.game, "clan": c.clan.name, "season": season_label(&c.season, c.year), "week": c.week}));
    out.insert("note".into(), json!(kept_note(c)));
    let mut cols = Map::new();
    for t in tables {
        cols.insert(t.key.into(), json!({"about": t.about, "file": t.file, "columns": t.cols.iter().map(|c| json!({"key": c.key, "header": c.header, "about": c.about})).collect::<Vec<_>>()}));
        let rows: Vec<Value> = t.rows.iter().map(|r| Value::Object(t.cols.iter().zip(r).map(|(c, v)| (c.key.to_string(), v.clone())).collect())).collect();
        out.insert(t.key.into(), json!(rows));
    }
    out.insert("columns".into(), Value::Object(cols));
    Value::Object(out)
}

/// A file name part from the career's name (letters, digits, spaces, - and _)
pub fn file_stem(c: &Career) -> String {
    let s: String = c.name.chars().map(|ch| if ch.is_alphanumeric() || ch == ' ' || ch == '-' || ch == '_' { ch } else { ' ' }).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s: String = s.chars().take(40).collect();
    if s.is_empty() {
        "Career".into()
    } else {
        s
    }
}

/// Writes the CSV files and the about file into a new folder inside `parent`; returns the folder
pub fn write_csv_folder(parent: &std::path::Path, c: &Career) -> Result<std::path::PathBuf, String> {
    let tables = tables(c);
    let base = format!("{} - Career stats", file_stem(c));
    let mut dir = parent.join(&base);
    let mut n = 2;
    while dir.exists() {
        dir = parent.join(format!("{base} ({n})"));
        n += 1;
        if n > 999 {
            return Err(crate::i18n::Msg::new("career.statsExport.couldntFindFreeFolder", "Couldn't find a free folder name there.").en().into());
        }
    }
    std::fs::create_dir_all(&dir).map_err(|e| crate::i18n::Msg::new("tools.assets.couldntMakeTheFolder", "Couldn't make the folder: {{reason}}").arg("reason", &e).en())?;
    for t in &tables {
        crate::sys::write_atomic(&dir.join(t.file), csv(t).as_bytes()).map_err(|e| crate::i18n::Msg::new("tools.creatures.couldntSave", "Couldn't save {{file}}: {{reason}}").arg("file", &t.file).arg("reason", &e).en())?;
    }
    crate::sys::write_atomic(&dir.join("About these files.txt"), readme(c, &tables).as_bytes()).map_err(|e| crate::i18n::Msg::new("career.statsExport.couldntSaveAboutFile", "Couldn't save the about file: {{reason}}").arg("reason", &e).en())?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::save::{Line, Outcome, Round};

    fn played(c: &mut Career) {
        c.extra.insert("you".into(), json!({"name": "Player"}));
        let o = Outcome {
            score: [16, 13],
            rounds: 29,
            map: "de_dust2".into(),
            date: "2026-12-08 21:40".into(),
            how: "play".into(),
            teams: [
                vec![
                    Line { name: "Player".into(), id: "you".into(), k: 24, d: 17, hs: 11, dmg: 2710, ok: 4, od: 2, clutch: 1, rounds: 29, ..Default::default() },
                    Line { name: "=cmd|Vex".into(), id: c.players[0].id.clone(), bot: 1, k: 21, d: 0, hs: 9, dmg: 2380, rounds: 29, ..Default::default() },
                ],
                vec![Line { name: "lawnchair, jr".into(), bot: 1, k: 27, d: 18, rounds: 29, ..Default::default() }],
            ],
            log: vec![Round { w: 1, side: "T".into(), why: "elim".into(), ..Default::default() }, Round { w: 0, side: "CT".into(), why: "defuse".into(), clutch: "Player".into(), vs: 2, buy: [2, 0], ..Default::default() }],
            ..Default::default()
        };
        let n = c.nights.iter_mut().find(|n| n.kind == "match").unwrap();
        n.state = "done".into();
        n.result = Some(o);
    }

    #[test]
    fn the_tables_say_what_happened() {
        let mut c = crate::career::new_career("c-stats", "cstrike", 1);
        played(&mut c);
        let t = tables(&c);
        let get = |k: &str| t.iter().find(|x| x.key == k).unwrap();
        let m = get("matches");
        assert_eq!(m.rows.len(), 1);
        let row = |t: &Table, r: usize, h: &str| t.rows[r][t.cols.iter().position(|c| c.header == h).unwrap()].clone();
        assert_eq!((row(m, 0, "Your score"), row(m, 0, "Result"), row(m, 0, "How it was played")), (json!(16), json!("Win"), json!("You played")));
        assert!(row(m, 0, "Night").as_str().unwrap().starts_with("Week"));
        let p = get("players");
        assert_eq!(p.rows.len(), 3);
        // your clan first, you not a bot, the card for a clan player, K/D empty with no deaths
        assert_eq!((row(p, 0, "Your clan"), row(p, 0, "Bot"), row(p, 0, "Kills")), (json!("Yes"), json!("No"), json!(24)));
        assert_eq!(row(p, 1, "K/D"), json!(null));
        assert_eq!(row(p, 1, "Aim"), json!(c.players[0].stats.aim));
        assert_eq!(row(p, 2, "Your clan"), json!("No"));
        let r = get("rounds");
        assert_eq!((row(r, 0, "Winner"), row(r, 0, "Your side"), row(r, 0, "How it ended")), (json!("Them"), json!("CT"), json!("Team eliminated")));
        assert_eq!((row(r, 1, "Your side"), row(r, 1, "T buy"), row(r, 1, "Clutch vs")), (json!("CT"), json!("Force buy"), json!(2)));
        assert!(get("seasons").rows.iter().any(|r| r[7] == json!("In progress")));
        assert!(!get("league_table").rows.is_empty());
        // CSV: BOM, header, quoting, a formula-looking name kept as text
        let pm = csv(get("player_matches"));
        assert!(pm.starts_with("\u{feff}Season,Night,Opponent,Map,Player,"));
        assert!(pm.contains(",'=cmd|Vex,"), "{pm}");
        assert!(pm.contains(",\"lawnchair, jr\","));
        assert!(pm.lines().all(|l| l.split(',').count() >= 2));
        // JSON: keys from the columns, the about words with them
        let j = json_all(&c, &t);
        assert_eq!(j["players"][0]["kills"], 24);
        assert_eq!(j["columns"]["rounds"]["columns"][0]["header"], "Season");
        let about = readme(&c, &t);
        for x in &t {
            assert!(about.contains(x.file));
            for col in &x.cols {
                assert!(about.contains(col.about), "{}", col.header);
            }
        }
    }

    #[test]
    fn a_season_is_kept_when_the_next_one_starts() {
        let mut c = crate::career::new_career("c-stats2", "cstrike", 1);
        played(&mut c);
        keep_season(&mut c);
        // (as the stats routes read it: stats.json's seasons in memory, archive.rs with_stats)
        assert_eq!(c.moved.stats.len(), 1);
        c.extra.insert("statsSeasons".into(), json!(c.moved.stats.clone()));
        c.nights.clear();
        c.season = "summer".into();
        let t = tables(&c);
        let m = t.iter().find(|x| x.key == "matches").unwrap();
        assert_eq!(m.rows.len(), 1);
        assert!(m.rows[0][0].as_str().unwrap().starts_with("Spring"), "{:?}", m.rows[0][0]);
        assert_eq!(t.iter().find(|x| x.key == "rounds").unwrap().rows.len(), 2);
        assert_eq!(t.iter().find(|x| x.key == "players").unwrap().rows[0][7], json!(24));
        // the folder
        let dir = std::env::temp_dir().join(format!("ls-statsexport-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = write_csv_folder(&dir, &c).unwrap();
        let b = write_csv_folder(&dir, &c).unwrap();
        assert_ne!(a, b);
        assert!(a.join("players.csv").is_file() && a.join("About these files.txt").is_file());
        std::fs::remove_dir_all(&dir).ok();
    }
}
