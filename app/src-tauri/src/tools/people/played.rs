//! Bot people › Played with (2.0.0): the bot regulars you've played with, each with who they are
//! now, and a way to make any of them a named bot (the same person in every game) from exactly that.
//!
//! Where the list comes from: files the game writes for the app.
//! - `people_played.txt` (gm_people write_played): every bot regular you've been in a game with (not a
//!   Career match's, not plain bots'), as the game really played them the last time: the kind it kept
//!   for the name, every trait and both hobbies, the aim, reflexes, aggression and teamwork (this
//!   lobby's lean and gm_humanbots' level in them), a man or a woman, the date and the maps together.
//!   `v=1`, then `[bots]` lines `name|when|games|archetype|traits`; a line with fewer fields is read as
//!   far as it goes and words this doesn't know are skipped (a later version adds after these).
//! - `memories.txt` (gm_people; botmemory.rs): every bot with a day together (10 minutes or more on a
//!   day), a moment or a nickname for you: days together, kills each way, the last day together and
//!   how it feels about you. Written only while Bots remember you (gm_memory) is on.
//! - `last_game.ini` (gm_people; botfriends.rs; left out when it's a Career match's, career=): who was in your last game, with every trait, both
//!   hobbies and the aim, reflexes, aggression and teamwork the game played them by (person_traits).
//! - `botfriends.json`: bot friends, with games together. A friend's own line (botfriends.ini) is read
//!   after people.ini and a later line for a name wins, so a friend is changed on their card (Bot
//!   friends), never here.
//! - Career saves (and the people a new career starts with): a name that is a Career player too is
//!   marked. A Career night reads the career's own people (people_fixed.ini, read after people.ini),
//!   so a named bot made here doesn't change a career.
//!
//! Who they are, the first of: people_played.txt ("played"), your last game ("game": a game from
//! before people_played.txt), worked out from the name with people.ini now ("name": people::who, and
//! gm_people's person_traits numbers for a plain lobby; a name the game met keeps the kind it first
//! got, in gm_people's vault, which the app doesn't read, so this can differ). `sure` says which in
//! two words: "played" (exactly as you last played them, `playedAt`) or "name". `from` is "named"
//! for a named bot (their own values shown), else the same three.
//!
//! Each row carries `asPlayed`: the named bot they'd be from who they are above (what Reset to as
//! played puts back), and `fixed`: the named bot they become (theirs when named, else `asPlayed`),
//! exactly as it is now (kind, play style, aim,
//! reflexes, aggression, teamwork, a man or a woman when one is chosen; a skill of its own only when
//! the aim alone would make it known as another level). Its traits not written are worked out from the
//! name and kind as they are now, so they stay too.
//!
//! Routes (app window; MCP reads the list, and editing asks):
//! - `GET /api/tools/people/played`: `{ok, game, memoryOn, lastGame: {map, mode, when} | null, room,
//!   bots: [Row]}` (newest first).
//! - `POST /api/tools/people/played/edit` `{name, reset?, arch?, style?, skill?, aim?, reflexes?,
//!   aggression?, teamwork?, sex?, micspam?, voice?}`: makes that bot a named bot from who they are now
//!   plus the changes given, or changes their named bot; `reset` (field names or "all") puts those
//!   back as played first. Saved like the page's Save (people.ini backed up first; the game reads it
//!   again when it runs). A bot friend is refused (their card is who they are).
//! - `POST /api/tools/people/played/bulk` `{names, action: keep | reset | unname}`: several at once in
//!   one save: keep makes each a named bot exactly as played, reset puts a named bot's values back as
//!   played, unname takes their named bot out (the game works them out from the name again).

use super::*;
use crate::botfriends::{LastGame, Store};
use crate::botmemory::Memories;

/// gm_people aggr_team: aggression and teamwork by play style (rusher roamer lurker careful camper
/// awper knifer nader ninja objective weirdgun)
const AGGR: [f32; 11] = [0.9, 0.65, 0.35, 0.2, 0.15, 0.35, 0.95, 0.5, 0.4, 0.55, 0.6];
const TEAM: [f32; 11] = [0.25, 0.2, 0.05, 0.35, 0.3, 0.3, 0.15, 0.45, 0.05, 0.75, 0.25];
/// gm_people person_traits: aim and reflexes around this for newbie, average, good, pro
const LEVEL: [i32; 4] = [30, 50, 65, 80];
const T_WARMTH: usize = 0;
const T_TEMPER: usize = 2;
const T_AGE: usize = 5;
const T_SKILL: usize = 6;
const T_ROLE: usize = 7;

/// The skill level people know someone by from their aim (gm_people align_skill)
pub fn level_of(aim: u8) -> usize {
    if aim < 50 {
        0
    } else if aim < 65 {
        1
    } else if aim < 78 {
        2
    } else {
        3
    }
}

/// gm_people's person_traits numbers for someone who isn't named, in a plain lobby: (aim, reflexes,
/// aggression, teamwork). `name`: the name as the game shows it (g_For).
pub fn numbers(name: &str, t: &[usize; 10]) -> (u8, u8, u8, u8) {
    let h = name_seed(name);
    let level = LEVEL[t[T_SKILL].min(3)];
    let aim = (level + h % 17 - 8).clamp(5, 99) as u8;
    let reflexes = (level + (h / 17) % 17 - 8).clamp(5, 99) as u8;
    let style = t[T_STYLE].min(AGGR.len() - 1);
    let mut aggr = AGGR[style] + 0.1 * (t[T_TEMPER] as f32 - 1.0);
    if t[T_AGE] == 0 {
        aggr += 0.1;
    }
    let mut team = TEAM[style] + 0.1 * (t[T_WARMTH] as f32 - 1.0);
    if t[T_ROLE] == 3 {
        team += 0.15;
    }
    aggr += (h % 21 - 10) as f32 / 100.0;
    team += ((h / 21) % 21 - 10) as f32 / 100.0;
    let pct = |v: f32| (v * 100.0).round().clamp(0.0, 100.0) as u8;
    (aim, reflexes, pct(aggr), pct(team))
}

/// How they did in your last game
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct InLast {
    pub kills: u32,
    pub deaths: u32,
}

/// A bot regular you've played with
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub name: String,
    /// their kind of person ("" when the game didn't say and the name works out to none)
    pub arch: String,
    /// every trait, by name
    pub traits: std::collections::BTreeMap<String, String>,
    pub hobbies: Vec<String>,
    pub aim: u8,
    pub reflexes: u8,
    pub aggression: u8,
    pub teamwork: u8,
    /// "named", "played", "game" or "name" (module notes)
    pub from: String,
    /// how sure who they are is: "played" (exactly as you last played them) or "name" (worked out)
    pub sure: String,
    /// when you last played them as that (unix seconds; 0 for "name")
    pub played_at: u64,
    /// unix seconds they last played with you (0: not known)
    pub last_seen: u64,
    /// days together (gm_people: 10 minutes or more on a day)
    pub days: u32,
    /// games together (a bot friend's, else the maps together people_played.txt counts)
    pub games: Option<u32>,
    pub killed_you: u32,
    pub you_killed: u32,
    /// how they feel about you, -50..50 (memories.txt)
    pub feeling: Option<i32>,
    pub nickname: String,
    pub last_game: Option<InLast>,
    pub named: bool,
    /// their bot friend id: changed on their card (Bot friends), not here
    pub friend: Option<String>,
    /// Career players with this name ("Vex (Ascension)"): Career keeps its own people
    pub career: Vec<String>,
    /// the named bot they become (or are): who they are now
    pub fixed: Fixed,
    /// the named bot they'd be as played (or worked out): what Reset to as played puts back
    pub as_played: Fixed,
}

fn key(name: &str) -> String {
    bare_name(name).to_ascii_lowercase()
}

/// gm_people's record of who the bots were: data/gamemodes/people_played.txt (module notes)
pub const PLAYED_FILE: &str = "people_played.txt";

/// One bot regular as the game last played them (people_played.txt)
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Seen {
    pub name: String,
    /// unix seconds
    pub when: u64,
    /// maps together
    pub games: u32,
    /// "-" or "" when it didn't say
    pub arch: String,
    /// a [people] line's traits, with sex= and named=1
    pub traits: String,
}

/// people_played.txt: any version (v=1 now); lines before [bots], comments and nameless ones skipped
pub fn parse_seen(text: &str) -> Vec<Seen> {
    let mut out: Vec<Seen> = vec![];
    let mut bots = false;
    for l in text.lines().map(str::trim) {
        if l.starts_with('[') {
            bots = l.eq_ignore_ascii_case("[bots]");
            continue;
        }
        if !bots || l.is_empty() || l.starts_with(';') {
            continue;
        }
        // (a field after these, from a later version, is left out)
        let mut f = l.split('|').map(str::trim);
        let name = f.next().unwrap_or_default();
        if name.is_empty() || name.contains('#') {
            continue;
        }
        let when = f.next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
        let games = f.next().and_then(|x| x.parse::<u32>().ok()).unwrap_or(0);
        let arch = f.next().unwrap_or_default().to_string();
        let traits = f.next().unwrap_or_default().to_string();
        // (the first line for a name is the newest: gm_people writes who's here first)
        if !out.iter().any(|s| key(&s.name) == key(name)) {
            out.push(Seen { name: name.to_string(), when, games, arch, traits });
        }
    }
    out
}

/// A last_game.ini or people_played.txt traits field ("warmth=warm ... hobby=x hobby=y aim=61
/// reflexes=58 ... sex=man"): the traits, hobbies, numbers and a man or a woman; other words skipped
fn read_traits(s: &str) -> (Vec<Pair>, Vec<String>, [Option<u8>; 4], Option<&'static str>) {
    let (mut traits, mut hobbies, mut nums, mut sex) = (vec![], vec![], [None; 4], None);
    for (k, v) in s.split_whitespace().filter_map(|w| w.split_once('=')) {
        let k = k.to_ascii_lowercase();
        if let Some(i) = ["aim", "reflexes", "aggression", "teamwork"].iter().position(|n| *n == k) {
            nums[i] = v.parse::<u8>().ok().map(|n| n.min(100));
        } else if k == "hobby" {
            hobbies.push(v.to_string());
        } else if k == "sex" {
            sex = sex_word(v);
        } else if TRAITS.iter().any(|(n, vals)| *n == k && vals.contains(&v)) {
            traits.push(Pair { key: k, value: v.to_string() });
        }
    }
    (traits, hobbies, nums, sex)
}

/// What the game said someone was: people_played.txt's line ("played") or your last game's ("game")
#[derive(Clone, Copy)]
struct Said<'a> {
    arch: &'a str,
    traits: &'a str,
    when: u64,
    from: &'static str,
}

/// Who someone is now (who_now)
struct Now {
    arch: String,
    traits: std::collections::BTreeMap<String, String>,
    hobbies: Vec<String>,
    /// aim, reflexes, aggression, teamwork
    nums: [u8; 4],
    /// a man or a woman as played ("" not known)
    sex: String,
    from: &'static str,
    when: u64,
}

/// Who someone is now: as the game last played them when it said, else worked out from their name
fn who_now(p: &People, name: &str, said: Option<Said>) -> Now {
    let ids = known_hobby_ids(p);
    let worked = who(p, name);
    let mut traits = std::collections::BTreeMap::new();
    let mut hobbies = vec![];
    let mut arch = String::new();
    let mut nums = [50u8; 4];
    if let Some((a, t, h)) = worked {
        for (i, (k, vals)) in TRAITS.iter().enumerate() {
            traits.insert(k.to_string(), vals[t[i]].to_string());
        }
        hobbies = h.iter().map(|&i| ids.get(i).cloned().unwrap_or_default()).filter(|x| !x.is_empty()).collect();
        arch = p.archetypes[a].name.clone();
        let (aim, reflexes, aggr, team) = numbers(name, &t);
        nums = [aim, reflexes, aggr, team];
    }
    let (mut from, mut when, mut sex) = ("name", 0, String::new());
    if let Some(Said { arch: a, traits: t, when: w, from: f }) = said.filter(|s| !s.traits.trim().is_empty()) {
        (from, when) = (f, w);
        let (tr, hob, n, x) = read_traits(t);
        sex = x.unwrap_or_default().to_string();
        for q in tr {
            traits.insert(q.key, q.value);
        }
        if !hob.is_empty() {
            hobbies = hob;
        }
        for (i, v) in n.into_iter().enumerate() {
            if let Some(v) = v {
                nums[i] = v;
            }
        }
        if !a.is_empty() && a != "-" {
            arch = a.to_string();
        }
    }
    Now { arch, traits, hobbies, nums, sex, from, when }
}

/// The named bot someone becomes, as they are now (module notes); `sex`: a man or a woman as played
fn fixed_from(p: &People, r: &Row, sex: &str) -> Fixed {
    let arch = p.archetypes.iter().find(|a| a.name.eq_ignore_ascii_case(&r.arch)).map(|a| a.name.clone()).unwrap_or_else(|| "-".into());
    let mut traits = vec![];
    if let Some(s) = r.traits.get("style") {
        traits.push(Pair { key: "style".into(), value: s.clone() });
    }
    // (known by their aim from now on: a skill of their own only when the aim would say another one)
    if let Some(s) = r.traits.get("skill") {
        let have = TRAITS[T_SKILL].1.iter().position(|v| v == s);
        if have.is_some_and(|i| i != level_of(r.aim)) {
            traits.push(Pair { key: "skill".into(), value: s.clone() });
        }
    }
    Fixed {
        name: r.name.clone(),
        arch,
        traits,
        aim: Some(r.aim),
        reflexes: Some(r.reflexes),
        aggression: Some(r.aggression),
        teamwork: Some(r.teamwork),
        sex: if sex.is_empty() { chosen_sex(p, &r.name).unwrap_or_default().to_string() } else { sex.to_string() },
        ..Default::default()
    }
}

/// Career's people by name: (key, "Vex (Ascension)"): every saved career's players and the people a
/// new career starts with
pub fn career_people(careers: &Path) -> Vec<(String, String)> {
    fn add(out: &mut Vec<(String, String)>, name: &str, clan: &str) {
        let label = if clan.is_empty() { name.to_string() } else { format!("{name} ({clan})") };
        if !out.iter().any(|(_, l)| *l == label) {
            out.push((key(name), label));
        }
    }
    let mut out: Vec<(String, String)> = vec![];
    for c in crate::career::save::list_in(careers) {
        for p in &c.players {
            add(&mut out, &p.name, &c.clan_name(&p.clan));
        }
    }
    use crate::career::world;
    for c in [&world::HOME, &world::SPARRING].into_iter().chain(world::LEAGUE.iter().copied()) {
        for p in c.players {
            if !out.iter().any(|(k, _)| *k == key(p.name)) {
                add(&mut out, p.name, c.name);
            }
        }
    }
    out
}

/// One row for a name, with what's known of your games together filled in by the caller
fn row_for(p: &People, name: &str, said: Option<Said>, career: &[(String, String)]) -> Row {
    let k = key(name);
    let named = p.fixed.iter().rev().find(|f| bare_name(&f.name).eq_ignore_ascii_case(&bare_name(name)));
    let Now { arch, traits, hobbies, nums: n, sex, from, when } = who_now(p, name, said);
    let mut r = Row {
        name: name.to_string(),
        arch,
        traits,
        hobbies,
        aim: n[0],
        reflexes: n[1],
        aggression: n[2],
        teamwork: n[3],
        from: from.into(),
        sure: if from == "name" { "name" } else { "played" }.into(),
        played_at: when,
        named: named.is_some(),
        career: career.iter().filter(|(c, _)| *c == k).map(|(_, l)| l.clone()).collect(),
        ..Default::default()
    };
    r.as_played = fixed_from(p, &r, &sex);
    r.fixed = r.as_played.clone();
    // (a named bot: their own values are who they are from the next map)
    if let Some(f) = named {
        r.from = "named".into();
        for (slot, v) in [(&mut r.aim, f.aim), (&mut r.reflexes, f.reflexes), (&mut r.aggression, f.aggression), (&mut r.teamwork, f.teamwork)] {
            if let Some(v) = v {
                *slot = v.min(100);
            }
        }
        r.fixed = f.clone();
    }
    r
}

/// What the game said someone was, the first of people_played.txt and your last game (module notes)
fn said_for<'a>(name: &str, seen: &'a [Seen], last: Option<&'a LastGame>) -> Option<Said<'a>> {
    let k = key(name);
    if let Some(s) = seen.iter().find(|s| key(&s.name) == k && !s.traits.trim().is_empty()) {
        return Some(Said { arch: &s.arch, traits: &s.traits, when: s.when, from: "played" });
    }
    let g = last.filter(|g| !g.career)?;
    g.players.iter().find(|x| x.bot && key(&x.name) == k && !x.traits.trim().is_empty()).map(|x| Said { arch: &x.arch, traits: &x.traits, when: g.when, from: "game" })
}

/// The regulars you've played with, newest first (module notes)
pub fn played(p: &People, mem: &Memories, seen: &[Seen], last: Option<&LastGame>, friends: &Store, career: &[(String, String)]) -> Vec<Row> {
    let mut rows: Vec<Row> = vec![];
    let at = |rows: &mut Vec<Row>, name: &str| -> usize {
        let k = key(name);
        if let Some(i) = rows.iter().position(|r| key(&r.name) == k) {
            return i;
        }
        rows.push(row_for(p, name, said_for(name, seen, last), career));
        rows.len() - 1
    };
    // (your last game first, then everyone the game played with you, what they remember, your friends;
    // a Career match's game isn't who they are outside Career, so it's left out)
    let last = last.filter(|g| !g.career);
    if let Some(g) = last {
        for lp in g.players.iter().filter(|x| x.bot && !x.name.is_empty()) {
            let i = at(&mut rows, &lp.name);
            let r = &mut rows[i];
            r.last_game = Some(InLast { kills: lp.kills, deaths: lp.deaths });
            r.last_seen = r.last_seen.max(g.when);
        }
    }
    for s in seen {
        let i = at(&mut rows, &s.name);
        let r = &mut rows[i];
        r.last_seen = r.last_seen.max(s.when);
        if s.games > 0 {
            r.games = Some(r.games.unwrap_or(0).max(s.games));
        }
    }
    for b in &mem.bots {
        // ("Dave#2": a second bot with the same name in one game, not a regular of its own)
        if b.bot.contains('#') || b.bot.is_empty() {
            continue;
        }
        let i = at(&mut rows, &b.bot);
        let r = &mut rows[i];
        r.nickname = b.nickname.clone();
        if let Some(n) = &b.numbers {
            r.days = n.days;
            r.killed_you = n.killed_you;
            r.you_killed = n.you_killed;
            r.feeling = Some(n.feeling);
            r.last_seen = r.last_seen.max(n.last_seen.max(0) as u64);
        }
        for m in &b.moments {
            r.last_seen = r.last_seen.max(m.last.max(0) as u64);
        }
    }
    for f in friends.friends.iter().filter(|f| f.kind == "bot") {
        let i = at(&mut rows, &f.card.name);
        let r = &mut rows[i];
        r.games = Some(f.history.games);
        r.last_seen = r.last_seen.max(f.history.last);
    }
    // (every friend is marked, a made one too: their card is who they are)
    for r in rows.iter_mut() {
        r.friend = friends.find(&r.name).map(|f| f.id.clone());
    }
    rows.sort_by(|a, b| b.last_seen.cmp(&a.last_seen).then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase())));
    rows
}

/// Your own game's plugin data folder (Play's: never a remote or dedicated one)
fn play_data(st: &Shared) -> Option<(std::sync::Arc<crate::game::Game>, PathBuf)> {
    st.local_game().filter(|g| g.remote.is_none() && !g.dedicated).map(|g| {
        let d = g.dir.join(crate::botfriends::DATA_DIR);
        (g, d)
    })
}

fn careers_of(f: &Files) -> PathBuf {
    // (Career keeps its saves in the app's folder, as hobby_uses_answer reads them)
    f.app.join(crate::career::save::root().file_name().unwrap_or_default())
}

fn gather(f: &Files, data: Option<&Path>, p: &People) -> (Vec<Row>, Option<LastGame>) {
    let mem = data.map(crate::botmemory::read_local).unwrap_or_default();
    let last = data.and_then(|d| crate::sys::read_latin1(&d.join(crate::botfriends::LAST_GAME_FILE)).ok()).and_then(|t| crate::botfriends::parse_last_game(&t));
    let seen = data.and_then(|d| crate::sys::read_latin1(&d.join(PLAYED_FILE)).ok()).map(|t| parse_seen(&t)).unwrap_or_default();
    let friends = crate::botfriends::load(&crate::botfriends::store_path());
    let career = career_people(&careers_of(f));
    (played(p, &mem, &seen, last.as_ref(), &friends, &career), last)
}

async fn api_list(State(st): State<Shared>) -> Response {
    let (_, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    let play = play_data(&st);
    blocking(move || {
        let Some(text) = read_text(&f.people())? else { return Err(NOT_SET_UP.into()) };
        let p = parse(&text).people;
        let data = play.as_ref().map(|(_, d)| d.clone());
        let (bots, last) = gather(&f, data.as_deref(), &p);
        let memory_on = play.as_ref().is_none_or(|(g, _)| crate::botmemory::memory_on(g));
        Ok(json!({
            "ok": true,
            "game": play.is_some(),
            "memoryOn": memory_on,
            "lastGame": last.map(|g| json!({"map": g.map, "mode": g.mode, "when": g.when})),
            "room": MAX_PEOPLE.saturating_sub(p.fixed.len()),
            "bots": bots,
        }))
    })
    .await
}

#[derive(Deserialize, Default, Debug)]
#[serde(default)]
struct EditReq {
    /// the bot, as the list (or the game) names it
    name: String,
    /// fields put back as played (or as worked out) first: arch style skill aim reflexes aggression
    /// teamwork sex, or "all" (Reset to as played)
    reset: Vec<String>,
    /// a kind of person's name, or "-" (worked out from the name)
    arch: Option<String>,
    /// a play style, or "" (worked out from the name)
    style: Option<String>,
    /// newbie | average | good | pro, or "" (known by the aim)
    skill: Option<String>,
    aim: Option<u8>,
    reflexes: Option<u8>,
    aggression: Option<u8>,
    teamwork: Option<u8>,
    /// man | woman | "" (automatic)
    sex: Option<String>,
    /// never | music | sound | "" (by personality)
    micspam: Option<String>,
    /// a bot voice id, or "" (automatic)
    voice: Option<String>,
}

fn set_trait(f: &mut Fixed, k: &str, v: &str) {
    f.traits.retain(|t| t.key != k);
    if !v.is_empty() {
        f.traits.push(Pair { key: k.into(), value: v.into() });
    }
}

/// The fields Reset to as played puts back, one by one
pub const AS_PLAYED: [&str; 8] = ["arch", "style", "skill", "aim", "reflexes", "aggression", "teamwork", "sex"];

/// `fields` (AS_PLAYED's, or "all") put back as `base` has them
fn reset_fields(f: &mut Fixed, base: &Fixed, fields: &[String]) -> Result<(), String> {
    for k in fields.iter().map(|k| k.trim().to_ascii_lowercase()) {
        if k != "all" && !AS_PLAYED.contains(&k.as_str()) {
            return Err(format!("reset takes {} or \"all\", not {k:?}.", AS_PLAYED.join(", ")));
        }
        for x in AS_PLAYED.iter().filter(|x| k == "all" || **x == k) {
            match *x {
                "arch" => f.arch = base.arch.clone(),
                "style" | "skill" => {
                    let v = base.traits.iter().find(|t| t.key == *x).map(|t| t.value.clone()).unwrap_or_default();
                    set_trait(f, x, &v);
                }
                "aim" => f.aim = base.aim,
                "reflexes" => f.reflexes = base.reflexes,
                "aggression" => f.aggression = base.aggression,
                "teamwork" => f.teamwork = base.teamwork,
                _ => f.sex = base.sex.clone(),
            }
        }
    }
    Ok(())
}

/// The named bot after an edit: who they are now (or their named bot), the fields asked for put back
/// as played (`base`), then the changes given
fn edited(p: &People, start: &Fixed, base: &Fixed, r: &EditReq) -> Result<Fixed, String> {
    let mut f = start.clone();
    reset_fields(&mut f, base, &r.reset)?;
    if let Some(a) = r.arch.as_deref().map(str::trim) {
        if a != "-" && !a.is_empty() && !p.archetypes.iter().any(|x| x.name.eq_ignore_ascii_case(a)) {
            return Err(format!("There's no kind of person called {a:?} (GET /api/tools/people lists them; \"-\" works it out from the name)."));
        }
        f.arch = p.archetypes.iter().find(|x| x.name.eq_ignore_ascii_case(a)).map(|x| x.name.clone()).unwrap_or_else(|| "-".into());
    }
    for (k, v) in [("style", &r.style), ("skill", &r.skill)] {
        if let Some(v) = v.as_deref().map(|s| s.trim().to_ascii_lowercase()) {
            let vals = TRAITS.iter().find(|(n, _)| *n == k).map(|(_, v)| *v).unwrap_or_default();
            if !v.is_empty() && !vals.contains(&v.as_str()) {
                return Err(format!("{k} is one of {} (or \"\"), not {v:?}.", vals.join(", ")));
            }
            set_trait(&mut f, k, &v);
        }
    }
    for (slot, v) in [(&mut f.aim, r.aim), (&mut f.reflexes, r.reflexes), (&mut f.aggression, r.aggression), (&mut f.teamwork, r.teamwork)] {
        if let Some(v) = v {
            if v > 100 {
                return Err("aim, reflexes, aggression and teamwork are 0 to 100.".into());
            }
            *slot = Some(v);
        }
    }
    if let Some(s) = r.sex.as_deref().map(str::trim) {
        f.sex = if s.is_empty() { String::new() } else { sex_word(s).ok_or("sex is man, woman or \"\" (automatic).")?.to_string() };
    }
    if let Some(m) = r.micspam.as_deref().map(str::trim) {
        if !m.is_empty() && !MICSPAM.contains(&m) {
            return Err("micspam is never, music, sound or \"\" (by personality).".into());
        }
        f.micspam = m.to_string();
    }
    if let Some(v) = r.voice.as_deref().map(str::trim) {
        if !v.is_empty() && !crate::botvoice::valid_id(v) {
            return Err(format!("{v:?} isn't a bot voice id (GET /api/botvoice/voices lists them)."));
        }
        f.voice = v.to_string();
    }
    Ok(f)
}

/// Puts the named bot into the model: in place of their line, else at the end
fn put_named(p: &mut People, f: Fixed) -> Result<(), String> {
    let bare = bare_name(&f.name);
    if let Some(i) = p.fixed.iter().rposition(|x| bare_name(&x.name).eq_ignore_ascii_case(&bare)) {
        p.fixed[i] = f;
        return Ok(());
    }
    if p.fixed.len() >= MAX_PEOPLE {
        return Err(crate::i18n::Msg::new("tools.people.played.theresRoomNamedBots", "There's room for {{max}} named bots and that's reached: take one out first.").arg("max", MAX_PEOPLE).en());
    }
    p.fixed.push(f);
    Ok(())
}

async fn api_edit(State(st): State<Shared>, h: HeaderMap, Json(r): Json<EditReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (g, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    let data = play_data(&st).map(|(_, d)| d);
    blocking(move || {
        let name = r.name.trim().to_string();
        if let Some(why) = name_problem(&name) {
            return Err(why.en());
        }
        let Some(text) = read_text(&f.people())? else { return Err(NOT_SET_UP.into()) };
        let mut people = parse(&text).people;
        let friends = crate::botfriends::load(&crate::botfriends::store_path());
        if let Some(fr) = friends.find(&name) {
            return Err(format!("{} is a bot friend: who they are is their card (POST /api/botfriends/update {{id: {:?}}}), which the game reads over a named bot.", fr.card.name, fr.id));
        }
        let (rows, _) = gather(&f, data.as_deref(), &people);
        let career = career_people(&careers_of(&f));
        let row = rows.into_iter().find(|x| key(&x.name) == key(&name)).unwrap_or_else(|| row_for(&people, &name, None, &career));
        let was_named = row.named;
        let fixed = edited(&people, &row.fixed, &row.as_played, &r)?;
        put_named(&mut people, fixed.clone())?;
        let wrote = save(&f, &SaveReq { people: Some(people), ..Default::default() })?;
        let live = wrote.contains(&"people") && reload(&g);
        // (one message for each mix, so it's translated whole)
        use crate::i18n::Msg;
        let career = !row.career.is_empty();
        let message = match (wrote.is_empty(), was_named, live, career) {
            (true, _, _, false) => Msg::new("tools.people.nothingChanged", "Nothing changed."),
            (true, _, _, true) => Msg::new("tools.people.played.nothingCareer", "Nothing changed. Career keeps its own people: a career's nights still play them as the career has them."),
            (false, true, true, false) => Msg::new("tools.people.played.changedLive", "Saved: {{name}} is changed. The game knows now."),
            (false, true, false, false) => Msg::new("tools.people.played.changedNext", "Saved: {{name}} is changed. Used from the next game."),
            (false, false, true, false) => Msg::new("tools.people.played.namedLive", "Saved: {{name}} is a named bot now, the same person in every game. The game knows now."),
            (false, false, false, false) => Msg::new("tools.people.played.namedNext", "Saved: {{name}} is a named bot now, the same person in every game. Used from the next game."),
            (false, true, true, true) => Msg::new("tools.people.played.changedLiveCareer", "Saved: {{name}} is changed. The game knows now. Career keeps its own people: a career's nights still play them as the career has them."),
            (false, true, false, true) => Msg::new("tools.people.played.changedNextCareer", "Saved: {{name}} is changed. Used from the next game. Career keeps its own people: a career's nights still play them as the career has them."),
            (false, false, true, true) => Msg::new("tools.people.played.namedLiveCareer", "Saved: {{name}} is a named bot now, the same person in every game. The game knows now. Career keeps its own people: a career's nights still play them as the career has them."),
            (false, false, false, true) => Msg::new("tools.people.played.namedNextCareer", "Saved: {{name}} is a named bot now, the same person in every game. Used from the next game. Career keeps its own people: a career's nights still play them as the career has them."),
        }
        .arg("name", &fixed.name)
        .en();
        Ok(super::keyed(json!({"ok": true, "message": message, "live": live, "named": fixed, "career": row.career, "status": status(&f)?}), "message"))
    })
    .await
}

#[derive(Deserialize, Default, Debug)]
#[serde(default)]
struct BulkReq {
    names: Vec<String>,
    /// keep (a named bot exactly as played) | reset (a named bot's values back as played) | unname
    action: String,
}

/// How many bots one bulk change takes
const BULK_MAX: usize = 500;

/// What a bulk change did to the model: (done, skipped: (name, why))
fn bulk(p: &mut People, rows: &[Row], names: &[String], action: &str, friends: &Store) -> Result<(Vec<String>, Vec<(String, String)>), String> {
    if !["keep", "reset", "unname"].contains(&action) {
        return Err("action is keep (make each a named bot exactly as played), reset (a named bot's values back as played) or unname (take their named bot out).".into());
    }
    if names.is_empty() || names.len() > BULK_MAX {
        return Err(format!("names lists 1 to {BULK_MAX} bots."));
    }
    let (mut done, mut skipped) = (vec![], vec![]);
    for name in names.iter().map(|n| n.trim()) {
        let k = key(name);
        if done.iter().any(|d: &String| key(d) == k) {
            continue;
        }
        let Some(r) = rows.iter().find(|r| key(&r.name) == k) else {
            skipped.push((name.to_string(), "not someone you've played with".to_string()));
            continue;
        };
        if friends.find(&r.name).is_some() {
            skipped.push((r.name.clone(), "a bot friend: their card is who they are".into()));
            continue;
        }
        let at = p.fixed.iter().rposition(|x| bare_name(&x.name).eq_ignore_ascii_case(&bare_name(&r.name)));
        match (action, at) {
            ("keep", Some(_)) => skipped.push((r.name.clone(), "a named bot already".into())),
            ("keep", None) => match put_named(p, r.as_played.clone()) {
                Ok(()) => done.push(r.name.clone()),
                Err(e) => skipped.push((r.name.clone(), e)),
            },
            ("reset", Some(i)) => {
                let mut f = p.fixed[i].clone();
                reset_fields(&mut f, &r.as_played, &["all".into()])?;
                p.fixed[i] = f;
                done.push(r.name.clone());
            }
            ("unname", Some(i)) => {
                p.fixed.remove(i);
                done.push(r.name.clone());
            }
            _ => skipped.push((r.name.clone(), "not a named bot".into())),
        }
    }
    Ok((done, skipped))
}

async fn api_bulk(State(st): State<Shared>, h: HeaderMap, Json(r): Json<BulkReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (g, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    let data = play_data(&st).map(|(_, d)| d);
    blocking(move || {
        let Some(text) = read_text(&f.people())? else { return Err(NOT_SET_UP.into()) };
        let mut people = parse(&text).people;
        let friends = crate::botfriends::load(&crate::botfriends::store_path());
        let (rows, _) = gather(&f, data.as_deref(), &people);
        let action = r.action.trim().to_ascii_lowercase();
        let (done, skipped) = bulk(&mut people, &rows, &r.names, &action, &friends)?;
        let skipped: Vec<Value> = skipped.into_iter().map(|(name, why)| json!({"name": name, "why": why})).collect();
        if done.is_empty() {
            return Ok(json!({"ok": true, "message": "Nothing changed.", "done": done, "skipped": skipped, "live": false, "status": status(&f)?}));
        }
        let wrote = save(&f, &SaveReq { people: Some(people), ..Default::default() })?;
        let live = wrote.contains(&"people") && reload(&g);
        use crate::i18n::Msg;
        let message = match (action.as_str(), live) {
            ("keep", true) => Msg::plural("tools.people.played.keepLive", "Saved: {{names}} is a named bot now, exactly as you last played them. The game knows now.", "Saved: {{names}} are named bots now, exactly as you last played them. The game knows now."),
            ("keep", false) => Msg::plural("tools.people.played.keepNext", "Saved: {{names}} is a named bot now, exactly as you last played them. Used from the next game.", "Saved: {{names}} are named bots now, exactly as you last played them. Used from the next game."),
            ("reset", true) => Msg::plural("tools.people.played.resetLive", "Saved: {{names}} is back as you last played them. The game knows now.", "Saved: {{names}} are back as you last played them. The game knows now."),
            ("reset", false) => Msg::plural("tools.people.played.resetNext", "Saved: {{names}} is back as you last played them. Used from the next game.", "Saved: {{names}} are back as you last played them. Used from the next game."),
            (_, true) => Msg::plural("tools.people.played.unnameLive", "Saved: {{names}} isn't a named bot any more: the game works them out from their name again. The game knows now.", "Saved: {{names}} aren't named bots any more: the game works them out from their names again. The game knows now."),
            (_, false) => Msg::plural("tools.people.played.unnameNext", "Saved: {{names}} isn't a named bot any more: the game works them out from their name again. Used from the next game.", "Saved: {{names}} aren't named bots any more: the game works them out from their names again. Used from the next game."),
        }
        .count(done.len())
        .arg("names", done.join(", "));
        // put, not annotate: the one-bot form has no {{count}} for annotate to find
        let mut v = json!({"ok": true, "done": done, "skipped": skipped, "live": live, "status": status(&f)?});
        message.put(&mut v, "message");
        Ok(v)
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/people/played", get(api_list))
        .route("/api/tools/people/played/edit", post(api_edit))
        .route("/api/tools/people/played/bulk", post(api_bulk))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::botfriends::{Friend, History, LastPlayer};
    use crate::botmemory::{BotMemory, Numbers};

    fn real() -> People {
        let t = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/configs/gamemodes/people.ini")).unwrap();
        parse(&t).people
    }

    fn mem(bot: &str, days: u32, last_day: i64) -> BotMemory {
        BotMemory { bot: bot.into(), numbers: Some(Numbers { feeling: 12, days, killed_you: 3, you_killed: 5, last_seen: last_day * 86400, text: String::new() }), ..Default::default() }
    }

    #[test]
    fn the_numbers_follow_gm_people() {
        let p = real();
        let (_, t, _) = who(&p, "Sable").unwrap();
        let (aim, reflexes, aggr, team) = numbers("Sable", &t);
        let h = name_seed("Sable");
        assert_eq!(aim as i32, (LEVEL[t[T_SKILL]] + h % 17 - 8).clamp(5, 99));
        assert_eq!(reflexes as i32, (LEVEL[t[T_SKILL]] + (h / 17) % 17 - 8).clamp(5, 99));
        assert!(aggr <= 100 && team <= 100);
        // a careful, chill, cold adult with no tag of their own: the table, less what the traits take off
        let mut t2 = [1usize; 10];
        t2[T_STYLE] = 3;
        t2[T_AGE] = 2;
        let (_, _, a2, m2) = numbers("Sable", &t2);
        assert_eq!(a2, ((0.2f32 + (h % 21 - 10) as f32 / 100.0) * 100.0).round() as u8);
        assert_eq!(m2, ((0.35f32 + ((h / 21) % 21 - 10) as f32 / 100.0) * 100.0).round() as u8);
    }

    #[test]
    fn the_list_joins_the_last_game_memories_and_friends() {
        let p = real();
        let traits = "warmth=warm ego=normal temper=chill talk=chatty humor=dry age=adult skill=good role=regular region=uk style=lurker hobby=fishing aim=71 reflexes=66 aggression=40 teamwork=22";
        let arch = p.archetypes[3].name.clone();
        let last = LastGame { map: "de_dust2".into(), mode: "classic".into(), when: 2_000_000_000, career: false, players: vec![
            LastPlayer { name: "Sable".into(), arch: arch.clone(), traits: traits.into(), kills: 9, deaths: 4, bot: true, ..Default::default() },
            LastPlayer { name: "You".into(), bot: false, ..Default::default() },
        ] };
        let memories = Memories { you: "STEAM_0:1:5".into(), bots: vec![mem("Sable", 4, 20_000), mem("Kettle", 2, 21_000), mem("Dave#2", 1, 21_000)] };
        let friends = Store { friends: vec![Friend { id: "f1".into(), kind: "bot".into(), card: crate::career::rosters::PlayerFile { name: "Glacier".into(), ..Default::default() }, history: History { games: 14, last: 1_500_000_000, ..Default::default() }, ..Default::default() }], ..Default::default() };
        let career = vec![(key("Kettle"), "Kettle (Ascension)".to_string())];
        let rows = played(&p, &memories, &[], Some(&last), &friends, &career);
        let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        // newest first; the second Dave isn't a regular of his own; you aren't a bot
        assert_eq!(names, ["Sable", "Kettle", "Glacier"]);
        let s = &rows[0];
        assert_eq!((s.from.as_str(), s.arch.as_str(), s.aim, s.reflexes, s.aggression, s.teamwork), ("game", arch.as_str(), 71, 66, 40, 22));
        assert_eq!((s.days, s.killed_you, s.you_killed, s.last_game.as_ref().map(|l| l.kills)), (4, 3, 5, Some(9)));
        assert_eq!(s.traits["style"], "lurker");
        assert_eq!(s.hobbies, ["fishing"]);
        // the named bot they'd become: exactly that (aim 71 is "good" already, so no skill of its own)
        assert_eq!(s.fixed.arch, arch);
        assert_eq!((s.fixed.aim, s.fixed.reflexes, s.fixed.aggression, s.fixed.teamwork), (Some(71), Some(66), Some(40), Some(22)));
        assert_eq!(s.fixed.traits, vec![Pair { key: "style".into(), value: "lurker".into() }]);
        let k = &rows[1];
        assert_eq!((k.from.as_str(), k.career.as_slice()), ("name", &["Kettle (Ascension)".to_string()][..]));
        assert_eq!(k.last_seen, 21_000 * 86400);
        let g = &rows[2];
        assert_eq!((g.games, g.friend.as_deref()), (Some(14), Some("f1")));
    }

    #[test]
    fn a_skill_the_aim_wouldnt_say_is_kept() {
        let p = real();
        let said = Said { arch: "-", traits: "skill=average style=rusher aim=45 reflexes=50 aggression=90 teamwork=20", when: 5, from: "game" };
        let mut r = row_for(&p, "Sable", Some(said), &[]);
        assert_eq!((r.from.as_str(), r.sure.as_str(), r.played_at), ("game", "played", 5));
        assert!(r.fixed.traits.contains(&Pair { key: "skill".into(), value: "average".into() }), "{:?}", r.fixed.traits);
        r.aim = 55;
        assert!(!fixed_from(&p, &r, "").traits.iter().any(|t| t.key == "skill"));
    }

    #[test]
    fn an_edit_starts_from_who_they_are_and_checks_what_it_is_given() {
        let mut p = real();
        let r = row_for(&p, "Sable", None, &[]);
        assert_eq!(r.from, "name");
        let req = EditReq { name: "Sable".into(), aim: Some(88), style: Some("awper".into()), ..Default::default() };
        let f = edited(&p, &r.fixed, &r.as_played, &req).unwrap();
        assert_eq!((f.aim, f.reflexes, f.arch.as_str()), (Some(88), r.fixed.reflexes, r.fixed.arch.as_str()));
        assert!(f.traits.contains(&Pair { key: "style".into(), value: "awper".into() }));
        let bad = |e: EditReq| edited(&p, &r.fixed, &r.as_played, &e).is_err();
        assert!(bad(EditReq { arch: Some("no_such_kind".into()), ..Default::default() }));
        assert!(bad(EditReq { aim: Some(101), ..Default::default() }));
        assert!(bad(EditReq { style: Some("sprinter".into()), ..Default::default() }));
        assert!(bad(EditReq { sex: Some("x".into()), ..Default::default() }));
        assert!(bad(EditReq { reset: vec!["hobbies".into()], ..Default::default() }));
        // made a named bot, then changed in place (one line for the name)
        let n = p.fixed.len();
        put_named(&mut p, f.clone()).unwrap();
        put_named(&mut p, Fixed { aim: Some(60), ..f }).unwrap();
        assert_eq!(p.fixed.len(), n + 1);
        assert_eq!(p.fixed.last().unwrap().aim, Some(60));
        assert!(check(&p).iter().all(|x| !x.error), "{:?}", check(&p));
        // and the list says so
        let again = row_for(&p, "Sable", None, &[]);
        assert_eq!((again.named, again.from.as_str(), again.aim), (true, "named", 60));
    }

    /// A line as gm_people writes it (write_played: person_traits, then sex= and named=1)
    const VEX: &str = "warmth=cold ego=showoff temper=tilty talk=chatty humor=troll age=teen skill=pro role=clan region=se style=rusher hobby=cars hobby=metal aim=83 reflexes=79 aggression=88 teamwork=31 sex=woman";

    #[test]
    fn people_played_reads_every_version_as_far_as_it_goes() {
        let text = format!("; Written by Loner-Strike (gm_people)\nv=1\n[bots]\n; name|when|games|archetype|traits\nVex|1766400000|12|salty_vet|{VEX}\nvex|1700000000|3|-|aim=10\nKettle|1766300000\nDave#2|1766400000|1|-|aim=50\nNova|1766200000|2|just_plays|aim=61 later=1 more=x|a field from a later version\n");
        let seen = parse_seen(&text);
        let names: Vec<&str> = seen.iter().map(|s| s.name.as_str()).collect();
        // (the first line for a name is the newest one; a second bot with a name isn't a regular)
        assert_eq!(names, ["Vex", "Kettle", "Nova"]);
        assert_eq!((seen[0].when, seen[0].games, seen[0].arch.as_str(), seen[0].traits.as_str()), (1_766_400_000, 12, "salty_vet", VEX));
        assert_eq!((seen[1].when, seen[1].games, seen[1].traits.as_str()), (1_766_300_000, 0, ""));
        assert_eq!(seen[2].traits, "aim=61 later=1 more=x");
        // words it doesn't know are skipped, the rest read
        let (_, _, n, _) = read_traits(&seen[2].traits);
        assert_eq!(n[0], Some(61));
        // no file, or a file with no [bots]: nobody
        assert!(parse_seen("").is_empty() && parse_seen("v=2\nVex|1|1|-|aim=3").is_empty());
    }

    #[test]
    fn who_they_are_comes_from_the_record_then_the_last_game_then_the_name() {
        let p = real();
        let arch = p.archetypes[2].name.clone();
        let seen = vec![Seen { name: "Vex".into(), when: 1_766_400_000, games: 12, arch: arch.clone(), traits: VEX.into() }];
        let last = LastGame { when: 1_766_500_000, players: vec![
            LastPlayer { name: "Vex".into(), arch: "-".into(), traits: "style=camper aim=20".into(), bot: true, ..Default::default() },
            LastPlayer { name: "Sable".into(), arch: "-".into(), traits: "style=camper aim=44 reflexes=40 aggression=12 teamwork=60".into(), bot: true, ..Default::default() },
        ], ..Default::default() };
        let rows = played(&p, &Memories::default(), &seen, Some(&last), &Store::default(), &[]);
        let at = |n: &str| rows.iter().find(|r| r.name == n).unwrap();
        // the record first, even with a last game that says otherwise
        let v = at("Vex");
        assert_eq!((v.from.as_str(), v.sure.as_str(), v.played_at, v.arch.as_str(), v.aim, v.reflexes, v.aggression, v.teamwork), ("played", "played", 1_766_400_000, arch.as_str(), 83, 79, 88, 31));
        assert_eq!((v.traits["style"].as_str(), v.hobbies.clone(), v.games), ("rusher", vec!["cars".to_string(), "metal".to_string()], Some(12)));
        assert_eq!((v.as_played.sex.as_str(), v.fixed.sex.as_str()), ("woman", "woman"));
        // then your last game (one from before the record)
        let s = at("Sable");
        assert_eq!((s.from.as_str(), s.sure.as_str(), s.played_at, s.aim), ("game", "played", 1_766_500_000, 44));
        // then the name: someone the record doesn't have and the last game didn't
        let r = row_for(&p, "Kettle", said_for("Kettle", &seen, Some(&last)), &[]);
        assert_eq!((r.from.as_str(), r.sure.as_str(), r.played_at), ("name", "name", 0));
        // someone only in the record (met for less than 10 minutes, or with Bots remember you off) is listed too
        assert_eq!(rows.len(), 2);
        let only = played(&p, &Memories::default(), &seen, None, &Store::default(), &[]);
        assert_eq!((only.len(), only[0].last_seen, only[0].games), (1, 1_766_400_000, Some(12)));
    }

    #[test]
    fn a_career_matchs_last_game_is_never_who_they_are_outside_career() {
        let p = real();
        let text = "map=de_dust2\nmode=classic\nwhen=1766500000\ncareer=c-1-scrim1-1\n[players]\nVex|-|style=camper aim=20 reflexes=20 aggression=5 teamwork=5|9|4|0|0|1|0\nKettle|-|style=camper aim=20|1|1|0|0|1|0\n";
        let last = crate::botfriends::parse_last_game(text).unwrap();
        assert!(last.career);
        assert!(!crate::botfriends::parse_last_game(&text.replace("career=c-1-scrim1-1\n", "")).unwrap().career);
        let seen = vec![Seen { name: "Vex".into(), when: 1_766_400_000, games: 3, arch: "-".into(), traits: VEX.into() }];
        let rows = played(&p, &Memories::default(), &seen, Some(&last), &Store::default(), &[]);
        // Vex: as you last played him outside Career; Kettle (only in the Career match) isn't listed from it
        assert_eq!(rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["Vex"]);
        assert_eq!((rows[0].from.as_str(), rows[0].aim, rows[0].last_game.is_none()), ("played", 83, true));
        // and someone asked for by name falls through to the name, not the Career values
        let k = row_for(&p, "Kettle", said_for("Kettle", &seen, Some(&last)), &[]);
        assert_eq!((k.from.as_str(), k.sure.as_str()), ("name", "name"));
        assert_ne!(k.aim, 20);
    }

    #[test]
    fn as_played_round_trips_through_people_ini() {
        let doc = parse(&std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/configs/gamemodes/people.ini")).unwrap());
        let mut p = doc.people.clone();
        let arch = p.archetypes[2].name.clone();
        let said = Said { arch: &arch, traits: VEX, when: 1, from: "played" };
        let r = row_for(&p, "Vex", Some(said), &[]);
        // the named bot as played: the kind, style, the numbers and a woman; pro is what aim 83 says already
        let f = &r.as_played;
        assert_eq!((f.arch.as_str(), f.aim, f.reflexes, f.aggression, f.teamwork, f.sex.as_str()), (arch.as_str(), Some(83), Some(79), Some(88), Some(31), "woman"));
        assert_eq!(f.traits, vec![Pair { key: "style".into(), value: "rusher".into() }]);
        put_named(&mut p, f.clone()).unwrap();
        let back = parse(&doc.write(&p)).people;
        let again = back.fixed.iter().find(|x| x.name == "Vex").unwrap();
        assert_eq!(again, f);
        // named now: who they are from the next map is that named bot, and as played stays to reset to
        let named = row_for(&back, "Vex", Some(said), &[]);
        assert_eq!((named.from.as_str(), named.sure.as_str(), &named.fixed, &named.as_played), ("named", "played", again, f));
    }

    #[test]
    fn reset_puts_fields_back_as_played_one_by_one_or_all() {
        let p = real();
        let said = Said { arch: "-", traits: VEX, when: 1, from: "played" };
        let r = row_for(&p, "Vex", Some(said), &[]);
        let mine = Fixed { aim: Some(40), reflexes: Some(41), sex: "man".into(), traits: vec![Pair { key: "style".into(), value: "camper".into() }, Pair { key: "skill".into(), value: "newbie".into() }], ..r.as_played.clone() };
        // aim back, the rest yours; then a change on top of a reset
        let f = edited(&p, &mine, &r.as_played, &EditReq { reset: vec!["aim".into(), "style".into()], reflexes: Some(50), ..Default::default() }).unwrap();
        assert_eq!((f.aim, f.reflexes, f.sex.as_str()), (Some(83), Some(50), "man"));
        assert!(f.traits.contains(&Pair { key: "style".into(), value: "rusher".into() }) && f.traits.contains(&Pair { key: "skill".into(), value: "newbie".into() }), "{:?}", f.traits);
        // all: exactly as played (a skill the aim says already goes)
        let all = edited(&p, &mine, &r.as_played, &EditReq { reset: vec!["all".into()], ..Default::default() }).unwrap();
        assert_eq!(all, r.as_played);
    }

    #[test]
    fn bulk_keeps_resets_and_unnames_and_says_who_it_skipped() {
        let mut p = real();
        let seen = vec![
            Seen { name: "Vex".into(), when: 3, games: 1, arch: "-".into(), traits: VEX.into() },
            Seen { name: "Sable".into(), when: 2, games: 1, arch: "-".into(), traits: "style=camper aim=44".into() },
            Seen { name: "Glacier".into(), when: 1, games: 1, arch: "-".into(), traits: "aim=70".into() },
        ];
        let friends = Store { friends: vec![Friend { id: "f1".into(), kind: "bot".into(), card: crate::career::rosters::PlayerFile { name: "Glacier".into(), ..Default::default() }, ..Default::default() }], ..Default::default() };
        let rows = played(&p, &Memories::default(), &seen, None, &friends, &[]);
        let n = p.fixed.len();
        let names = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let (done, skipped) = bulk(&mut p, &rows, &names(&["Vex", "Sable", "Glacier", "Nobody", "vex"]), "keep", &friends).unwrap();
        assert_eq!(done, ["Vex", "Sable"]);
        assert_eq!(skipped.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["Glacier", "Nobody"]);
        assert_eq!(p.fixed.len(), n + 2);
        assert_eq!(p.fixed.iter().find(|f| f.name == "Vex").unwrap(), &rows[0].as_played);
        // a named bot changed, then put back as played
        p.fixed.iter_mut().find(|f| f.name == "Vex").unwrap().aim = Some(10);
        let (done, skipped) = bulk(&mut p, &rows, &names(&["Vex"]), "reset", &friends).unwrap();
        assert_eq!((done.len(), skipped.len(), p.fixed.iter().find(|f| f.name == "Vex").unwrap().aim), (1, 0, Some(83)));
        // and both taken out; keeping someone named already, or unnaming someone who isn't, is skipped
        assert_eq!(bulk(&mut p, &rows, &names(&["Vex", "Sable"]), "unname", &friends).unwrap().0.len(), 2);
        assert_eq!(p.fixed.len(), n);
        assert_eq!(bulk(&mut p, &rows, &names(&["Vex"]), "unname", &friends).unwrap().1.len(), 1);
        assert!(bulk(&mut p, &rows, &names(&["Vex"]), "explode", &friends).is_err());
        assert!(bulk(&mut p, &rows, &[], "keep", &friends).is_err());
    }
}
