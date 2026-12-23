//! Your own clan and its tryouts (CAREER-PLAN.md 2.1, Slice 4).
//!
//! - **Create**: name, tag and tag style, home region, crest colors; you start in the CXL (the
//!   pre-made league) with $60 in the fund and nobody but you.
//! - **Candidates** from #findclan: eight people with a line and sometimes a condition (only if
//!   he starts, only as the AWPer, a fee). You don't know their numbers: you see ranges until you
//!   read a report (narrower ranges and what he's good at) or hold a **tryout night**.
//! - **Tryout night**: a short real game, 2v2 on the week's map, him on your side against two of
//!   the sparring clan. Play it with him, watch it, or skip it (bots on the hidden server, or the
//!   quick model on Quick). Afterwards you know his real numbers and how he did.
//! - **Signing**: the condition has to hold; the first four you sign start, the fifth sits on the
//!   bench. A clan needs four besides you before its first night.
//!
//! Candidates are players with the clan "trial" in the save, so everything that reads players
//! (the night's files, the result, people.rs) works for them too.

use super::save::{Career, Clan, Night, Player, Stats};
use serde_json::{json, Value};

/// The clan id of candidates who haven't signed
pub const TRIAL: &str = "trial";
/// Your own clan's id
pub const OWN: &str = "own";
/// Players besides you a clan needs before its first night
pub const NEED: usize = 4;
/// Players besides you a clan can have: eight members in all (you and four start, three on the
/// bench; only five play a night, and a bench that rarely plays gets restless: people.rs
/// bench_after_match)
pub const MAX: usize = 7;
/// A Custom world career may keep a bigger roster
pub const MAX_CUSTOM: usize = 11;

/// Players besides you this career's clan can have
pub fn max(c: &Career) -> usize {
    if super::budget::custom_world(c) {
        MAX_CUSTOM
    } else if super::coop::is_on(c) {
        // (co-op: room for 5 people and a full five of bots: coop/mod.rs)
        super::coop::MAX_COOP
    } else {
        MAX
    }
}

/// Whether the roster is full (signing, poaching and imports check it)
pub fn full(c: &Career) -> bool {
    signed(c) >= max(c)
}

pub fn full_msg(c: &Career) -> String {
    crate::i18n::Msg::new("career.rosterFull", "Your roster is full: {{n}} members (five play, the rest on the bench).").arg("n", max(c) + 1).en()
}
/// A candidate's fee, when he asks for one
pub const FEE: i32 = 15;

/// Tag styles of the era (how the tag goes on a name)
/// (the Clan tab offers the first six, as the v5 mockup; "(tag)" stays for clans that have it)
pub const TAG_STYLES: &[&str] = &["[tag]", "tag|", "-=tag=-", "tag.", "{tag}", "~tag~", "(tag)"];
/// Home countries to pick from (each in one of the world's seven regions, regions.rs; the first
/// twelve were 1.x's, the rest came with regions)
pub const REGIONS: &[&str] = &["us", "uk", "de", "se", "fi", "pl", "fr", "nl", "dk", "br", "ru", "au", "ca", "es", "ar", "cl", "ua", "kr", "cn", "jp", "za", "tr", "eg", "nz"];

/// Handles for candidates (made up, real-feeling and easy to give orders to by name; the first eight
/// not taken in this career are used)
const HANDLES: &[&str] = &[
    "Riggs", "Cobalt", "Pike", "Hopper", "Exo", "Frey", "Dov", "Mercer", "Kip", "Ruckus", "Lazer", "Wren", "Flint", "Jax", "Clyde", "Banks",
    "Mace", "Hugo", "Nolan", "Knox", "Vin", "Zed", "Rudy", "Boyd",
];
/// The positions the eight cover (the first five: one of each)
const POSITIONS: &[&str] = &["entry", "awp", "support", "lurk", "anchor", "entry", "support", "lurk"];
/// Conditions (tryouts.cond.*): "" none
const CONDITIONS: &[&str] = &["", "awp", "", "starter", "fee", "", "starter", ""];

/// A seeded number from the career, a candidate and a key
fn roll(c: &Career, who: &str, key: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in c.seed().bytes().chain(who.bytes()).chain(key.bytes()) {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    (h ^ (h >> 15)).wrapping_mul(2246822519)
}

/// The tag as it goes on a name ("[OWN]", "OWN|"...)
pub fn styled_tag(tag: &str, style: &str) -> String {
    let style = if TAG_STYLES.contains(&style) { style } else { TAG_STYLES[0] };
    style.replace("tag", tag)
}

/// Your clan from the creation form (cleaned: lengths, characters the files can carry)
pub fn own_clan(name: &str, tag: &str, style: &str, region: &str, colors: &[String]) -> Result<Clan, String> {
    let name: String = super::night::safe_name(name).trim().chars().take(24).collect();
    let tag: String = super::night::safe_name(tag).chars().filter(|c| !c.is_whitespace()).take(5).collect();
    if name.chars().count() < 2 {
        return Err(crate::i18n::Msg::new("career.nameShort", "Give your clan a name (two letters at least).").en());
    }
    if tag.is_empty() {
        return Err(crate::i18n::Msg::new("career.tagEmpty", "Give your clan a tag (up to five letters).").en());
    }
    let region = if REGIONS.contains(&region) { region } else { "us" };
    let mut clan = Clan { id: OWN.into(), name, tag, region: region.into(), ..Default::default() };
    clan.extra.insert("tagStyle".into(), json!(if TAG_STYLES.contains(&style) { style } else { TAG_STYLES[0] }));
    // crest colors: #rrggbb only
    let ok = |s: &String| s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit());
    let cols: Vec<String> = colors.iter().filter(|s| ok(s)).take(3).cloned().collect();
    if cols.len() == 3 {
        clan.extra.insert("colors".into(), json!(cols));
    }
    Ok(clan)
}

/// The eight candidates for a new clan (seeded by the career: the same eight every time)
/// Eight different names nobody in the career has: the era handles still free, stepping through
/// them from `seed`, then made ones (a handle and a number) once they run out. (L-03: the step of 5
/// gave the same four names twice once 20, 15, 10 or 5 were left, and none left was a panic.)
fn eight_names(taken: &[String], seed: usize) -> Vec<String> {
    let free: Vec<&str> = HANDLES.iter().copied().filter(|h| !taken.contains(&h.to_lowercase())).collect();
    let mut out: Vec<String> = Vec::new();
    if !free.is_empty() {
        let start = seed % free.len();
        // (a step that visits every name: 5 when it shares nothing with how many are left)
        let step = if free.len() % 5 == 0 { 1 } else { 5 };
        for k in 0..free.len().min(8) {
            out.push(free[(start + k * step) % free.len()].to_string());
        }
    }
    let mut n = 2;
    let mut k = seed;
    while out.len() < 8 {
        let made = format!("{}{n}", HANDLES[k % HANDLES.len()]);
        k += 1;
        if k % HANDLES.len() == seed % HANDLES.len() {
            n += 1;
        }
        if !taken.contains(&made.to_lowercase()) && !out.iter().any(|o| o.eq_ignore_ascii_case(&made)) {
            out.push(made);
        }
    }
    out
}

pub fn candidates(c: &Career) -> Vec<Player> {
    // (names in the league are taken; the candidates' own aren't, so it's the same eight every time)
    let taken: Vec<String> = c.players.iter().filter(|p| p.clan != TRIAL).map(|p| p.name.to_lowercase()).collect();
    // (a later off-season's batch: other people, other ids)
    let batch = c.extra.get("tryoutBatch").and_then(|v| v.as_u64()).unwrap_or(0);
    let salt = if batch == 0 { String::new() } else { format!("b{batch}") };
    let names = eight_names(&taken, roll(c, &salt, "names") as usize);
    (0..8)
        .map(|i| {
            let name = names[i].as_str();
            let id = if batch == 0 { format!("t{}", i + 1) } else { format!("b{batch}t{}", i + 1) };
            let r = |k: &str| roll(c, &id, k);
            let pos = POSITIONS[i];
            // a level for him (48-74), then each stat around it, the position's own a bit higher
            let level = 48 + r("level") % 27;
            let around = |k: &str, bonus: u32| ((level + r(k) % 13 + bonus).saturating_sub(6)).clamp(30, 90) as u8;
            let (aim_b, ref_b, ner_b, team_b, agg_b) = match pos {
                "entry" => (2, 4, 0, 0, 20),
                "awp" => (6, 4, 2, 0, 0),
                "support" => (0, 0, 2, 8, 0),
                "anchor" => (2, 0, 8, 4, 0),
                _ => (2, 2, 4, 0, 8),
            };
            let age = 15 + (r("age") % 21) as u8;
            // (most from your country, some from elsewhere in your region, now and then from far away)
            let home = super::regions::region(super::regions::home(c)).map_or(&["us"][..], |x| x.countries);
            let region = match r("region") % 10 {
                0..=6 => c.clan.region.clone(),
                7 | 8 => home[(r("away") as usize) % home.len()].to_string(),
                _ => REGIONS[(r("away") as usize) % 12].to_string(),
            };
            let gun = match pos {
                "awp" => "awp",
                "support" => {
                    if r("gun") % 2 == 0 {
                        "m4a1"
                    } else {
                        "mp5"
                    }
                }
                _ => {
                    if r("gun") % 3 == 0 {
                        "m4a1"
                    } else {
                        "ak47"
                    }
                }
            };
            let mut p = Player {
                id: id.clone(),
                name: name.into(),
                clan: TRIAL.into(),
                pos: pos.into(),
                stats: Stats { aim: around("aim", aim_b), reflexes: around("ref", ref_b), nerve: around("ner", ner_b), teamwork: around("team", team_b), aggression: (30 + r("agg") % 40 + agg_b) as u8, utility: around("util", 0) },
                gun: gun.into(),
                age,
                region,
                pitch: (85 + r("pitch") % 30) as u8,
                ..Default::default()
            };
            // (each his own line: the eight turned by a seeded offset)
            p.extra.insert("line".into(), json!(((roll(c, &salt, "lines") as usize + i) % 8) as u32));
            p.extra.insert("cond".into(), json!(CONDITIONS[i]));
            p
        })
        .collect()
}

/// What you know of a candidate: "unknown" (ranges of +-10), "report" (+-4 and what he's good
/// at) or "seen" (his real numbers, after a tryout night)
pub fn known(p: &Player) -> &str {
    p.extra.get("known").and_then(|v| v.as_str()).unwrap_or("unknown")
}

/// A stat as the page may show it: the number when seen, else a range around it (seeded, so the
/// truth isn't always in the middle)
pub fn shown(p: &Player, stat: u8, key: &str) -> Value {
    let width = match known(p) {
        "seen" => return json!(stat),
        "report" => 4,
        _ => 10,
    };
    let off = (p.id.bytes().chain(key.bytes()).fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) % (width * 2 + 1)) as i32 - width as i32;
    let mid = stat as i32 - off / 2;
    json!([(mid - width as i32).clamp(1, 99), (mid + width as i32).clamp(1, 99)])
}

/// The career as the page may see it: candidates' numbers as ranges until they're known
pub fn masked(c: &Career) -> Career {
    let mut c = c.clone();
    for p in c.players.iter_mut().filter(|p| p.clan == TRIAL && known(p) != "seen") {
        let s = p.stats.clone();
        let range = json!({
            "aim": shown(p, s.aim, "aim"), "reflexes": shown(p, s.reflexes, "reflexes"), "nerve": shown(p, s.nerve, "nerve"),
            "teamwork": shown(p, s.teamwork, "teamwork"), "aggression": shown(p, s.aggression, "aggression"),
            // (Scouting's Utility row: grenades, ranged like the rest)
            "utility": shown(p, s.utility, "utility"),
        });
        p.extra.insert("range".into(), range);
        // his best and worst, from a report
        if known(p) == "report" {
            let all = [("aim", s.aim), ("reflexes", s.reflexes), ("nerve", s.nerve), ("teamwork", s.teamwork)];
            let best = all.iter().max_by_key(|x| x.1).map(|x| x.0).unwrap_or("aim");
            let worst = all.iter().min_by_key(|x| x.1).map(|x| x.0).unwrap_or("nerve");
            p.extra.insert("report".into(), json!({"best": best, "worst": worst}));
        }
        p.stats = Stats::default();
    }
    c
}

/// Your signed players (besides you)
pub fn signed(c: &Career) -> usize {
    c.players.iter().filter(|p| p.clan == c.clan.id).count()
}

/// Players besides you the clan needs signed for its nights: four, five for a Coach, who doesn't
/// play (the first on the bench takes his place: night.rs lineup; K-05)
pub fn need(c: &Career) -> usize {
    NEED + super::role::coach(c) as usize
}

/// Whether the clan can play its nights (four besides you; five when you coach)
pub fn ready(c: &Career) -> bool {
    signed(c) >= need(c)
}

/// Tryouts are open: your own clan from the start, or any clan short of players after people
/// left (new candidates in #findclan)
pub fn open(c: &Career) -> bool {
    c.clan.id == OWN || c.players.iter().any(|p| p.clan == TRIAL)
}

/// The bench steps in until four start (when there are four)
pub fn fill_starters(c: &mut Career) {
    let me = c.clan.id.clone();
    while c.players.iter().filter(|p| p.clan == me && !p.bench).count() < NEED {
        let Some(p) = c.players.iter_mut().filter(|p| p.clan == me && p.bench && !super::accuse::banned(p)).max_by_key(|p| p.stats.aim) else { break };
        p.bench = false;
    }
}

/// The candidates who didn't sign go: someone you approached from another clan goes back to it, on
/// its bench (its stand-in keeps his place), the rest were only ever candidates and leave the save
/// (L-02: the approached player was deleted with them, his card and memories gone)
pub fn let_go(c: &mut Career) {
    let back: Vec<(String, String)> = c.players.iter().filter(|p| p.clan == TRIAL).filter_map(|p| Some((p.id.clone(), p.extra.get("fromClan")?.as_str()?.to_string()))).filter(|(_, from)| c.others.iter().any(|o| o.id == *from)).collect();
    for (id, from) in back {
        if let Some(p) = c.player_mut(&id) {
            p.clan = from;
            p.bench = true;
            for k in ["fromClan", "line", "cond", "known"] {
                p.extra.remove(k);
            }
        }
    }
    c.players.retain(|p| p.clan != TRIAL);
}

/// A new off-season's candidates when the clan is short (the old ones who didn't sign go): eight
/// fresh people in #findclan, seeded by the season
pub fn reopen(c: &mut Career) -> bool {
    let_go(c);
    if full(c) {
        return false;
    }
    let batch = c.extra.get("tryoutBatch").and_then(|v| v.as_u64()).unwrap_or(0) + 1;
    c.extra.insert("tryoutBatch".into(), json!(batch));
    let fresh = candidates(c);
    c.players.extend(fresh);
    super::people::assign_genders(c);
    let posts: Vec<(String, u32)> = c.players.iter().filter(|p| p.clan == TRIAL).map(|p| (p.id.clone(), p.extra.get("line").and_then(|v| v.as_u64()).unwrap_or(0) as u32)).collect();
    // (four signed already: the room left on the bench, not "need 0")
    let need = need(c).saturating_sub(signed(c));
    if need == 0 {
        super::story::say(c, "#clan", "*", "tryouts.irc.reopenBench", json!({"room": max(c).saturating_sub(signed(c)).max(1)}), "");
    } else {
        super::story::say(c, "#clan", "*", "tryouts.irc.reopen", json!({"need": need}), "");
    }
    for (id, line) in posts {
        super::story::say(c, "#findclan", &id, &format!("tryouts.lines.{line}"), json!({}), "");
    }
    true
}

/// Reads a candidate's report: narrower ranges and what he's good at
pub fn report(c: &mut Career, who: &str) -> Result<(), String> {
    let p = c.players.iter_mut().find(|p| p.id == who && p.clan == TRIAL).ok_or_else(|| crate::i18n::Msg::new("career.noCandidate", "That player isn't trying out anymore.").en())?;
    if known(p) == "unknown" {
        p.extra.insert("known".into(), json!("report"));
    }
    Ok(())
}

/// Signs a candidate if his condition holds. The first four start; the fifth sits on the bench
/// (one who only joins as a starter takes the place of the starter in the coldest form).
pub fn sign(c: &mut Career, who: &str) -> Result<(), String> {
    let p = c.players.iter().find(|p| p.id == who && p.clan == TRIAL).cloned().ok_or_else(|| crate::i18n::Msg::new("career.noCandidate", "That player isn't trying out anymore.").en())?;
    if full(c) {
        return Err(full_msg(c));
    }
    let me = c.clan.id.clone();
    let cond = p.extra.get("cond").and_then(|v| v.as_str()).unwrap_or("").to_string();
    match cond.as_str() {
        "awp" if c.players.iter().any(|q| q.clan == me && q.pos == "awp") => {
            return Err(crate::i18n::Msg::new("career.wantsAwp", "{{name}} only joins as the AWPer, and you have one.").arg("name", &p.name).en());
        }
        "fee" if c.fund < FEE => {
            return Err(crate::i18n::Msg::new("career.feeShort", "{{name}} wants ${{fee}}, and the fund doesn't have it.").arg("name", &p.name).arg("fee", FEE).en());
        }
        _ => {}
    }
    let starters = c.players.iter().filter(|q| q.clan == me && !q.bench).count();
    let bench = starters >= NEED && cond != "starter";
    if cond == "starter" && starters >= NEED {
        // the starter in the coldest form makes room
        if let Some(out) = c.players.iter().filter(|q| q.clan == me && !q.bench).min_by(|a, b| super::people::form(a).total_cmp(&super::people::form(b))).map(|q| q.id.clone()) {
            if let Some(q) = c.player_mut(&out) {
                q.bench = true;
            }
        }
    }
    if cond == "fee" {
        c.fund -= FEE;
        super::money::ledger(c, json!({"key": "more.money.signFee", "who": p.name, "amount": -FEE}));
    }
    let was_ready = ready(c);
    // (the candidate himself: never someone signed before under the same id, R-005)
    let q = c.players.iter_mut().find(|q| q.id == who && q.clan == TRIAL).expect("the candidate");
    q.clan = me;
    q.bench = bench;
    q.feel = 1;
    // (the channel's "tryouts this week. need 4" topic changes once the five are there)
    if !was_ready && ready(c) {
        super::story::say(c, "#clan", "*", "tryouts.irc.topicFull", json!({}), "");
    }
    Ok(())
}

/// The tryout night for a candidate: 2v2 on the next night's map against two of the sparring
/// clan, put first in the calendar (so it's the next night: played, watched or skipped like any)
pub fn tryout_night(c: &mut Career, who: &str) -> Result<String, String> {
    let p = c.players.iter().find(|p| p.id == who && p.clan == TRIAL).cloned().ok_or_else(|| crate::i18n::Msg::new("career.noCandidate", "That player isn't trying out anymore.").en())?;
    if c.nights.iter().any(|n| n.kind == "tryout" && n.state != "done") {
        return Err(crate::i18n::Msg::new("career.oneTryout", "Finish the tryout night that's on first.").en());
    }
    let id = format!("try_{}_{}", p.id, c.nights.iter().filter(|n| n.kind == "tryout").count() + 1);
    let at = c.nights.iter().position(|n| n.state != "done").unwrap_or(c.nights.len());
    let map = c.nights.get(at).map(|n| n.map.clone()).unwrap_or_else(|| "de_dust2".into());
    let sparring = super::world::SPARRING.id.to_string();
    let mut n = Night { id: id.clone(), kind: "tryout".into(), vs: sparring, map, maxrounds: 10, playall: true, state: "next".into(), ..Default::default() };
    n.extra.insert("who".into(), json!(p.id));
    c.nights.insert(at, n);
    Ok(id)
}

/// A tryout night's lineup: him, and with you watching or away the best you've signed (or
/// another candidate); two of the sparring clan
pub fn lineup<'a>(c: &'a Career, n: &Night, you_play: bool) -> [Vec<&'a Player>; 2] {
    let who = n.extra.get("who").and_then(|v| v.as_str()).unwrap_or("");
    let mut home: Vec<&Player> = c.players.iter().filter(|p| p.id == who).collect();
    if !you_play {
        // (not a banned one: accuse.rs)
        let mate = c.players.iter().filter(|p| p.clan == c.clan.id && !super::accuse::banned(p)).max_by_key(|p| p.stats.aim).or_else(|| c.players.iter().filter(|p| p.clan == TRIAL && p.id != who).max_by_key(|p| p.stats.teamwork));
        home.extend(mate);
    }
    [home, c.players.iter().filter(|p| p.clan == n.vs).take(2).collect()]
}

/// After a tryout night: you know him now, and the channel says how he did
pub fn after_tryout(c: &mut Career, n: &Night, o: &super::save::Outcome) {
    let who = n.extra.get("who").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let line = o.teams[0].iter().find(|l| l.id == who).cloned();
    let name = c.player(&who).map(|p| p.name.clone()).unwrap_or_default();
    if let Some(p) = c.player_mut(&who) {
        p.extra.insert("known".into(), json!("seen"));
        if let Some(l) = &line {
            p.extra.insert("tryout".into(), json!({"k": l.k, "d": l.d, "hs": l.hs, "rounds": l.rounds, "score": o.score}));
        }
    }
    let (k, d) = line.map(|l| (l.k, l.d)).unwrap_or((0, 0));
    let key = if k >= d + 4 { "tryouts.irc.great" } else if d > k + 4 { "tryouts.irc.rough" } else { "tryouts.irc.fine" };
    let g = c.player(&who).map(|p| super::people::gender(p).to_string()).unwrap_or_default();
    super::story::say(c, "#clan", "*", key, json!({"name": name, "k": k, "d": d, "us": o.score[0], "them": o.score[1], "g": g}), &n.id);
}

/// A new own clan's first lines: the empty channel, and the candidates' posts in #findclan
pub fn opening(c: &mut Career) {
    let tag = styled_tag(&c.clan.tag, c.clan.extra.get("tagStyle").and_then(|v| v.as_str()).unwrap_or("[tag]"));
    super::story::say(c, "#clan", "*", "tryouts.irc.open.0", json!({"tag": tag}), "");
    super::story::say(c, "#clan", "*", "tryouts.irc.open.1", json!({"tag": tag}), "");
    let posts: Vec<(String, u32)> = c.players.iter().filter(|p| p.clan == TRIAL).map(|p| (p.id.clone(), p.extra.get("line").and_then(|v| v.as_u64()).unwrap_or(0) as u32)).collect();
    for (id, line) in posts {
        super::story::say(c, "#findclan", &id, &format!("tryouts.lines.{line}"), json!({}), "");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn own() -> Career {
        let clan = own_clan("Midnight Mice", "MM", "tag|", "fi", &["#112233".into(), "#445566".into(), "#ddeeff".into()]).unwrap();
        super::super::new_own_career("c-own", "cstrike", 1, clan)
    }

    #[test]
    fn a_clan_from_the_form() {
        let c = own_clan("  Midnight; Mice  ", "M M|", "-=tag=-", "xx", &["red".into()]).unwrap();
        assert_eq!((c.name.as_str(), c.tag.as_str(), c.region.as_str()), ("Midnight Mice", "MM", "us"));
        assert_eq!(styled_tag(&c.tag, c.extra["tagStyle"].as_str().unwrap()), "-=MM=-");
        assert!(!c.extra.contains_key("colors"), "bad colors dropped");
        assert!(own_clan("x", "MM", "", "us", &[]).is_err());
        assert!(own_clan("Mice", "", "", "us", &[]).is_err());
    }

    #[test]
    fn eight_candidates_the_same_every_time_with_ranges_until_known() {
        let c = own();
        let t: Vec<&Player> = c.players.iter().filter(|p| p.clan == TRIAL).collect();
        assert_eq!(t.len(), 8);
        assert_eq!(candidates(&c).iter().map(|p| p.name.clone()).collect::<Vec<_>>(), t.iter().map(|p| p.name.clone()).collect::<Vec<_>>());
        assert_eq!(t.iter().map(|p| p.pos.as_str()).take(5).collect::<Vec<_>>(), ["entry", "awp", "support", "lurk", "anchor"]);
        assert!(t.iter().all(|p| (30..=90).contains(&p.stats.aim) && (15..=35).contains(&p.age)));
        // nobody's named like a league player
        assert!(t.iter().all(|p| c.players.iter().filter(|q| q.name.eq_ignore_ascii_case(&p.name)).count() == 1));
        // every one his own line; the AWP condition on the AWPer
        let mut lines: Vec<u64> = t.iter().map(|p| p.extra["line"].as_u64().unwrap()).collect();
        lines.sort();
        lines.dedup();
        assert_eq!(lines.len(), 8);
        assert!(t.iter().filter(|p| p.extra["cond"] == "awp").all(|p| p.pos == "awp"));
        // the page sees ranges: 20 wide, then 8 after a report, the truth inside; the number once seen
        let m = masked(&c);
        let p = m.player("t1").unwrap();
        let r = &p.extra["range"]["aim"];
        let truth = c.player("t1").unwrap().stats.aim as i64;
        assert!(r[0].as_i64().unwrap() <= truth && truth <= r[1].as_i64().unwrap() && r[1].as_i64().unwrap() - r[0].as_i64().unwrap() <= 20);
        assert_eq!(p.stats.aim, 0, "the number isn't sent");
        // (Scouting's Utility row: ranged the same way)
        let u = &p.extra["range"]["utility"];
        let util = c.player("t1").unwrap().stats.utility as i64;
        assert!(u[0].as_i64().unwrap() <= util && util <= u[1].as_i64().unwrap() && u[1].as_i64().unwrap() - u[0].as_i64().unwrap() <= 20, "{u} {util}");
        assert_eq!(p.stats.utility, 0, "the number isn't sent");
        let mut c2 = c.clone();
        report(&mut c2, "t1").unwrap();
        let m = masked(&c2);
        let r = &m.player("t1").unwrap().extra["range"]["aim"];
        assert!(r[1].as_i64().unwrap() - r[0].as_i64().unwrap() <= 8 && r[0].as_i64().unwrap() <= truth && truth <= r[1].as_i64().unwrap());
        assert!(m.player("t1").unwrap().extra["report"]["best"].is_string());
        c2.player_mut("t1").unwrap().extra.insert("known".into(), json!("seen"));
        assert_eq!(masked(&c2).player("t1").unwrap().stats.aim as i64, truth);
    }

    #[test]
    fn signing_with_conditions_and_the_bench() {
        let mut c = own();
        assert!(!ready(&c));
        // t2: only as the AWPer; with an AWPer signed first he won't join
        let mut c2 = c.clone();
        c2.player_mut("t1").unwrap().pos = "awp".into();
        sign(&mut c2, "t1").unwrap();
        assert!(sign(&mut c2, "t2").is_err());
        sign(&mut c, "t2").unwrap();
        // t5: a fee
        let fund = c.fund;
        sign(&mut c, "t5").unwrap();
        assert_eq!(c.fund, fund - FEE);
        sign(&mut c, "t1").unwrap();
        sign(&mut c, "t3").unwrap();
        assert!(ready(&c));
        // the fifth sits on the bench, unless he only joins as a starter (t7): then someone sits
        // (t4 too only joins as a starter; the bench is full after t7 anyway)
        sign(&mut c, "t7").unwrap();
        assert_eq!(c.players.iter().filter(|p| p.clan == OWN && !p.bench).count(), 4);
        assert!(!c.player("t7").unwrap().bench);
        assert_eq!(c.players.iter().filter(|p| p.clan == OWN && p.bench).count(), 1);
        // eight members at most (you and seven): fill the bench, then it's full
        let mut k = 0;
        while !full(&c) {
            k += 1;
            let mut p = c.player("t7").unwrap().clone();
            p.id = format!("filler{k}");
            p.name = format!("filler{k}");
            p.bench = true;
            c.players.push(p);
        }
        assert_eq!(signed(&c), MAX);
        assert!(sign(&mut c, "t6").is_err(), "full");
    }

    /// A tryout night's files for the bench (as a skipped one: him and another candidate against
    /// two of Hiisi): `LS_CAREER_OUT=<dir> cargo test career_tryout_files -- --ignored`
    #[test]
    #[ignore]
    fn career_tryout_files() {
        let out = std::path::PathBuf::from(std::env::var("LS_CAREER_OUT").expect("LS_CAREER_OUT"));
        let mut c = own();
        let id = tryout_night(&mut c, "t3").unwrap();
        c.night_mut(&id).unwrap().how = "skip".into();
        c.night_mut(&id).unwrap().starts = 1;
        let n = c.night(&id).unwrap().clone();
        let d = out.join("tryout");
        println!("{}", super::super::night::write_files(None, &d, &d.join("data"), &c, &n).unwrap());
    }

    #[test]
    fn a_tryout_night_is_the_next_night_and_shows_him() {
        let mut c = own();
        let id = tryout_night(&mut c, "t3").unwrap();
        assert_eq!(c.next_night().unwrap().id, id);
        assert!(tryout_night(&mut c, "t4").is_err(), "one at a time");
        let n = c.night(&id).unwrap().clone();
        // with you: him and you against two; without you: him and another candidate
        let [h, a] = lineup(&c, &n, true);
        assert_eq!((h.len(), a.len()), (1, 2));
        let [h, _] = lineup(&c, &n, false);
        assert_eq!(h.len(), 2);
        let mut o = super::super::save::Outcome { score: [7, 3], ..Default::default() };
        o.teams[0] = vec![super::super::save::Line { id: "t3".into(), name: "x".into(), k: 14, d: 6, rounds: 10, ..Default::default() }];
        after_tryout(&mut c, &n, &o);
        assert_eq!(known(c.player("t3").unwrap()), "seen");
        assert_eq!(c.player("t3").unwrap().extra["tryout"]["k"], 14);
        assert!(c.messages.iter().any(|m| m.key == "tryouts.irc.great"));
    }
}
