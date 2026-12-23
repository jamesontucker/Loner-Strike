//! The league forum's everyday life (owner review 2026-12-22: "for the Open league forum,
//! shouldn't there be more interesting stuff happening there in the standard play?"). Before
//! this, the forum only had cheating claims (Living world Full, accuse.rs) and transfer rumors
//! (Full, transfers.rs), so on Lively and Focused it stayed empty all season.
//!
//! - **Every week** (the first of your nights in a week, more.rs): a few new threads by the
//!   league's own people, picked by who they are (the chatty post most, the hot-headed start the
//!   trash talk and the map gripes, the youngest ask the newbie questions, the warm veterans
//!   answer them), and a reply or two in the threads of the two weeks before. Open is busy (two or
//!   three a week) with the small scene: LF clan, recruiting, scrim calls, mixes and PUGs, cheap
//!   servers, configs and sens, newbie questions, map pool gripes, LAN parties, new clan sites,
//!   polls. Main has one or two a week, Premier and Invite one most weeks, without the Open-only
//!   kinds (LF clan, newbies, server ads).
//! - **From what happens**: a thread for each of your matches (the winners post it; both clans
//!   and the regulars reply: gg, salt, streaks, a ringer jab), other clans' results, your roster
//!   changes (a new clan's first roster in its own thread), promotion and sponsor talk in the
//!   second half of the season, the admins' schedule thread at the start of a season.
//! - **Light drama only**, with Drama on (Lively up): trash talk before your next match, ringer
//!   claims, the no-show dispute. Cheating claims stay where they were (accuse.rs, Full).
//! - **No repeats in a season**: an opening post or a reply is used once a season while its pool
//!   has one left (career extra "forumScene" used), a kind rests two weeks after it's used, and
//!   the posters in a new thread are all different people.
//!
//! Text: locales career `more.forum.scene.<kind>.<n>.{title,post}` and `.re.<n>` (results,
//! roster: their own shapes); the counts are below and a test checks them against the English
//! file. Nothing here asks anything; the forum is on at every Living world level ("site"). The
//! posts are written lines only (AI Conversation doesn't write the forum).
//!
//! State: career extra "forumScene" {stamp, week, used: [pool.n], recent: [{k, w}], live: [{id,
//! pool, w}], roster: [your clan's ids], start: [the division's players at the season's start]}.

use super::league::Fixture;
use super::save::{Career, Night, Outcome, Player};
use super::{events, ladder, site};
use serde_json::{json, Map, Value};

const ST: &str = "forumScene";
/// A thread's posts at most (its opening post and the replies)
const MAX_POSTS: usize = 8;

/// A weekly kind: its id, opening posts, replies, and its weight in Open, Main, Premier, Invite
/// (0: not in that division)
struct Kind {
    id: &'static str,
    n: u32,
    re: u32,
    w: [u32; 4],
}

const KINDS: &[Kind] = &[
    Kind { id: "lfClan", n: 4, re: 6, w: [3, 0, 0, 0] },
    Kind { id: "recruit", n: 4, re: 6, w: [3, 2, 0, 0] },
    Kind { id: "scrim", n: 4, re: 6, w: [4, 3, 2, 1] },
    Kind { id: "poll", n: 3, re: 6, w: [2, 2, 2, 2] },
    Kind { id: "config", n: 4, re: 6, w: [3, 2, 1, 1] },
    Kind { id: "newbie", n: 4, re: 6, w: [3, 0, 0, 0] },
    Kind { id: "server", n: 3, re: 5, w: [2, 0, 0, 0] },
    Kind { id: "mix", n: 3, re: 5, w: [3, 2, 0, 0] },
    Kind { id: "mapPool", n: 3, re: 6, w: [2, 2, 2, 2] },
    Kind { id: "lan", n: 3, re: 5, w: [2, 2, 3, 3] },
    Kind { id: "site", n: 3, re: 5, w: [2, 1, 0, 0] },
    Kind { id: "sponsor", n: 3, re: 5, w: [2, 2, 3, 3] },
    Kind { id: "promo", n: 3, re: 5, w: [3, 3, 2, 0] },
    Kind { id: "trash", n: 4, re: 6, w: [3, 3, 2, 2] },
    Kind { id: "ringer", n: 3, re: 5, w: [2, 1, 0, 0] },
    Kind { id: "otherResult", n: 3, re: 5, w: [3, 3, 3, 3] },
];
/// The admins' schedule thread: opening posts, replies
const SIGNUPS: (u32, u32) = (3, 5);
/// Your match's thread: its titles and opening posts (`result.<id>.<n>`)
const RESULT: &[(&str, u32)] = &[("title", 3), ("win", 5), ("draw", 2), ("noshow", 2), ("forfeit", 2)];
/// ... and its replies (`result.re.<id>.<n>`)
const RESULT_RE: &[(&str, u32)] = &[("winner", 6), ("gg", 4), ("salty", 5), ("crowd", 6), ("streakWon", 3), ("streakLost", 2), ("ringer", 3), ("free", 3), ("dispute", 3), ("sorry", 3), ("admin", 2)];
/// Roster news: id, opening posts (`roster.<id>.<n>.{title,post}`), replies (`roster.re.<id>.<n>`)
const ROSTER: &[(&str, u32, u32)] = &[("join", 3, 4), ("leave", 2, 3), ("newClan", 2, 3)];

fn st(c: &Career) -> Value {
    c.extra.get(ST).filter(|v| v.is_object()).cloned().unwrap_or_else(|| json!({}))
}

fn st_mut(c: &mut Career) -> &mut Value {
    let v = c.extra.entry(ST).or_insert_with(|| json!({}));
    if !v.is_object() {
        *v = json!({});
    }
    v
}

fn ids(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

fn ready(c: &Career) -> bool {
    events::feature(c, "site") && c.league.is_some()
}

/// The division's place on the ladder: 0 Open ... 3 Invite
fn division(c: &Career) -> usize {
    let d = c.league.as_ref().map(|s| s.division.as_str()).unwrap_or("");
    ladder::DIVISIONS.iter().position(|x| *x == d).unwrap_or(0)
}

// ---- how many texts a pool has, and which one ---------------------------------------------------

/// The texts in a pool: "lfClan" (opening posts), "lfClan.re", "result.win", "result.re.salty",
/// "roster.join", "roster.re.join", "signups", "signups.re"
fn pool_count(pool: &str) -> u32 {
    let parts: Vec<&str> = pool.split('.').collect();
    let n = match parts.as_slice() {
        ["result", "re", p] => RESULT_RE.iter().find(|x| x.0 == *p).map(|x| x.1),
        ["result", p] => RESULT.iter().find(|x| x.0 == *p).map(|x| x.1),
        ["roster", "re", p] => ROSTER.iter().find(|x| x.0 == *p).map(|x| x.2),
        ["roster", p] => ROSTER.iter().find(|x| x.0 == *p).map(|x| x.1),
        ["signups", "re"] => Some(SIGNUPS.1),
        ["signups"] => Some(SIGNUPS.0),
        [k, "re"] => KINDS.iter().find(|x| x.id == *k).map(|x| x.re),
        [k] => KINDS.iter().find(|x| x.id == *k).map(|x| x.n),
        _ => None,
    };
    n.unwrap_or(1).max(1)
}

fn used(c: &Career, id: &str) -> bool {
    st(c)["used"].as_array().is_some_and(|a| a.iter().any(|x| x.as_str() == Some(id)))
}

fn mark(c: &mut Career, id: &str) {
    let s = st_mut(c);
    if !s["used"].is_array() {
        s["used"] = json!([]);
    }
    if let Some(a) = s["used"].as_array_mut() {
        a.push(json!(id));
    }
}

/// Whether a pool still has a text not used this season
fn fresh(c: &Career, pool: &str) -> bool {
    (0..pool_count(pool)).any(|v| !used(c, &format!("{pool}.{v}")))
}

/// One of a pool's texts: one not used this season when there is one, never one in `not` (the
/// thread's own) while another is left. None: every text is in `not`.
fn variant(c: &mut Career, pool: &str, salt: &str, not: &[u32]) -> Option<u32> {
    let n = pool_count(pool);
    let start = events::roll(c, &format!("scene/{pool}/{salt}")) % n;
    let list: Vec<u32> = (0..n).map(|k| (start + k) % n).filter(|v| !not.contains(v)).collect();
    let v = list.iter().copied().find(|v| !used(c, &format!("{pool}.{v}"))).or_else(|| list.first().copied())?;
    mark(c, &format!("{pool}.{v}"));
    Some(v)
}

// ---- who posts --------------------------------------------------------------------------------

fn has_trait(p: &Player, t: &str) -> bool {
    p.traits.split_whitespace().any(|x| x == t)
}

/// Bots only (a co-op friend's words are their own), and nobody banned
fn may_post(p: &Player) -> bool {
    !super::coop::is_human(p) && p.extra.get("banned").is_none()
}

/// How much someone posts: the chatty a lot, the quiet a little
fn talk(p: &Player) -> u32 {
    if has_trait(p, "talk=chatty") {
        4
    } else if has_trait(p, "talk=quiet") {
        1
    } else {
        2
    }
}

#[derive(Clone, Copy)]
enum Role {
    /// anyone, the chatty first
    Any,
    /// the aggressive and the cold: trash talk, gripes, salt
    Hot,
    /// the youngest: newbie questions
    Kid,
    /// the older and warm ones: they answer the newbies
    Vet,
}

fn weight(p: &Player, r: Role) -> u32 {
    let t = talk(p);
    match r {
        Role::Any => t,
        Role::Hot => t + p.stats.aggression as u32 / 12 + (if has_trait(p, "warmth=cold") { 4 } else { 0 }),
        Role::Kid => t + 24u32.saturating_sub(p.age as u32),
        Role::Vet => t + (p.age as u32).saturating_sub(20) / 3 + (if has_trait(p, "warmth=warm") { 4 } else { 0 }) + (if p.arch == "helpful_vet" { 6 } else { 0 }),
    }
}

/// Someone of these clans, by the role (nobody in `not`)
fn who(c: &Career, clans: &[String], r: Role, salt: &str, not: &[String]) -> Option<String> {
    let list: Vec<(&Player, u32)> = c.players.iter().filter(|p| clans.contains(&p.clan) && may_post(p) && !not.contains(&p.id)).map(|p| (p, weight(p, r).max(1))).collect();
    let total: u32 = list.iter().map(|x| x.1).sum();
    if total == 0 {
        return None;
    }
    let mut at = events::roll(c, &format!("scene/who/{salt}")) % total;
    for (p, w) in list {
        if at < w {
            return Some(p.id.clone());
        }
        at -= w;
    }
    None
}

/// A clan's voice on the forum: the one with the most teamwork
fn lead(c: &Career, clan: &str, not: &[String]) -> Option<String> {
    c.players.iter().filter(|p| p.clan == clan && may_post(p) && !not.contains(&p.id)).max_by_key(|p| (p.stats.teamwork, talk(p))).map(|p| p.id.clone())
}

/// Someone looking for a clan: a candidate nobody signed, else a benchwarmer, else a kid
fn lf_poster(c: &Career, salt: &str) -> Option<String> {
    let trial = [super::tryouts::TRIAL.to_string()];
    if let Some(p) = who(c, &trial, Role::Any, salt, &[]) {
        return Some(p);
    }
    let others = others(c);
    let bench: Vec<&Player> = c.players.iter().filter(|p| p.bench && others.contains(&p.clan) && may_post(p)).collect();
    if !bench.is_empty() {
        return Some(bench[events::roll(c, &format!("scene/lf/{salt}")) as usize % bench.len()].id.clone());
    }
    who(c, &others, Role::Kid, salt, &[])
}

fn clans(c: &Career) -> Vec<String> {
    c.league.as_ref().map(|s| s.clans.clone()).unwrap_or_default()
}

/// The division's clans but yours
fn others(c: &Career) -> Vec<String> {
    clans(c).into_iter().filter(|x| *x != c.clan.id).collect()
}

fn pick_clan(c: &Career, from: &[String], salt: &str) -> Option<String> {
    (!from.is_empty()).then(|| from[events::roll(c, &format!("scene/clan/{salt}")) as usize % from.len()].clone())
}

fn tag_of(c: &Career, id: &str) -> String {
    if id == c.clan.id {
        return c.clan.tag.clone();
    }
    c.others.iter().find(|o| o.id == id).map(|o| o.tag.clone()).unwrap_or_default()
}

fn name_of(c: &Career, id: &str) -> String {
    c.player(id).map(|p| p.name.clone()).unwrap_or_default()
}

fn clan_of(c: &Career, who: &str) -> String {
    c.player(who).map(|p| p.clan.clone()).unwrap_or_default()
}

// ---- the table --------------------------------------------------------------------------------

fn strength(c: &Career, id: &str) -> f32 {
    super::quick::strength(&super::season::five(c, id))
}

/// The best clan but `not`: the table's first once games are in, else the strongest five
fn best(c: &Career, not: &str) -> String {
    let Some(s) = c.league.as_ref() else { return String::new() };
    let t = super::league::standings(&s.clans, &s.fixtures);
    if t.iter().any(|r| r.played > 0) {
        return t.iter().find(|r| r.clan != not).map(|r| r.clan.clone()).unwrap_or_default();
    }
    s.clans.iter().filter(|x| *x != not).max_by(|a, b| strength(c, a).total_cmp(&strength(c, b))).cloned().unwrap_or_default()
}

/// Your place in the table (1 = first), once half the season's games are in
fn late_place(c: &Career) -> Option<usize> {
    let s = c.league.as_ref()?;
    let t = super::league::standings(&s.clans, &s.fixtures);
    let i = t.iter().position(|r| r.clan == c.clan.id)?;
    let rr = super::season::rr(s).max(2);
    (t[i].played >= 2 && t[i].played * 2 >= rr).then_some(i + 1)
}

/// The second half of the season (anyone's games: your own may be a bye)
fn late(c: &Career) -> bool {
    let Some(s) = c.league.as_ref() else { return false };
    let reached = s.fixtures.iter().filter(|f| f.stage == "league" && f.score.is_some()).map(|f| f.week).max().unwrap_or(0);
    reached >= 2 && reached * 2 >= super::season::rr(s)
}

/// The league one up from yours, when there is one
fn up(c: &Career) -> Option<String> {
    let i = division(c);
    let top = super::custom::tier_count(c).unwrap_or(ladder::DIVISIONS.len()).min(ladder::DIVISIONS.len());
    (i + 1 < top).then(|| ladder::league_name_in(c, ladder::DIVISIONS[i + 1]))
}

/// A match of the latest week between two other clans, with a winner: (winner, loser, their
/// scores, map)
fn other_fixture(c: &Career, salt: &str) -> Option<(String, String, u32, u32, String)> {
    let s = c.league.as_ref()?;
    let me = &c.clan.id;
    let list: Vec<&Fixture> = s.fixtures.iter().filter(|f| f.score.is_some_and(|x| x[0] != x[1]) && &f.a != me && &f.b != me && f.how != "forfeit").collect();
    let top = list.iter().map(|f| f.week).max()?;
    let last: Vec<&Fixture> = list.into_iter().filter(|f| f.week == top).collect();
    let f = last[events::roll(c, &format!("scene/fx/{salt}")) as usize % last.len()];
    let [x, y] = f.score?;
    Some(if x > y { (f.a.clone(), f.b.clone(), x, y, f.map.clone()) } else { (f.b.clone(), f.a.clone(), y, x, f.map.clone()) })
}

/// Your clan's run this season after `o` (the night `id`): +3 three wins in a row, -2 two losses
fn streak(c: &Career, id: &str, o: &Outcome) -> i32 {
    let sign = |o: &Outcome| -> i32 {
        if matches!(o.how.as_str(), "noshow" | "forfeit") || o.score[0] < o.score[1] {
            -1
        } else if o.score[0] > o.score[1] {
            1
        } else {
            0
        }
    };
    let results = c.nights.iter().filter(|n| n.state == "done" && n.kind == "match" && n.id != id).filter_map(|n| n.result.as_ref()).chain(std::iter::once(o));
    let mut s = 0i32;
    for o in results {
        let r = sign(o);
        s = if r == 0 {
            0
        } else if s == 0 || r.signum() == s.signum() {
            s + r
        } else {
            r
        };
    }
    s
}

// ---- the words' arguments ---------------------------------------------------------------------

fn maps(c: &Career, salt: &str) -> (String, String) {
    let pool = super::era::pool_of(c);
    if pool.is_empty() {
        return ("de_dust2".into(), "de_inferno".into());
    }
    let n = pool.len();
    let i = events::roll(c, &format!("scene/map/{salt}")) as usize % n;
    let j = (i + 1 + events::roll(c, &format!("scene/map2/{salt}")) as usize % (n - 1).max(1)) % n;
    (pool[i].clone(), pool[j].clone())
}

/// What any of the scene's texts may name: the league, your clan, the poster's clan, the table's
/// top, your next opponent, the maps, the match rules, a server's slots and price
fn base(c: &Career, by: &str, salt: &str) -> Map<String, Value> {
    let s = c.league.as_ref();
    let me = c.clan.id.clone();
    let own = clan_of(c, by);
    let top = best(c, "");
    let other = best(c, &me);
    let next = super::season::next_opponent(c).filter(|x| *x != me).unwrap_or_else(|| other.clone());
    let (m1, m2) = maps(c, salt);
    let mr = s.and_then(|s| s.extra.get("maxrounds")).and_then(|v| v.as_u64()).unwrap_or(30) as u32;
    let h = events::roll(c, &format!("scene/num/{salt}"));
    let slots = [10, 12, 14, 16][(h % 4) as usize];
    let price = format!("${}", 12 + (h / 4) % 4 * 3);
    let mut a = Map::new();
    for (k, v) in [
        ("league", json!(s.map(|s| s.name.clone()).unwrap_or_default())),
        ("us", json!(c.clan.name)),
        ("usTag", json!(c.clan.tag)),
        ("clan", json!(c.clan_name(&own))),
        ("tag", json!(tag_of(c, &own))),
        ("top", json!(c.clan_name(&top))),
        ("topTag", json!(tag_of(c, &top))),
        ("other", json!(c.clan_name(&other))),
        ("otherTag", json!(tag_of(c, &other))),
        ("next", json!(c.clan_name(&next))),
        ("nextTag", json!(tag_of(c, &next))),
        ("map", json!(m1)),
        ("map2", json!(m2)),
        ("mr", json!(mr / 2)),
        ("win", json!(mr / 2 + 1)),
        ("slots", json!(slots)),
        ("price", json!(price)),
    ] {
        a.insert(k.into(), v);
    }
    a
}

/// One post's arguments: the thread's, with its own sens, dpi and clan pick
fn post_args(c: &Career, base: &Map<String, Value>, salt: &str) -> Value {
    let mut a = base.clone();
    let h = events::roll(c, &format!("scene/post/{salt}"));
    a.insert("sens".into(), json!(format!("{:.1}", 1.2 + (h % 36) as f32 / 10.0)));
    let dpi = if (h / 36) % 3 == 0 { 800 } else { 400 };
    a.insert("dpi".into(), json!(dpi));
    let cl = clans(c);
    if !cl.is_empty() {
        a.insert("pick".into(), json!(c.clan_name(&cl[(h / 108) as usize % cl.len()])));
    }
    Value::Object(a)
}

// ---- threads ----------------------------------------------------------------------------------

/// A thread's id: "sc-<year>-<season>-<week>-<what>" (abs_week is the same in spring and summer;
/// site.rs drops the "sc" ones first)
fn tid(c: &Career, what: &str) -> String {
    format!("sc-{}-{}-{}-{what}", c.year, c.season, c.week)
}

fn thread_of(c: &Career, id: &str) -> Option<Value> {
    c.extra.get("forum").and_then(|v| v.as_array()).and_then(|a| a.iter().find(|t| t["id"] == json!(id))).cloned()
}

/// The texts of `pool` already in the thread
fn in_thread(c: &Career, id: &str, pool: &str) -> Vec<u32> {
    let pre = format!("more.forum.scene.{pool}.");
    thread_of(c, id).and_then(|t| t["posts"].as_array().cloned()).map(|p| p.iter().filter_map(|x| x["key"].as_str()?.strip_prefix(pre.as_str())?.parse::<u32>().ok()).collect::<Vec<u32>>()).unwrap_or_default()
}

/// A reply in a thread from `pool` (not one already in it), with its own arguments (`extra`; the
/// page reads the thread's for the rest). False when the thread is full or the pool is used up
/// in it.
fn say(c: &mut Career, id: &str, pool: &str, by: &str, extra: &Map<String, Value>, salt: &str) -> bool {
    let full = thread_of(c, id).and_then(|t| t["posts"].as_array().map(|p| p.len())).is_none_or(|n| n >= MAX_POSTS);
    if full {
        return false;
    }
    let not = in_thread(c, id, pool);
    let Some(v) = variant(c, pool, salt, &not) else { return false };
    let a = post_args(c, extra, salt);
    site::forum(c, id, by, &format!("more.forum.scene.{pool}.{v}"), a);
    true
}

/// A thread the next weeks may come back to (a reply from `pool`); the kind rests two weeks
fn remember(c: &mut Career, kind: &str, id: &str, pool: &str, w: u32) {
    let s = st_mut(c);
    for k in ["recent", "live"] {
        if !s[k].is_array() {
            s[k] = json!([]);
        }
    }
    if let Some(a) = s["recent"].as_array_mut() {
        a.push(json!({"k": kind, "w": w}));
        a.retain(|x| x["w"].as_u64().is_some_and(|x| x as u32 + 3 > w));
    }
    if let Some(a) = s["live"].as_array_mut() {
        a.push(json!({"id": id, "pool": pool, "w": w}));
        let n = a.len();
        if n > 12 {
            a.drain(..n - 12);
        }
    }
}

/// How many replies a new thread gets: Open is busier
fn replies(c: &Career, salt: &str) -> u32 {
    let r = events::roll(c, &format!("scene/replies/{salt}"));
    if division(c) == 0 {
        2 + r % 2
    } else {
        1 + r % 2
    }
}

/// Whether a weekly kind can go up this week
fn eligible(c: &Career, k: &Kind, w: u32) -> bool {
    if !fresh(c, k.id) {
        return false;
    }
    let rested = st(c)["recent"].as_array().is_none_or(|a| !a.iter().any(|x| x["k"].as_str() == Some(k.id) && x["w"].as_u64().is_some_and(|x| x as u32 + 2 >= w)));
    if !rested {
        return false;
    }
    let me = c.clan.id.clone();
    match k.id {
        "sponsor" => late(c),
        "promo" => late_place(c).is_some_and(|p| p <= 2) && up(c).is_some(),
        "trash" => events::on(c, "drama") && super::season::next_opponent(c).is_some_and(|x| x != me && clans(c).contains(&x)),
        "ringer" => events::on(c, "drama") && other_fixture(c, "check").is_some(),
        "otherResult" => other_fixture(c, "check").is_some(),
        _ => true,
    }
}

/// How many new threads this week: Open two or three, Main one or two, above one most weeks;
/// the event frequency moves it by one, Focused keeps one
fn how_many(c: &Career) -> u32 {
    let r = events::roll(c, "scene/count");
    let d = division(c);
    let mut n = match d {
        0 => 2 + r % 2,
        1 => 1 + r % 2,
        _ => u32::from(r % 100 < 70),
    };
    match events::freq(c) {
        "few" => n = n.saturating_sub(1).max(u32::from(d == 0)),
        "lots" => n += 1,
        _ => {}
    }
    if events::preset(c) == "focused" {
        n = n.min(1);
    }
    n
}

fn choose(c: &Career, w: u32, i: u32, done: &[&str]) -> Option<&'static Kind> {
    let d = division(c).min(3);
    let list: Vec<&'static Kind> = KINDS.iter().filter(|k| k.w[d] > 0 && !done.contains(&k.id) && eligible(c, k, w)).collect();
    let total: u32 = list.iter().map(|k| k.w[d]).sum();
    if total == 0 {
        return None;
    }
    let mut at = events::roll(c, &format!("scene/kind/{i}")) % total;
    for k in list {
        if at < k.w[d] {
            return Some(k);
        }
        at -= k.w[d];
    }
    None
}

/// A weekly kind's new thread: its opener (by who they are), the opening post and the replies
fn start(c: &mut Career, k: &Kind, w: u32) -> Option<()> {
    let id = tid(c, k.id);
    let me = c.clan.id.clone();
    let others = others(c);
    let mut extra = Map::new();
    let by = match k.id {
        "lfClan" => lf_poster(c, &id),
        "recruit" | "scrim" | "site" => pick_clan(c, &others, &id).and_then(|cl| lead(c, &cl, &[])),
        "newbie" => who(c, &others, Role::Kid, &id, &[]),
        "mapPool" => who(c, &others, Role::Hot, &id, &[]),
        "trash" => {
            let nx = super::season::next_opponent(c).filter(|x| *x != me)?;
            who(c, &[nx], Role::Hot, &id, &[])
        }
        "ringer" | "otherResult" => {
            let (wc, lc, ws, ls, map) = other_fixture(c, &id)?;
            for (key, v) in [("fw", json!(c.clan_name(&wc))), ("fwTag", json!(tag_of(c, &wc))), ("fl", json!(c.clan_name(&lc))), ("flTag", json!(tag_of(c, &lc))), ("fws", json!(ws)), ("fls", json!(ls)), ("fmap", json!(map))] {
                extra.insert(key.into(), v);
            }
            if k.id == "ringer" {
                who(c, &[lc], Role::Hot, &id, &[])
            } else {
                lead(c, &wc, &[])
            }
        }
        "sponsor" => {
            let subject = if late_place(c).is_some_and(|p| p <= 2) { me.clone() } else { best(c, "") };
            extra.insert("sClan".into(), json!(c.clan_name(&subject)));
            extra.insert("sTag".into(), json!(tag_of(c, &subject)));
            let pool: Vec<String> = others.iter().filter(|x| **x != subject).cloned().collect();
            who(c, &pool, Role::Any, &id, &[])
        }
        "promo" => {
            extra.insert("up".into(), json!(up(c)?));
            who(c, &others, Role::Any, &id, &[])
        }
        _ => who(c, &others, Role::Any, &id, &[]),
    }?;
    let v = variant(c, k.id, &id, &[])?;
    let mut args = base(c, &by, &id);
    args.extend(extra);
    let a = post_args(c, &args, &format!("{id}/0"));
    site::thread(c, &id, &format!("more.forum.scene.{}.{v}.title", k.id), &by, &format!("more.forum.scene.{}.{v}.post", k.id), a);
    let pool = format!("{}.re", k.id);
    let everyone = clans(c);
    let mut posters = vec![by];
    for j in 0..replies(c, &id) {
        let salt = format!("{id}/r{j}");
        // (a newbie's question: a veteran answers first)
        let role = if k.id == "newbie" && j == 0 { Role::Vet } else { Role::Any };
        let Some(p) = who(c, &everyone, role, &salt, &posters) else { break };
        if !say(c, &id, &pool, &p, &Map::new(), &salt) {
            break;
        }
        posters.push(p);
    }
    remember(c, k.id, &id, &pool, w);
    Some(())
}

/// Last weeks' threads: one or two get a new reply
fn follow_ups(c: &mut Career, w: u32) {
    let live: Vec<Value> = st(c)["live"].as_array().cloned().unwrap_or_default();
    let pct = if division(c) == 0 { 55 } else { 35 };
    let everyone = clans(c);
    let mut done = 0;
    for l in live.iter().rev() {
        if done >= 2 {
            break;
        }
        let (Some(id), Some(pool), Some(at)) = (l["id"].as_str(), l["pool"].as_str(), l["w"].as_u64()) else { continue };
        let at = at as u32;
        if at >= w || at + 2 < w || events::roll(c, &format!("scene/bump/{id}")) % 100 >= pct {
            continue;
        }
        let Some(t) = thread_of(c, id) else { continue };
        let last = t["posts"].as_array().and_then(|p| p.last()).and_then(|p| p["who"].as_str()).unwrap_or("").to_string();
        let salt = format!("{id}/b{w}");
        let Some(p) = who(c, &everyone, Role::Any, &salt, &[last]) else { continue };
        if say(c, id, pool, &p, &Map::new(), &salt) {
            done += 1;
        }
    }
}

/// Your clan's roster against last week's: a thread for who joined (a new clan's whole first
/// roster) or left
fn roster(c: &mut Career, w: u32) {
    let me = c.clan.id.clone();
    let now: Vec<String> = c.players.iter().filter(|p| p.clan == me).map(|p| p.id.clone()).collect();
    let before = st(c).get("roster").filter(|v| v.is_array()).map(ids);
    st_mut(c)["roster"] = json!(now);
    let Some(before) = before else { return };
    let joined: Vec<String> = now.iter().filter(|x| !before.contains(x)).cloned().collect();
    let left: Vec<String> = before.iter().filter(|x| !now.contains(x) && c.player(x).is_some()).cloned().collect();
    let (sub, subject) = if before.len() < 3 && joined.len() >= 3 {
        ("newClan", joined[0].clone())
    } else if let Some(j) = joined.first() {
        ("join", j.clone())
    } else if let Some(l) = left.first() {
        ("leave", l.clone())
    } else {
        return;
    };
    let id = tid(c, "roster");
    let pool = format!("roster.{sub}");
    let Some(v) = variant(c, &pool, &id, &[]) else { return };
    let by = lead(c, &me, &[subject.clone()]).or_else(|| lead(c, &me, &[])).unwrap_or_else(|| "*".into());
    let mut args = base(c, &by, &id);
    args.insert("name".into(), json!(name_of(c, &subject)));
    args.insert("names".into(), json!(now.iter().map(|x| name_of(c, x)).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ")));
    let a = post_args(c, &args, &format!("{id}/0"));
    site::thread(c, &id, &format!("more.forum.scene.{pool}.{v}.title"), &by, &format!("more.forum.scene.{pool}.{v}.post"), a);
    let re = format!("roster.re.{sub}");
    let others = others(c);
    let mut posters = vec![by];
    for j in 0..replies(c, &id).min(2) {
        let salt = format!("{id}/r{j}");
        let Some(p) = who(c, &others, Role::Any, &salt, &posters) else { break };
        if !say(c, &id, &re, &p, &Map::new(), &salt) {
            break;
        }
        posters.push(p);
    }
    remember(c, "roster", &id, &re, w);
}

/// A new season: the used texts start over, the rosters are noted, and the admins post the
/// schedule; then the first week's threads
pub fn season_start(c: &mut Career) {
    if !ready(c) {
        return;
    }
    let stamp = format!("{}-{}", c.season, c.year);
    // (a career with its own clan starts its first season twice, the second time with its own
    // league: the first one's threads go)
    if st(c)["stamp"].as_str() == Some(stamp.as_str()) {
        if let Some(a) = c.extra.get_mut("forum").and_then(|v| v.as_array_mut()) {
            a.retain(|t| !t["id"].as_str().is_some_and(|s| s.starts_with("sc")));
        }
    }
    let me = c.clan.id.clone();
    let div = clans(c);
    let roster: Vec<String> = c.players.iter().filter(|p| p.clan == me).map(|p| p.id.clone()).collect();
    let start: Vec<String> = c.players.iter().filter(|p| div.contains(&p.clan)).map(|p| p.id.clone()).collect();
    *st_mut(c) = json!({"stamp": stamp, "used": [], "recent": [], "live": [], "roster": roster, "start": start});
    let w = events::abs_week(c);
    let id = tid(c, "signups");
    if let Some(v) = variant(c, "signups", &id, &[]) {
        let args = base(c, "admin", &id);
        let a = post_args(c, &args, &format!("{id}/0"));
        site::thread(c, &id, &format!("more.forum.scene.signups.{v}.title"), "admin", &format!("more.forum.scene.signups.{v}.post"), a);
        let mut posters: Vec<String> = vec![];
        for j in 0..replies(c, &id) {
            let salt = format!("{id}/r{j}");
            let Some(p) = who(c, &div, Role::Any, &salt, &posters) else { break };
            if !say(c, &id, "signups.re", &p, &Map::new(), &salt) {
                break;
            }
            posters.push(p);
        }
        remember(c, "signups", &id, "signups.re", w);
    }
    week(c);
}

/// The week's forum (once a week, the first of your nights in it): roster news, replies in last
/// weeks' threads, the new threads
pub fn week(c: &mut Career) {
    if !ready(c) {
        return;
    }
    let w = events::abs_week(c);
    if st(c)["week"].as_u64() == Some(w as u64) {
        return;
    }
    st_mut(c)["week"] = json!(w);
    roster(c, w);
    follow_ups(c, w);
    let mut done: Vec<&str> = Vec::new();
    for i in 0..how_many(c) {
        let Some(k) = choose(c, w, i, &done) else { break };
        done.push(k.id);
        let _ = start(c, k, w);
    }
}

/// A reply in your match's thread by someone of `clans` (not anyone in it already)
fn reply(c: &mut Career, id: &str, clans: &[String], role: Role, pool: &str, tag: &str, posters: &mut Vec<String>) {
    let salt = format!("{id}/{tag}");
    if let Some(p) = who(c, clans, role, &salt, posters) {
        if say(c, id, pool, &p, &Map::new(), &salt) {
            posters.push(p);
        }
    }
}

/// A seeded 0-99 for your match's thread
fn chance(c: &Career, id: &str, k: &str) -> u32 {
    events::roll(c, &format!("scene/result/{id}/{k}")) % 100
}

/// After one of your matches (a league match, a cup game, the LAN): its thread. The winners post
/// it (the admins for a no-show or a forfeit); the losers reply (gg, or salt from the hot-headed
/// with Drama on), the winners gloat, the regulars chip in, a streak gets named, and with Drama
/// on a ringer jab or the no-show dispute.
pub fn after_night(c: &mut Career, n: &Night, o: &Outcome) {
    if !ready(c) || !matches!(n.kind.as_str(), "match" | "cup" | "lan") || n.vs.is_empty() {
        return;
    }
    let w = events::abs_week(c);
    let id = tid(c, &format!("r-{}", n.id));
    if thread_of(c, &id).is_some() {
        return;
    }
    let me = c.clan.id.clone();
    let vs = n.vs.clone();
    let given = matches!(o.how.as_str(), "noshow" | "forfeit");
    let (us, them) = (o.score[0], o.score[1]);
    let draw = us == them && !given;
    let won = us > them && !given;
    let (wc, lc, ws, ls) = if won || draw { (me.clone(), vs.clone(), us, them) } else { (vs.clone(), me.clone(), them, us) };
    let side = if wc == me { 0 } else { 1 };
    let top = o.teams[side].iter().filter(|l| !l.id.is_empty()).max_by_key(|l| l.k);
    let star = top.map(|l| l.name.clone()).unwrap_or_default();
    let star_id = top.map(|l| l.id.clone()).unwrap_or_default();
    let drama = events::on(c, "drama");
    let mut args = base(c, "", &id);
    for (k, v) in [("w", json!(c.clan_name(&wc))), ("wTag", json!(tag_of(c, &wc))), ("l", json!(c.clan_name(&lc))), ("lTag", json!(tag_of(c, &lc))), ("ws", json!(ws)), ("ls", json!(ls)), ("star", json!(star)), ("map", json!(o.map))] {
        args.insert(k.into(), v);
    }
    let (title, opener) = if given {
        (format!("more.forum.scene.result.{}", if o.how == "noshow" { "titleNoshow" } else { "titleForfeit" }), "admin".to_string())
    } else {
        let Some(t) = variant(c, "result.title", &id, &[]) else { return };
        (format!("more.forum.scene.result.title.{t}"), lead(c, &wc, &[]).unwrap_or_else(|| "*".into()))
    };
    let pool = if given {
        format!("result.{}", o.how)
    } else if draw {
        "result.draw".into()
    } else {
        "result.win".into()
    };
    let Some(v) = variant(c, &pool, &id, &[]) else { return };
    let a = post_args(c, &args, &format!("{id}/0"));
    site::thread(c, &id, &title, &opener, &format!("more.forum.scene.{pool}.{v}"), a);
    let mut posters = vec![opener];
    let none = Map::new();
    if given {
        reply(c, &id, &[wc.clone()], Role::Any, "result.re.free", "free", &mut posters);
        if drama {
            reply(c, &id, &[me.clone()], Role::Hot, "result.re.dispute", "dispute", &mut posters);
            let salt = format!("{id}/admin");
            if say(c, &id, "result.re.admin", "admin", &none, &salt) {
                posters.push("admin".into());
            }
        } else {
            reply(c, &id, &[me.clone()], Role::Any, "result.re.sorry", "sorry", &mut posters);
        }
    } else if draw {
        reply(c, &id, &[wc.clone(), lc.clone()], Role::Any, "result.re.crowd", "draw", &mut posters);
    } else {
        // the losers: gg, or salt from a hot head (Drama on)
        if let Some(p) = who(c, &[lc.clone()], Role::Hot, &format!("{id}/loser"), &posters) {
            let hot = c.player(&p).is_some_and(|x| x.stats.aggression >= 65 || has_trait(x, "warmth=cold"));
            let salty = drama && hot && chance(c, &id, "salty") < 70;
            if say(c, &id, if salty { "result.re.salty" } else { "result.re.gg" }, &p, &none, &format!("{id}/loser")) {
                posters.push(p);
            }
        }
        if chance(c, &id, "winner") < 75 {
            reply(c, &id, &[wc.clone()], Role::Any, "result.re.winner", "winner", &mut posters);
        }
        // (a ringer jab: the winners' star new this season, or now and then just salt)
        let start = ids(&st(c)["start"]);
        let new_star = !star_id.is_empty() && c.player(&star_id).is_some() && !start.contains(&star_id);
        let jab = if new_star { 50 } else { 10 };
        if drama && !star.is_empty() && chance(c, &id, "ringer") < jab {
            reply(c, &id, &[lc.clone()], Role::Hot, "result.re.ringer", "ringer", &mut posters);
        }
    }
    // the regulars
    let crowd: Vec<String> = clans(c).into_iter().filter(|x| *x != wc && *x != lc).collect();
    let k = if division(c) == 0 { 1 + chance(c, &id, "crowd") % 2 } else { chance(c, &id, "crowd") % 2 };
    for j in 0..k {
        reply(c, &id, &crowd, Role::Any, "result.re.crowd", &format!("crowd{j}"), &mut posters);
    }
    // a streak (yours) gets named
    let s = if n.kind == "match" { streak(c, &n.id, o) } else { 0 };
    if s.abs() >= 3 {
        let mut sa = Map::new();
        sa.insert("streak".into(), json!(s.abs()));
        sa.insert("sTag".into(), json!(c.clan.tag));
        let pool = if s > 0 { "result.re.streakWon" } else { "result.re.streakLost" };
        let salt = format!("{id}/streak");
        if let Some(p) = who(c, &crowd, Role::Any, &salt, &posters) {
            say(c, &id, pool, &p, &sa, &salt);
        }
    }
    remember(c, "result", &id, "result.re.crowd", w);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words() -> Value {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/src/locales/en/career.json");
        serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
    }

    fn count_in(v: &Value) -> u32 {
        v.as_object().map_or(0, |o| o.keys().filter(|k| k.parse::<u32>().is_ok()).count() as u32)
    }

    /// Every pool's count is the English file's, and every text is there
    #[test]
    fn counts_match_the_english_file() {
        let w = words();
        let s = &w["more"]["forum"]["scene"];
        for k in KINDS.iter().map(|k| (k.id, k.n, k.re)).chain([("signups", SIGNUPS.0, SIGNUPS.1)]) {
            assert_eq!(count_in(&s[k.0]), k.1, "{}", k.0);
            assert_eq!(count_in(&s[k.0]["re"]), k.2, "{}.re", k.0);
            for v in 0..k.1 {
                assert!(s[k.0][v.to_string()]["title"].is_string() && s[k.0][v.to_string()]["post"].is_string(), "{}.{v}", k.0);
            }
            assert_eq!(pool_count(k.0), k.1);
            assert_eq!(pool_count(&format!("{}.re", k.0)), k.2);
        }
        for (p, n) in RESULT {
            assert_eq!(count_in(&s["result"][p]), *n, "result.{p}");
        }
        assert!(s["result"]["titleNoshow"].is_string() && s["result"]["titleForfeit"].is_string());
        for (p, n) in RESULT_RE {
            assert_eq!(count_in(&s["result"]["re"][p]), *n, "result.re.{p}");
        }
        for (p, n, r) in ROSTER {
            assert_eq!(count_in(&s["roster"][p]), *n, "roster.{p}");
            assert_eq!(count_in(&s["roster"]["re"][p]), *r, "roster.re.{p}");
        }
        // (each kind has its line under the thread's title)
        for k in KINDS.iter().map(|k| k.id).chain(["result", "roster", "signups"]) {
            assert!(w["moreLeague"]["thread"]["sub"][k].is_string(), "moreLeague.thread.sub.{k}");
        }
    }

    fn posts(c: &Career) -> Vec<(String, String, String)> {
        let mut out = vec![];
        for t in c.extra.get("forum").and_then(|v| v.as_array()).cloned().unwrap_or_default() {
            for p in t["posts"].as_array().cloned().unwrap_or_default() {
                out.push((t["id"].as_str().unwrap_or("").to_string(), p["who"].as_str().unwrap_or("").to_string(), p["key"].as_str().unwrap_or("").to_string()));
            }
        }
        out
    }

    /// A season on Lively in the Open: threads every week, real people, no text twice, no
    /// cheating claims; Premier quieter and without the Open-only kinds
    #[test]
    fn a_season_of_open_forum() {
        let mut c = crate::career::new_career("scene1", "cstrike", 1);
        assert!(c.extra.get("forum").and_then(|v| v.as_array()).is_some_and(|a| !a.is_empty()), "the schedule thread and the first week's at the start");
        let rr = super::super::season::rr(c.league.as_ref().unwrap());
        let mut per_week = vec![];
        for wk in 2..=rr + 1 {
            c.week = wk;
            // (the other clans' games of the week before are in)
            let s = c.league.as_mut().unwrap();
            for f in s.fixtures.iter_mut().filter(|f| f.week + 1 == wk && f.stage == "league") {
                f.score = Some([16, 9 + wk % 5]);
            }
            week(&mut c);
            let vs = c.league.as_ref().unwrap().clans[1].clone();
            let n = Night { id: format!("w{}", wk - 1), kind: "match".into(), vs, ..Default::default() };
            let o = Outcome { score: [16, 12], map: "de_dust2".into(), ..Default::default() };
            after_night(&mut c, &n, &o);
            // (threads begun this week: the forum keeps its newest, older ones drop off)
            per_week.push(c.extra["forum"].as_array().unwrap().iter().filter(|t| t["posts"][0]["when"]["week"] == json!(wk)).count());
        }
        assert!(per_week.iter().all(|&n| n >= 2), "Open: two threads a week at least (one is your match's): {per_week:?}");
        let all = posts(&c);
        // real posters: the league's people or the admins
        for (_, who, key) in &all {
            assert!(who == "admin" || who == "*" || c.player(who).is_some(), "{who} {key}");
            assert!(!key.contains("claim"), "no cheating claims on Lively: {key}");
        }
        // no opening post twice
        let opening: Vec<&String> = all.iter().filter(|(_, _, k)| k.ends_with(".post")).map(|(_, _, k)| k).collect();
        let mut seen = std::collections::BTreeSet::new();
        for k in &opening {
            assert!(seen.insert(k.to_string()), "{k} twice in a season");
        }
        // no line twice in one thread
        for t in c.extra["forum"].as_array().unwrap() {
            let p = t["posts"].as_array().unwrap();
            let keys: Vec<&str> = p.iter().map(|x| x["key"].as_str().unwrap()).collect();
            let set: std::collections::BTreeSet<&str> = keys.iter().copied().collect();
            assert_eq!(set.len(), keys.len(), "{}", t["id"]);
            assert!(p.len() <= MAX_POSTS);
        }
        // the args every text may use are there
        let t = &c.extra["forum"].as_array().unwrap()[0];
        for k in ["league", "us", "usTag", "map", "map2", "top", "pick", "sens"] {
            assert!(t["args"].get(k).is_some(), "{k}");
        }
        // Premier: quieter, no LF clan / newbie / server ads
        let mut p = crate::career::new_career("scene2", "cstrike", 1);
        p.league.as_mut().unwrap().division = "premier".into();
        p.extra.remove("forum");
        p.extra.remove(ST);
        season_start(&mut p);
        let mut total = 0;
        for wk in 2..=8 {
            p.week = wk;
            let before = p.extra.get("forum").and_then(|v| v.as_array()).map_or(0, |a| a.len());
            week(&mut p);
            total += p.extra.get("forum").and_then(|v| v.as_array()).map_or(0, |a| a.len()) - before;
        }
        assert!(total <= 7, "Premier: one a week at most: {total}");
        for (_, _, key) in posts(&p) {
            assert!(!key.contains(".lfClan.") && !key.contains(".newbie.") && !key.contains(".server."), "{key}");
        }
    }

    /// The no-show's thread: the admins post it; with Drama on your side disputes it
    #[test]
    fn a_no_show_and_drama() {
        let mut c = crate::career::new_career("scene3", "cstrike", 1);
        let vs = c.league.as_ref().unwrap().clans[1].clone();
        let n = Night { id: "w1".into(), kind: "match".into(), vs, ..Default::default() };
        let o = Outcome { score: [0, 16], map: "de_nuke".into(), how: "noshow".into(), ..Default::default() };
        after_night(&mut c, &n, &o);
        let all = posts(&c);
        let mine: Vec<&(String, String, String)> = all.iter().filter(|p| p.0.contains("-r-")).collect();
        assert_eq!(mine[0].1, "admin");
        assert!(mine[0].2.starts_with("more.forum.scene.result.noshow."));
        assert!(mine.iter().any(|p| p.2.contains("result.re.dispute")), "Lively: the dispute");
        // Focused: no drama, the forum still lives
        let mut f = crate::career::new_career("scene4", "cstrike", 1);
        events::set_world(&mut f, "focused", &serde_json::Map::new()).unwrap();
        after_night(&mut f, &n, &o);
        let all = posts(&f);
        assert!(all.iter().any(|p| p.2.contains("result.re.sorry")) && !all.iter().any(|p| p.2.contains("dispute")));
    }
}
