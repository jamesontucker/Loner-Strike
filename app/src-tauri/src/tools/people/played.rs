//! Bot people › Played with (2.0.0): the bot regulars you've played with, each with who they are
//! now, and a way to make any of them a named bot (the same person in every game) from exactly that.
//!
//! Where the list comes from: files the game already writes for the app (nothing new in the plugins).
//! - `memories.txt` (gm_people; botmemory.rs): every bot with a day together (10 minutes or more on a
//!   day), a moment or a nickname for you: days together, kills each way, the last day together and
//!   how it feels about you. Written only while Bots remember you (gm_memory) is on.
//! - `last_game.ini` (gm_people; botfriends.rs): who was in your last game, with every trait, both
//!   hobbies and the aim, reflexes, aggression and teamwork the game played them by (person_traits).
//! - `botfriends.json`: bot friends, with games together. A friend's own line (botfriends.ini) is read
//!   after people.ini and a later line for a name wins, so a friend is changed on their card (Bot
//!   friends), never here.
//! - Career saves (and the people a new career starts with): a name that is a Career player too is
//!   marked. A Career night reads the career's own people (people_fixed.ini, read after people.ini),
//!   so a named bot made here doesn't change a career.
//!
//! Who they are (`from`): "game" as your last game played them; "named" their named bot; "name"
//! worked out from the name with people.ini now (people::who, and gm_people's person_traits numbers
//! for a plain lobby). A name the game has met keeps the kind it first got (gm_people's vault, which
//! the app doesn't read), so "name" can differ from the game when the kinds changed since.
//!
//! Each row carries `fixed`: the named bot it becomes, exactly as it is now (kind, play style, aim,
//! reflexes, aggression, teamwork, a man or a woman when one is chosen; a skill of its own only when
//! the aim alone would make it known as another level). Its traits not written are worked out from the
//! name and kind as they are now, so they stay too.
//!
//! Routes (app window; MCP reads the list, and editing asks):
//! - `GET /api/tools/people/played`: `{ok, game, memoryOn, lastGame: {map, mode, when} | null, room,
//!   bots: [Row]}` (newest first).
//! - `POST /api/tools/people/played/edit` `{name, arch?, style?, skill?, aim?, reflexes?, aggression?,
//!   teamwork?, sex?, micspam?, voice?}`: makes that bot a named bot from who they are now plus the
//!   changes given, or changes their named bot; saved like the page's Save (people.ini backed up first;
//!   the game reads it again when it runs). A bot friend is refused (their card is who they are).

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
    /// "game", "named" or "name" (module notes)
    pub from: String,
    /// unix seconds they last played with you (0: not known)
    pub last_seen: u64,
    /// days together (gm_people: 10 minutes or more on a day)
    pub days: u32,
    /// games together (bot friends only)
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
}

fn key(name: &str) -> String {
    bare_name(name).to_ascii_lowercase()
}

/// A last_game.ini traits field ("warmth=warm ... hobby=x hobby=y aim=61 reflexes=58 ...")
fn read_traits(s: &str) -> (Vec<Pair>, Vec<String>, [Option<u8>; 4]) {
    let (mut traits, mut hobbies, mut nums) = (vec![], vec![], [None; 4]);
    for (k, v) in s.split_whitespace().filter_map(|w| w.split_once('=')) {
        let k = k.to_ascii_lowercase();
        if let Some(i) = ["aim", "reflexes", "aggression", "teamwork"].iter().position(|n| *n == k) {
            nums[i] = v.parse::<u8>().ok().map(|n| n.min(100));
        } else if k == "hobby" {
            hobbies.push(v.to_string());
        } else if TRAITS.iter().any(|(n, vals)| *n == k && vals.contains(&v)) {
            traits.push(Pair { key: k, value: v.to_string() });
        }
    }
    (traits, hobbies, nums)
}

/// Who someone is now (who_now)
struct Now {
    arch: String,
    traits: std::collections::BTreeMap<String, String>,
    hobbies: Vec<String>,
    /// aim, reflexes, aggression, teamwork
    nums: [u8; 4],
    from: &'static str,
}

/// Who someone is now: from your last game when they were in it, else their named bot or their name
fn who_now(p: &People, name: &str, last: Option<(&str, &str)>, named: Option<&Fixed>) -> Now {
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
    let mut from = "name";
    if let Some(f) = named {
        from = "named";
        for (i, v) in [f.aim, f.reflexes, f.aggression, f.teamwork].into_iter().enumerate() {
            if let Some(v) = v {
                nums[i] = v.min(100);
            }
        }
    } else if let Some((a, t)) = last.filter(|(_, t)| !t.trim().is_empty()) {
        from = "game";
        let (tr, hob, n) = read_traits(t);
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
    Now { arch, traits, hobbies, nums, from }
}

/// The named bot someone becomes, as they are now (module notes)
fn fixed_from(p: &People, r: &Row) -> Fixed {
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
        sex: chosen_sex(p, &r.name).unwrap_or_default().to_string(),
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
fn row_for(p: &People, name: &str, last: Option<(&str, &str)>, career: &[(String, String)]) -> Row {
    let k = key(name);
    let named = p.fixed.iter().rev().find(|f| bare_name(&f.name).eq_ignore_ascii_case(&bare_name(name)));
    let Now { arch, traits, hobbies, nums: n, from } = who_now(p, name, last, named);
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
        named: named.is_some(),
        career: career.iter().filter(|(c, _)| *c == k).map(|(_, l)| l.clone()).collect(),
        ..Default::default()
    };
    r.fixed = named.cloned().unwrap_or_else(|| fixed_from(p, &r));
    r
}

/// The regulars you've played with, newest first (module notes)
pub fn played(p: &People, mem: &Memories, last: Option<&LastGame>, friends: &Store, career: &[(String, String)]) -> Vec<Row> {
    let mut rows: Vec<Row> = vec![];
    let at = |rows: &mut Vec<Row>, name: &str, lastp: Option<(&str, &str)>| -> usize {
        let k = key(name);
        if let Some(i) = rows.iter().position(|r| key(&r.name) == k) {
            return i;
        }
        rows.push(row_for(p, name, lastp, career));
        rows.len() - 1
    };
    // (your last game first: who they were in it is what the game itself said)
    if let Some(g) = last {
        for lp in g.players.iter().filter(|x| x.bot && !x.name.is_empty()) {
            let i = at(&mut rows, &lp.name, Some((lp.arch.as_str(), lp.traits.as_str())));
            let r = &mut rows[i];
            r.last_game = Some(InLast { kills: lp.kills, deaths: lp.deaths });
            r.last_seen = r.last_seen.max(g.when);
        }
    }
    for b in &mem.bots {
        // ("Dave#2": a second bot with the same name in one game, not a regular of its own)
        if b.bot.contains('#') || b.bot.is_empty() {
            continue;
        }
        let i = at(&mut rows, &b.bot, None);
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
        let i = at(&mut rows, &f.card.name, None);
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
    let friends = crate::botfriends::load(&crate::botfriends::store_path());
    let career = career_people(&careers_of(f));
    (played(p, &mem, last.as_ref(), &friends, &career), last)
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

/// The named bot after an edit: who they are now (or their named bot) with the changes given
fn edited(p: &People, start: &Fixed, r: &EditReq) -> Result<Fixed, String> {
    let mut f = start.clone();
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
        return Err(format!("There's room for {MAX_PEOPLE} named bots and that's reached: take one out first."));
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
        let fixed = edited(&people, &row.fixed, &r)?;
        put_named(&mut people, fixed.clone())?;
        let wrote = save(&f, &SaveReq { people: Some(people), ..Default::default() })?;
        let live = wrote.contains(&"people") && reload(&g);
        let mut message = if wrote.is_empty() {
            "Nothing changed.".to_string()
        } else if was_named {
            format!("Saved: {} is changed. {}", fixed.name, if live { "The game knows now." } else { "Used from the next game." })
        } else {
            format!("Saved: {} is a named bot now, the same person in every game. {}", fixed.name, if live { "The game knows now." } else { "Used from the next game." })
        };
        if !row.career.is_empty() {
            message.push_str(" Career keeps its own people: a career's nights still play them as the career has them.");
        }
        Ok(json!({"ok": true, "message": message, "live": live, "named": fixed, "career": row.career, "status": status(&f)?}))
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/people/played", get(api_list))
        .route("/api/tools/people/played/edit", post(api_edit))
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
        let last = LastGame { map: "de_dust2".into(), mode: "classic".into(), when: 2_000_000_000, players: vec![
            LastPlayer { name: "Sable".into(), arch: arch.clone(), traits: traits.into(), kills: 9, deaths: 4, bot: true, ..Default::default() },
            LastPlayer { name: "You".into(), bot: false, ..Default::default() },
        ] };
        let memories = Memories { you: "STEAM_0:1:5".into(), bots: vec![mem("Sable", 4, 20_000), mem("Kettle", 2, 21_000), mem("Dave#2", 1, 21_000)] };
        let friends = Store { friends: vec![Friend { id: "f1".into(), kind: "bot".into(), card: crate::career::rosters::PlayerFile { name: "Glacier".into(), ..Default::default() }, history: History { games: 14, last: 1_500_000_000, ..Default::default() }, ..Default::default() }], ..Default::default() };
        let career = vec![(key("Kettle"), "Kettle (Ascension)".to_string())];
        let rows = played(&p, &memories, Some(&last), &friends, &career);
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
        let mut r = row_for(&p, "Sable", Some(("-", "skill=average style=rusher aim=45 reflexes=50 aggression=90 teamwork=20")), &[]);
        assert_eq!(r.from, "game");
        assert!(r.fixed.traits.contains(&Pair { key: "skill".into(), value: "average".into() }), "{:?}", r.fixed.traits);
        r.aim = 55;
        assert!(!fixed_from(&p, &r).traits.iter().any(|t| t.key == "skill"));
    }

    #[test]
    fn an_edit_starts_from_who_they_are_and_checks_what_it_is_given() {
        let mut p = real();
        let r = row_for(&p, "Sable", None, &[]);
        assert_eq!(r.from, "name");
        let req = EditReq { name: "Sable".into(), aim: Some(88), style: Some("awper".into()), ..Default::default() };
        let f = edited(&p, &r.fixed, &req).unwrap();
        assert_eq!((f.aim, f.reflexes, f.arch.as_str()), (Some(88), r.fixed.reflexes, r.fixed.arch.as_str()));
        assert!(f.traits.contains(&Pair { key: "style".into(), value: "awper".into() }));
        assert!(edited(&p, &r.fixed, &EditReq { arch: Some("no_such_kind".into()), ..Default::default() }).is_err());
        assert!(edited(&p, &r.fixed, &EditReq { aim: Some(101), ..Default::default() }).is_err());
        assert!(edited(&p, &r.fixed, &EditReq { style: Some("sprinter".into()), ..Default::default() }).is_err());
        assert!(edited(&p, &r.fixed, &EditReq { sex: Some("x".into()), ..Default::default() }).is_err());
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
}
