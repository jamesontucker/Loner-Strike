//! The World Cyber Gathering LAN (CAREER-PLAN.md 2.5 and 2.10, Slice 6): eight clans fly to it,
//! qualified through the regions (regions.rs `home_slots`, `field_now`): two from your region, its
//! top division's champion and its regional cup's winner (the top division's runner-up when the
//! champion won the cup too; while your clan is below the top division, the cup's two finalists),
//! and each other region's cup winner (an older save without the regions: the Invite final's two
//! clans, `qualified`). Two groups of four play each other
//! once (Bo1), the top two of each go to the semifinals, then a final: both best of three, the maps
//! by thumbs-down veto (each side strikes one of the five, you first; the three left are played in
//! a drawn order, era-true to WCG). The trip costs the fund flights and the entry; prize money at
//! the end. Your games are nights like any (play, watch, skip); the others (and the whole LAN
//! when you're not there) are played by the league's own sim, the Match simulation level
//! (regions.rs play_or_queue: the hidden server or the quick model).

use super::league::{self, Fixture};
use super::save::{Career, Clan, Night, Outcome, Player, Stats};
use super::season;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

/// The LAN's map pool (stock maps with navs in both games)
pub const POOL: &[&str] = &["de_dust2", "de_inferno", "de_nuke", "de_train", "de_aztec"];
/// What the trip costs: flights and the entry
pub const TRAVEL: i32 = 120;
pub const ENTRY: i32 = 40;

/// A best of three
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Series {
    /// "sf1", "sf2", "final"
    pub id: String,
    pub a: String,
    pub b: String,
    /// (who struck it: a clan id, map)
    pub bans: Vec<(String, String)>,
    /// the three maps, in the order they're played (once the veto's done)
    pub maps: Vec<String>,
    /// each game's score, [a, b]
    pub games: Vec<[u32; 2]>,
    pub wins: [u32; 2],
}

impl Series {
    pub fn winner(&self) -> Option<&str> {
        if self.wins[0] >= 2 {
            Some(&self.a)
        } else if self.wins[1] >= 2 {
            Some(&self.b)
        } else {
            None
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Worlds {
    pub year: u32,
    pub groups: [Vec<String>; 2],
    /// the group games (stage "group", week = the day)
    pub fixtures: Vec<Fixture>,
    pub series: Vec<Series>,
    /// how it ended for you: "champions", "final", "semi", "group" (empty while it's on)
    pub ended: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

fn roll(c: &Career, key: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in c.id.bytes().chain(c.year.to_le_bytes()).chain(key.bytes()) {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    (h ^ (h >> 15)).wrapping_mul(2246822519) >> 3
}

/// The other regions' clans of before regions (made once a career, strong): (id, name, tag, region).
/// Since regions they're their regions' best (regions.rs top), kept by these ids.
const WORLD: &[(&str, &str, &str, &str)] = &[
    ("wf1", "Frostbyte Five", "fb5", "se"),
    ("wf2", "Kebab Shop Kings", "KSK", "de"),
    ("wf3", "Gato Preto", "GP", "br"),
    ("wf4", "Polar Night", "PN", "fi"),
    ("wf5", "Seoul Static", "SST", "kr"),
    ("wf6", "Kvass", "kvs", "ru"),
];
pub(super) const HANDLES: &[&str] = &["fr0zt", "byt3r", "sn0wbird", "k4l1", "v1king", "d0ner", "schn1tzel", "k4ffee", "blitzk", "s4mba", "g4to", "farof4", "p1ranha", "tup1", "revont", "s4una", "kaam0s", "lumi5", "p0hj0la", "h4n", "j1nbo", "s3oul", "k1mchi", "b4duk", "v0dka", "medv3d", "bors4", "t0lstoy", "sp4tnik", "kv4s"];

/// The six from the other regions, with their players (level 74-86): a season from before regions
/// (no world drawn) goes to the World Cyber Gathering against these
pub(super) fn world_clans(c: &mut Career) -> Vec<String> {
    let mut out = Vec::new();
    for (k, (id, name, tag, region)) in WORLD.iter().enumerate() {
        out.push(id.to_string());
        if c.others.iter().any(|o| o.id == *id) {
            continue;
        }
        // (74-86, moved by the Rival skill setting: Gentle 67-79, Steep 77-89; no year term, curve.rs)
        let level = (74 + (roll(c, id) % 13) as i32 + super::curve::worlds_shift(c)) as u32;
        let mut clan = Clan { id: id.to_string(), name: name.to_string(), tag: tag.to_string(), region: region.to_string(), ..Default::default() };
        clan.extra.insert("division".into(), json!("world"));
        clan.extra.insert("zone".into(), json!(super::regions::of_country(region)));
        clan.extra.insert("style".into(), json!(["awp", "slow", "fakes", "rush", "plain", "slow"][k]));
        for (j, pos) in ["entry", "awp", "support", "lurk", "anchor"].iter().enumerate() {
            let pid = format!("{id}p{}", j + 1);
            let r = |key: &str| roll(c, &format!("{pid}/{key}"));
            let around = |key: &str| (level + r(key) % 9).saturating_sub(4).min(94) as u8;
            let handle = HANDLES[(k * 5 + j) % HANDLES.len()];
            let p = Player {
                id: pid.clone(),
                name: handle.into(),
                clan: id.to_string(),
                pos: pos.to_string(),
                stats: Stats { aim: around("aim"), reflexes: around("ref"), nerve: around("ner"), teamwork: around("team"), aggression: (35 + r("agg") % 45) as u8, utility: around("util") },
                gun: if *pos == "awp" { "awp" } else if j % 2 == 0 { "ak47" } else { "m4a1" }.into(),
                age: (17 + r("age") % 12) as u8,
                region: region.to_string(),
                pitch: (85 + r("pitch") % 30) as u8,
                ..Default::default()
            };
            c.players.push(p);
        }
        c.others.push(clan);
    }
    out
}

/// This season's call on the trip is yours: you're one of the World Cyber Gathering's eight (regions.rs; a
/// season from before regions: the Invite final's two), and you haven't gone or stayed yet
pub fn qualified(c: &Career) -> bool {
    if c.extra.get("worlds").is_some() {
        return false;
    }
    match super::regions::get(c) {
        Some(w) => w.field.len() == 8 && w.field.iter().any(|e| e.clan == c.clan.id),
        None => c.league.as_ref().is_some_and(|s| s.division == "invite" && (s.ended == "champions" || s.ended == "final")),
    }
}

/// You're through to the World Cyber Gathering but the field isn't set yet (another region's cup is still
/// being played): the trip waits on it
pub fn waiting_for_field(c: &Career) -> bool {
    c.extra.get("worlds").is_none() && super::regions::going(c) && !qualified(c)
}

/// The season can't turn yet: the trip's to decide, or your LAN is on
pub fn holds_season(c: &Career) -> Option<String> {
    if qualified(c) {
        return Some(crate::i18n::Msg::new("career.lanDecide", "You're going to the {{worldLan}}: go, or stay home, first.").arg("worldLan", super::world::lan_name(c)).en());
    }
    if waiting_for_field(c) {
        return Some(crate::i18n::Msg::new("career.lanField", "The field of the {{worldLan}} waits on the regional cups still being played. Wait for them, or settle the rest from the report on the League page.").arg("worldLan", super::world::lan_name(c)).en());
    }
    if get(c).is_some_and(|w| w.ended.is_empty() && w.extra.get("stayed").is_none() && w.extra.get("away").is_none()) {
        return Some(crate::i18n::Msg::new("career.lanOn", "Finish the {{worldLan}} first.").arg("worldLan", super::world::lan_name(c)).en());
    }
    None
}

/// Going (the fund pays the trip) or not. Going: the field, the groups, the group days' nights.
pub fn go(c: &mut Career, map_for: &dyn Fn(&str) -> String) -> Result<(), String> {
    if !qualified(c) {
        return Err(crate::i18n::Msg::new("career.notQualified", "Only the clans that qualified go to the {{worldLan}}.").arg("worldLan", super::world::lan_name(c)).en());
    }
    let cost = TRAVEL + ENTRY;
    if c.fund < cost {
        return Err(crate::i18n::Msg::new("career.tripShort", "The trip costs ${{cost}} and the fund has ${{fund}}.").arg("cost", cost).arg("fund", c.fund).en());
    }
    c.fund -= cost;
    super::money::ledger(c, json!({"key": "money.worldsTrip", "amount": -cost}));
    let field: Vec<String> = match super::regions::get(c) {
        // (your region's two first: they're drawn into different groups)
        Some(w) => w.field.iter().map(|e| e.clan.clone()).collect(),
        None => {
            // (a season from before regions: the other finalist of the Invite final, and the six)
            let s = c.league.clone().expect("the season");
            let fin = s.fixtures.iter().find(|f| f.stage == "final");
            let other = fin.map(|f| if f.a == c.clan.id { f.b.clone() } else { f.a.clone() }).unwrap_or_default();
            let mut field = vec![c.clan.id.clone(), other];
            field.extend(world_clans(c));
            field
        }
    };
    start(c, &field, true, map_for);
    Ok(())
}

/// The World Cyber Gathering of these eight (the first two, your region's, in different groups): with you
/// (your group nights), or without you (`with_me` false: played a group day a league week)
pub fn start(c: &mut Career, field: &[String], with_me: bool, map_for: &dyn Fn(&str) -> String) {
    if field.len() < 8 {
        return;
    }
    // the groups: your region's two apart, the rest drawn
    let mut rest: Vec<String> = field[2..].to_vec();
    rest.sort_by_key(|id| roll(c, id));
    let groups = [vec![field[0].clone(), rest[0].clone(), rest[1].clone(), rest[2].clone()], vec![field[1].clone(), rest[3].clone(), rest[4].clone(), rest[5].clone()]];
    let mut fixtures = Vec::new();
    for g in &groups {
        for (day, games) in league::round_robin(g).into_iter().enumerate() {
            for (a, b) in games {
                let map = map_for(POOL[(roll(c, &format!("{a}{b}")) as usize) % POOL.len()]);
                fixtures.push(Fixture { week: day as u32 + 1, stage: "group".into(), a, b, map, ..Default::default() });
            }
        }
    }
    let mut w = Worlds { year: c.year, groups, fixtures, ..Default::default() };
    if !with_me {
        w.extra.insert("away".into(), json!(true));
        if c.extra.get("worldsStayed").and_then(|v| v.as_str()) == Some(&format!("{}-{}", c.season, c.year)) {
            w.extra.insert("stayed".into(), json!(true));
        }
    }
    put(c, &w);
    if with_me {
        // your three group nights
        let me = c.clan.id.clone();
        let rounds = super::era::maxrounds_now(c);
        for f in w.fixtures.iter().filter(|f| f.a == me || f.b == me) {
            let vs = if f.a == me { f.b.clone() } else { f.a.clone() };
            c.nights.push(Night { id: format!("lan_g{}", f.week), kind: "lan".into(), vs, map: f.map.clone(), maxrounds: rounds, knife: true, overtime: true, state: "next".into(), ..Default::default() });
        }
    }
    play_due(c, false);
}

pub fn get(c: &Career) -> Option<Worlds> {
    c.extra.get("worlds").and_then(|v| serde_json::from_value(v.clone()).ok())
}

pub(super) fn put(c: &mut Career, w: &Worlds) {
    c.extra.insert("worlds".into(), serde_json::to_value(w).unwrap_or_default());
}

/// A group's table (the group games only)
pub fn table(w: &Worlds, g: usize) -> Vec<league::Row> {
    let fx: Vec<Fixture> = w.fixtures.iter().filter(|f| f.stage == "group" && w.groups[g].contains(&f.a)).map(|f| Fixture { stage: "league".into(), ..f.clone() }).collect();
    league::standings(&w.groups[g], &fx)
}

/// A LAN game of yours (played as a night, never in the queue)
pub fn mine(c: &Career, f: &Fixture) -> bool {
    f.a == c.clan.id || f.b == c.clan.id
}

/// The LAN's games between two other clans that are due, played or queued (season.rs's sim): the
/// group days you've played (without you: a day a league week since it began; `all`, or your
/// season over: every day), then the playoffs' games as their series need them
pub fn play_due(c: &mut Career, all: bool) {
    let Some(w) = get(c) else { return };
    if w.fixtures.is_empty() {
        return;
    }
    let me = c.clan.id.clone();
    let away = w.extra.get("away").is_some();
    let season_over = c.league.as_ref().is_some_and(|s| !s.ended.is_empty());
    let days = if all || (away && season_over) {
        3
    } else if away {
        let from = super::regions::get(c).map_or(0, |x| x.lan_from);
        super::regions::reached(c).saturating_sub(from) + 1
    } else {
        w.fixtures.iter().filter(|f| f.stage == "group" && (f.a == me || f.b == me) && f.score.is_some()).count() as u32
    };
    let due: Vec<usize> = w.fixtures.iter().enumerate().filter(|(_, f)| f.score.is_none() && !mine(c, f) && (f.stage != "group" || f.week <= days)).map(|(j, _)| j).collect();
    for j in due {
        super::regions::play_or_queue(c, super::regions::LAN_BASE + j);
    }
    advance(c);
}

/// A LAN game between two other clans is in (regions.rs result_in): its series, then on
pub fn game_in(c: &mut Career, j: usize) {
    let Some(mut w) = get(c) else { return };
    let Some(f) = w.fixtures.get(j).cloned() else { return };
    if f.stage != "group" {
        if let (Some(s), Some(score)) = (w.series.iter_mut().find(|s| s.id == f.stage), f.score) {
            if s.games.len() + 1 == f.week as usize && s.winner().is_none() {
                s.games.push(score);
                s.wins[if score[0] > score[1] { 0 } else { 1 }] += 1;
            }
        }
        put(c, &w);
    }
    play_due(c, false);
}

/// After one of your LAN nights: the game in, the day's other games, the next stage
pub fn after_my_night(c: &mut Career, n: &Night, o: &Outcome) {
    let Some(mut w) = get(c) else { return };
    let me = c.clan.id.clone();
    if let Some(day) = n.id.strip_prefix("lan_g").and_then(|d| d.parse::<u32>().ok()) {
        if let Some(f) = w.fixtures.iter_mut().find(|f| f.stage == "group" && f.week == day && (f.a == me || f.b == me)) {
            f.score = Some(if f.a == me { o.score } else { [o.score[1], o.score[0]] });
            f.how = o.how.clone();
        }
    } else if let Some(rest) = n.id.strip_prefix("lan_") {
        // "lan_<series>_<game>"
        let sid = rest.rsplit_once('_').map(|(s, _)| s).unwrap_or(rest).to_string();
        if let Some(s) = w.series.iter_mut().find(|s| s.id == sid) {
            let score = if s.a == me { o.score } else { [o.score[1], o.score[0]] };
            s.games.push(score);
            s.wins[if score[0] > score[1] { 0 } else { 1 }] += 1;
            // decided: the game left isn't played
            if s.winner().is_some() {
                let sid = s.id.clone();
                c.nights.retain(|x| !(x.id.starts_with(&format!("lan_{sid}_")) && x.state != "done" && x.id != n.id));
            }
        }
    }
    put(c, &w);
    play_due(c, false);
}

/// The semifinals once the groups are done, the final once both semis are, the end. A series
/// between two other clans gets its next game as a LAN game (played or queued by play_due).
fn advance(c: &mut Career) {
    let Some(mut w) = get(c) else { return };
    let me = c.clan.id.clone();
    let away = w.extra.get("away").is_some();
    let groups_done = w.fixtures.iter().any(|f| f.stage == "group") && w.fixtures.iter().filter(|f| f.stage == "group").all(|f| f.score.is_some());
    if groups_done && w.series.is_empty() {
        let (ta, tb) = (table(&w, 0), table(&w, 1));
        w.series.push(Series { id: "sf1".into(), a: ta[0].clan.clone(), b: tb[1].clan.clone(), ..Default::default() });
        w.series.push(Series { id: "sf2".into(), a: tb[0].clan.clone(), b: ta[1].clan.clone(), ..Default::default() });
        if !away && !w.series.iter().any(|s| s.a == me || s.b == me) {
            w.ended = "group".into();
        }
    }
    let semis: Vec<&Series> = w.series.iter().filter(|s| s.id.starts_with("sf")).collect();
    if semis.len() == 2 && semis.iter().all(|s| s.winner().is_some()) && !w.series.iter().any(|s| s.id == "final") {
        let (a, b) = (semis[0].winner().unwrap().to_string(), semis[1].winner().unwrap().to_string());
        if !away && w.ended.is_empty() && a != me && b != me {
            w.ended = "semi".into();
        }
        w.series.push(Series { id: "final".into(), a, b, ..Default::default() });
    }
    // the other series' next games (no veto for theirs: three maps drawn from the pool)
    let mut made = false;
    for i in 0..w.series.len() {
        let s = w.series[i].clone();
        if s.a == me || s.b == me || s.winner().is_some() || s.a.is_empty() {
            continue;
        }
        if s.maps.is_empty() {
            w.series[i].maps = drawn(c, &s.id, &[]);
        }
        let g = w.series[i].games.len();
        if g < 3 && !w.fixtures.iter().any(|f| f.stage == s.id && f.week == g as u32 + 1) {
            let map = super::map_for(&c.game, &w.series[i].maps[g]);
            w.fixtures.push(Fixture { week: g as u32 + 1, stage: s.id.clone(), a: s.a.clone(), b: s.b.clone(), map, ..Default::default() });
            made = true;
        }
    }
    if let Some(f) = w.series.iter().find(|s| s.id == "final") {
        if let Some(win) = f.winner() {
            let win = win.to_string();
            if f.a == me || f.b == me {
                w.ended = if win == me { "champions".into() } else { "final".into() };
            }
            if w.extra.get("paid").is_none() {
                let prize = if away {
                    0
                } else {
                    match w.ended.as_str() {
                        "champions" => 1000,
                        "final" => 500,
                        "semi" => 250,
                        _ => 0,
                    }
                };
                c.fund += prize;
                if prize > 0 {
                    super::money::ledger(c, json!({"key": "money.worldsPrize", "amount": prize}));
                    // (a LAN result: the semifinals or better at the LAN you went to raises the made
                    // players' cap, +15 each; budget.rs. Review item 9: nothing wrote it before)
                    let n = c.extra.get("lanResults").and_then(|v| v.as_u64()).unwrap_or(0);
                    c.extra.insert("lanResults".into(), json!(n + 1));
                }
                w.extra.insert("paid".into(), json!(prize));
                let name = c.clan_name(&win);
                w.extra.insert("champion".into(), json!(name));
                w.extra.insert("championId".into(), json!(win));
                let week = super::regions::reached(c);
                if let Some(s) = c.league.as_mut() {
                    s.news.push(season::News { week, key: "news.worldChampion".into(), args: json!({"clan": name}).as_object().cloned().unwrap_or_default() });
                }
            }
        }
    }
    put(c, &w);
    if made {
        play_due(c, false);
    }
}

/// Three maps from the pool without the struck ones, in a drawn order
fn drawn(c: &Career, key: &str, bans: &[(String, String)]) -> Vec<String> {
    let mut left: Vec<String> = POOL.iter().map(|m| m.to_string()).filter(|m| !bans.iter().any(|(_, b)| b == m)).collect();
    left.sort_by_key(|m| roll(c, &format!("{key}/{m}")));
    left.truncate(3);
    left
}

/// Your series that waits for your strike (the veto), if any
pub fn veto_open(w: &Worlds, me: &str) -> Option<Series> {
    w.series.iter().find(|s| (s.a == me || s.b == me) && s.maps.is_empty() && !s.a.is_empty()).cloned()
}

/// You strike a map; they strike theirs (the map they did worst on of what's left: their real
/// results on it, else drawn); the three left are played in a drawn order and the series' nights
/// are on
pub fn strike(c: &mut Career, map: &str, map_for: &dyn Fn(&str) -> String) -> Result<(), String> {
    let Some(mut w) = get(c) else { return Err(crate::i18n::Msg::new("career.noWorlds", "There's no LAN on.").en()) };
    let me = c.clan.id.clone();
    let Some(s) = veto_open(&w, &me) else { return Err(crate::i18n::Msg::new("career.noVeto", "There's no map veto waiting.").en()) };
    let base = |m: &str| m.trim_end_matches("_cz").to_string();
    let map = base(map);
    if !POOL.contains(&map.as_str()) || s.bans.iter().any(|(_, b)| *b == map) {
        return Err(crate::i18n::Msg::new("career.badStrike", "That map isn't in the veto.").en());
    }
    let them = if s.a == me { s.b.clone() } else { s.a.clone() };
    let mut s2 = s.clone();
    s2.bans.push((me.clone(), map));
    // theirs: of what's left, the one they lost most on this season, else drawn
    let left: Vec<String> = POOL.iter().map(|m| m.to_string()).filter(|m| !s2.bans.iter().any(|(_, b)| b == m)).collect();
    let lost_on = |m: &str| -> i64 {
        let fx = c.league.iter().flat_map(|l| l.fixtures.iter()).chain(w.fixtures.iter());
        fx.filter(|f| base(&f.map) == m && (f.a == them || f.b == them)).filter_map(|f| f.score.map(|[x, y]| if f.a == them { y as i64 - x as i64 } else { x as i64 - y as i64 })).sum()
    };
    let theirs = left.iter().max_by_key(|m| (lost_on(m), roll(c, &format!("{}{m}", s2.id)) as i64)).cloned().unwrap_or_default();
    s2.bans.push((them, theirs));
    if s2.bans.len() >= 2 {
        s2.maps = drawn(c, &s2.id, &s2.bans);
        let vs = if s2.a == me { s2.b.clone() } else { s2.a.clone() };
        let rounds = super::era::maxrounds_now(c);
        for (g, m) in s2.maps.iter().enumerate() {
            c.nights.push(Night { id: format!("lan_{}_{}", s2.id, g + 1), kind: "lan".into(), vs: vs.clone(), map: map_for(m), maxrounds: rounds, knife: true, overtime: true, state: "next".into(), ..Default::default() });
        }
    }
    if let Some(x) = w.series.iter_mut().find(|x| x.id == s2.id) {
        *x = s2;
    }
    put(c, &w);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A career whose clan just lost the Invite final
    fn finalist() -> Career {
        let mut c = super::super::new_career("c-worlds", "cstrike", 1);
        let s = c.league.as_mut().unwrap();
        // (Quick: the others' games at once; on Balanced or Full they'd wait on the hidden server)
        s.level = "quick".into();
        s.division = "invite".into();
        s.ended = "final".into();
        s.fixtures.push(Fixture { week: 10, stage: "final".into(), a: "ns".into(), b: "bh".into(), score: Some([16, 12]), map: "de_inferno".into(), ..Default::default() });
        c.fund = 500;
        c
    }

    fn play_mine(c: &mut Career, us: u32, them: u32) -> bool {
        let Some(n) = c.nights.iter().find(|n| n.kind == "lan" && n.state != "done").cloned() else { return false };
        c.night_mut(&n.id).unwrap().state = "done".into();
        after_my_night(c, &n, &Outcome { score: [us, them], ..Default::default() });
        true
    }

    #[test]
    fn the_trip_the_groups_the_veto_and_the_trophy() {
        let mut c = super::super::new_career("c-noworlds", "cstrike", 1);
        assert!(!qualified(&c) && go(&mut c, &|m| m.into()).is_err());
        let mut c = finalist();
        assert!(qualified(&c));
        c.fund = 100;
        assert!(go(&mut c, &|m| m.into()).is_err(), "can't pay the trip");
        c.fund = 500;
        go(&mut c, &|m| m.into()).unwrap();
        assert_eq!(c.fund, 500 - TRAVEL - ENTRY);
        // (K-14: the trip in the ledger)
        let last = c.extra["ledger"].as_array().unwrap().last().unwrap().clone();
        assert_eq!((last["lines"][0]["key"].as_str(), last["lines"][0]["amount"].as_i64()), (Some("money.worldsTrip"), Some(-(TRAVEL + ENTRY) as i64)));
        let w = get(&c).unwrap();
        assert!(w.groups[0].contains(&"bh".to_string()) && w.groups[1].contains(&"ns".to_string()), "the finalists apart");
        assert_eq!(w.fixtures.len(), 12);
        assert_eq!(c.nights.iter().filter(|n| n.kind == "lan").count(), 3);
        assert!(!qualified(&c), "once");
        // the six world clans are strong
        assert!(super::super::quick::strength(&season::five(&c, "wf1")) > 72.0);
        // win the group: the semifinal waits for your veto
        for _ in 0..3 {
            play_mine(&mut c, 16, 4);
        }
        let w = get(&c).unwrap();
        assert!(w.fixtures.iter().all(|f| f.score.is_some()));
        assert_eq!(table(&w, 0)[0].clan, "bh");
        let s = veto_open(&w, "bh").expect("your semifinal's veto");
        assert_eq!(s.a, "bh");
        assert!(!play_mine(&mut c, 16, 0), "no nights until the veto");
        // a strike each: three maps, drawn order, three nights
        assert!(strike(&mut c, "de_mirage", &|m| m.into()).is_err(), "not in the pool");
        strike(&mut c, "de_nuke", &|m| m.into()).unwrap();
        assert!(strike(&mut c, "de_train", &|m| m.into()).is_err(), "the veto's done");
        let s = get(&c).unwrap().series.iter().find(|s| s.a == "bh" || s.b == "bh").cloned().unwrap();
        assert_eq!((s.bans.len(), s.maps.len()), (2, 3));
        assert_eq!(s.bans[0], ("bh".to_string(), "de_nuke".to_string()));
        assert!(s.maps.iter().all(|m| !s.bans.iter().any(|(_, b)| b == m)));
        assert_eq!(c.nights.iter().filter(|n| n.id.starts_with("lan_sf")).count(), 3);
        // 2-0: the third game goes; the other semi was played; the final's veto waits
        play_mine(&mut c, 16, 10);
        play_mine(&mut c, 16, 14);
        assert_eq!(c.nights.iter().filter(|n| n.id.starts_with("lan_sf")).count(), 2);
        let w = get(&c).unwrap();
        assert!(w.series.iter().filter(|s| s.id.starts_with("sf")).all(|s| s.winner().is_some()));
        let f = veto_open(&w, "bh").expect("the final's veto");
        assert_eq!(f.id, "final");
        strike(&mut c, "de_aztec", &|m| m.into()).unwrap();
        // lose one, win two
        play_mine(&mut c, 10, 16);
        play_mine(&mut c, 16, 8);
        play_mine(&mut c, 19, 17);
        let w = get(&c).unwrap();
        assert_eq!(w.ended, "champions");
        assert_eq!(w.extra["paid"], 1000);
        assert_eq!(c.fund, 500 - TRAVEL - ENTRY + 1000);
        // review item 9: a LAN result, written where it's decided: the made players' cap +15
        assert_eq!(c.extra["lanResults"], 1);
        assert_eq!(super::super::budget::cap(&c), super::super::budget::OPEN_CAP + 60 + 15, "Invite's +60, the LAN's +15");
    }

    #[test]
    fn out_in_the_group() {
        let mut c = finalist();
        go(&mut c, &|m| m.into()).unwrap();
        for _ in 0..3 {
            play_mine(&mut c, 2, 16);
        }
        let w = get(&c).unwrap();
        assert_eq!(w.ended, "group");
        // the rest of the LAN was played without you, to a champion
        assert!(w.series.iter().all(|s| s.winner().is_some()));
        assert!(w.extra.get("champion").is_some());
        // out in the group isn't a LAN result (review item 9)
        assert!(c.extra.get("lanResults").is_none());
    }

    #[test]
    fn the_world_clans_move_with_the_rival_skill_setting() {
        let level = |setting: &str, year: u32| {
            let mut c = finalist();
            super::super::curve::set(&mut c, setting).unwrap();
            c.year = year;
            go(&mut c, &|m| m.into()).unwrap();
            let all: Vec<&Player> = c.players.iter().filter(|p| p.clan.starts_with("wf")).collect();
            assert_eq!(all.len(), 30);
            all.iter().map(|p| p.stats.aim as i32).sum::<i32>() / 30
        };
        let (g, n, s) = (level("gentle", 2004), level("normal", 2004), level("steep", 2004));
        // (the same rolls, moved: -7 and +3, give or take the 94 cap)
        assert!((n - g - 7).abs() <= 1 && (s - n - 3).abs() <= 1, "{g} {n} {s}");
        // a save that never set it plays as Normal
        let mut c = finalist();
        c.extra.remove("rivals");
        go(&mut c, &|m| m.into()).unwrap();
        assert_eq!(c.players.iter().filter(|p| p.clan.starts_with("wf")).map(|p| p.stats.aim as i32).sum::<i32>() / 30, n);
        // the world clans are made once: changing it later moves nothing made
        let mut c = finalist();
        go(&mut c, &|m| m.into()).unwrap();
        let before: Vec<u8> = c.players.iter().map(|p| p.stats.aim).collect();
        super::super::curve::set(&mut c, "gentle").unwrap();
        world_clans(&mut c);
        assert_eq!(c.players.iter().map(|p| p.stats.aim).collect::<Vec<_>>(), before);
    }
}
