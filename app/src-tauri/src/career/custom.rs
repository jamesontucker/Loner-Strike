//! Custom leagues (2.0.0; the user, 2026-12-10: "yeah sure, let people create their own"): in a
//! Custom world (budget.rs) the player makes the whole league: its tiers, their clans and every
//! player, and the map pool. Old clans from back in the day, a LAN party's teams, anything.
//!
//! - **The file** (`.lsleague`, JSON): `{format: "lsleague", version: 1, name, length, maps, tiers,
//!   clans, sparring, start}`. Tiers go from the bottom (where a new clan starts) up, at most four;
//!   they ride the ladder's divisions in order (open, main, premier, invite), so promotion,
//!   relegation, prize money, sponsors and the World Finals (the top tier's champion and its
//!   region's cup winner, regions.rs) work as in any career. A tier lists 2-40 clans; you make one more (or you are one
//!   you took over). A clan has 0-12 players (`rosters::PlayerFile`, plus an optional `real` name
//!   and `key`); fewer than five are made up to five at its strength. `maps` empty: the era's pool.
//! - **Checked strictly** (`check`): 1.5 MB at most, the format and version, every count above,
//!   names through the same filters as rosters and clans (night::safe_name, clan::sanitize: no
//!   quotes, separators, markup or control characters), keys and map names plain words (never a
//!   path), regions, styles, crests and colors as the clan page knows them. What can be fixed is
//!   fixed with a note (a clashing player name gets a number); what can't is refused with why.
//! - **Defaults are invented**: the template is the pre-made world (the Dial Tone League and the
//!   ladder's made-up clans) or a small league of made-up clans. Never real rosters; people may
//!   type any names they like into their own world.
//! - **Seasons** (season.rs, length.rs): a tier bigger than the season's weeks plays the first
//!   weeks of its round robin (every clan the same count), then the positional week and the
//!   playoffs; a tier of three has no semifinals (the top two play the final). Odd counts get a
//!   bye a week; the week you sit out is played with the week before it.
//! - **Between seasons** (`apply_edit`): the same editor changes the league for the next season:
//!   clans and players matched by key keep their history; a clan taken out of every tier stays in
//!   the world's history, its players with it; your own clan is edited on the Team and Clan pages.
//! - **Out of the Hall of Fame and ratings**: only a Custom world career has a custom league (the
//!   new-career request and the edit route both check), and a Custom world is already out of both.
//!
//! State: career extra "customLeague" {name, length, maps, tiers: [{name, clans: [ids]}], start};
//! a clan of it has extra "key" (its file key), a player of it extra "key" when the file gave one.

use super::rosters::{self, PlayerFile};
use super::save::{Career, Clan, Player};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const FORMAT: &str = "lsleague";
pub const VERSION: u32 = 1;
/// A league file's size at most (a full one, 160 clans of 12, is about 900 KB)
pub const MAX_BYTES: usize = 1536 * 1024;
pub const MAX_TIERS: usize = 4;
/// Clans a tier lists: at least two (you make the third), at most forty
pub const MIN_TIER: usize = 2;
pub const MAX_TIER: usize = 40;
/// The clans of a season at most (you among them)
pub const MAX_SEASON: usize = 40;
pub const MAX_CLANS: usize = 160;
pub const MAX_PLAYERS: usize = 12;
/// A clan plays five: fewer are made up to five at the clan's strength
pub const FIVE: usize = 5;
pub const MAX_MAPS: usize = 16;
pub const STRENGTH_MIN: u8 = 30;
pub const STRENGTH_MAX: u8 = 92;
pub const DEFAULT_STRENGTH: u8 = 60;
pub const STATE: &str = "customLeague";
/// The season lengths (length.rs): the most league weeks a season has
pub const LENGTHS: &[&str] = &["normal", "short"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct LeagueFile {
    pub format: String,
    pub version: u32,
    pub name: String,
    /// "normal" (8 league weeks at most) or "short" (6)
    pub length: String,
    /// the map pool (empty: the era's, year by year)
    pub maps: Vec<String>,
    /// the tiers, the bottom first
    pub tiers: Vec<TierFile>,
    pub clans: Vec<ClanEntry>,
    /// the practice partner (scrims, tryouts, practice nights); none: Sauna Rush
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sparring: Option<ClanEntry>,
    /// the tier a new career's own clan starts in (0: the bottom)
    pub start: usize,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct TierFile {
    pub name: String,
    /// its clans' keys
    pub clans: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ClanEntry {
    /// the clan's key in the file (letters, digits, - and _; tiers name clans by it)
    pub key: String,
    pub name: String,
    pub tag: String,
    pub region: String,
    /// crest colors, three #rrggbb
    pub colors: Vec<String>,
    /// the crest (clan.rs clean_logo: shape, pattern, symbol, three colors)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<Value>,
    /// how it plays (playbook.rs STYLES)
    pub style: String,
    /// its level, 30-92: the players made for it (and the editor's "set to strength")
    pub strength: u8,
    pub players: Vec<PlayerFile>,
}

fn bad_file() -> String {
    crate::i18n::Msg::new("career.league.badFile", "That isn't a Loner-Strike league file.").en()
}

/// A league file's text: the size, JSON, the format and the version (then `check`)
pub fn parse(text: &str) -> Result<LeagueFile, String> {
    if text.len() > MAX_BYTES {
        return Err(crate::i18n::Msg::new("career.league.tooBig", "That league file is too big (1.5 MB at most).").en());
    }
    let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| bad_file())?;
    from_value(v)
}

/// A league from the request: the file's text or the editor's object
pub fn from_request(v: &Value) -> Result<LeagueFile, String> {
    match v {
        Value::String(s) => parse(s),
        Value::Object(_) => {
            if serde_json::to_string(v).map(|s| s.len()).unwrap_or(usize::MAX) > MAX_BYTES {
                return Err(crate::i18n::Msg::new("career.league.tooBig", "That league file is too big (1.5 MB at most).").en());
            }
            from_value(v.clone())
        }
        _ => Err(bad_file()),
    }
}

fn from_value(v: Value) -> Result<LeagueFile, String> {
    if v["format"].as_str() != Some(FORMAT) {
        return Err(bad_file());
    }
    match v["version"].as_u64() {
        Some(1) => {}
        Some(n) if n > 1 => return Err(crate::i18n::Msg::new("career.league.newer", "That league file was made by a newer Loner-Strike. Update the app to open it.").en()),
        _ => return Err(bad_file()),
    }
    // (every field's type checked by the struct: a number where a name goes is refused, not guessed)
    serde_json::from_value(v).map_err(|_| bad_file())
}

/// A name as players and clans keep them: the game's separators, quotes, markup and control
/// characters gone (night::safe_name, clan::sanitize), no ; or # first (read as a note), trimmed
pub fn clean_name(s: &str, max: usize) -> String {
    let s = super::night::safe_name(s);
    let s: String = s.chars().filter(|ch| !ch.is_control() && !matches!(ch, '<' | '>' | '"' | '`')).collect();
    s.trim().trim_start_matches([';', '#']).trim().chars().take(max).collect()
}

/// A key: letters, digits, - and _ (1-24), lowercase; anything else isn't one
pub fn clean_key(s: &str) -> Option<String> {
    let k = s.trim().to_ascii_lowercase();
    (!k.is_empty() && k.len() <= 24 && k.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')).then_some(k)
}

/// A pool's map name as the league keeps it: plain (clean_map gives it back as it is) and a safe file
/// name (archive.rs safe_map)
pub fn pool_map_ok(m: &str) -> bool {
    clean_map(m).is_ok_and(|x| x == m) && crate::archive::safe_map(m)
}

/// A map name for the pool: a plain map name (de_ or cs_, letters, digits, _ and -), never a path;
/// ".bsp" at the end is dropped
pub fn clean_map(s: &str) -> Result<String, String> {
    let m = s.trim().to_ascii_lowercase();
    let m = m.strip_suffix(".bsp").unwrap_or(&m).to_string();
    let plain = !m.is_empty() && m.len() <= 31 && m.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
    if !plain {
        return Err(crate::i18n::Msg::new("career.league.mapPath", "{{map}} isn't a map name (just the name, like de_dust2: no folders).").arg("map", s.chars().take(40).collect::<String>()).en());
    }
    if !(m.starts_with("de_") || m.starts_with("cs_")) {
        return Err(crate::i18n::Msg::new("career.league.mapKind", "{{map}} isn't a bomb or hostage map: Career plays de_ and cs_ maps.").arg("map", &m).en());
    }
    Ok(m)
}

fn clean_region(r: &str, or: &str) -> String {
    let r = r.trim().to_ascii_lowercase();
    if super::tryouts::REGIONS.contains(&r.as_str()) {
        r
    } else {
        or.into()
    }
}

/// A clan of the file made fair (its players `check_player`); `taken` the player names so far
fn check_clan(e: &ClanEntry, i: usize, taken: &mut Vec<String>, notes: &mut Vec<String>) -> Result<ClanEntry, String> {
    let name = clean_name(&e.name, 24);
    if name.chars().count() < 2 {
        return Err(crate::i18n::Msg::new("career.league.clanName", "Clan {{n}} needs a name (two letters at least).").arg("n", i + 1).en());
    }
    let key = if e.key.trim().is_empty() {
        format!("c{}", i + 1)
    } else {
        clean_key(&e.key).ok_or_else(|| crate::i18n::Msg::new("career.league.clanKey", "{{clan}}'s key isn't plain letters and digits.").arg("clan", &name).en())?
    };
    let mut tag: String = clean_name(&e.tag, 5).chars().filter(|ch| !ch.is_whitespace()).collect();
    if tag.is_empty() {
        tag = name.split_whitespace().filter_map(|w| w.chars().next()).take(5).collect();
    }
    let region = clean_region(&e.region, "us");
    let hex = |s: &str| s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit());
    let colors: Vec<String> = if e.colors.len() == 3 && e.colors.iter().all(|c| hex(c)) { e.colors.iter().map(|c| c.to_lowercase()).collect() } else { vec![] };
    let logo = e.logo.as_ref().and_then(super::clan::clean_logo);
    let style = if super::playbook::STYLES.contains(&e.style.as_str()) { e.style.clone() } else { "plain".into() };
    let strength = if e.strength == 0 { DEFAULT_STRENGTH } else { e.strength.clamp(STRENGTH_MIN, STRENGTH_MAX) };
    if e.players.len() > MAX_PLAYERS {
        return Err(crate::i18n::Msg::new("career.league.clanPlayers", "{{clan}} has {{count}} players: 12 at most.").arg("clan", &name).arg("count", e.players.len()).en());
    }
    let mut players = Vec::new();
    for (j, f) in e.players.iter().enumerate() {
        players.push(check_player(f, &region, &name, j, taken, notes)?);
    }
    let mut pkeys: Vec<&str> = players.iter().map(|p| p.key.as_str()).filter(|k| !k.is_empty()).collect();
    pkeys.sort();
    if pkeys.windows(2).any(|w| w[0] == w[1]) {
        return Err(crate::i18n::Msg::new("career.league.playerKeyTwice", "Two players of {{clan}} have the same key.").arg("clan", &name).en());
    }
    Ok(ClanEntry { key, name, tag, region, colors, logo, style, strength, players })
}

/// A player of the file as a Custom world keeps him: rosters::player_from's rules without the
/// points budget (a Custom world has none), the name free in the world (a clash gets a number)
fn check_player(f: &PlayerFile, region: &str, clan: &str, j: usize, taken: &mut Vec<String>, notes: &mut Vec<String>) -> Result<PlayerFile, String> {
    let mut f2 = f.clone();
    f2.name = clean_name(&f.name, 24);
    let mut p = rosters::player_from_as(&f2, "x", "x", false).map_err(|_| crate::i18n::Msg::new("career.league.playerName", "Player {{n}} of {{clan}} needs a name (two letters at least).").arg("n", j + 1).arg("clan", clan).en())?;
    let base = p.name.clone();
    let mut name = base.clone();
    let mut k = 2;
    while taken.iter().any(|t| t.eq_ignore_ascii_case(&name)) {
        name = format!("{base}{k}");
        k += 1;
    }
    if name != base {
        notes.push(crate::i18n::Msg::new("career.league.renamed", "Two players were called {{name}}: the one in {{clan}} is {{now}} now.").arg("name", &base).arg("clan", clan).arg("now", &name).en());
    }
    p.name = name.clone();
    taken.push(name);
    if p.region.len() != 2 || !p.region.bytes().all(|b| b.is_ascii_lowercase()) {
        p.region = region.into();
    }
    let mut out = rosters::player_file(&p);
    out.gender = if f.gender == "f" || f.gender == "m" { f.gender.clone() } else { String::new() };
    out.real = clean_name(&f.real, 32);
    out.key = if f.key.trim().is_empty() { String::new() } else { clean_key(&f.key).unwrap_or_default() };
    Ok(out)
}

/// A league file checked and made fair: the normalized file, and notes on what was fixed. Refused
/// (with why) when it can't be: too many or too few of anything, a tier naming a clan that isn't
/// there or one twice, a map that isn't a plain map name.
pub fn check(f: &LeagueFile) -> Result<(LeagueFile, Vec<String>), String> {
    let mut notes = Vec::new();
    let name = clean_name(&f.name, 40);
    if name.chars().count() < 2 {
        return Err(crate::i18n::Msg::new("career.league.name", "The league needs a name (two letters at least).").en());
    }
    let length = if LENGTHS.contains(&f.length.as_str()) { f.length.clone() } else { "normal".into() };
    if f.maps.len() > MAX_MAPS {
        return Err(crate::i18n::Msg::new("career.league.maps", "A map pool has 16 maps at most.").en());
    }
    let mut maps: Vec<String> = Vec::new();
    for m in &f.maps {
        let m = clean_map(m)?;
        if !maps.contains(&m) {
            maps.push(m);
        }
    }
    if f.tiers.is_empty() || f.tiers.len() > MAX_TIERS {
        return Err(crate::i18n::Msg::new("career.league.tiers", "A league has 1 to 4 tiers.").en());
    }
    if f.clans.len() > MAX_CLANS {
        return Err(crate::i18n::Msg::new("career.league.clans", "A league has 160 clans at most.").en());
    }
    let mut taken: Vec<String> = Vec::new();
    let mut clans = Vec::new();
    for (i, e) in f.clans.iter().enumerate() {
        let c = check_clan(e, i, &mut taken, &mut notes)?;
        if clans.iter().any(|x: &ClanEntry| x.key == c.key) {
            return Err(crate::i18n::Msg::new("career.league.keyTwice", "Two clans have the key {{key}}.").arg("key", &c.key).en());
        }
        clans.push(c);
    }
    let sparring = match &f.sparring {
        Some(e) => {
            let mut s = check_clan(e, f.clans.len(), &mut taken, &mut notes)?;
            s.key = "sparring".into();
            Some(s)
        }
        None => None,
    };
    let mut tiers = Vec::new();
    let mut placed: Vec<String> = Vec::new();
    for (i, t) in f.tiers.iter().enumerate() {
        let tname = clean_name(&t.name, 24);
        let tname = if tname.is_empty() { crate::i18n::Msg::new("career.league.tierN", "Tier {{n}}").arg("n", i + 1).en() } else { tname };
        if t.clans.len() < MIN_TIER || t.clans.len() > MAX_TIER {
            return Err(crate::i18n::Msg::new("career.league.tierSize", "{{tier}} has {{count}} clans: a tier has 2 to 40 (you make one more).").arg("tier", &tname).arg("count", t.clans.len()).en());
        }
        let mut ids = Vec::new();
        for k in &t.clans {
            let k = clean_key(k).ok_or_else(|| crate::i18n::Msg::new("career.league.tierKey", "{{tier}} names a clan that isn't in the file.").arg("tier", &tname).en())?;
            if !clans.iter().any(|c| c.key == k) {
                return Err(crate::i18n::Msg::new("career.league.tierKey", "{{tier}} names a clan that isn't in the file.").arg("tier", &tname).en());
            }
            if placed.contains(&k) {
                let cname = clans.iter().find(|c| c.key == k).map(|c| c.name.clone()).unwrap_or_default();
                return Err(crate::i18n::Msg::new("career.league.twoTiers", "{{clan}} is in two tiers.").arg("clan", cname).en());
            }
            placed.push(k.clone());
            ids.push(k);
        }
        tiers.push(TierFile { name: tname, clans: ids });
    }
    let start = if f.start < tiers.len() { f.start } else { 0 };
    let out = LeagueFile { format: FORMAT.into(), version: VERSION, name, length, maps, tiers, clans, sparring, start };
    Ok((out, notes))
}

/// The made-up handles for filling clans: the ladder's, then the same with a number
fn handle(i: usize) -> String {
    let h = super::ladder::HANDLES;
    let base = h[i % h.len()];
    match i / h.len() {
        0 => base.into(),
        n => format!("{base}{}", n + 1),
    }
}

/// Clans with fewer than five players filled up to five at their strength (the positions they
/// lack first), seeded by `seed` and the clan's key: the same names and numbers every time
pub fn fill(f: &mut LeagueFile, seed: &str) {
    let mut taken: Vec<String> = f.clans.iter().chain(f.sparring.iter()).flat_map(|c| c.players.iter().map(|p| p.name.to_lowercase())).collect();
    let mut next = super::ladder::roll_in(seed, "fill") as usize % super::ladder::HANDLES.len();
    let clans = f.clans.iter_mut().chain(f.sparring.iter_mut());
    for c in clans {
        let mut j = c.players.len();
        while c.players.len() < FIVE {
            let have: Vec<String> = c.players.iter().map(|p| p.pos.clone()).collect();
            let pos = super::ladder::POS.iter().find(|p| !have.iter().any(|h| h == *p)).copied().unwrap_or(super::ladder::POS[j % 5]);
            let mut name = handle(next);
            while taken.contains(&name.to_lowercase()) {
                next += 1;
                name = handle(next);
            }
            next += 1;
            taken.push(name.to_lowercase());
            j += 1;
            let mut p = super::ladder::made_player(seed, &format!("{}/{j}", c.key), "x", pos, c.strength as u32, &name, &c.region);
            p.age = p.age.max(16);
            let mut pf = rosters::player_file(&p);
            // (the career's Men <-> Women slider decides)
            pf.gender = String::new();
            c.players.push(pf);
        }
    }
}

/// A clan's five skills (aim, reflexes, nerve, teamwork, utility) moved so their average is near
/// the strength, each player keeping his shape (the editor's "set to strength")
pub fn set_strength(e: &mut ClanEntry, strength: u8) {
    let to = strength.clamp(STRENGTH_MIN, STRENGTH_MAX) as i32;
    e.strength = to as u8;
    for p in e.players.iter_mut() {
        let s = &mut p.stats;
        let sum = s.aim as i32 + s.reflexes as i32 + s.nerve as i32 + s.teamwork as i32 + s.utility as i32;
        let d = to - sum / 5;
        for v in [&mut s.aim, &mut s.reflexes, &mut s.nerve, &mut s.teamwork, &mut s.utility] {
            *v = (*v as i32 + d).clamp(rosters::MIN_STAT as i32, rosters::MAX_STAT as i32) as u8;
        }
    }
}

// ---- templates -----------------------------------------------------------------------------

fn entry_of(c: &Career, clan: &Clan) -> ClanEntry {
    let players: Vec<PlayerFile> = c
        .players
        .iter()
        .filter(|p| p.clan == clan.id)
        .map(|p| {
            let mut f = rosters::player_file(p);
            f.key = p.extra.get("key").and_then(|v| v.as_str()).map(String::from).unwrap_or_else(|| clean_key(&p.id).unwrap_or_default());
            f.real = p.extra.get("real").and_then(|v| v.as_str()).unwrap_or("").into();
            f
        })
        .take(MAX_PLAYERS)
        .collect();
    let level = if players.is_empty() { DEFAULT_STRENGTH as u32 } else { players.iter().map(|p| (p.stats.aim as u32 + p.stats.reflexes as u32 + p.stats.nerve as u32 + p.stats.teamwork as u32 + p.stats.utility as u32) / 5).sum::<u32>() / players.len() as u32 };
    ClanEntry {
        key: clan.extra.get("key").and_then(|v| v.as_str()).map(String::from).unwrap_or_else(|| clean_key(&clan.id).unwrap_or_else(|| "clan".into())),
        name: clan.name.clone(),
        tag: clan.tag.clone(),
        region: clan.region.clone(),
        colors: clan.extra.get("colors").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        logo: clan.extra.get("logo").cloned(),
        style: super::playbook::style_of(&clan.id, &clan.extra),
        strength: (level as u8).clamp(STRENGTH_MIN, STRENGTH_MAX),
        players,
    }
}

/// The pre-made world as a league file: the Dial Tone League and the ladder's three tiers above it
/// (the clans a career makes for them, from `seed`), Sauna Rush as the practice partner. All
/// invented.
pub fn template_dialtone(seed: &str, game: &str) -> LeagueFile {
    let mut c = super::new_career(seed, game, 0);
    let mut tiers = Vec::new();
    for d in super::ladder::DIVISIONS {
        let ids = super::ladder::clans_for(&mut c, d);
        tiers.push((d, ids));
    }
    let mut clans = Vec::new();
    let mut tier_files = Vec::new();
    for (d, ids) in &tiers {
        let mut keys = Vec::new();
        for id in ids {
            let Some(clan) = c.others.iter().chain([&c.clan]).find(|o| &o.id == id).cloned() else { continue };
            let e = entry_of(&c, &clan);
            keys.push(e.key.clone());
            if !clans.iter().any(|x: &ClanEntry| x.key == e.key) {
                clans.push(e);
            }
        }
        tier_files.push(TierFile { name: super::ladder::league_name(d), clans: keys });
    }
    // (the tiers' names without the league's own in front)
    let short = ["Open", "Main", "Premier", "Invite"];
    for (t, s) in tier_files.iter_mut().zip(short) {
        t.name = s.into();
    }
    let sparring = c.others.iter().find(|o| o.id == super::world::SPARRING.id).map(|o| entry_of(&c, o));
    LeagueFile { format: FORMAT.into(), version: VERSION, name: super::regions::full_league(&c).into(), length: "normal".into(), maps: vec![], tiers: tier_files, clans, sparring, start: 0 }
}

/// A small league of made-up clans: one tier of seven, their players made at mixed strengths
pub fn template_small(seed: &str) -> LeagueFile {
    let (adj, noun) = (super::ladder::ADJ, super::ladder::NOUN);
    let k = super::ladder::roll_in(seed, "small") as usize;
    let mut clans = Vec::new();
    for i in 0..7 {
        let name = format!("{} {}", adj[(k + i * 7) % adj.len()], noun[(k / 3 + i * 3) % noun.len()]);
        let tag: String = name.split(' ').filter_map(|w| w.chars().next()).collect();
        let strength = 52 + (super::ladder::roll_in(seed, &format!("small/{i}")) % 16) as u8;
        clans.push(ClanEntry { key: format!("c{}", i + 1), name, tag, region: "us".into(), style: super::playbook::STYLES[i % 5].into(), strength, ..Default::default() });
    }
    let mut f = LeagueFile {
        format: FORMAT.into(),
        version: VERSION,
        name: crate::i18n::Msg::new("career.league.myLeague", "My League").en(),
        length: "normal".into(),
        maps: vec![],
        tiers: vec![TierFile { name: crate::i18n::Msg::new("career.league.firstTier", "Division 1").en(), clans: clans.iter().map(|c| c.key.clone()).collect() }],
        clans,
        sparring: None,
        start: 0,
    };
    fill(&mut f, seed);
    f
}

// ---- in a career ---------------------------------------------------------------------------

/// Whether this career plays a custom league
pub fn on(c: &Career) -> bool {
    c.extra.get(STATE).is_some_and(|v| v.is_object())
}

fn state(c: &Career) -> Option<&Value> {
    c.extra.get(STATE).filter(|v| v.is_object())
}

/// The tiers (name, clan ids), the bottom first
pub fn tiers(c: &Career) -> Vec<(String, Vec<String>)> {
    let Some(s) = state(c) else { return vec![] };
    s["tiers"]
        .as_array()
        .map(|a| a.iter().map(|t| (t["name"].as_str().unwrap_or("").to_string(), t["clans"].as_array().map(|x| x.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default())).collect())
        .unwrap_or_default()
}

fn tier_index(division: &str) -> usize {
    super::ladder::DIVISIONS.iter().position(|d| *d == division).unwrap_or(0)
}

/// How many tiers the custom league has (None: not a custom league)
pub fn tier_count(c: &Career) -> Option<usize> {
    on(c).then(|| tiers(c).len().max(1))
}

/// A division's other clans in the custom league (you not among them): all of its tier, the
/// strongest when it lists more than a season holds
pub fn tier_clans(c: &Career, division: &str) -> Option<Vec<String>> {
    if !on(c) {
        return None;
    }
    let t = tiers(c);
    let i = tier_index(division).min(t.len().saturating_sub(1));
    let mut ids: Vec<String> = t.get(i).map(|x| x.1.clone()).unwrap_or_default();
    ids.retain(|id| *id != c.clan.id && c.others.iter().any(|o| &o.id == id));
    if ids.len() > MAX_SEASON - 1 {
        let st = |id: &String| (super::quick::strength(&super::season::five(c, id)) * 10.0) as i64;
        ids.sort_by_key(|id| std::cmp::Reverse(st(id)));
        ids.truncate(MAX_SEASON - 1);
    }
    Some(ids)
}

/// A division's name in the custom league: the league's own for one tier, else league and tier
pub fn tier_name(c: &Career, division: &str) -> Option<String> {
    let s = state(c)?;
    let t = tiers(c);
    let league = s["name"].as_str().unwrap_or("").to_string();
    if t.len() <= 1 {
        return Some(league);
    }
    let tier = t.get(tier_index(division).min(t.len() - 1)).map(|x| x.0.clone()).unwrap_or_default();
    Some(if tier.to_lowercase().contains(&league.to_lowercase()) { tier } else { format!("{league} {tier}") })
}

/// A division's tier name alone in the custom league (None: not a custom league)
pub fn tier_label(c: &Career, division: &str) -> Option<String> {
    on(c).then(|| tiers(c)).and_then(|t| t.get(tier_index(division).min(t.len().saturating_sub(1))).map(|x| x.0.clone()))
}

/// The custom pool (None: the era's)
pub fn maps(c: &Career) -> Option<Vec<String>> {
    // (never a name that isn't a plain map name: a pool from an imported career file is checked
    // when it comes in, regions.rs check_untrusted; this keeps a path out of every map whatever)
    let m: Vec<String> = state(c)?["maps"].as_array()?.iter().filter_map(|v| v.as_str()).filter(|m| pool_map_ok(m)).map(String::from).collect();
    (!m.is_empty()).then_some(m)
}

/// The round-robin weeks a season of the custom league plays at most (its league weeks less the
/// positional one)
pub fn rr_cap(c: &Career) -> Option<u32> {
    let s = state(c)?;
    Some(super::length::weeks_for(s["length"].as_str() == Some("short")) - 1)
}

/// A clan brought in from a roster (rosters.rs as_rival) takes the weakest's place in a custom
/// league's tier for good (the weakest stays in the world, in no tier)
pub fn join_tier(c: &mut Career, division: &str, id: &str, weakest: &str) {
    if !on(c) {
        return;
    }
    let i = tier_index(division);
    if let Some(t) = c.extra.get_mut(STATE).and_then(|s| s["tiers"].get_mut(i)).and_then(|t| t["clans"].as_array_mut()) {
        t.retain(|v| v.as_str() != Some(weakest) && v.as_str() != Some(id));
        t.push(json!(id));
    }
}

/// The tier a clan is in (its index)
fn tier_of(c: &Career, id: &str) -> Option<usize> {
    tiers(c).iter().position(|(_, ids)| ids.iter().any(|x| x == id))
}

fn put_state(c: &mut Career, f: &LeagueFile, ids: &[Vec<String>]) {
    let tiers: Vec<Value> = f.tiers.iter().zip(ids).map(|(t, ids)| json!({"name": t.name, "clans": ids})).collect();
    c.extra.insert(STATE.into(), json!({"name": f.name, "length": f.length, "maps": f.maps, "tiers": tiers, "start": f.start}));
}

fn clan_from(e: &ClanEntry, id: &str) -> Clan {
    let mut clan = Clan { id: id.into(), name: e.name.clone(), tag: e.tag.clone(), region: e.region.clone(), ..Default::default() };
    clan.extra.insert("key".into(), json!(e.key));
    clan.extra.insert("style".into(), json!(e.style));
    clan.extra.insert("strength".into(), json!(e.strength));
    if e.colors.len() == 3 {
        clan.extra.insert("colors".into(), json!(e.colors));
    }
    if let Some(l) = &e.logo {
        clan.extra.insert("logo".into(), l.clone());
    }
    super::clan::sanitize(&mut clan);
    clan
}

/// A free name in the career for one of the file's players
fn free_name(c: &Career, name: &str, me: &str) -> String {
    let taken = |n: &str| c.players.iter().any(|p| p.id != me && p.name.eq_ignore_ascii_case(n));
    if !taken(name) {
        return name.into();
    }
    (2..).map(|i| format!("{name}{i}")).find(|n| !taken(n)).unwrap()
}

fn player_in(c: &Career, f: &PlayerFile, id: &str, clan: &str, j: usize) -> Result<Player, String> {
    let mut p = rosters::player_from_as(f, id, clan, false)?;
    p.name = free_name(c, &p.name, id);
    p.bench = j >= FIVE;
    if !f.real.is_empty() {
        p.extra.insert("real".into(), json!(clean_name(&f.real, 32)));
    }
    if let Some(k) = clean_key(&f.key) {
        p.extra.insert("key".into(), json!(k));
    }
    // (a league player isn't a made one: no potential to grow into, no suspicion)
    p.extra.remove("custom");
    Ok(p)
}

/// The next free clan id (cw1, cw2...)
fn next_id(c: &Career) -> usize {
    c.others.iter().chain([&c.clan]).filter_map(|o| o.id.strip_prefix("cw").and_then(|n| n.parse::<usize>().ok())).max().unwrap_or(0) + 1
}

/// The practice partner from the file (Sauna Rush's place: scrims, tryouts and practice nights
/// play it): its name and look, and its players
fn set_sparring(c: &mut Career, e: &ClanEntry) -> Result<(), String> {
    let id = super::world::SPARRING.id.to_string();
    let mut clan = clan_from(e, &id);
    clan.extra.remove("key");
    c.others.retain(|o| o.id != id);
    c.others.push(clan);
    c.players.retain(|p| p.clan != id);
    for (j, f) in e.players.iter().enumerate() {
        let p = player_in(c, f, &format!("{id}x{}", j + 1), &id, j)?;
        c.players.push(p);
    }
    Ok(())
}

/// A new Custom world career into the custom league: the pre-made league's clans out, the file's
/// in (clans filled to five), the season in the start tier (or the tier of the clan you take
/// over, by its key). Your own clan (built or from a roster) joins the start tier; a clan you take
/// over becomes yours.
pub fn apply_new(c: &mut Career, file: &LeagueFile, takeover: Option<&str>, map_for: &dyn Fn(&str) -> String) -> Result<(), String> {
    if !super::budget::custom_world(c) {
        return Err(crate::i18n::Msg::new("career.league.customOnly", "A league of your own is for a Custom world career.").en());
    }
    let (mut f, _) = check(file)?;
    fill(&mut f, c.seed());
    // the pre-made world's clans and their people go (your own clan, candidates and the practice
    // partner stay)
    let me = c.clan.id.clone();
    let sparring = super::world::SPARRING.id;
    let keep = |id: &str| id == me || id == sparring;
    let gone: Vec<String> = c.others.iter().filter(|o| !keep(&o.id)).map(|o| o.id.clone()).collect();
    c.others.retain(|o| keep(&o.id));
    c.players.retain(|p| !gone.contains(&p.clan));
    if let Some(s) = &f.sparring {
        set_sparring(c, s)?;
    }
    // the file's clans
    let mut ids_by_key: Vec<(String, String)> = Vec::new();
    for e in &f.clans {
        let id = format!("cw{}", next_id(c));
        let clan = clan_from(e, &id);
        c.others.push(clan);
        for (j, pf) in e.players.iter().enumerate() {
            let p = player_in(c, pf, &format!("{id}p{}", j + 1), &id, j)?;
            c.players.push(p);
        }
        ids_by_key.push((e.key.clone(), id));
    }
    let id_of = |k: &str| ids_by_key.iter().find(|(key, _)| key == k).map(|(_, id)| id.clone());
    let tier_ids: Vec<Vec<String>> = f.tiers.iter().map(|t| t.clans.iter().filter_map(|k| id_of(k)).collect()).collect();
    put_state(c, &f, &tier_ids);
    // (the career's season length is the league's: length.rs reads it for the estimate and the view)
    let _ = super::length::set(c, super::length::start_year(c), &f.length);
    // your clan: one you take over, or yours joining the start tier
    let start = match takeover {
        Some(key) => {
            let id = id_of(key).ok_or_else(|| crate::i18n::Msg::new("career.noSuchClan", "That clan isn't in the league.").en())?;
            let t = tier_of(c, &id).ok_or_else(|| crate::i18n::Msg::new("career.league.takeNoTier", "Take over a clan that's in a tier.").en())?;
            if tier_ids[t].len() < 3 {
                return Err(crate::i18n::Msg::new("career.league.takeSmall", "Taking over needs a tier of three clans at least.").en());
            }
            take(c, &id);
            t
        }
        None => f.start,
    };
    // a fresh calendar: the preseason scrim on the pool's first map, then the season
    super::calendar::fresh(c);
    c.league = None;
    if takeover.is_some() {
        // (not the pre-made clan's channel: yours is the clan you took over)
        c.messages.clear();
        c.events.clear();
    }
    let pool = super::era::pool_of(c);
    let scrim = &super::world::NIGHTS[0];
    c.nights.push(super::save::Night { id: scrim.id.into(), kind: scrim.kind.into(), vs: sparring.into(), map: map_for(&pool[0]), maxrounds: scrim.maxrounds, playall: scrim.playall, knife: scrim.knife, overtime: scrim.overtime, state: "next".into(), ..Default::default() });
    let division = super::ladder::DIVISIONS[start.min(MAX_TIERS - 1)];
    let others = super::ladder::clans_for(c, division);
    let rival = strongest(c, &others);
    let name = tier_name(c, division).unwrap_or_default();
    super::season::start_with(c, others, &name, division, &rival, map_for);
    if takeover.is_some() {
        super::takeover::set_goal(c);
        let star = super::season::five(c, &c.clan.id).iter().max_by_key(|p| p.stats.aim).map(|p| p.id.clone());
        super::takeover::opening(c, star.as_deref());
    }
    Ok(())
}

fn strongest(c: &Career, ids: &[String]) -> String {
    ids.iter().max_by_key(|id| (super::quick::strength(&super::season::five(c, id)) * 10.0) as i64).cloned().unwrap_or_default()
}

/// A league clan becomes yours (takeover.rs's start, the pre-made clan gone instead of joining):
/// you take a starting spot (their weakest starter sits), they don't know you yet
fn take(c: &mut Career, id: &str) {
    let old = c.clan.id.clone();
    c.players.retain(|p| p.clan != old);
    let Some(target) = c.others.iter().find(|o| o.id == id).cloned() else { return };
    c.others.retain(|o| o.id != id);
    c.name = target.name.clone();
    c.clan = target;
    // (you're one of them now: room for you in the roster)
    let max = super::tryouts::max(c);
    let mut mine: Vec<String> = c.players.iter().filter(|p| p.clan == id).map(|p| p.id.clone()).collect();
    let left = json!({"season": c.season, "year": c.year, "why": "roster"});
    for extra in mine.split_off(max.min(mine.len())) {
        if let Some(p) = c.player_mut(&extra) {
            p.clan = super::people::LEFT.into();
            p.bench = false;
            p.extra.insert("left".into(), left.clone());
        }
    }
    let weakest = c.players.iter().filter(|p| p.clan == id && !p.bench).min_by_key(|p| (p.stats.aim as u32 * 2 + p.stats.reflexes as u32, p.id.clone())).map(|p| p.id.clone());
    if c.players.iter().filter(|p| p.clan == id && !p.bench).count() > 4 {
        if let Some(w) = weakest {
            if let Some(p) = c.player_mut(&w) {
                p.bench = true;
            }
        }
    }
    let star = super::season::five(c, id).iter().max_by_key(|p| p.stats.aim).map(|p| p.id.clone());
    for p in c.players.iter_mut().filter(|p| p.clan == id) {
        p.feel = if Some(&p.id) == star.as_ref() { -1 } else { 0 };
        p.morale = 0;
    }
    c.extra.insert("takeover".into(), json!({"from": id}));
}

/// Whether the league can be edited now: a Custom world with a custom league (or the pre-made one,
/// to make it a custom league), between two seasons (or before the first night)
pub fn editable(c: &Career) -> Result<(), String> {
    if !super::budget::custom_world(c) {
        return Err(crate::i18n::Msg::new("career.league.customOnly", "A league of your own is for a Custom world career.").en());
    }
    let between = c.league.as_ref().is_none_or(|s| !s.ended.is_empty());
    let fresh = c.nights.iter().all(|n| n.state == "next") && c.league.as_ref().is_some_and(|s| s.fixtures.iter().all(|f| f.score.is_none()));
    if !(between || fresh) {
        return Err(crate::i18n::Msg::new("career.league.between", "The league can be changed between seasons: when this one is over.").en());
    }
    if c.nights.iter().any(|n| n.state == "playing" || n.state == "simulating") || c.league.as_ref().is_some_and(|s| s.running.is_some()) {
        return Err(crate::i18n::Msg::new("career.league.busy", "A night is being played. Change the league when it's done.").en());
    }
    Ok(())
}

/// The career's league as a file (to share, or to edit): its tiers, every clan in them with its
/// players as they are now, your clan among them (without you), the practice partner, the pool
pub fn export(c: &Career) -> LeagueFile {
    let ts = tiers(c);
    let st = state(c).cloned().unwrap_or(Value::Null);
    let mut clans: Vec<ClanEntry> = Vec::new();
    let mut tier_files = Vec::new();
    let custom = on(c);
    let divs: Vec<(String, Vec<String>)> = if custom {
        ts.clone()
    } else {
        // (the pre-made league: its Open clans and the ladder's tiers made so far)
        super::ladder::DIVISIONS
            .iter()
            .map(|d| {
                let ids: Vec<String> = if *d == "open" { c.league.as_ref().filter(|s| s.division.is_empty() || s.division == "open").map(|s| s.clans.clone()).unwrap_or_else(|| super::world::LEAGUE.iter().map(|s| s.id.to_string()).collect()) } else { c.others.iter().filter(|o| o.extra.get("division").and_then(|v| v.as_str()) == Some(d)).map(|o| o.id.clone()).collect() };
                (["Open", "Main", "Premier", "Invite"][tier_index(d)].to_string(), ids)
            })
            .filter(|(_, ids)| ids.len() >= MIN_TIER)
            .collect()
    };
    // (your clan in the tier you're in now)
    let my_div = c.league.as_ref().map(|s| tier_index(if s.division.is_empty() { "open" } else { &s.division })).unwrap_or(0);
    for (i, (name, ids)) in divs.iter().enumerate() {
        let mut keys = Vec::new();
        let mut ids = ids.clone();
        if i == my_div && !ids.contains(&c.clan.id) {
            ids.push(c.clan.id.clone());
        }
        for id in &ids {
            let Some(clan) = c.others.iter().chain([&c.clan]).find(|o| &o.id == id) else { continue };
            let mut e = entry_of(c, clan);
            while clans.iter().any(|x| x.key == e.key) {
                e.key = format!("{}-{}", e.key, clans.len() + 1);
            }
            keys.push(e.key.clone());
            clans.push(e);
        }
        tier_files.push(TierFile { name: name.clone(), clans: keys });
    }
    let sparring = c.others.iter().find(|o| o.id == super::world::SPARRING.id).map(|o| entry_of(c, o));
    let name = st["name"].as_str().map(String::from).unwrap_or_else(|| super::regions::full_league(c).into());
    let length = st["length"].as_str().map(String::from).unwrap_or_else(|| super::length::length(c).into());
    let maps = st["maps"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default();
    // (as checked: a clan of more than 12 players keeps its first 12, and so on)
    let raw = LeagueFile { format: FORMAT.into(), version: VERSION, name, length, maps, tiers: tier_files, clans, sparring, start: my_div };
    check(&raw).map(|(f, _)| f).unwrap_or(raw)
}

/// The key of your own clan in an exported file (an edit leaves it alone)
pub fn my_key(c: &Career) -> String {
    c.clan.extra.get("key").and_then(|v| v.as_str()).map(String::from).unwrap_or_else(|| clean_key(&c.clan.id).unwrap_or_default())
}

/// The league changed between seasons (or before the first night): clans and players matched by
/// key keep their ids, memories and history; new ones come in; a clan in no tier stays in the
/// world (its history, its people) but plays no league; a player taken out of a clan leaves the
/// scene. Your own clan and players aren't touched here. The next season is made from it (or,
/// before the first night, this one again). Returns notes.
pub fn apply_edit(c: &mut Career, file: &LeagueFile, map_for: &dyn Fn(&str) -> String) -> Result<Vec<String>, String> {
    editable(c)?;
    let (mut f, mut notes) = check(file)?;
    let mine = my_key(c);
    if f.clans.iter().any(|e| e.key == mine) {
        notes.push(crate::i18n::Msg::new("career.league.yoursOnTeam", "Your own clan is changed on the Team and Clan pages: the file's copy of it was left out.").en());
    }
    fill(&mut f, &format!("{}/{}{}", c.seed(), c.season, c.year));
    let sparring = super::world::SPARRING.id;
    if let Some(s) = &f.sparring {
        set_sparring(c, s)?;
    }
    let mut ids_by_key: Vec<(String, String)> = vec![(mine.clone(), c.clan.id.clone())];
    for e in f.clans.iter().filter(|e| e.key != mine) {
        let existing = c.others.iter().find(|o| o.id != sparring && (o.extra.get("key").and_then(|v| v.as_str()) == Some(e.key.as_str()) || (o.extra.get("key").is_none() && clean_key(&o.id).as_deref() == Some(e.key.as_str())))).map(|o| o.id.clone());
        let id = existing.clone().unwrap_or_else(|| format!("cw{}", next_id(c)));
        let mut clan = clan_from(e, &id);
        if let Some(old) = c.others.iter().find(|o| o.id == id) {
            // (what the career added to the clan stays: its site, its history)
            for (k, v) in old.extra.iter() {
                clan.extra.entry(k.clone()).or_insert(v.clone());
            }
            clan.extra.remove("division");
        }
        c.others.retain(|o| o.id != id);
        c.others.push(clan);
        // the players: matched by key (or, from an export, by id), the rest new; the clan's own not
        // in the file leave the scene
        let mut kept = Vec::new();
        for (j, pf) in e.players.iter().enumerate() {
            let pid = c.players.iter().find(|p| p.clan == id && !pf.key.is_empty() && (p.extra.get("key").and_then(|v| v.as_str()) == Some(pf.key.as_str()) || p.id == pf.key)).map(|p| p.id.clone());
            let pid = pid.unwrap_or_else(|| {
                let mut n = j + 1;
                while c.players.iter().any(|p| p.id == format!("{id}p{n}")) {
                    n += 1;
                }
                format!("{id}p{n}")
            });
            let fresh = player_in(c, pf, &pid, &id, j)?;
            match c.player_mut(&pid) {
                Some(p) => {
                    // (who he is and his numbers from the file; his memories, form and mood stay)
                    p.name = fresh.name;
                    p.pos = fresh.pos;
                    p.stats = fresh.stats;
                    p.gun = fresh.gun;
                    p.age = fresh.age;
                    p.region = fresh.region;
                    p.arch = fresh.arch;
                    p.traits = fresh.traits;
                    p.pitch = fresh.pitch;
                    p.bench = fresh.bench;
                    for k in ["real", "bio", "voice", "micspam", "g", super::people::GENDER_FROM_FILE, "key"] {
                        match fresh.extra.get(k) {
                            Some(v) => {
                                p.extra.insert(k.into(), v.clone());
                            }
                            None => {
                                p.extra.remove(k);
                            }
                        }
                    }
                }
                None => c.players.push(fresh),
            }
            kept.push(pid);
        }
        for p in c.players.iter_mut().filter(|p| p.clan == id && !kept.contains(&p.id)) {
            p.clan = super::people::LEFT.into();
            p.bench = false;
            p.extra.insert("left".into(), json!({"season": c.season, "year": c.year, "why": "released"}));
        }
        ids_by_key.push((e.key.clone(), id));
    }
    let id_of = |k: &str| ids_by_key.iter().find(|(key, _)| key == k).map(|(_, id)| id.clone());
    let tier_ids: Vec<Vec<String>> = f.tiers.iter().map(|t| t.clans.iter().filter_map(|k| id_of(k)).filter(|id| *id != c.clan.id).collect()).collect();
    put_state(c, &f, &tier_ids);
    let _ = super::length::set(c, super::length::start_year(c), &f.length);
    super::people::assign_genders(c);
    // before the first night: this season made again from the league as it is now
    let fresh = c.league.as_ref().is_some_and(|s| s.ended.is_empty());
    if fresh {
        let s = c.league.clone().expect("the season");
        let div = if s.division.is_empty() { "open".to_string() } else { s.division.clone() };
        let div = super::ladder::DIVISIONS[tier_index(&div).min(f.tiers.len() - 1)];
        let ids: Vec<String> = s.fixtures.iter().map(super::season::night_id).collect();
        c.nights.retain(|n| !(ids.contains(&n.id) || ((n.id.starts_with('s') || n.id.starts_with('r')) && n.id[1..].parse::<u32>().is_ok())));
        let pool = super::era::pool_of(c);
        if let Some(n) = c.nights.iter_mut().find(|n| n.id == super::world::NIGHTS[0].id) {
            n.map = map_for(&pool[0]);
        }
        let others = super::ladder::clans_for(c, div);
        let rival = strongest(c, &others);
        let name = tier_name(c, div).unwrap_or_default();
        let level = s.level.clone();
        c.league = None;
        super::season::start_with(c, others, &name, div, &rival, map_for);
        if let Some(sn) = c.league.as_mut() {
            sn.level = level;
        }
        super::takeover::set_goal(c);
    }
    Ok(notes)
}

/// Takeover choices for the new-career page from a checked file: each tier's clans by strength
/// with what taking them over means (takeover.rs goal_for), their two best players
pub fn options(f: &LeagueFile) -> Vec<Value> {
    let strength = |e: &ClanEntry| -> f32 {
        let mut five: Vec<Player> = e.players.iter().take(FIVE).filter_map(|p| rosters::player_from_as(p, "x", "x", false).ok()).collect();
        if five.is_empty() {
            return e.strength as f32;
        }
        five.truncate(FIVE);
        super::quick::strength(&five.iter().collect::<Vec<_>>())
    };
    let mut out = Vec::new();
    for (t, tier) in f.tiers.iter().enumerate() {
        let mut all: Vec<(&ClanEntry, f32)> = tier.clans.iter().filter_map(|k| f.clans.iter().find(|e| &e.key == k)).map(|e| (e, strength(e))).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        let n = all.len();
        for (i, (e, s)) in all.iter().enumerate() {
            let mut stars: Vec<&PlayerFile> = e.players.iter().collect();
            stars.sort_by(|a, b| b.stats.aim.cmp(&a.stats.aim));
            out.push(json!({
                "id": e.key, "name": e.name, "tag": e.tag, "region": e.region, "colors": e.colors, "logo": e.logo,
                "strength": (*s * 10.0).round() / 10.0, "rank": i + 1, "goal": super::takeover::goal_for(i, n), "style": e.style,
                "stars": stars.iter().take(2).map(|p| json!({"id": format!("{}-{}", e.key, p.name), "name": p.name, "pos": p.pos, "aim": p.stats.aim, "age": p.age})).collect::<Vec<_>>(),
                "tier": t, "tierName": tier.name, "premade": false,
            }));
        }
    }
    out
}

/// What the editor needs besides the file: the limits and the choices
pub fn choices() -> Value {
    json!({
        "maxTiers": MAX_TIERS, "minTier": MIN_TIER, "maxTier": MAX_TIER, "maxClans": MAX_CLANS, "maxPlayers": MAX_PLAYERS, "five": FIVE,
        "maxMaps": MAX_MAPS, "strength": [STRENGTH_MIN, STRENGTH_MAX], "defaultStrength": DEFAULT_STRENGTH, "lengths": LENGTHS,
        "weeks": {"normal": super::length::NORMAL_WEEKS, "short": super::length::SHORT_WEEKS},
        "regions": super::tryouts::REGIONS, "styles": super::playbook::STYLES, "positions": rosters::POSITIONS, "guns": rosters::GUNS,
        "stat": [rosters::MIN_STAT, rosters::MAX_STAT], "maxBytes": MAX_BYTES,
        "traits": crate::tools::people::TRAITS.iter().filter(|(k, _)| matches!(*k, "warmth" | "ego" | "talk" | "humor" | "style")).map(|(k, v)| json!({"key": k, "values": v})).collect::<Vec<_>>(),
        "divisions": super::ladder::DIVISIONS,
    })
}

#[cfg(test)]
#[path = "custom_tests.rs"]
mod tests;
