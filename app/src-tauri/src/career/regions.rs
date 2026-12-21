//! Regions and regional cups (CAREER-PLAN.md 2.5 "Worldwide" and its season table; Career phase B,
//! 2.0.0). The world is seven regions, each with its own league and clans; you play in yours.
//!
//! - **Your region** comes from your clan's home country (New career's Home country), so a clan
//!   from Finland starts in the EuroLeague Open (Western Europe), one from Brazil in the Liga
//!   Latina de Clanes. The pre-made world and a takeover are the CXL's (North America).
//!   Kept as career extra "region". A save from before regions is in North America: its leagues,
//!   clans and history are the CXL's (`migrate`).
//! - **Leagues**: every region has the same ladder (Open, Main, Premier, Invite), named after its
//!   league ("EuroLeague Open", "EuroLeague Main", "EuroLeague Premier", "EuroLeague Invite").
//!   Open's clans are written per region (the v5 mockup's); the divisions above are made by the
//!   ladder (ladder.rs), their clans from the region's countries.
//! - **Regional cups** (the season's weeks 5-8, short seasons 3-5): every region plays a four-clan
//!   cup, semifinals (1 v 4, 2 v 3), then the final and a third-place game. Yours is between your
//!   region's best: the top division's top four at the cut (after week 4) when you're in it; its
//!   three best on paper and the division below's leader (a wild card: you, if you lead it) when
//!   you're one division under; its four best on paper otherwise. The other six regions' cups are
//!   between each region's four best clans (made once a career, around the World Cyber Gathering's level:
//!   Rival skill moves them, curve.rs worlds_shift).
//! - **Qualifying for the World Cyber Gathering** (eight clans): two from your region, the top division's
//!   champion and the regional cup's winner (the same clan: the top division's runner-up goes);
//!   when you're below the top division, the cup's two finalists. One from each other region: its
//!   cup's winner. A season with no world drawn (a save from before) keeps the old rule: the
//!   Invite final's two (worlds.rs).
//! - **Played by the same sim as the league**: every cup game and World Cyber Gathering game between two
//!   other clans goes by the career's Match simulation level (season.rs): Full plays them all on
//!   the hidden server, Balanced the ones of your next opponent and your rivals, Quick and Light
//!   none (the quick model). They wait in the league's queue; a queue entry names a league fixture,
//!   a cup game (CUP_BASE) or a World Cyber Gathering game (LAN_BASE). Your own cup games are nights of kind
//!   "cup" ("rc_semi", "rc_final", "rc_third"), played, watched or skipped like any.
//! - **When you're not going**, the World Cyber Gathering is played without you, a group day a league week
//!   (all of it once your season's over); the champion goes into the world's history. Starting the
//!   next season settles what's left from the quick model.
//!
//! State: career extra "region" (your region), "world" (this season's: `World`), "worldHistory"
//! [{season, year, champion, name, runnerUp, field, you, cups: [{region, name, champion}]}].

use super::league::{self, Fixture};
use super::save::{Career, Clan, Night, Outcome};
use super::{quick, season};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

pub struct Region {
    pub id: &'static str,
    /// its league (the bottom division); the ones above are named from `short`
    pub league: &'static str,
    pub short: &'static str,
    /// its home countries (gm_people region values; the first is its own when a made clan needs one)
    pub countries: &'static [&'static str],
    /// how strong its best are against the world's (skill points)
    pub bias: i32,
    /// its Open division's clans (name, tag, level), the strongest last (the season's rival); North
    /// America's are the CXL's written ones (world.rs)
    pub open: &'static [(&'static str, &'static str, u32)],
    /// its best clans, the four its regional cup is between when it isn't yours (id, name, tag,
    /// country, style); "wf.." are the World Finals clans of before (worlds.rs), kept by id
    pub top: &'static [(&'static str, &'static str, &'static str, &'static str, &'static str)],
    /// handles for its made players (one or two syllables, easy to say and to give orders to)
    pub handles: &'static [&'static str],
}

pub const REGIONS: &[Region] = &[
    Region {
        id: "na",
        league: "CXL – Cyberstrike Amateur League",
        short: "CXL",
        countries: &["us", "ca"],
        bias: 0,
        open: &[],
        top: &[("wna1", "simpLicity", "sL", "us", "fakes"), ("wna2", "Team 4D", "4D", "us", "plain"), ("wna3", "Evil Masterminds", "EM", "ca", "awp"), ("wna4", "United 6", "U6", "us", "rush")],
        handles: &["Ryder", "Dusk", "Mav", "Logan", "Jett", "Brody", "Tanner", "Sawyer", "Hux", "Grady", "Rocco", "Bishop", "Bodie", "Kane", "Archer", "Nash", "Blaze", "Fletch", "Duke", "Rhett"],
    },
    Region {
        id: "sa",
        league: "Liga Latina de Clanes",
        short: "LLC",
        countries: &["br", "ar", "cl"],
        bias: -1,
        open: &[("Tormenta", "TRM", 55), ("Os Brabos", "OSB", 58), ("Guerreiros", "GRR", 60), ("Los Lobos", "LBS", 64), ("Relâmpago", "RLP", 67), ("Caçadores", "CCD", 70), ("Bala Perdida", "BP", 74)],
        top: &[("wf3", "Feito no Rio", "FnR", "br", "rush"), ("wsa2", "g4x", "g4x", "br", "plain"), ("wsa3", "Los Tranquilos", "LT", "ar", "slow"), ("wsa4", "Curious Aim", "CA", "ar", "awp")],
        handles: &["Tatu", "Pedro", "Leco", "Biel", "Duda", "Lalo", "Memo", "Pipo", "Tito", "Bruxo", "Toro", "Zeca", "Beto", "Mono", "Chino", "Cuervo", "Rayo", "Pancho", "Nene", "Facu"],
    },
    Region {
        id: "eu",
        league: "ClanHub EuroLeague",
        short: "EuroLeague",
        countries: &["uk", "de", "fr", "nl", "se", "fi", "dk", "es"],
        bias: 2,
        open: &[("Team Insanity", "iNs", 54), ("aXiom", "aX", 58), ("Les Furieux", "LF", 61), ("Squadra Rossa", "SqR", 64), ("dynamiX", "dX", 66), ("Nordic Wolves", "NW", 69), ("eXcellence", "eXc", 76)],
        top: &[("wf1", "Pirates in Pyjamas", "PiP", "se", "awp"), ("wf2", "SX Esports", "SX", "se", "fakes"), ("wf4", "ratsports", "rat", "de", "plain"), ("weu4", "Frantic", "frn", "se", "rush")],
        handles: &["Jens", "Lasse", "Kalle", "Olli", "Sven", "Moritz", "Basti", "Timo", "Jules", "Florian", "Remy", "Thijs", "Sander", "Daan", "Pelle", "Mads", "Iker", "Rafa", "Gaz", "Robbo"],
    },
    Region {
        id: "ee",
        league: "Eastern Cyber League",
        short: "ECL",
        countries: &["pl", "ru", "ua"],
        bias: 2,
        open: &[("Arsenal", "ARS", 55), ("Delirium", "DLR", 57), ("Legion", "LGN", 60), ("Zenith", "ZNT", 63), ("Dynamo", "DNM", 66), ("Kometa", "KMT", 70), ("Red Star", "RS", 77)],
        top: &[("wf6", "Vortex.pro", "Vx", "ru", "rush"), ("wee2", "Hexagram", "Hx", "pl", "fakes"), ("wee3", "freeZe", "frZ", "ru", "slow"), ("wee4", "h3k", "h3k", "ru", "awp")],
        handles: &["Kuba", "Bartek", "Maciek", "Wojtek", "Sasha", "Dima", "Vova", "Kolya", "Zhenya", "Taras", "Bogdan", "Lyosha", "Grisha", "Roma", "Lev", "Tolik", "Fedya", "Yarik", "Igor", "Artem"],
    },
    Region {
        id: "as",
        league: "PC Bang Pro League",
        short: "PC Bang",
        countries: &["kr", "cn", "jp"],
        bias: 1,
        open: &[("Phantom", "PTM", 56), ("Storm", "STM", 59), ("Red Dragon", "RD", 62), ("Ronin", "RNN", 65), ("Eclipse", "ECL", 68), ("Thunder", "THD", 71), ("Black Tiger", "BT", 77)],
        top: &[("wf5", "WeMade WOLF", "WOLF", "kr", "fakes"), ("was2", "Prototype_kr", "pkr", "kr", "slow"), ("was3", "wNw", "wNw", "cn", "rush"), ("was4", "Packer Gaming", "PG", "cn", "awp")],
        handles: &["Jun", "Hyuk", "Jae", "Sung", "Hwan", "Wei", "Chen", "Feng", "Hao", "Kenji", "Ryo", "Kaito", "Daichi", "Sora", "Yuki", "Seojin", "Jian", "Haru", "Gen", "Minho"],
    },
    Region {
        id: "me",
        league: "NetWeb Gaming League",
        short: "NetWeb",
        countries: &["za", "tr", "eg"],
        bias: -2,
        open: &[("Sahara Storm", "SS", 53), ("Saqr", "SQR", 57), ("Lions of Cairo", "LoC", 60), ("Anatolia", "ANT", 63), ("Desert Eagles", "DE", 66), ("Springbok Gaming", "SBG", 70), ("Jozi Kings", "JZK", 74)],
        top: &[("wme1", "Desperado Gaming", "DSP", "za", "rush"), ("wme2", "Dark Corridor", "DC", "tr", "fakes"), ("wme3", "Nile Delay", "ND", "eg", "slow"), ("wme4", "Braai Squad", "BRS", "za", "plain")],
        handles: &["Thabo", "Sipho", "Lindo", "Ruan", "Jaco", "Pieter", "Emre", "Burak", "Yusuf", "Ozan", "Cem", "Mert", "Omar", "Karim", "Tarek", "Ziad", "Hany", "Amr", "Bongani", "Lwazi"],
    },
    Region {
        id: "oc",
        league: "CyberFragger League",
        short: "CFL",
        countries: &["au", "nz"],
        bias: -1,
        open: &[("Outback", "OB", 54), ("Southern Lights", "SL", 57), ("Riptide", "RPT", 60), ("Kiwi Strike", "KS", 62), ("Bushfire", "BF", 65), ("Redback", "RB", 69), ("Taipan", "TPN", 73)],
        top: &[("woc1", "Drop Bears", "DB", "au", "rush"), ("woc2", "Kiwi Flick", "KF", "nz", "awp"), ("woc3", "Sequel Gaming", "SQL", "au", "slow"), ("woc4", "junction zer0", "jz0", "au", "fakes")],
        handles: &["Bazza", "Davo", "Jacko", "Fergo", "Shane", "Kenzie", "Lachie", "Tama", "Wiremu", "Hemi", "Nikau", "Fozz", "Scotty", "Mitch", "Hamish", "Riley", "Rhys", "Coops", "Benno", "Tuck"],
    },
];

/// The region ids, in the map's order
pub fn ids() -> Vec<&'static str> {
    REGIONS.iter().map(|r| r.id).collect()
}

pub fn region(id: &str) -> Option<&'static Region> {
    REGIONS.iter().find(|r| r.id == id)
}

/// The region a home country is in (an unknown one: North America)
pub fn of_country(country: &str) -> &'static str {
    REGIONS.iter().find(|r| r.countries.contains(&country)).map_or("na", |r| r.id)
}

const KEY: &str = "region";

/// Your region (a save from before regions: North America, where its leagues are)
pub fn home(c: &Career) -> &'static str {
    c.extra.get(KEY).and_then(Value::as_str).and_then(region).map_or("na", |r| r.id)
}

pub fn set_home(c: &mut Career, id: &str) {
    let id = region(id).map_or("na", |r| r.id);
    c.extra.insert(KEY.into(), json!(id));
}

/// A save from before regions (no "region"): placed in North America, the CXL's
/// region, where its clans, rivals and history are (read when the career loads, save.rs)
pub fn migrate(c: &mut Career) {
    if c.extra.get(KEY).is_none() {
        c.extra.insert(KEY.into(), json!("na"));
        c.extra.insert("regionFrom".into(), json!("migrated"));
    }
}

/// The regions as this career names them: 2.0's world, or the names of before for a save made
/// before it (oldworld.rs: an old career keeps every name it had)
pub fn table(c: &Career) -> &'static [Region] {
    if super::world::new_names(c) {
        REGIONS
    } else {
        super::oldworld::REGIONS
    }
}

/// A region as this career names it
pub fn region_in(c: &Career, id: &str) -> Option<&'static Region> {
    table(c).iter().find(|r| r.id == id)
}

/// A division's league name in a region: its short name and the division ("CXL Open", "CXL Main",
/// "CXL Premier", "CXL Invite")
pub fn league_name(region_id: &str, division: &str) -> String {
    division_name(region(region_id).unwrap_or(&REGIONS[0]), division, true)
}

/// A division's league name in a region, as this career names it (an old save: "Dial Tone League",
/// "Dial Tone League Main", "Dial Tone Premier", "Dial Tone Invite")
pub fn league_name_for(c: &Career, region_id: &str, division: &str) -> String {
    let new = super::world::new_names(c);
    division_name(region_in(c, region_id).unwrap_or(&table(c)[0]), division, new)
}

fn division_name(r: &Region, division: &str, new: bool) -> String {
    match (division, new) {
        ("main", true) => format!("{} Main", r.short),
        ("main", false) => format!("{} Main", r.league),
        ("premier", _) => format!("{} Premier", r.short),
        ("invite", _) => format!("{} Invite", r.short),
        (_, true) => format!("{} Open", r.short),
        _ => r.league.to_string(),
    }
}

/// Your region's league by its whole name ("CXL – Cyberstrike Amateur League"), as this career
/// names it
pub fn full_league(c: &Career) -> &'static str {
    region_in(c, home(c)).unwrap_or(&table(c)[0]).league
}

/// A region's cup ("CXL Cup")
pub fn cup_name(region_id: &str) -> String {
    format!("{} Cup", region(region_id).unwrap_or(&REGIONS[0]).short)
}

/// A region's cup, as this career names it
pub fn cup_name_for(c: &Career, region_id: &str) -> String {
    format!("{} Cup", region_in(c, region_id).unwrap_or(&table(c)[0]).short)
}

/// A country for one of a region's made people or clans, seeded by `key`
pub fn country_for(c: &Career, region_id: &str, key: &str) -> String {
    let r = region(region_id).unwrap_or(&REGIONS[0]);
    r.countries[(roll(c, &format!("country/{key}")) as usize) % r.countries.len()].to_string()
}

fn roll(c: &Career, key: &str) -> u32 {
    super::ladder::roll_in(c.seed(), &format!("regions/{key}"))
}

/// A handle nobody in the career has: the region's own first, then the ladder's, then ones made
/// from words the way people wrote them ("v3lvet", "s0cket"); numbered only when every one of
/// those is taken (C-022: a "2" read like the same person twice on a scoreboard)
pub fn handle(c: &Career, region_id: &str, key: &str) -> String {
    // (2.0's handles are real-feeling ones, easy to give orders to by name; an old save keeps the
    // handles of before for the people it makes later, oldworld.rs)
    let r = region_in(c, region_id).unwrap_or(&table(c)[0]);
    let taken = |h: &str| c.players.iter().any(|p| p.name.eq_ignore_ascii_case(h));
    let start = roll(c, &format!("handle/{key}")) as usize;
    let all: Vec<&str> = r.handles.iter().chain(super::ladder::HANDLES.iter()).copied().collect();
    for i in 0..all.len() {
        let h = all[(start + i) % all.len()];
        if !taken(h) {
            return h.to_string();
        }
    }
    let made = made_handles();
    for i in 0..made.len() {
        let h = &made[(start + i) % made.len()];
        if !taken(h) {
            return h.clone();
        }
    }
    let base = all[start % all.len()];
    (2..).map(|n| format!("{base}{n}")).find(|h| !taken(h)).unwrap_or_else(|| base.to_string())
}

/// More handles: words with a vowel swapped for its number (first or last vowel), as 2004 wrote them
fn made_handles() -> Vec<String> {
    const MORE: &[&str] = &["frost", "viper", "pulse", "glitch", "shadow", "nova", "rogue", "drone", "flux", "venom", "blade", "spark", "havoc", "ripper", "mojo", "gecko", "pickle", "noodle", "waffle", "biscuit", "rocket", "turbo", "cobra", "falcon", "panda", "lemon", "pepper", "rascal", "goblin", "walrus"];
    let leet = |ch: char| match ch {
        'a' => Some('4'),
        'e' => Some('3'),
        'i' => Some('1'),
        'o' => Some('0'),
        _ => None,
    };
    let mut out: Vec<String> = Vec::new();
    for w in super::ladder::ADJ.iter().chain(super::ladder::NOUN.iter()).chain(MORE.iter()) {
        let mut w = w.to_lowercase();
        if w.len() > 4 && w.ends_with('s') {
            w.pop();
        }
        let vowels: Vec<usize> = w.char_indices().filter(|(_, ch)| leet(*ch).is_some()).map(|(i, _)| i).collect();
        for at in [vowels.first(), vowels.last()].into_iter().flatten() {
            let h: String = w.char_indices().map(|(i, ch)| if i == *at { leet(ch).unwrap_or(ch) } else { ch }).collect();
            if !out.contains(&h) {
                out.push(h);
            }
        }
    }
    out
}

/// A clan of five made for this career (none when it's there already)
fn make_clan(c: &mut Career, id: &str, name: &str, tag: &str, country: &str, style: &str, level: u32, division: &str, region_id: &str, handles: Option<&[&str]>) {
    // (made once; and never again as someone else when it's the clan you took over)
    if c.clan.id == id || c.others.iter().any(|o| o.id == id) {
        return;
    }
    let mut clan = Clan { id: id.into(), name: name.into(), tag: tag.into(), region: country.into(), ..Default::default() };
    clan.extra.insert("division".into(), json!(division));
    clan.extra.insert("zone".into(), json!(region_id));
    clan.extra.insert("style".into(), json!(style));
    // (a 2.0 clan's written crest, world.rs LOGOS; an old save's names have none: picked from the name)
    if let Some(l) = super::world::logo_for(name) {
        clan.extra.insert("logo".into(), l);
    }
    for (j, pos) in super::ladder::POS.iter().enumerate() {
        let pid = format!("{id}p{}", j + 1);
        let h = match handles.and_then(|h| h.get(j)) {
            Some(h) if !c.players.iter().any(|p| p.name.eq_ignore_ascii_case(h)) => h.to_string(),
            _ => handle(c, region_id, &pid),
        };
        let home = if roll(c, &format!("{pid}/away")) % 10 < 8 { country.to_string() } else { country_for(c, region_id, &pid) };
        let p = super::ladder::made_player(c.seed(), &pid, id, pos, level, &h, &home);
        c.players.push(p);
    }
    c.others.push(clan);
}

/// Another region's best (made for the cups and the World Cyber Gathering): never a scrim partner, a
/// weekend cup's clan or a poacher at home
pub fn abroad(o: &Clan) -> bool {
    o.extra.get("division").and_then(Value::as_str) == Some("world")
}

// ---- your region's Open --------------------------------------------------------------------------

/// Your region's Open clans, the strongest last (North America: the CXL's written
/// ones; another region's made the first time, at their written levels)
pub fn open_ids(c: &mut Career) -> Vec<String> {
    let home = home(c);
    if home == "na" {
        return super::world::LEAGUE.iter().map(|s| s.id.to_string()).collect();
    }
    let r = region_in(c, home).expect("a region");
    let mut out = Vec::new();
    for (i, (name, tag, level)) in r.open.iter().enumerate() {
        let id = format!("{home}o{}", i + 1);
        let country = country_for(c, home, &id);
        let style = ["rush", "awp", "slow", "fakes", "plain"][(roll(c, &format!("{id}/style")) % 5) as usize];
        make_clan(c, &id, name, tag, &country, style, *level, "open", home, None);
        out.push(id);
    }
    out
}

/// The ids your region's Open clans have (without making any)
pub fn open_known(c: &Career) -> Vec<String> {
    let home = home(c);
    if home == "na" {
        return super::world::LEAGUE.iter().map(|s| s.id.to_string()).collect();
    }
    let n = region_in(c, home).map_or(0, |r| r.open.len());
    (1..=n).map(|i| format!("{home}o{i}")).collect()
}

/// Your region's Open rival (the strongest, written last: Rampage Gaming in North America)
pub fn open_rival(c: &Career) -> String {
    open_known(c).last().cloned().unwrap_or_else(|| super::world::RIVAL.id.to_string())
}

/// The newcomer to your region's Open (another region's): a clan you took over leaves its eighth
/// place to it, as Ascension take it in North America. A made-up name, a new clan's level.
pub fn newcomer(c: &mut Career) -> String {
    let home = home(c);
    let id = format!("{home}o8");
    if c.clan.id != id && !c.others.iter().any(|o| o.id == id) {
        let taken: Vec<String> = c.others.iter().map(|o| o.name.clone()).chain([c.clan.name.clone()]).collect();
        let (adj, noun) = (super::ladder::ADJ, super::ladder::NOUN);
        let k = roll(c, "newcomer") as usize;
        let name = (0..400).map(|i| format!("{} {}", adj[(k + i * 7) % adj.len()], noun[(k / 3 + i * 3) % noun.len()])).find(|n| !taken.contains(n)).unwrap_or_else(|| "Fresh Start".into());
        let tag: String = name.split(' ').filter_map(|w| w.chars().next()).collect();
        let country = country_for(c, home, &id);
        make_clan(c, &id, &name, &tag, &country, "plain", 56, "open", home, None);
    }
    id
}

/// A fresh world in another region for taking over one of its clans (New career, Take over a
/// clan): that region's Open, Ascension standing in until you pick (they go home when you
/// do: takeover.rs). North America's is the pre-made world as it is.
pub fn region_world(c: &mut Career, region_id: &str, map_for: &dyn Fn(&str) -> String) -> Result<(), String> {
    let Some(r) = region(region_id) else { return Err(crate::i18n::Msg::new("career.badRegion", "That isn't one of the regions.").en()) };
    if r.id == "na" {
        return Ok(());
    }
    set_home(c, r.id);
    let dial: Vec<&str> = super::world::LEAGUE.iter().map(|s| s.id).collect();
    c.others.retain(|o| !dial.contains(&o.id.as_str()));
    c.players.retain(|p| !dial.contains(&p.clan.as_str()));
    c.league = None;
    c.nights.retain(|n| super::world::NIGHTS.iter().any(|s| s.id == n.id));
    season::start(c, map_for);
    Ok(())
}

/// A new career with your own clan placed in its home country's region: another region's Open
/// replaces the CXL's clans (Hiisi stays: the practice partner)
pub fn place(c: &mut Career) {
    let r = of_country(&c.clan.region);
    set_home(c, r);
    if r == "na" {
        return;
    }
    let dial: Vec<&str> = super::world::LEAGUE.iter().map(|s| s.id).collect();
    c.others.retain(|o| !dial.contains(&o.id.as_str()));
    c.players.retain(|p| !dial.contains(&p.clan.as_str()));
}

// ---- the world's season --------------------------------------------------------------------------

/// A regional cup
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Cup {
    pub region: String,
    pub name: String,
    /// its four, seeded (the semifinals: 1 v 4, 2 v 3)
    pub clans: Vec<String>,
    /// how each got in: "table" (the top division's top four at the cut), "wildcard" (the leader of
    /// the division below), "paper" (the top division's best on paper), "top" (another region's best)
    pub how: Vec<String>,
    /// semifinal 1, semifinal 2, then the final and the third-place game (stage semi/final/third)
    pub games: Vec<Fixture>,
    /// champion, runner-up, third, fourth (once it's over)
    pub places: Vec<String>,
}

/// One of the World Cyber Gathering's eight
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Entry {
    pub clan: String,
    pub region: String,
    /// "champion" (your top division's), "cup" (a regional cup's winner), "cupRunnerUp",
    /// "runnerUp" (the top division's, when its champion won the cup too), "instead" (in your place)
    pub how: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct World {
    pub year: u32,
    pub season: String,
    /// the seven regions' cups, the map's order
    pub cups: Vec<Cup>,
    /// the World Cyber Gathering's eight once known: your region's two first
    pub field: Vec<Entry>,
    /// the league week reached when the World Cyber Gathering began without you (a group day a week after it)
    pub lan_from: u32,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

const WORLD: &str = "world";
pub const HISTORY: &str = "worldHistory";

/// This season's world (none before the cut, nor in a season from before regions)
pub fn get(c: &Career) -> Option<World> {
    let w: World = serde_json::from_value(c.extra.get(WORLD)?.clone()).ok()?;
    (w.year == c.year && w.season == c.season).then_some(w)
}

fn put(c: &mut Career, w: &World) {
    c.extra.insert(WORLD.into(), serde_json::to_value(w).unwrap_or_default());
}

/// The division at the top of your ladder (a custom league's top tier)
pub fn top_division(c: &Career) -> &'static str {
    let n = super::custom::tier_count(c).unwrap_or(super::ladder::DIVISIONS.len()).clamp(1, super::ladder::DIVISIONS.len());
    super::ladder::DIVISIONS[n - 1]
}

fn division_of(c: &Career) -> &str {
    c.league.as_ref().map(|s| if s.division.is_empty() { "open" } else { s.division.as_str() }).unwrap_or("open")
}

fn div_index(d: &str) -> usize {
    super::ladder::DIVISIONS.iter().position(|x| *x == d).unwrap_or(0)
}

/// The season's cup weeks: the cut (the table the draw reads; 0 = on paper at the start), the
/// semifinals' week and the week the final and third-place game come after
pub fn weeks(s: &season::Season) -> (u32, u32, u32) {
    let rr = season::rr(s).max(1);
    let semi = rr.saturating_sub(2).max(1);
    (semi - 1, semi, (semi + 1).max(rr.min(semi + 2)))
}

/// The last league week whose matches are all played (0: none yet); the playoffs count on from it
pub fn reached(c: &Career) -> u32 {
    let Some(s) = c.league.as_ref() else { return 0 };
    let mut weeks: Vec<u32> = s.fixtures.iter().map(|f| f.week).collect();
    weeks.sort();
    weeks.dedup();
    let mut r = 0;
    for w in weeks {
        if s.fixtures.iter().filter(|f| f.week == w).all(|f| f.score.is_some()) {
            r = w;
        } else {
            break;
        }
    }
    r
}

fn strength(c: &Career, clan: &str) -> f32 {
    quick::strength(&season::five(c, clan))
}

/// The best `n` on paper
fn best(c: &Career, ids: &[String], n: usize) -> Vec<String> {
    let mut v: Vec<(String, f32)> = ids.iter().map(|id| (id.clone(), strength(c, id))).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    v.into_iter().take(n).map(|(id, _)| id).collect()
}

/// Another region's four best (made once a career: around the World Cyber Gathering's level, its own bias,
/// moved by Rival skill)
pub fn top_clans(c: &mut Career, region_id: &str) -> Vec<String> {
    let Some(r) = region_in(c, region_id) else { return vec![] };
    let mut out = Vec::new();
    for (id, name, tag, country, style) in r.top {
        if !c.others.iter().any(|o| o.id == *id) {
            let level = (72 + (roll(c, &format!("{id}/level")) % 13) as i32 + r.bias + super::curve::worlds_shift(c)).clamp(55, 92) as u32;
            // (2.0's parody clans: their parody handles, world.rs PROS; an old save's World Cyber Gathering
            // clans of before keep their written handles)
            let pros = if super::world::new_names(c) { super::world::pros(id) } else { None };
            let handles: Option<Vec<&str>> = match pros {
                Some(five) => Some(five.iter().map(|p| p.handle).collect()),
                None if super::world::new_names(c) => None,
                None => id.strip_prefix("wf").and_then(|n| n.parse::<usize>().ok()).map(|n| super::worlds::HANDLES.iter().skip((n - 1) * 5).take(5).copied().collect()),
            };
            make_clan(c, id, name, tag, country, style, level, "world", region_id, handles.as_deref());
            // (the AWPer's parody aims a little better; the in-game leader's calls: teamwork and utility)
            for (j, pro) in pros.into_iter().flatten().enumerate() {
                let pid = format!("{id}p{}", j + 1);
                if let Some(p) = c.players.iter_mut().find(|p| p.id == pid) {
                    let up = |v: u8, by: u8| v.saturating_add(by).min(94);
                    if p.pos == "awp" {
                        p.stats.aim = up(p.stats.aim, 3);
                    }
                    if pro.igl {
                        p.stats.teamwork = up(p.stats.teamwork, 8);
                        p.stats.utility = up(p.stats.utility, 5);
                        p.stats.nerve = up(p.stats.nerve, 3);
                    }
                }
            }
        }
        // (a World Cyber Gathering clan made before regions: now its region's)
        if let Some(o) = c.others.iter_mut().find(|o| o.id == *id) {
            o.extra.insert("zone".into(), json!(region_id));
        }
        out.push(id.to_string());
    }
    out
}

/// Your region's cup: its four and how each got in
fn home_cup(c: &mut Career) -> Vec<(String, &'static str)> {
    let top = top_division(c);
    let mine = division_of(c).to_string();
    let Some(s) = c.league.clone() else { return vec![] };
    let (cut, _, _) = weeks(&s);
    let table = || {
        let fx: Vec<Fixture> = s.fixtures.iter().filter(|f| f.stage == "league" && f.week <= cut).cloned().collect();
        league::standings(&s.clans, &fx)
    };
    if mine == top {
        return table().into_iter().take(4).map(|r| (r.clan, "table")).collect();
    }
    let ids = super::ladder::clans_for(c, top);
    if div_index(&mine) + 1 == div_index(top) {
        let leader = table().first().map(|r| r.clan.clone()).unwrap_or_default();
        let mut four: Vec<(String, &'static str)> = best(c, &ids, 3).into_iter().map(|id| (id, "paper")).collect();
        if !leader.is_empty() {
            four.push((leader, "wildcard"));
        }
        return four;
    }
    best(c, &ids, 4).into_iter().map(|id| (id, "paper")).collect()
}

/// The cups drawn: yours from the cut's table, the rest from each region's best; their semifinals
fn draw(c: &mut Career) {
    let home = home(c);
    let mut cups = Vec::new();
    for r in REGIONS {
        let (clans, how): (Vec<String>, Vec<String>) = if r.id == home {
            home_cup(c).into_iter().map(|(id, h)| (id, h.to_string())).unzip()
        } else {
            let ids = top_clans(c, r.id);
            // (seeded by strength: the region's favorite is 1)
            let ids = best(c, &ids, 4);
            let n = ids.len();
            (ids, vec!["top".to_string(); n])
        };
        cups.push(Cup { region: r.id.into(), name: cup_name_for(c, r.id), clans, how, ..Default::default() });
    }
    // (a top division of fewer than four: no cup, its best on paper go)
    for k in cups.iter_mut().filter(|k| k.clans.len() < 4) {
        k.places = best(c, &k.clans, 4);
    }
    let w = World { year: c.year, season: c.season.clone(), cups, ..Default::default() };
    put(c, &w);
    let me = c.clan.id.clone();
    let mine = w.cups.iter().find(|k| k.region == home).is_some_and(|k| k.clans.contains(&me));
    let home_cup = w.cups.iter().find(|k| k.region == home).cloned().unwrap_or_default();
    let names = home_cup.clans.iter().map(|id| c.clan_name(id)).collect::<Vec<_>>().join(", ");
    let week = reached(c);
    if home_cup.clans.len() == 4 {
        news(c, week, if mine { "news.cupDrawnIn" } else { "news.cupDrawn" }, json!({"cup": home_cup.name, "clans": names}));
        if mine {
            super::story::say(c, "#clan", "*", "worldView.irc.cupIn", json!({"cup": home_cup.name}), "");
        }
    }
    for k in 0..w.cups.len() {
        semis(c, k);
    }
}

fn news(c: &mut Career, week: u32, key: &str, args: Value) {
    if let Some(s) = c.league.as_mut() {
        s.news.push(season::News { week, key: key.into(), args: args.as_object().cloned().unwrap_or_default() });
    }
}

/// A cup game's map: one of the season's pool, seeded
fn cup_map(c: &Career, key: &str) -> String {
    let pool = super::era::pool_of(c);
    let m = pool[(roll(c, &format!("map/{}/{}/{key}", c.year, c.season)) as usize) % pool.len().max(1)].clone();
    super::map_for(&c.game, &m)
}

/// The queue entry of a cup game (CUP_BASE + cup * 8 + game) and of a World Cyber Gathering game
pub const CUP_BASE: usize = 1 << 20;
pub const LAN_BASE: usize = 1 << 21;

/// Where a queue entry points
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum At {
    League(usize),
    Cup(usize, usize),
    Lan(usize),
}

pub fn at(i: usize) -> At {
    if i >= LAN_BASE {
        At::Lan(i - LAN_BASE)
    } else if i >= CUP_BASE {
        At::Cup((i - CUP_BASE) / 8, (i - CUP_BASE) % 8)
    } else {
        At::League(i)
    }
}

pub fn cup_code(k: usize, j: usize) -> usize {
    CUP_BASE + k * 8 + j
}

/// Whether a game between two other clans is played on the hidden server at the career's Match
/// simulation level (season.rs: Full every one, Balanced your next opponent's and your rivals')
pub fn real_now(c: &Career, a: &str, b: &str) -> bool {
    let Some(s) = c.league.as_ref() else { return false };
    match s.level.as_str() {
        "full" => true,
        "balanced" => {
            let next = c.nights.iter().find(|n| n.state != "done" && matches!(n.kind.as_str(), "match" | "lan" | "cup")).map(|n| n.vs.as_str());
            season::rivals(s).iter().chain(next.iter()).any(|x| !x.is_empty() && (*x == a || *x == b))
        }
        _ => false,
    }
}

/// A game between two other clans: into the queue (real), or played now by the quick model
pub fn play_or_queue(c: &mut Career, code: usize) {
    let Some(f) = fixture(c, code) else { return };
    if f.score.is_some() || c.league.as_ref().is_some_and(|s| s.queue.contains(&code) || s.running.as_ref().is_some_and(|r| r.0 == code)) {
        return;
    }
    if real_now(c, &f.a, &f.b) {
        if let Some(s) = c.league.as_mut() {
            s.queue.push(code);
        }
    } else {
        let o = quick_game(c, code, &f);
        result_in(c, code, &o, "quick");
    }
}

fn quick_game(c: &Career, code: usize, f: &Fixture) -> Outcome {
    let seed = season::seed(c, code) ^ (c.year as u64) << 7 ^ super::ladder::roll_in(&c.season, "s") as u64;
    let mut o = quick::play(&season::five(c, &f.a), &season::five(c, &f.b), rounds_for(c, code), true, seed);
    // (a knockout needs a winner: a draw after every overtime goes to the higher seed)
    if o.score[0] == o.score[1] {
        o.score[0] += 1;
    }
    o
}

/// A game's match length: the league's for its own, the year's rules for the world's
pub fn rounds_for(c: &Career, code: usize) -> u32 {
    match at(code) {
        At::League(_) => c.league.as_ref().map_or(30, season::rounds),
        _ => super::era::maxrounds_now(c),
    }
}

/// A queue entry's game (a copy)
pub fn fixture(c: &Career, code: usize) -> Option<Fixture> {
    match at(code) {
        At::League(i) => c.league.as_ref()?.fixtures.get(i).cloned(),
        At::Cup(k, j) => get(c)?.cups.get(k)?.games.get(j).cloned(),
        At::Lan(j) => super::worlds::get(c)?.fixtures.get(j).cloned(),
    }
}

/// Changes a queue entry's game
pub fn edit(c: &mut Career, code: usize, f: impl FnOnce(&mut Fixture)) {
    match at(code) {
        At::League(i) => {
            if let Some(x) = c.league.as_mut().and_then(|s| s.fixtures.get_mut(i)) {
                f(x);
            }
        }
        At::Cup(k, j) => {
            if let Some(mut w) = get(c) {
                if let Some(x) = w.cups.get_mut(k).and_then(|cup| cup.games.get_mut(j)) {
                    f(x);
                    put(c, &w);
                }
            }
        }
        At::Lan(j) => {
            if let Some(mut w) = super::worlds::get(c) {
                if let Some(x) = w.fixtures.get_mut(j) {
                    f(x);
                    super::worlds::put(c, &w);
                }
            }
        }
    }
}

/// A world game's result in (from the hidden server or the quick model): the score, then what
/// comes next. Out of the queue; not running.
pub fn result_in(c: &mut Career, code: usize, o: &Outcome, how: &str) {
    let mut score = o.score;
    // (a knockout's draw: the higher seed goes through)
    if score[0] == score[1] {
        score[0] += 1;
    }
    let log = o.log.clone();
    edit(c, code, |f| {
        f.score = Some(score);
        f.how = how.into();
        if how != "quick" {
            let mut l: Vec<super::save::Round> = f.so_far.iter().take(f.from as usize).cloned().collect();
            l.extend(log);
            f.log = l;
            // (its recording for Replay: the live match page's "Replay later" keeps it, recordings.rs)
            f.recording = o.recording.clone();
        }
        f.so_far.clear();
        f.from = 0;
    });
    if let Some(s) = c.league.as_mut() {
        s.queue.retain(|&q| q != code);
        if s.running.as_ref().is_some_and(|r| r.0 == code) {
            s.running = None;
        }
    }
    match at(code) {
        At::Lan(j) => super::worlds::game_in(c, j),
        _ => tick(c),
    }
}

/// World games that four failed tries on the hidden server left with no score (settled by the
/// quick model, like the league's: season.rs orphans)
pub fn stuck(c: &Career) -> Vec<usize> {
    let mut out = Vec::new();
    let waiting = |code: usize| c.league.as_ref().is_some_and(|s| s.queue.contains(&code) || s.running.as_ref().is_some_and(|r| r.0 == code));
    if let Some(w) = get(c) {
        for (k, cup) in w.cups.iter().enumerate() {
            for (j, f) in cup.games.iter().enumerate() {
                if f.score.is_none() && f.tries >= season::MAX_TRIES && !waiting(cup_code(k, j)) {
                    out.push(cup_code(k, j));
                }
            }
        }
    }
    if let Some(w) = super::worlds::get(c) {
        for (j, f) in w.fixtures.iter().enumerate() {
            if f.score.is_none() && f.tries >= season::MAX_TRIES && !waiting(LAN_BASE + j) && !super::worlds::mine(c, f) {
                out.push(LAN_BASE + j);
            }
        }
    }
    out
}

/// Settles a world game from the quick model (four failed tries, or not waited for)
pub fn settle(c: &mut Career, code: usize) {
    let Some(f) = fixture(c, code) else { return };
    if f.score.is_some() {
        return;
    }
    let o = quick_game(c, code, &f);
    result_in(c, code, &o, "quick");
}

/// Every world game still waiting settled from the quick model, the bracket on to its end ("Don't
/// wait": the route's settle, and the season's turn). A game of yours is never settled.
pub fn settle_all(c: &mut Career) -> usize {
    let mut n = 0;
    for _ in 0..64 {
        let mut waiting: Vec<usize> = Vec::new();
        if let Some(w) = get(c) {
            for (k, cup) in w.cups.iter().enumerate() {
                for (j, f) in cup.games.iter().enumerate() {
                    if f.score.is_none() && !mine_in(c, f) {
                        waiting.push(cup_code(k, j));
                    }
                }
            }
        }
        if let Some(w) = super::worlds::get(c) {
            for (j, f) in w.fixtures.iter().enumerate() {
                if f.score.is_none() && !super::worlds::mine(c, f) {
                    waiting.push(LAN_BASE + j);
                }
            }
        }
        // (the one on the hidden server now is stopped first by the caller: mod.rs yield_league)
        let running = c.league.as_ref().and_then(|s| s.running.as_ref().map(|r| r.0));
        waiting.retain(|code| Some(*code) != running);
        if waiting.is_empty() {
            break;
        }
        for code in waiting {
            settle(c, code);
            n += 1;
        }
        // (an away World Cyber Gathering's days all due now)
        super::worlds::play_due(c, true);
    }
    n
}

fn mine_in(c: &Career, f: &Fixture) -> bool {
    f.a == c.clan.id || f.b == c.clan.id
}

/// The night ids of your cup games
pub const NIGHT_SEMI: &str = "rc_semi";
pub const NIGHT_FINAL: &str = "rc_final";
pub const NIGHT_THIRD: &str = "rc_third";

/// A cup game of yours: a night before your next match night (kind "cup", so it's played,
/// watched or skipped like a weekend cup's)
fn my_night(c: &mut Career, cup: &Cup, j: usize) {
    let f = &cup.games[j];
    let id = match f.stage.as_str() {
        "semi" => NIGHT_SEMI,
        "final" => NIGHT_FINAL,
        _ => NIGHT_THIRD,
    };
    if c.night(id).is_some() {
        return;
    }
    let me = c.clan.id.clone();
    let vs = if f.a == me { f.b.clone() } else { f.a.clone() };
    let mut n = Night { id: id.into(), kind: super::cups::KIND.into(), vs, map: f.map.clone(), maxrounds: super::era::maxrounds_now(c), knife: true, overtime: true, state: "next".into(), ..Default::default() };
    n.extra.insert("rcup".into(), json!(cup.region));
    n.extra.insert("cupName".into(), json!(cup.name));
    n.extra.insert("round".into(), json!(if f.stage == "semi" { 2 } else { 3 }));
    n.extra.insert("stage".into(), json!(f.stage));
    if super::pace::realtime(c) {
        let ma = c.nights.iter().find(|x| x.kind == "match" && x.state != "done").and_then(super::pace::at);
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        // (never on another night's slot, a weekend cup's round included: U-017)
        n.extra.insert("at".into(), json!(super::cups::free_at(c, super::cups::round_at(ma, if f.stage == "semi" { 2 } else { 3 }, now))));
    }
    super::cups::insert_night(c, n);
}

/// A cup's semifinals made: yours a night, the others played or queued
fn semis(c: &mut Career, k: usize) {
    let Some(mut w) = get(c) else { return };
    let cup = &mut w.cups[k];
    if !cup.games.is_empty() || cup.clans.len() < 4 {
        return;
    }
    let key = cup.region.clone();
    let pairs = [(cup.clans[0].clone(), cup.clans[3].clone()), (cup.clans[1].clone(), cup.clans[2].clone())];
    for (g, (a, b)) in pairs.into_iter().enumerate() {
        let map = cup_map(c, &format!("{key}/semi{g}"));
        w.cups[k].games.push(Fixture { week: g as u32 + 1, stage: "semi".into(), a, b, map, ..Default::default() });
    }
    put(c, &w);
    start_games(c, k);
}

/// The cup's games not played yet: yours as nights, the others played or queued
fn start_games(c: &mut Career, k: usize) {
    let Some(w) = get(c) else { return };
    let cup = w.cups[k].clone();
    for (j, f) in cup.games.iter().enumerate() {
        if f.score.is_some() {
            continue;
        }
        if mine_in(c, f) {
            my_night(c, &cup, j);
        } else {
            play_or_queue(c, cup_code(k, j));
        }
    }
}

/// After one of your cup nights: its score in the cup, then on
pub fn after_my_night(c: &mut Career, n: &Night, o: &Outcome) {
    let Some(region_id) = n.extra.get("rcup").and_then(Value::as_str).map(String::from) else { return };
    let Some(mut w) = get(c) else { return };
    let Some(k) = w.cups.iter().position(|x| x.region == region_id) else { return };
    let stage = n.extra.get("stage").and_then(Value::as_str).unwrap_or("semi").to_string();
    let me = c.clan.id.clone();
    let Some(f) = w.cups[k].games.iter_mut().find(|f| f.stage == stage && (f.a == me || f.b == me) && f.score.is_none()) else { return };
    // (yours a draw or a no-show: lost; a knockout has a winner)
    let won = o.how != "noshow" && o.score[0] > o.score[1];
    let (us, them) = (o.score[0], o.score[1]);
    let (us, them) = if won { (us, them.min(us.saturating_sub(1))) } else { (us.min(them.saturating_sub(1)), them.max(1)) };
    f.score = Some(if f.a == me { [us, them] } else { [them, us] });
    f.how = if o.how.is_empty() { "play".into() } else { o.how.clone() };
    put(c, &w);
    tick(c);
}

/// What the cups and the World Cyber Gathering do next (after any result, any week): the draw at the cut,
/// the finals once the semifinals are in (and the league reached the semifinals' week), the places,
/// the World Cyber Gathering's field, and the World Cyber Gathering without you. Safe to call any time.
pub fn tick(c: &mut Career) {
    let Some(s) = c.league.clone() else { return };
    let (cut, semi_w, _) = weeks(&s);
    let r = reached(c);
    let ended = !s.ended.is_empty();
    if get(c).is_none() {
        // (a season from before regions that's over: no cups this season)
        if ended || r < cut {
            return;
        }
        draw(c);
    }
    for _ in 0..8 {
        let Some(mut w) = get(c) else { return };
        let mut changed = false;
        for k in 0..w.cups.len() {
            let cup = w.cups[k].clone();
            if cup.games.len() == 2 && cup.games.iter().all(|f| f.score.is_some()) && (r >= semi_w || ended) {
                let (w1, w2) = (knockout_winner(&cup.games[0]), knockout_winner(&cup.games[1]));
                let (l1, l2) = (loser(&cup.games[0]), loser(&cup.games[1]));
                let key = cup.region.clone();
                let fm = cup_map(c, &format!("{key}/final"));
                let tm = cup_map(c, &format!("{key}/third"));
                w.cups[k].games.push(Fixture { week: 3, stage: "final".into(), a: w1, b: w2, map: fm, ..Default::default() });
                w.cups[k].games.push(Fixture { week: 3, stage: "third".into(), a: l1, b: l2, map: tm, ..Default::default() });
                put(c, &w);
                start_games(c, k);
                changed = true;
                break;
            }
            if cup.games.len() == 4 && cup.places.is_empty() && cup.games.iter().all(|f| f.score.is_some()) {
                let places = vec![knockout_winner(&cup.games[2]), loser(&cup.games[2]), knockout_winner(&cup.games[3]), loser(&cup.games[3])];
                w.cups[k].places = places.clone();
                put(c, &w);
                cup_over(c, &cup, &places);
                changed = true;
                break;
            }
        }
        if !changed {
            break;
        }
    }
    let Some(mut w) = get(c) else { return };
    if w.field.is_empty() {
        if let Some(field) = field_now(c, &w) {
            w.field = field;
            put(c, &w);
            field_set(c);
        }
    }
    super::worlds::play_due(c, false);
}

fn knockout_winner(f: &Fixture) -> String {
    let w = league::winner(f);
    if w.is_empty() {
        f.a.clone()
    } else {
        w
    }
}

fn loser(f: &Fixture) -> String {
    if knockout_winner(f) == f.a {
        f.b.clone()
    } else {
        f.a.clone()
    }
}

/// A cup over: the news, and your prize, trophy and reputation when you were in it
fn cup_over(c: &mut Career, cup: &Cup, places: &[String]) {
    let me = c.clan.id.clone();
    let week = reached(c);
    let champ = c.clan_name(&places[0]);
    let final_game = cup.games.get(2).cloned().unwrap_or_default();
    let [x, y] = final_game.score.unwrap_or([0, 0]);
    let (ws, ls) = if knockout_winner(&final_game) == final_game.a { (x, y) } else { (y, x) };
    let home = home(c);
    let second = c.clan_name(&places[1]);
    if cup.region == home {
        // (a final given by a forfeit or a no-show says so, U-019)
        let key = match final_game.how.as_str() {
            "forfeit" => "news.cupWonForfeit",
            "noshow" => "news.cupWonNoShow",
            _ => "news.cupWon",
        };
        news(c, week, key, json!({"clan": champ, "cup": cup.name, "l": second, "ws": ws, "ls": ls}));
    } else {
        let rn = cup.region.clone();
        news(c, week, "news.cupAbroad", json!({"clan": champ, "cup": cup.name, "region": rn}));
    }
    let Some(place) = places.iter().position(|p| *p == me) else { return };
    let (money, rep, key) = match place {
        0 => (300, 8, "won"),
        1 => (120, 4, "final"),
        2 => (50, 2, "third"),
        _ => (0, 1, "fourth"),
    };
    if money > 0 {
        c.fund += money;
        super::money::ledger(c, json!({"key": "worldView.money.cupPrize", "name": cup.name, "amount": money}));
    }
    super::rep::add(c, rep);
    let id = format!("rcup_{}_{}", c.year, c.season);
    if place == 0 {
        super::looks::earn(c, &id, "trophy", "", json!({"kind": "cup", "name": cup.name, "year": c.year}));
    } else if place == 1 {
        super::looks::earn(c, &id, "trophy", "", json!({"kind": "cupFinal", "name": cup.name, "year": c.year}));
    }
    let who = super::story::voice(c, "celery", "lead");
    super::story::say(c, "#clan", &who, &format!("worldView.irc.cupDone.{key}"), json!({"cup": cup.name, "prize": money}), "");
    if super::events::feature(c, "news") {
        super::site::news(c, "worldView.site.cup", json!({"cup": cup.name, "winner": champ}));
    }
}

/// Your region's two for the World Cyber Gathering, once both are known: the top division's champion and
/// the cup's winner (the same clan: the top division's runner-up) when you're in the top
/// division, else the cup's two finalists
fn home_slots(c: &Career, w: &World) -> Option<Vec<Entry>> {
    let home = home(c);
    let s = c.league.as_ref()?;
    let hc = w.cups.iter().find(|k| k.region == home)?;
    let e = |clan: &str, how: &str| Entry { clan: clan.into(), region: home.into(), how: how.into() };
    if division_of(c) == top_division(c) {
        if s.ended.is_empty() {
            return None;
        }
        let fin = s.fixtures.iter().filter(|f| f.stage == "final").last()?;
        let (champ, second) = (knockout_winner(fin), loser(fin));
        // (the champion's slot is known now; the cup's when it's over)
        let cup = hc.places.first()?;
        return Some(vec![e(&champ, "champion"), if *cup != champ { e(cup, "cup") } else { e(&second, "runnerUp") }]);
    }
    if hc.places.len() < 2 {
        return None;
    }
    Some(vec![e(&hc.places[0], "cup"), e(&hc.places[1], "cupRunnerUp")])
}

/// Whether you're going to the World Cyber Gathering (going_how)
#[derive(Clone, Debug, PartialEq)]
pub enum Going {
    /// one of your region's two for sure (in the field, named by home_slots, or the top division's champion)
    Sure,
    /// the top division's runner-up while your region's cup is still played: you go when its
    /// champion wins the cup too, or when you win it yourself (`in_cup`)
    Maybe { champion: String, in_cup: bool },
}

/// Still able to win the cup: in it, and not beaten in a semifinal or the final
fn can_win(cup: &Cup, id: &str) -> bool {
    cup.places.is_empty() && cup.clans.iter().any(|x| x == id) && !cup.games.iter().filter(|f| f.stage != "third" && f.score.is_some() && (f.a == id || f.b == id)).any(|f| knockout_winner(f) != id)
}

/// You're one of your region's two for the World Cyber Gathering (known before the rest of the field is)
/// (also when it may be you and your region's cup is still being played: you lost the top
/// division's final and its champion, or you, may still win the cup)
pub fn going(c: &Career) -> bool {
    going_how(c).is_some()
}

/// going, with how sure it is (U-055)
pub fn going_how(c: &Career) -> Option<Going> {
    let w = get(c)?;
    let me = &c.clan.id;
    if w.field.iter().any(|e| e.clan == *me) || home_slots(c, &w).is_some_and(|v| v.iter().any(|e| e.clan == *me)) {
        return Some(Going::Sure);
    }
    let s = c.league.as_ref().filter(|s| !s.ended.is_empty())?;
    if division_of(c) != top_division(c) || !w.field.is_empty() {
        return None;
    }
    let fin = s.fixtures.iter().filter(|f| f.stage == "final").last().filter(|f| f.a == *me || f.b == *me)?;
    let champion = knockout_winner(fin);
    if champion == *me {
        return Some(Going::Sure);
    }
    let cup = w.cups.iter().find(|k| k.region == home(c))?;
    let in_cup = can_win(cup, me);
    if !in_cup && !can_win(cup, &champion) {
        return None;
    }
    // (only you and the champion can still win it: you go either way)
    if cup.clans.iter().filter(|x| can_win(cup, x)).all(|x| *x == *me || *x == champion) {
        return Some(Going::Sure);
    }
    Some(Going::Maybe { champion, in_cup })
}

/// The World Cyber Gathering's eight, once every slot is known: your region's two, then each other region's
/// cup winner
fn field_now(c: &Career, w: &World) -> Option<Vec<Entry>> {
    let home = home(c);
    let mut field = home_slots(c, w)?;
    for k in w.cups.iter().filter(|k| k.region != home) {
        field.push(Entry { clan: k.places.first()?.clone(), region: k.region.clone(), how: "cup".into() });
    }
    Some(field)
}

/// The field is set: the news; you're going (worlds.rs qualified), or the World Cyber Gathering begin
/// without you
fn field_set(c: &mut Career) {
    let Some(w) = get(c) else { return };
    let me = c.clan.id.clone();
    let week = reached(c);
    let names: Vec<String> = w.field.iter().map(|e| c.clan_name(&e.clan)).collect();
    news(c, week, "news.worldsField", json!({"clans": names.join(", ")}));
    if w.field.iter().any(|e| e.clan == me) {
        super::story::say(c, "#clan", "*", "worldView.irc.flyOut", json!({}), "");
        return;
    }
    if w.field.len() == 8 && super::worlds::get(c).is_none() {
        let mut w2 = w.clone();
        w2.lan_from = week;
        put(c, &w2);
        let ids: Vec<String> = w.field.iter().map(|e| e.clan.clone()).collect();
        let game = c.game.clone();
        super::worlds::start(c, &ids, false, &|m| super::map_for(&game, m));
    }
}

/// You're one of the field (and haven't decided yet)
pub fn in_field(c: &Career) -> bool {
    get(c).is_some_and(|w| w.field.iter().any(|e| e.clan == c.clan.id))
}

/// Who goes in your place when you stay home: the next of your region's (the top division's
/// runner-up, the cup's runner-up, then the cup's third) not in the field already
fn instead_of_me(c: &Career, w: &World) -> Option<String> {
    let me = c.clan.id.clone();
    let home = home(c);
    let hc = w.cups.iter().find(|k| k.region == home).cloned().unwrap_or_default();
    // (your league's playoffs only count when it's the top division)
    let top = division_of(c) == top_division(c);
    let mut next: Vec<String> = Vec::new();
    if let Some(fin) = c.league.as_ref().filter(|_| top).and_then(|s| s.fixtures.iter().find(|f| f.stage == "final")) {
        next.push(knockout_winner(fin));
        next.push(loser(fin));
    }
    next.extend(hc.places.iter().cloned());
    if let Some(s) = c.league.as_ref().filter(|_| top) {
        for f in s.fixtures.iter().filter(|f| f.stage == "semi") {
            next.push(loser(f));
        }
    }
    next.into_iter().find(|id| *id != me && !id.is_empty() && !w.field.iter().any(|e| e.clan == *id))
}

/// The career view's World Cyber Gathering extras (mod.rs view's "worlds"): how you got into the field
/// (the invite card's words, U-016), who'd go in your place if you stay home, and whether a trip
/// waiting on the field is sure or still hangs on your region's cup (U-055)
pub fn worlds_view(c: &Career, out: &mut Value) {
    let w = get(c);
    let me = &c.clan.id;
    let home = home(c);
    let cup = w.as_ref().and_then(|w| w.cups.iter().find(|k| k.region == home)).map(|k| k.name.clone()).unwrap_or_else(|| cup_name_for(c, home));
    out["how"] = json!(w.as_ref().and_then(|w| w.field.iter().find(|e| e.clan == *me)).map(|e| e.how.clone()));
    out["cup"] = json!(cup);
    out["top"] = json!(super::ladder::league_name_in(c, top_division(c)));
    out["instead"] = json!(w.as_ref().filter(|w| w.field.iter().any(|e| e.clan == *me)).and_then(|w| instead_of_me(c, w)).map(|id| c.clan_name(&id)));
    out["waitingSure"] = json!(match going_how(c) {
        Some(Going::Maybe { champion, in_cup }) => json!({"sure": false, "champion": c.clan_name(&champion), "inCup": in_cup}),
        Some(Going::Sure) => json!({"sure": true}),
        None => Value::Null,
    });
}

/// A regional cup night of yours is still to come (U-017): one not played yet, you're in your
/// region's cup and it isn't over, or the draw is near and you may be in it. No weekend cup is
/// offered or joined then, so the two never fight over one evening (cups.rs).
pub fn cup_pending_for_me(c: &Career) -> bool {
    if c.nights.iter().any(|n| n.state != "done" && n.extra.contains_key("rcup")) {
        return true;
    }
    let me = &c.clan.id;
    if let Some(w) = get(c) {
        return w.cups.iter().find(|k| k.region == home(c)).is_some_and(|k| k.clans.contains(me) && k.places.is_empty());
    }
    // (not drawn yet: from the week before the cut, when you're in the top division or the one under it)
    let Some(s) = c.league.as_ref().filter(|s| s.ended.is_empty()) else { return false };
    let (cut, _, _) = weeks(s);
    let mine = division_of(c);
    let top = top_division(c);
    (mine == top || div_index(mine) + 1 == div_index(top)) && reached(c) + 1 >= cut
}

/// You stay home: the next of your region's goes in your place (the top division's runner-up, the
/// cup's runner-up, then the cup's third), and the World Cyber Gathering begin without you
pub fn stay_home(c: &mut Career) -> Result<(), String> {
    let Some(mut w) = get(c) else { return Err(crate::i18n::Msg::new("career.noWorlds", "There's no LAN on.").en()) };
    let me = c.clan.id.clone();
    let Some(slot) = w.field.iter().position(|e| e.clan == me) else { return Err(crate::i18n::Msg::new("career.notQualified", "Only the clans that qualified go to the {{worldLan}}.").arg("worldLan", super::world::lan_name(c)).en()) };
    let home = home(c);
    match instead_of_me(c, &w) {
        Some(id) => w.field[slot] = Entry { clan: id, region: home.into(), how: "instead".into() },
        None => {
            w.field.remove(slot);
        }
    }
    w.lan_from = reached(c);
    put(c, &w);
    c.extra.insert("worldsStayed".into(), json!(format!("{}-{}", c.season, c.year)));
    let ids: Vec<String> = w.field.iter().map(|e| e.clan.clone()).collect();
    let game = c.game.clone();
    if ids.len() == 8 {
        super::worlds::start(c, &ids, false, &|m| super::map_for(&game, m));
    }
    Ok(())
}

/// The season turns: what the world hasn't played is settled, the World Cyber Gathering's champion and the
/// cups go into the world's history, and the world goes (ladder.rs next_season calls it first)
pub fn close_season(c: &mut Career) {
    // (the recordings kept by hand outlive their fixtures: recordings.rs, U-015)
    super::recordings::note_kept(c);
    if get(c).is_none() {
        return;
    }
    settle_all(c);
    let Some(w) = get(c) else { return };
    let lan = super::worlds::get(c);
    let me = c.clan.id.clone();
    let champion = lan.as_ref().and_then(|l| l.extra.get("championId").and_then(Value::as_str).map(String::from)).unwrap_or_default();
    let runner_up = lan.as_ref().and_then(|l| l.series.iter().find(|s| s.id == "final")).and_then(|f| f.winner().map(|x| if x == f.a { f.b.clone() } else { f.a.clone() })).unwrap_or_default();
    let you = lan.as_ref().filter(|l| l.groups.iter().any(|g| g.contains(&me))).map(|l| l.ended.clone()).unwrap_or_default();
    let cups: Vec<Value> = w.cups.iter().map(|k| json!({"region": k.region, "name": k.name, "champion": k.places.first().map(|id| c.clan_name(id)).unwrap_or_default(), "you": k.places.iter().position(|p| *p == me)})).collect();
    let field: Vec<Value> = w.field.iter().map(|e| json!({"clan": e.clan, "name": c.clan_name(&e.clan), "region": e.region, "how": e.how})).collect();
    let entry = json!({"season": c.season, "year": c.year, "champion": champion, "name": c.clan_name(&champion), "runnerUp": c.clan_name(&runner_up), "field": field, "you": you, "cups": cups});
    let h = c.extra.entry(HISTORY).or_insert_with(|| json!([]));
    if let Some(a) = h.as_array_mut() {
        a.push(entry);
        let n = a.len();
        if n > 40 {
            a.drain(..n - 40);
        }
    }
    c.extra.remove(WORLD);
}

/// The world's history (oldest first)
pub fn history(c: &Career) -> Vec<Value> {
    c.extra.get(HISTORY).and_then(Value::as_array).cloned().unwrap_or_default()
}

/// World games left to play this season (not yours)
pub fn waiting_count(c: &Career) -> usize {
    let mut n = 0;
    if let Some(w) = get(c) {
        n += w.cups.iter().flat_map(|k| k.games.iter()).filter(|f| f.score.is_none() && !mine_in(c, f)).count();
    }
    if let Some(w) = super::worlds::get(c) {
        n += w.fixtures.iter().filter(|f| f.score.is_none() && !super::worlds::mine(c, f)).count();
    }
    n
}

/// A clan's card for the page (who, where from, how strong on paper)
fn clan_card(c: &Career, id: &str) -> Value {
    let o = if c.clan.id == id { Some(&c.clan) } else { c.others.iter().find(|o| o.id == id) };
    let five = season::five(c, id);
    let mut stars: Vec<_> = five.clone();
    stars.sort_by(|a, b| b.stats.aim.cmp(&a.stats.aim));
    json!({
        "id": id, "name": o.map(|o| o.name.clone()).unwrap_or_default(), "tag": o.map(|o| o.tag.clone()).unwrap_or_default(),
        "country": o.map(|o| o.region.clone()).unwrap_or_default(), "strength": (quick::strength(&five) * 10.0).round() / 10.0,
        "star": stars.first().map(|p| json!({"id": p.id, "name": p.name, "pos": p.pos})),
    })
}

fn game_view(c: &Career, code: usize, f: &Fixture) -> Value {
    let s = c.league.as_ref();
    json!({
        "q": code, "stage": f.stage, "a": f.a, "b": f.b, "map": f.map, "score": f.score, "how": f.how, "note": f.note, "tries": f.tries,
        "queued": s.is_some_and(|s| s.queue.contains(&code)), "running": s.is_some_and(|s| s.running.as_ref().is_some_and(|r| r.0 == code)),
        "goesOn": f.so_far.len(), "mine": mine_in(c, f),
        // (the live match page: Watch live while it's on the hidden server, Replay from its recording)
        "match": s.and_then(|s| s.running.as_ref().filter(|r| r.0 == code).map(|r| r.1.clone())), "recording": f.recording, "keep": f.keep,
    })
}

/// Every regional cup and World Cyber Gathering game of the season with its queue entry (the live match
/// page's recordings: recordings.rs)
pub fn world_games(c: &Career) -> Vec<(usize, Fixture)> {
    let mut out: Vec<(usize, Fixture)> = Vec::new();
    if let Some(w) = get(c) {
        for (k, cup) in w.cups.iter().enumerate() {
            out.extend(cup.games.iter().enumerate().map(|(j, f)| (cup_code(k, j), f.clone())));
        }
    }
    if let Some(l) = super::worlds::get(c) {
        out.extend(l.fixtures.iter().enumerate().map(|(j, f)| (LAN_BASE + j, f.clone())));
    }
    out
}

/// The page's world: every region (its league, its clans you know), this season's cups, the
/// World Cyber Gathering's field, the history
pub fn view(c: &Career) -> Value {
    let home = home(c);
    let w = get(c);
    let s = c.league.as_ref();
    let (cut, semi_w, final_w) = s.map(weeks).unwrap_or((0, 0, 0));
    let top = top_division(c);
    let mine = division_of(c).to_string();
    let path = if mine == top {
        "top"
    } else if div_index(&mine) + 1 == div_index(top) {
        "wildcard"
    } else {
        "watch"
    };
    let regions: Vec<Value> = table(c)
        .iter()
        .map(|r| {
            // (the clans of it you know: yours, its best)
            let known: Vec<Value> = if r.id == home {
                s.map(|s| s.clans.iter().map(|id| clan_card(c, id)).collect()).unwrap_or_default()
            } else {
                r.top.iter().filter(|t| c.others.iter().any(|o| o.id == t.0)).map(|t| clan_card(c, t.0)).collect()
            };
            json!({"id": r.id, "league": r.league, "cup": cup_name_for(c, r.id), "countries": r.countries, "home": r.id == home, "clans": known})
        })
        .collect();
    let cups: Vec<Value> = w
        .as_ref()
        .map(|w| {
            w.cups
                .iter()
                .enumerate()
                .map(|(k, cup)| {
                    json!({
                        "region": cup.region, "name": cup.name, "how": cup.how, "places": cup.places,
                        "clans": cup.clans.iter().map(|id| clan_card(c, id)).collect::<Vec<_>>(),
                        "games": cup.games.iter().enumerate().map(|(j, f)| game_view(c, cup_code(k, j), f)).collect::<Vec<_>>(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let lan_games: Vec<Value> = super::worlds::get(c).map(|l| l.fixtures.iter().enumerate().map(|(j, f)| game_view(c, LAN_BASE + j, f)).collect()).unwrap_or_default();
    json!({
        "home": home, "migrated": c.extra.get("regionFrom").is_some(), "regions": regions, "cups": cups,
        "drawn": w.is_some(), "weeks": {"cut": cut, "semi": semi_w, "final": final_w}, "reached": reached(c),
        "path": path, "top": top, "topName": super::ladder::league_name_in(c, top),
        "field": w.as_ref().map(|w| w.field.iter().map(|e| json!({"clan": e.clan, "name": c.clan_name(&e.clan), "region": e.region, "how": e.how})).collect::<Vec<_>>()).unwrap_or_default(),
        "lanGames": lan_games, "waiting": waiting_count(c), "history": history(c),
        "away": super::worlds::get(c).is_some_and(|l| l.extra.get("away").is_some()),
    })
}

/// A career file from elsewhere (save.rs import): the world's maps are map names, never paths
pub fn check_untrusted(c: &Career) -> Result<(), String> {
    let ok = |m: &str| m.is_empty() || crate::archive::safe_map(m);
    let refuse = |what: String| crate::i18n::Msg::new("career.unsafeCareerFile", "That career file has something in it Loner-Strike never writes ({{what}}), so it wasn't imported. Ask for a new copy of it, straight from the app.").arg("what", what).en();
    // a custom league's pool (custom.rs maps): the regional cups', the nights' and the season's maps
    // are drawn from it later, so every entry is a plain map name, nothing else
    if let Some(pool) = c.extra.get(super::custom::STATE).and_then(|s| s.get("maps")) {
        let Some(list) = pool.as_array() else { return Err(refuse("a map pool that isn't a list".into())) };
        for m in list {
            match m.as_str() {
                Some(m) if super::custom::pool_map_ok(m) => {}
                Some(m) => return Err(refuse(format!("the map name {m:?}"))),
                None => return Err(refuse("a map pool entry that isn't a name".into())),
            }
        }
    }
    let mut maps: Vec<String> = Vec::new();
    if let Some(w) = c.extra.get(WORLD).and_then(|v| serde_json::from_value::<World>(v.clone()).ok()) {
        maps.extend(w.cups.iter().flat_map(|k| k.games.iter().map(|f| f.map.clone())));
    }
    if let Some(w) = c.extra.get("worlds").and_then(|v| serde_json::from_value::<super::worlds::Worlds>(v.clone()).ok()) {
        maps.extend(w.fixtures.iter().map(|f| f.map.clone()));
        maps.extend(w.series.iter().flat_map(|s| s.maps.iter().cloned()));
    }
    if let Some(s) = c.league.as_ref() {
        maps.extend(s.fixtures.iter().map(|f| f.map.clone()));
    }
    match maps.into_iter().find(|m| !ok(m)) {
        Some(m) => Err(refuse(format!("the map name {m:?}"))),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::super::save::{self, Night, Outcome};
    use super::super::{curve, custom, finish_night, ladder, new_career, new_own_career, tryouts, turn_season, world, worlds};
    use super::*;

    const COLORS: [&str; 3] = ["#24395c", "#1a2740", "#d9cf8d"];

    fn own(id: &str, country: &str) -> Career {
        let clan = tryouts::own_clan("Test Clan", "TC", "[tag]", country, &COLORS.map(String::from)).unwrap();
        let mut c = new_own_career(id, "cstrike", 1_765_000_000, clan);
        c.league.as_mut().unwrap().level = "quick".into();
        c
    }

    fn premade(id: &str) -> Career {
        let mut c = new_career(id, "cstrike", 1_765_000_000);
        c.league.as_mut().unwrap().level = "quick".into();
        c.fund = 5000;
        c
    }

    /// 2.0's names (the owner's naming set): the parody clans with their parody fives, the AWPer's
    /// parody on the AWP, crests, the leagues, cups and the LAN; a save from before 2.0's names (no
    /// "worldNames") keeps every name it had, even for what's made later
    #[test]
    fn the_parody_world_and_old_saves_keep_their_names() {
        let mut c = premade("c-names");
        assert!(world::new_names(&c));
        top_clans(&mut c, "eu");
        let pip = c.others.iter().find(|o| o.id == "wf1").unwrap();
        assert_eq!((pip.name.as_str(), pip.tag.as_str(), pip.region.as_str()), ("Pirates in Pyjamas", "PiP", "se"));
        assert!(pip.extra.get("logo").is_some(), "its written crest");
        let five: Vec<&str> = c.players.iter().filter(|p| p.clan == "wf1").map(|p| p.name.as_str()).collect();
        assert_eq!(five, ["SpawnZ", "wally", "RobbiN", "zeta", "outs"]);
        assert_eq!(c.players.iter().find(|p| p.clan == "wf1" && p.pos == "awp").unwrap().name, "wally");
        assert_eq!(c.clan.name, "Ascension");
        assert_eq!((c.clan_name("ns"), c.clan_name("sr")), ("Rampage Gaming".to_string(), "Hiisi".to_string()));
        assert_eq!((ladder::league_name_in(&c, "open"), ladder::league_name_in(&c, "premier")), ("CXL Open".to_string(), "CXL Premier".to_string()));
        assert_eq!((cup_name_for(&c, "eu"), world::lan_name(&c), full_league(&c)), ("EuroLeague Cup".to_string(), "World Cyber Gathering", "CXL – Cyberstrike Amateur League"));
        // an old save: the names of before, for what it has and what's made later
        let mut old = premade("c-names-old");
        old.extra.remove(world::NAMES_KEY);
        top_clans(&mut old, "eu");
        assert_eq!(old.clan_name("wf1"), "Frostbyte Five");
        assert_eq!(old.players.iter().find(|p| p.id == "wf1p1").unwrap().name, "fr0zt");
        assert!(old.others.iter().find(|o| o.id == "wf1").unwrap().extra.get("logo").is_none(), "picked from its name, as before");
        assert_eq!((ladder::league_name_in(&old, "open"), ladder::league_name_in(&old, "main"), ladder::league_name_in(&old, "premier")), ("Dial Tone League".to_string(), "Dial Tone League Main".to_string(), "Dial Tone Premier".to_string()));
        assert_eq!((cup_name_for(&old, "eu"), world::lan_name(&old)), ("Night Bus Cup".to_string(), "World Finals"));
    }

    /// Every parody handle once (and never one of the made handles), short and plain ASCII; every
    /// parody clan written in the table, with a crest; every 2.0 clan has its crest
    #[test]
    fn the_parody_fives_and_crests_are_whole() {
        let all: Vec<String> = world::PROS.iter().flat_map(|(_, five)| five.iter().map(|p| p.handle.to_lowercase())).collect();
        assert!(unique(&all), "every handle once");
        assert!(world::PROS.iter().flat_map(|(_, f)| f.iter()).all(|p| p.handle.len() <= 12 && p.handle.chars().all(|ch| ch.is_ascii_graphic())));
        let made: Vec<String> = REGIONS.iter().flat_map(|r| r.handles.iter()).chain(ladder::HANDLES.iter()).map(|h| h.to_lowercase()).collect();
        assert!(all.iter().all(|h| !made.contains(h)), "never a made handle");
        for (id, five) in world::PROS {
            assert!(REGIONS.iter().any(|r| r.top.iter().any(|t| t.0 == *id)), "{id}");
            assert_eq!(five.iter().filter(|p| p.igl).count(), 1, "{id}: one in-game leader");
        }
        let kept = ["Los Tranquilos", "Nile Delay", "Braai Squad", "Drop Bears", "Kiwi Flick"];
        for r in REGIONS {
            for (id, name, ..) in r.top {
                assert!(kept.contains(name) || world::pros(id).is_some(), "{name}: its five");
                assert!(kept.contains(name) || world::logo_for(name).is_some(), "{name}: its crest");
            }
            for (name, ..) in r.open {
                assert!(world::logo_for(name).is_some(), "{name}: its crest");
            }
        }
        for s in world::LEAGUE.iter().copied().chain([&world::HOME, &world::SPARRING]) {
            assert!(world::logo_for(s.name).is_some(), "{}: its crest", s.name);
        }
        // (variety: no symbol on more than three clans, never two in one league table)
        let sym = |name: &str| world::logo_for(name).and_then(|l| l["sym"].as_u64());
        let mut count = std::collections::BTreeMap::new();
        for (_, [_, _, s], _) in world::LOGOS {
            *count.entry(*s).or_insert(0) += 1;
        }
        assert!(count.values().all(|n| *n <= 3), "{count:?}");
        let mut tables: Vec<Vec<&str>> = vec![world::LEAGUE.iter().map(|s| s.name).chain([world::HOME.name]).collect()];
        for r in REGIONS {
            tables.push(r.open.iter().map(|o| o.0).collect());
            tables.push(r.top.iter().map(|t| t.1).collect());
        }
        for t in tables {
            let syms: Vec<u64> = t.iter().filter_map(|n| sym(n)).collect();
            assert!(unique(&syms), "{t:?}");
        }
    }

    /// A career's season in another division (its clans by the ladder), from its first week
    fn in_division(id: &str, division: &str) -> Career {
        in_division_of(premade(id), division)
    }

    fn in_division_of(mut c: Career, division: &str) -> Career {
        c.fund = c.fund.max(5000);
        super::super::calendar::fresh(&mut c);
        let others = ladder::clans_for(&mut c, division);
        let name = ladder::league_name_in(&c, division);
        let rival = others[0].clone();
        season::start_with(&mut c, others, &name, division, &rival, &|m| m.to_string());
        c
    }

    fn next_mine(c: &Career) -> Option<Night> {
        c.nights.iter().find(|n| n.state != "done" && matches!(n.kind.as_str(), "match" | "cup" | "lan")).cloned()
    }

    fn play(c: &mut Career, n: &Night, us: u32, them: u32) {
        let o = Outcome { score: [us, them], how: "skip".into(), map: n.map.clone(), ..Default::default() };
        finish_night(c, n, o);
    }

    /// Your map veto at the LAN, when one waits: the first map left
    fn veto(c: &mut Career) -> bool {
        let Some(w) = worlds::get(c) else { return false };
        let Some(s) = worlds::veto_open(&w, &c.clan.id) else { return false };
        let m = worlds::POOL.iter().find(|m| !s.bans.iter().any(|(_, b)| b == *m)).unwrap();
        worlds::strike(c, m, &|m| m.to_string()).unwrap();
        true
    }

    /// Your nights at us:them until there's nothing left of the season (the LAN too: `go` decides
    /// the trip)
    fn season_out(c: &mut Career, us: u32, them: u32, go: bool) {
        for _ in 0..120 {
            if worlds::qualified(c) {
                if go {
                    c.fund = c.fund.max(1000);
                    worlds::go(c, &|m| m.to_string()).unwrap();
                } else if get(c).is_some() {
                    stay_home(c).unwrap();
                } else {
                    c.extra.insert("worlds".into(), json!({"stayed": true}));
                }
                continue;
            }
            if veto(c) {
                continue;
            }
            match next_mine(c) {
                Some(n) => play(c, &n, us, them),
                None => break,
            }
        }
    }

    /// Plays your match nights (and cup nights) until the league reaches `week`
    fn to_week(c: &mut Career, week: u32) {
        for _ in 0..40 {
            if reached(c) >= week {
                return;
            }
            let Some(n) = next_mine(c) else { return };
            play(c, &n, 16, 9);
        }
    }

    fn unique<T: Ord + Clone + std::fmt::Debug>(v: &[T]) -> bool {
        let mut s = v.to_vec();
        s.sort();
        s.dedup();
        s.len() == v.len()
    }

    /// C-022: a German career's made clans come from all over the region, and their players' handles
    /// are fresh ones (no "gvst2" beside the league's gvst)
    #[test]
    fn made_clans_spread_over_the_region_with_fresh_handles() {
        let mut c = own("c-rg-de", "de");
        let mut made = ladder::clans_for(&mut c, "main");
        made.extend(ladder::clans_for(&mut c, "premier"));
        let countries: std::collections::BTreeSet<String> = made.iter().map(|id| c.others.iter().find(|o| o.id == *id).unwrap().region.clone()).collect();
        assert!(countries.len() >= 3, "{countries:?}");
        assert!(countries.iter().all(|k| of_country(k) == "eu"), "{countries:?}");
        let names: Vec<String> = c.players.iter().map(|p| p.name.to_lowercase()).collect();
        assert!(unique(&names), "every handle once");
        let numbered: Vec<&String> = names.iter().filter(|n| n.ends_with('2') && names.contains(&n[..n.len() - 1].to_string())).collect();
        assert!(numbered.is_empty(), "{numbered:?}");
    }

    #[test]
    fn your_home_country_places_you_in_its_region() {
        let c = own("c-rg-fi", "fi");
        assert_eq!(home(&c), "eu");
        let s = c.league.as_ref().unwrap();
        assert_eq!((s.name.as_str(), s.rival.as_str(), s.clans.len()), ("EuroLeague Open", "euo7", 8));
        assert!(s.clans.iter().all(|id| *id == c.clan.id || id.starts_with("euo")), "{:?}", s.clans);
        assert_eq!(c.clan_name("euo7"), "eXcellence");
        assert_eq!(c.night("w1").unwrap().vs, "euo7", "week 1: the region's rival, as Rampage Gaming is in North America");
        assert!(!c.others.iter().any(|o| world::LEAGUE.iter().any(|s| s.id == o.id)), "no CXL clans");
        assert!(c.others.iter().any(|o| o.id == world::SPARRING.id), "Hiisi stays the practice partner");
        for p in c.players.iter().filter(|p| p.clan.starts_with("euo")) {
            assert_eq!(of_country(&p.region), "eu", "{} from {}", p.name, p.region);
        }
        assert!(unique(&c.players.iter().map(|p| p.name.to_lowercase()).collect::<Vec<_>>()), "every handle once");
        // (the region's Open plays at its written strengths: the rival the strongest)
        let st = |id: &str| quick::strength(&season::five(&c, id));
        assert!(s.clans.iter().filter(|id| **id != c.clan.id && *id != "euo7").all(|id| st(id) < st("euo7")));
        // up the ladder: named after the region, its clans from there
        let mut up = c.clone();
        let main = ladder::clans_for(&mut up, "main");
        assert_eq!((ladder::league_name_in(&up, "main").as_str(), ladder::league_name_in(&up, "invite").as_str()), ("EuroLeague Main", "EuroLeague Invite"));
        assert!(main.iter().all(|id| of_country(&up.others.iter().find(|o| o.id == *id).unwrap().region) == "eu"));
        // Brazil, Korea, Australia
        for (k, r, league) in [("br", "sa", "LLC Open"), ("kr", "as", "PC Bang Open"), ("nz", "oc", "CFL Open"), ("za", "me", "NetWeb Open"), ("ua", "ee", "ECL Open")] {
            let x = own(&format!("c-rg-{k}"), k);
            assert_eq!((home(&x), x.league.as_ref().unwrap().name.as_str()), (r, league), "{k}");
        }
        // the pre-made world and a US clan: North America's CXL Open, Rampage Gaming
        for x in [premade("c-rg-pre"), own("c-rg-us", "us"), own("c-rg-ca", "ca")] {
            let s = x.league.as_ref().unwrap();
            assert_eq!((home(&x), s.name.as_str(), s.rival.as_str()), ("na", "CXL Open", "ns"));
        }
        // every home country is in one region; every region has its countries, cup clans, Open
        for k in tryouts::REGIONS {
            assert_eq!(REGIONS.iter().filter(|r| r.countries.contains(k)).count(), 1, "{k}");
        }
        for r in REGIONS {
            assert!(r.countries.iter().all(|k| tryouts::REGIONS.contains(k)), "{}", r.id);
            assert_eq!(r.top.len(), 4);
            assert!(r.id == "na" || r.open.len() == 7);
            assert!(r.handles.len() >= 20 && unique(&r.handles.to_vec()));
        }
        assert!(unique(&REGIONS.iter().flat_map(|r| r.top.iter().map(|t| t.0)).collect::<Vec<_>>()));
        // a short season: six clans, the rival in
        let clan = tryouts::own_clan("Shorts", "SH", "[tag]", "de", &COLORS.map(String::from)).unwrap();
        let x = super::super::new_own_career_with("c-rg-short", "cstrike", 1, clan, &super::super::Start { year: 2004, short: true });
        let s = x.league.as_ref().unwrap();
        assert_eq!(s.clans.len(), 6);
        assert!(s.clans.contains(&"euo7".to_string()));
    }

    #[test]
    fn the_cups_are_drawn_at_the_cut_and_fit_the_season() {
        let mut c = premade("c-rg-draw");
        let (cut, semi, fin) = weeks(c.league.as_ref().unwrap());
        assert_eq!((cut, semi, fin), (4, 5, 7), "normal: drawn after week 4, semifinals week 5, the finals by week 7");
        to_week(&mut c, cut - 1);
        assert!(get(&c).is_none(), "nothing before the cut");
        to_week(&mut c, cut);
        let w = get(&c).expect("drawn at the cut");
        assert_eq!(w.cups.iter().map(|k| k.region.as_str()).collect::<Vec<_>>(), ids());
        for k in &w.cups {
            assert_eq!(k.clans.len(), 4, "{}", k.region);
            assert_eq!(k.games.len(), 2, "the semifinals: {}", k.region);
            assert_eq!(k.name, cup_name(&k.region));
        }
        let all: Vec<String> = w.cups.iter().flat_map(|k| k.clans.clone()).collect();
        assert!(unique(&all), "no clan in two cups");
        // yours, from Open: your region's four best of the top division on paper; you watch
        let hc = &w.cups[0];
        assert_eq!(hc.how, vec!["paper"; 4]);
        assert!(!hc.clans.contains(&c.clan.id));
        assert!(hc.clans.iter().all(|id| c.others.iter().find(|o| o.id == *id).unwrap().extra["division"] == "invite"));
        // the others: each region's best, theirs
        for k in &w.cups[1..] {
            assert!(k.clans.iter().all(|id| c.others.iter().find(|o| o.id == *id).is_some_and(|o| o.extra["zone"] == json!(k.region) && abroad(o))), "{}", k.region);
        }
        // the semifinals are played (Quick), the finals wait for the semifinals' week
        assert!(w.cups.iter().all(|k| k.games.iter().all(|f| f.score.is_some() && f.how == "quick")));
        to_week(&mut c, semi);
        let w = get(&c).unwrap();
        assert!(w.cups.iter().all(|k| k.games.len() == 4 && k.places.len() == 4), "the finals and the third-place games by week 6");
        assert_eq!(w.field.len(), 8, "the field: two from home, one from each other region");
        assert_eq!(w.field.iter().filter(|e| e.region == "na").count(), 2);
        assert!(ids().iter().filter(|r| **r != "na").all(|r| w.field.iter().filter(|e| e.region == *r).count() == 1));
        assert_eq!((w.field[0].how.as_str(), w.field[1].how.as_str()), ("cup", "cupRunnerUp"));
        assert_eq!(w.field[0].clan, w.cups[0].places[0]);
        // not you: the World Cyber Gathering begin without you, a group day a league week
        let l = worlds::get(&c).expect("the LAN without you");
        assert!(l.extra.get("away").is_some() && !worlds::qualified(&c) && worlds::holds_season(&c).is_none());
        let day1 = l.fixtures.iter().filter(|f| f.stage == "group" && f.week == 1).all(|f| f.score.is_some());
        let day3 = l.fixtures.iter().filter(|f| f.stage == "group" && f.week == 3).any(|f| f.score.is_some());
        assert!(day1 && !day3, "day 1 now, day 3 later");
        // the news says so
        let news: Vec<&str> = c.league.as_ref().unwrap().news.iter().map(|n| n.key.as_str()).collect();
        for k in ["news.cupDrawn", "news.cupWon", "news.cupAbroad", "news.worldsField"] {
            assert!(news.contains(&k), "{k}: {news:?}");
        }
        // the season out: the LAN to its champion
        season_out(&mut c, 16, 9, false);
        let l = worlds::get(&c).unwrap();
        let champ = l.extra["championId"].as_str().unwrap().to_string();
        assert!(get(&c).unwrap().field.iter().any(|e| e.clan == champ));
        assert!(l.series.iter().all(|s| s.winner().is_some()) && l.ended.is_empty() && l.extra["paid"] == 0);
    }

    #[test]
    fn seasons_with_cups_qualifying_and_the_world_finals() {
        let mut c = premade("c-rg-seasons");
        let mut went = Vec::new();
        let world_ids = |c: &Career| -> Vec<(String, Vec<u8>)> { c.others.iter().filter(|o| abroad(o)).map(|o| (o.id.clone(), season::five(c, &o.id).iter().map(|p| p.stats.aim).collect())).collect() };
        let mut before: Option<Vec<(String, Vec<u8>)>> = None;
        for n in 0..5 {
            let div = c.league.as_ref().unwrap().division.clone();
            season_out(&mut c, 16, 3, true);
            let w = get(&c).unwrap_or_else(|| panic!("season {n}: no world"));
            assert!(w.cups.iter().all(|k| k.places.len() == 4), "season {n}: every cup over");
            assert_eq!(w.field.len(), 8);
            assert!(unique(&w.field.iter().map(|e| e.clan.clone()).collect::<Vec<_>>()));
            let l = worlds::get(&c).expect("the World Finals every season");
            assert!(l.extra.get("championId").is_some(), "season {n} ({div}): a world champion");
            let me_in = w.field.iter().find(|e| e.clan == c.clan.id).map(|e| e.how.clone());
            match div.as_str() {
                // (Open and Main: you watch your region's cup)
                "" | "open" | "main" => assert!(me_in.is_none() && w.cups[0].how == vec!["paper"; 4], "season {n} {div}"),
                // (Premier: you led at the cut, the wild card; you won the cup and fly)
                "premier" => {
                    assert_eq!(w.cups[0].how, vec!["paper", "paper", "paper", "wildcard"]);
                    assert_eq!(w.cups[0].clans[3], c.clan.id);
                    assert_eq!(me_in.as_deref(), Some("cup"));
                    assert_eq!(w.field[1].how, "cupRunnerUp");
                }
                // (Invite: the table's top four; champion and cup winner both: the runner-up goes too)
                _ => {
                    assert_eq!(w.cups[0].how, vec!["table"; 4]);
                    assert_eq!(me_in.as_deref(), Some("champion"));
                    assert_eq!(w.field[1].how, "runnerUp");
                }
            }
            if me_in.is_some() {
                assert!(!l.extra.contains_key("away"));
                assert_eq!(l.ended, "champions", "season {n}: won every night");
                went.push(n);
            }
            // the world's best are the same clans season to season, as they were made
            let now = world_ids(&c);
            if let Some(b) = &before {
                for (id, aims) in b {
                    assert_eq!(now.iter().find(|x| x.0 == *id).map(|x| &x.1), Some(aims), "{id}");
                }
            }
            before = Some(now);
            let hist = history(&c).len();
            turn_season(&mut c).unwrap();
            assert_eq!(history(&c).len(), hist + 1);
            assert!(get(&c).is_none() && worlds::get(&c).is_none(), "a new season, a new world");
            assert!(unique(&c.others.iter().map(|o| o.id.clone()).collect::<Vec<_>>()));
            assert!(unique(&c.players.iter().map(|p| p.id.clone()).collect::<Vec<_>>()));
        }
        assert_eq!(went, vec![2, 3, 4], "Premier's cup, then Invite");
        let h = history(&c);
        assert_eq!(h.len(), 5);
        assert_eq!(h[2]["you"], "champions");
        assert!(h.iter().all(|x| x["cups"].as_array().unwrap().len() == 7 && !x["name"].as_str().unwrap().is_empty()));
        assert!(c.extra["history"].as_array().unwrap().iter().any(|x| x["worlds"] == "champions"));
    }

    #[test]
    fn staying_home_sends_the_next_one() {
        let mut c = in_division("c-rg-stay", "premier");
        season_out(&mut c, 16, 3, false);
        let w = get(&c).unwrap();
        assert!(!w.field.iter().any(|e| e.clan == c.clan.id));
        // (below the top both finalists go: the cup's third goes in your place)
        let instead = w.field.iter().find(|e| e.how == "instead").expect("the next of your region in your place");
        assert_eq!(instead.clan, w.cups[0].places[2]);
        let l = worlds::get(&c).unwrap();
        assert!(l.extra.get("stayed").is_some() && l.extra.get("championId").is_some());
        assert!(worlds::holds_season(&c).is_none());
        turn_season(&mut c).unwrap();
        assert_eq!(c.extra["history"].as_array().unwrap().last().unwrap()["worlds"], "stayed");
    }

    #[test]
    fn the_trip_waits_on_the_field_and_settle_sets_it() {
        // Invite, every game on the hidden server: your league done, another region's cup final still queued
        let mut c = in_division("c-rg-wait", "invite");
        c.league.as_mut().unwrap().level = "full".into();
        for _ in 0..200 {
            if let Some(n) = next_mine(&c) {
                play(&mut c, &n, 16, 3);
                continue;
            }
            // the runner: league fixtures in; world games left in the queue
            let q: Vec<usize> = c.league.as_ref().unwrap().queue.clone();
            let Some(i) = q.into_iter().find(|i| matches!(at(*i), At::League(_))) else { break };
            season::real_done(&mut c, i, &Outcome { score: [16, 11], ..Default::default() });
        }
        assert!(!c.league.as_ref().unwrap().ended.is_empty(), "the season's over");
        let queue = c.league.as_ref().unwrap().queue.clone();
        assert!(queue.iter().any(|i| matches!(at(*i), At::Cup(..))), "cup games on the hidden server: {queue:?}");
        // a cup game as the hidden server plays it: both fives by name, the year's rules
        let code = *queue.iter().find(|i| matches!(at(**i), At::Cup(..))).unwrap();
        let f = fixture(&c, code).unwrap();
        let files = season::fixture_files(&c, code, "m1", 100).unwrap();
        let ini = &files.iter().find(|(p, _)| p.ends_with(super::super::night::MATCH_FILE)).unwrap().1;
        assert!(ini.contains(&format!("team0={}", super::super::night::safe_name(&c.clan_name(&f.a)))) && ini.contains(&format!("maxrounds={}", super::super::era::maxrounds_now(&c))), "{ini}");
        // you're the champion: going, but the draw waits; the season can't turn
        assert!(going(&c) && worlds::waiting_for_field(&c) && !worlds::qualified(&c));
        assert!(worlds::holds_season(&c).unwrap().contains("regional cups"));
        assert!(turn_season(&mut c).is_err());
        // a real result in: the bracket moves on
        season::real_done(&mut c, code, &Outcome { score: [9, 16], ..Default::default() });
        assert_eq!(fixture(&c, code).unwrap().score, Some([9, 16]));
        // four failed tries: settled like a league match
        let code2 = *c.league.as_ref().unwrap().queue.iter().find(|i| !matches!(at(**i), At::League(_))).unwrap();
        edit(&mut c, code2, |f| f.tries = season::MAX_TRIES);
        c.league.as_mut().unwrap().queue.retain(|&q| q != code2);
        assert!(season::orphans(&c, true).contains(&code2));
        season::settle_quick(&mut c, code2);
        assert!(fixture(&c, code2).unwrap().score.is_some());
        // "Don't wait": the rest from the report (never yours: your cup final is a night to play)
        settle_all(&mut c);
        assert!(c.league.as_ref().unwrap().queue.iter().all(|i| matches!(at(*i), At::League(_))));
        while !worlds::qualified(&c) {
            let n = next_mine(&c).expect("your own cup game left");
            assert_eq!(n.kind, "cup");
            play(&mut c, &n, 16, 7);
        }
        assert_eq!(get(&c).unwrap().field.len(), 8);
        assert!(worlds::qualified(&c));
        worlds::go(&mut c, &|m| m.to_string()).unwrap();
        // at the LAN on Full: the others' games wait on the hidden server, as the league's do
        let n = next_mine(&c).unwrap();
        play(&mut c, &n, 16, 5);
        let lan: Vec<usize> = c.league.as_ref().unwrap().queue.iter().copied().filter(|i| matches!(at(*i), At::Lan(_))).collect();
        assert_eq!(lan.len(), 3, "day 1's other three games");
        assert!(season::fixture_files(&c, lan[0], "m2", 100).is_some());
        for i in lan {
            season::real_done(&mut c, i, &Outcome { score: [16, 14], ..Default::default() });
        }
        assert!(worlds::get(&c).unwrap().fixtures.iter().filter(|f| f.week == 1).all(|f| f.score.as_ref().is_some_and(|s| s[0] == 16 || s[1] == 16)));
    }

    #[test]
    fn rival_skill_moves_the_other_regions_best() {
        let avg = |setting: &str| {
            // (the same world each time: only the setting differs)
            let mut c = premade("c-rg-skill");
            curve::set(&mut c, setting).unwrap();
            let ids = top_clans(&mut c, "eu");
            let ps: Vec<u8> = ids.iter().flat_map(|id| season::five(&c, id).iter().map(|p| p.stats.aim).collect::<Vec<_>>()).collect();
            (ps.iter().map(|&a| a as i32).sum::<i32>() / ps.len() as i32, c)
        };
        let ((g, gc), (n, _), (s, _)) = (avg("gentle"), avg("normal"), avg("steep"));
        // (Steep's best can meet the 92 ceiling: a point less)
        assert!((n - g - 7).abs() <= 1 && (s - n - 3).abs() <= 2, "{g} {n} {s}");
        // Gentle's soft top on them in the brain, as on every other clan's bots
        let p = gc.players.iter().filter(|p| p.clan == "wf1").max_by_key(|p| p.stats.aim).unwrap();
        let add = curve::personality_add(99, 100);
        // (called through a name: night.rs is the one place the profile goes through it, curve.rs's test)
        let soft = curve::soft_top;
        assert!(soft(&gc, "wf1", 99, add) < 99 && curve::brain_skill(soft(&gc, "wf1", 99, add), add) < 95.0, "{}", p.name);
        // the parody clans: their parody fives (world.rs PROS)
        assert_eq!(gc.players.iter().filter(|p| p.clan == "wf1").map(|p| p.name.as_str()).collect::<Vec<_>>(), ["SpawnZ", "wally", "RobbiN", "zeta", "outs"]);
        // they never scrim you, play your weekend cups or poach
        assert!(gc.others.iter().filter(|o| abroad(o)).count() == 4);
        assert!(!season::scrim_partner(&gc, 3, "ns").starts_with('w'));
    }

    #[test]
    fn a_custom_league_has_its_regions_and_cups() {
        // one tier of seven: the top division is yours, its table's top four play your cup
        let clan = tryouts::own_clan("Homebrew", "HB", "[tag]", "de", &COLORS.map(String::from)).unwrap();
        let mut c = new_own_career("c-rg-custom", "cstrike", 1, clan);
        c.extra.insert("customWorld".into(), json!(true));
        custom::apply_new(&mut c, &custom::template_small("c-rg-custom"), None, &|m| m.to_string()).unwrap();
        let r = of_country(&c.clan.region);
        set_home(&mut c, r);
        c.league.as_mut().unwrap().level = "quick".into();
        assert_eq!((home(&c), top_division(&c)), ("eu", "open"));
        season_out(&mut c, 16, 3, true);
        let w = get(&c).unwrap();
        assert_eq!(w.cups.iter().find(|k| k.region == "eu").unwrap().how, vec!["table"; 4]);
        assert!(w.cups.iter().filter(|k| k.region != "eu").all(|k| k.places.len() == 4));
        assert_eq!(w.field[0].clan, c.clan.id);
        assert!(worlds::get(&c).is_some_and(|l| l.ended == "champions"));
        turn_season(&mut c).unwrap();
        assert!(custom::on(&c) && c.league.as_ref().unwrap().clans.iter().all(|id| id == &c.clan.id || id.starts_with("cw")));
        // the pre-made league's file in another region (four tiers): Invite is the top
        let clan = tryouts::own_clan("Dial Away", "DA", "[tag]", "pl", &COLORS.map(String::from)).unwrap();
        let mut d = new_own_career("c-rg-custom4", "cstrike", 1, clan);
        d.extra.insert("customWorld".into(), json!(true));
        custom::apply_new(&mut d, &custom::template_dialtone("c-rg-custom4", "cstrike"), None, &|m| m.to_string()).unwrap();
        let r = of_country(&d.clan.region);
        set_home(&mut d, r);
        d.league.as_mut().unwrap().level = "quick".into();
        assert_eq!((home(&d), top_division(&d)), ("ee", "invite"));
        to_week(&mut d, 4);
        let w = get(&d).unwrap();
        assert!(w.cups[3].clans.iter().all(|id| id.starts_with("cw")), "the league's own Invite clans: {:?}", w.cups[3].clans);
    }

    /// The c13 saves (tests/career-c13: written by the c13 app, before regions) load, are placed in
    /// North America, and play on into seasons with cups and the World Cyber Gathering
    #[test]
    fn c13_saves_migrate_and_play_on() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/career-c13");
        let mut n = 0;
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let name = e.file_name().to_string_lossy().trim_end_matches(".json").to_string();
            let text = std::fs::read_to_string(e.path()).unwrap();
            let folder = std::env::temp_dir().join(format!("ls-rg-c13-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&folder);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("career.json"), &text).unwrap();
            let (mut c, copy) = save::load_from(&folder).unwrap_or_else(|| panic!("{name}: doesn't load"));
            assert_eq!(copy, None);
            assert_eq!((home(&c), c.extra["regionFrom"].as_str()), ("na", Some("migrated")), "{name}");
            // (a migrated save keeps its league, its clans and its region's name for them)
            let s = c.league.clone().unwrap();
            assert!(s.name.starts_with("Dial Tone") || custom::on(&c), "{name}: {}", s.name);
            let v = super::super::view(&c, None);
            assert_eq!(v["world"]["home"], "na");
            assert!(v["world"]["regions"].as_array().unwrap().len() == 7);
            // saved here and read back the same
            save::save_to(&folder, &c).unwrap();
            // (an older save's stats seasons go to stats.json on its first save: archive.rs)
            let mut saved = c.clone();
            saved.extra.remove(super::super::archive::STATS_KEY);
            assert_eq!(save::load_from(&folder).unwrap().0, saved, "{name}");
            assert_eq!(super::super::archive::stats(&folder, &saved).len(), c.extra.get(super::super::archive::STATS_KEY).and_then(|v| v.as_array()).map_or(0, |a| a.iter().filter(|s| super::super::ladder::history(&c).iter().any(|h| h["season"] == s["season"] && h["year"] == s["year"])).count()), "{name}: the stats seasons in stats.json");
            c.fund = c.fund.max(2000);
            c.league.as_mut().unwrap().level = "quick".into();
            // what's waiting (premade-week6 had real league matches queued on Balanced) settles on Quick
            let waiting = c.league.as_ref().unwrap().queue.clone();
            for i in waiting {
                season::settle_quick(&mut c, i);
            }
            season::advance(&mut c);
            let was_ended = !s.ended.is_empty();
            let was_drawn_late = !was_ended && reached(&c) >= 4;
            match name.as_str() {
                // (season over before regions: the old rule, the six World Finals clans of before)
                "invite-qualified" => {
                    assert!(get(&c).is_none() && worlds::qualified(&c));
                    worlds::go(&mut c, &|m| m.to_string()).unwrap();
                    assert!(worlds::get(&c).unwrap().groups.iter().flatten().any(|id| id == "wf1"));
                }
                "invite-at-lan" => assert!(get(&c).is_none() && worlds::get(&c).is_some_and(|l| l.ended.is_empty())),
                "premade-week6" => assert!(was_drawn_late && get(&c).is_some(), "drawn on its next step, past the cut"),
                "open-ended" => assert!(get(&c).is_none() && worlds::holds_season(&c).is_none()),
                _ => assert!(get(&c).is_none(), "{name}: before the cut"),
            }
            season_out(&mut c, 16, 4, true);
            if let Some(l) = worlds::get(&c) {
                assert!(l.ended == "champions" || l.extra.get("away").is_some(), "{name}: the LAN finished: {}", l.ended);
            }
            if !was_ended {
                assert_eq!(get(&c).map(|w| w.field.len()), Some(8), "{name}: the cups and the field this season");
            }
            turn_season(&mut c).unwrap_or_else(|e| panic!("{name}: {e}"));
            // the next season: a full world, the old World Finals clans in their regions
            season_out(&mut c, 16, 4, true);
            let w = get(&c).unwrap_or_else(|| panic!("{name}: no world next season"));
            assert_eq!(w.field.len(), 8, "{name}");
            if c.others.iter().any(|o| o.id == "wf5") {
                assert_eq!(c.others.iter().find(|o| o.id == "wf5").unwrap().extra["zone"], "as");
                assert!(w.cups.iter().find(|k| k.region == "as").unwrap().clans.contains(&"wf5".to_string()));
            }
            turn_season(&mut c).unwrap();
            assert!(history(&c).len() >= 1);
            let _ = std::fs::remove_dir_all(&folder);
            n += 1;
        }
        assert_eq!(n, 7);
    }

    /// The world mid-season (cups drawn, games queued on the hidden server) in a .lscareer file and
    /// back, a Hardcore transfer's the same way; a world game's map with a path in it is refused
    #[test]
    fn the_world_goes_in_a_career_file_and_back() {
        let mut c = premade("c-rg-file");
        to_week(&mut c, 3);
        c.league.as_mut().unwrap().level = "full".into();
        let w4 = next_mine(&c).unwrap();
        assert_eq!(w4.id, "w4");
        play(&mut c, &w4, 16, 10);
        // (league fixtures on the hidden server first: in, so the cut is reached and the cups queue)
        for _ in 0..20 {
            let Some(i) = c.league.as_ref().unwrap().queue.iter().copied().find(|i| matches!(at(*i), At::League(_))) else { break };
            season::real_done(&mut c, i, &Outcome { score: [16, 8], ..Default::default() });
        }
        assert!(get(&c).is_some() && c.league.as_ref().unwrap().queue.iter().any(|i| matches!(at(*i), At::Cup(..))));
        let code = c.league.as_ref().unwrap().queue[0];
        c.league.as_mut().unwrap().running = Some((code, "m".into()));
        let folder = std::env::temp_dir().join(format!("ls-rg-file-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        save::save_to(&folder, &c).unwrap();
        let file = save::export(&folder, &c);
        let (back, _) = save::import(&file.to_string(), "c-rg-file2").unwrap();
        assert_eq!(get(&back), get(&c));
        assert_eq!(back.league.as_ref().unwrap().queue, c.league.as_ref().unwrap().queue);
        assert!(back.league.as_ref().unwrap().running.is_none(), "not running on the new computer");
        assert_eq!(home(&back), "na");
        // a tampered file: a cup game's map is a path
        let mut evil = file.clone();
        evil["career"]["world"]["cups"][2]["games"][0]["map"] = json!("../../cfg/autoexec");
        assert!(save::import(&evil.to_string(), "c-rg-evil").unwrap_err().contains("map name"));
        let mut evil = file.clone();
        evil["career"]["league"]["fixtures"][3]["map"] = json!("..\\x");
        assert!(save::import(&evil.to_string(), "c-rg-evil2").is_err());
        // a Hardcore transfer file: the same world on the other side
        let mut h = c.clone();
        h.id = "c-rg-hard".into();
        h.consequences = "hardcore".into();
        h.league.as_mut().unwrap().running = None;
        let hdir = save::dir(&h.id);
        let _ = std::fs::remove_dir_all(&hdir);
        save::save_to(&hdir, &h).unwrap();
        let (tf, _) = super::super::make_transfer(&save::root(), &mut h, 7).unwrap();
        let (there, _) = save::import(&tf.to_string(), "c-rg-there").unwrap();
        assert_eq!(get(&there), get(&c));
        let _ = std::fs::remove_dir_all(&folder);
        let _ = std::fs::remove_dir_all(&hdir);
    }

    /// A career file whose custom league pool holds a path: refused when it comes in; one that got
    /// in anyway (a pool written by hand into a save) never reaches a map name: the pool drops it,
    /// and the cups drawn from it are on plain maps
    #[test]
    fn a_map_pool_with_a_path_never_reaches_a_map() {
        let clan = tryouts::own_clan("Homebrew", "HB", "[tag]", "de", &COLORS.map(String::from)).unwrap();
        let mut c = new_own_career("c-rg-pool", "cstrike", 1, clan);
        c.extra.insert("customWorld".into(), json!(true));
        let mut f = custom::template_small("c-rg-pool");
        f.maps = vec!["de_nuke".into(), "de_train".into()];
        custom::apply_new(&mut c, &f, None, &|m| m.to_string()).unwrap();
        let file = json!({"format": "lscareer", "version": save::VERSION, "career": serde_json::to_value(&c).unwrap(), "journal": []});
        assert!(save::import(&file.to_string(), "c-rg-pool-ok").is_ok());
        for (what, bad) in [("a path", json!(["de_nuke", "../../cfg/x"])), ("a backslash path", json!(["..\\cfg\\x"])), ("dots", json!([".."])), ("a number", json!(["de_nuke", 7])), ("not a list", json!("de_nuke"))] {
            let mut evil = file.clone();
            evil["career"]["customLeague"]["maps"] = bad;
            let e = save::import(&evil.to_string(), "c-rg-pool-evil").err().unwrap_or_else(|| panic!("{what}: imported"));
            assert!(e.contains("never writes"), "{what}: {e}");
        }
        // (in a save by hand: dropped from the pool; the season's and the cups' maps stay plain)
        c.extra.get_mut("customLeague").unwrap()["maps"] = json!(["../../cfg/x", "de_nuke"]);
        assert_eq!(custom::maps(&c), Some(vec!["de_nuke".to_string()]));
        c.extra.get_mut("customLeague").unwrap()["maps"] = json!(["../../cfg/x"]);
        assert_eq!(custom::maps(&c), None);
        let pool = super::super::era::pool_of(&c);
        assert!(!pool.is_empty() && pool.iter().all(|m| crate::archive::safe_map(m) && !m.contains('/')), "{pool:?}");
        c.league.as_mut().unwrap().level = "quick".into();
        to_week(&mut c, 4);
        let w = get(&c).expect("the cups drawn");
        let maps: Vec<&str> = w.cups.iter().flat_map(|k| k.games.iter().map(|g| g.map.as_str())).collect();
        assert!(!maps.is_empty() && maps.iter().all(|m| crate::archive::safe_map(m) && !m.contains('/') && !m.contains('\\')), "{maps:?}");
        assert!(c.nights.iter().all(|n| n.map.is_empty() || crate::archive::safe_map(&n.map)));
    }

    /// Co-op in another region: the friend's view follows your regional cup nights (a wild card
    /// run from the region's Premier)
    #[test]
    fn co_op_in_a_region() {
        let mut p = in_division_of(own("c-rg-coop", "se"), "premier");
        assert_eq!((home(&p), p.league.as_ref().unwrap().name.as_str()), ("eu", "EuroLeague Premier"));
        super::super::coop::link::forget_career(&p.id);
        super::super::coop::set_on(&mut p, true).unwrap();
        let m = super::super::coop::link::test_mate("rg1", &p.id, "Kev", "STEAM_0:1:77");
        to_week(&mut p, 4);
        let night = p.nights.iter().find(|n| n.id == NIGHT_SEMI).cloned().expect("your semifinal night");
        assert_eq!((night.kind.as_str(), night.extra["cupName"].as_str(), night.extra["stage"].as_str()), ("cup", Some("EuroLeague Cup"), Some("semi")));
        assert_eq!(super::super::night::server_title(&p, &night).contains("EuroLeague Cup semifinal"), true);
        // (the week's rest night and scrim come first on the calendar: passed)
        for n in p.nights.iter_mut().take_while(|n| n.id != NIGHT_SEMI).filter(|n| n.state != "done") {
            n.state = "done".into();
        }
        let v = super::super::coop::friend_view(&p, &m);
        assert_eq!((v["next"]["id"].as_str(), v["next"]["kind"].as_str()), (Some(NIGHT_SEMI), Some("cup")));
        play(&mut p, &night, 16, 12);
        let v = super::super::coop::friend_view(&p, &m);
        assert!(v["results"].as_array().unwrap().iter().any(|r| r["night"] == NIGHT_SEMI && r["kind"] == "cup"));
        super::super::coop::link::forget_career(&p.id);
    }

    /// The every key the world writes for the page to word (news, #clan, the ledger, the site):
    /// in the panel's English words
    #[test]
    fn every_key_has_its_words() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/src/locales/en/career.json");
        let words: Value = serde_json::from_str(&std::fs::read_to_string(dir).unwrap()).unwrap();
        let src = include_str!("regions.rs").to_string() + include_str!("worlds.rs");
        let re = regex::Regex::new(r#""((?:news|worldView)\.[A-Za-z.]+)""#).unwrap();
        let mut n = 0;
        for k in re.captures_iter(&src).map(|c| c[1].to_string()) {
            let mut v = &words;
            for part in k.split('.') {
                v = &v[part];
            }
            assert!(v.is_string() || v.is_object(), "{k}");
            n += 1;
        }
        for k in ["won", "final", "third", "fourth"] {
            assert!(words["worldView"]["irc"]["cupDone"][k].is_string(), "{k}");
        }
        for k in ["champion", "cup", "cupRunnerUp", "runnerUp", "instead"] {
            assert!(words["worldView"]["field"][k].is_string(), "{k}");
        }
        for k in tryouts::REGIONS {
            assert!(words["regions"][k].is_string(), "{k}");
        }
        for r in ids() {
            assert!(words["league2"]["regions"][r]["name"].is_string(), "{r}");
        }
        assert!(n >= 10);
    }

    /// U-016: the invite card's words come from how you got in; staying home names who goes instead
    #[test]
    fn the_invite_says_how_you_got_in_and_who_goes_instead() {
        let mut c = in_division("c-rg-invite-how", "premier");
        for _ in 0..120 {
            if worlds::qualified(&c) {
                break;
            }
            if veto(&mut c) {
                continue;
            }
            match next_mine(&c) {
                Some(n) => play(&mut c, &n, 16, 3),
                None => break,
            }
        }
        assert!(worlds::qualified(&c), "won everything from Premier: the cup's finalists go");
        let mut v = json!({});
        worlds_view(&c, &mut v);
        // (below the top both of the cup's finalists go: you won it)
        assert_eq!(v["how"], "cup");
        assert!(v["cup"].as_str().is_some_and(|s| s.contains("Cup")) && v["top"].as_str().is_some_and(|s| !s.is_empty()), "{v}");
        let w = get(&c).unwrap();
        let third = w.cups.iter().find(|k| k.region == home(&c)).unwrap().places[2].clone();
        assert_eq!(v["instead"], json!(c.clan_name(&third)));
        stay_home(&mut c).unwrap();
        assert!(get(&c).unwrap().field.iter().any(|e| e.clan == third && e.how == "instead"), "the one the card named");
        let mut v = json!({});
        worlds_view(&c, &mut v);
        assert!(v["how"].is_null() && v["instead"].is_null());
    }

    /// Invite on Full: everything won but the league's final (lost 3-16, `final_how`: skip, forfeit...),
    /// and your region's cup made plain (you v one, the champion v another, both semifinals to play).
    /// The champion's id and the cup's index.
    fn lost_top_final(id: &str, final_how: &str) -> (Career, String, usize) {
        let mut c = in_division(id, "invite");
        c.league.as_mut().unwrap().level = "full".into();
        for _ in 0..200 {
            if let Some(n) = next_mine(&c) {
                // (the league's final lost, everything else won)
                let me = c.clan.id.clone();
                let fin = n.kind == "match" && c.league.as_ref().is_some_and(|s| s.fixtures.iter().any(|f| f.stage == "final" && f.score.is_none() && (f.a == me || f.b == me)));
                if fin {
                    finish_night(&mut c, &n, Outcome { score: [3, 16], how: final_how.into(), map: n.map.clone(), ..Default::default() });
                } else {
                    play(&mut c, &n, 16, 3);
                }
                continue;
            }
            let q: Vec<usize> = c.league.as_ref().unwrap().queue.clone();
            let Some(i) = q.into_iter().find(|i| matches!(at(*i), At::League(_))) else { break };
            season::real_done(&mut c, i, &Outcome { score: [16, 11], ..Default::default() });
        }
        let me = c.clan.id.clone();
        assert_eq!(c.league.as_ref().unwrap().ended, "final", "lost the final");
        let fin = c.league.as_ref().unwrap().fixtures.iter().filter(|f| f.stage == "final").last().cloned().unwrap();
        let champion = knockout_winner(&fin);
        let mut w = get(&c).unwrap();
        assert!(w.field.is_empty());
        // (your region's cup made plain: you v one, the champion v another)
        let k = w.cups.iter().position(|k| k.region == home(&c)).unwrap();
        let rest: Vec<String> = c.league.as_ref().unwrap().clans.iter().filter(|x| **x != me && **x != champion).take(2).cloned().collect();
        let semi = |a: &str, b: &str| Fixture { stage: "semi".into(), a: a.into(), b: b.into(), ..Default::default() };
        w.cups[k] = Cup { region: w.cups[k].region.clone(), name: w.cups[k].name.clone(), clans: vec![me.clone(), champion.clone(), rest[0].clone(), rest[1].clone()], how: vec!["table".into(); 4], games: vec![semi(&me, &rest[1]), semi(&champion, &rest[0])], places: vec![] };
        put(&mut c, &w);
        (c, champion, k)
    }

    /// U-055: the top division's final lost while your region's cup is on: maybe, not sure
    #[test]
    fn losing_the_top_final_is_a_maybe_until_the_cup_says() {
        let (mut c, champion, k) = lost_top_final("c-rg-maybe", "skip");
        let mut w = get(&c).unwrap();
        assert_eq!(going_how(&c), Some(Going::Maybe { champion: champion.clone(), in_cup: true }));
        assert!(worlds::waiting_for_field(&c));
        let mut v = json!({});
        worlds_view(&c, &mut v);
        assert_eq!(v["waitingSure"], json!({"sure": false, "champion": c.clan_name(&champion), "inCup": true}));
        // you lose your semifinal: it hangs on the champion
        w.cups[k].games[0].score = Some([5, 13]);
        put(&mut c, &w);
        assert_eq!(going_how(&c), Some(Going::Maybe { champion: champion.clone(), in_cup: false }));
        // the champion out too: you aren't going, and nothing waits on it
        w.cups[k].games[1].score = Some([5, 13]);
        put(&mut c, &w);
        assert_eq!(going_how(&c), None);
        assert!(!worlds::waiting_for_field(&c));
        // you and the champion both through to the cup's final: you go either way
        w.cups[k].games[0].score = Some([13, 5]);
        w.cups[k].games[1].score = Some([13, 5]);
        put(&mut c, &w);
        assert_eq!(going_how(&c), Some(Going::Sure));
        let mut v = json!({});
        worlds_view(&c, &mut v);
        assert_eq!(v["waitingSure"], json!({"sure": true}));
    }

    /// U-017: no weekend cup from your regional cup's draw to your last game in it
    #[test]
    fn no_weekend_cup_while_your_regional_cup_is_on() {
        let mut c = in_division("c-rg-wkcup", "invite");
        let (cut, _, _) = weeks(c.league.as_ref().unwrap());
        assert!(cut > 1 && !cup_pending_for_me(&c), "early in the season a weekend cup is fine");
        for _ in 0..60 {
            if c.night(NIGHT_SEMI).is_some() {
                break;
            }
            let Some(n) = next_mine(&c) else { break };
            play(&mut c, &n, 16, 9);
        }
        assert!(c.night(NIGHT_SEMI).is_some_and(|n| n.state != "done"), "your semifinal is a night to come");
        assert!(cup_pending_for_me(&c));
        // an offer from before the draw can't be joined now
        let wk = super::super::events::abs_week(&c);
        c.extra.insert("cup".into(), json!({"id": "cx", "name": "Sunday Frag Cup", "state": "offer", "entry": 5, "prize": 30, "offered": wk}));
        let fund = c.fund;
        assert!(super::super::cups::join(&mut c, "cx", 1000).unwrap_err().contains("regional cup"));
        assert_eq!(c.fund, fund, "nothing paid");
        // and none is offered, however often the week turns
        c.extra.remove("cup");
        c.extra.remove("cupLast");
        for _ in 0..20 {
            super::super::cups::after_week(&mut c);
        }
        assert!(c.extra.get("cup").is_none());
        // the semifinal played (won): still in it until the final and third-place game are over
        let n = c.night(NIGHT_SEMI).cloned().unwrap();
        play(&mut c, &n, 16, 9);
        assert!(cup_pending_for_me(&c));
        for _ in 0..60 {
            if get(&c).unwrap().cups.iter().find(|k| k.region == home(&c)).is_some_and(|k| !k.places.is_empty()) {
                break;
            }
            let Some(n) = next_mine(&c) else { break };
            play(&mut c, &n, 16, 9);
        }
        assert!(get(&c).unwrap().cups.iter().find(|k| k.region == home(&c)).is_some_and(|k| !k.places.is_empty()));
        assert!(!cup_pending_for_me(&c), "your cup's over: weekend cups again");
    }

    /// U-015: a recording kept by hand ("Replay later") outlives its fixture's season
    #[test]
    fn a_kept_recording_outlives_the_season() {
        use std::time::{Duration, SystemTime};
        let mut c = in_division("c-rg-keeprec", "premier");
        season_out(&mut c, 16, 3, false);
        let dir = std::env::temp_dir().join(format!("ls-rg-keeprec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let pre = format!("career-{}_", c.id.replace('-', "_"));
        let at = |i: u64| SystemTime::now() - Duration::from_secs(10 * 3600) + Duration::from_secs(i);
        let write = |name: &str, t: SystemTime| {
            std::fs::write(dir.join(name), vec![b'x'; 1 << 10]).unwrap();
            std::fs::File::options().write(true).open(dir.join(name)).unwrap().set_modified(t).unwrap();
        };
        // another clans' league game kept by hand, its recording in after the keep
        let me = c.clan.id.clone();
        let i = c.league.as_ref().unwrap().fixtures.iter().position(|f| f.a != me && f.b != me && f.score.is_some()).unwrap();
        let kept = format!("{pre}f{i}_1_de_x_1.csv");
        write(&kept, at(0));
        {
            let f = &mut c.league.as_mut().unwrap().fixtures[i];
            f.keep = true;
            f.recording = Some(kept.clone());
        }
        turn_season(&mut c).unwrap();
        assert!(!c.league.as_ref().unwrap().fixtures.iter().any(|f| f.recording.as_deref() == Some(kept.as_str())), "a new season: its fixture is gone");
        assert_eq!(super::super::recordings::kept_others(&c), vec![kept.clone()]);
        // eleven newer ones; keep the last one
        for j in 0..11u64 {
            write(&format!("{pre}f{}_1_de_y_1.csv", 500 + j), at(10 + j));
        }
        super::super::recordings::set(&mut c, 1, 500);
        let gone = super::super::recordings::trim(&mut c, &dir);
        assert_eq!(gone.len(), 10, "{gone:?}");
        assert!(dir.join(&kept).exists(), "kept however many newer ones came");
        // let go of: it goes with the older ones
        super::super::recordings::keep_other(&mut c, &kept, false);
        super::super::recordings::trim(&mut c, &dir);
        assert!(!dir.join(&kept).exists());
        assert!(super::super::recordings::kept_others(&c).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The League page's fixtures for the regions spec (app/ui/tests/fixtures/career/regions-*.json):
    /// `cargo test regions_ui_fixtures -- --ignored`
    #[test]
    #[ignore]
    fn regions_ui_fixtures() {
        let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/tests/fixtures/career");
        let put = |name: &str, v: Value| std::fs::write(out.join(format!("regions-{name}.json")), serde_json::to_string_pretty(&v).unwrap() + "\n").unwrap();
        let tidy = |c: &mut Career| {
            c.events.clear();
            c.messages.retain(|m| m.chan != "#clan" || m.who == "*");
        };
        // New career's Take over in Western Europe (GET /api/career/world?region=eu)
        let mut tk = new_career("c-world", "cstrike", 1_765_000_000);
        region_world(&mut tk, "eu", &|m| m.to_string()).unwrap();
        put("takeover-eu", json!({"clans": super::super::takeover::options(&tk), "region": home(&tk), "league": ladder::league_name_in(&tk, "open")}));
        // a Finnish clan just made: the EuroLeague Open
        let mut fi = own("c-20440-1", "fi");
        tidy(&mut fi);
        put("eu-new", super::super::view(&fi, None));
        // Open, on Full, after the cut: the cups drawn, some games played, one on the hidden server now
        let mut w = premade("c-20440-2");
        to_week(&mut w, 3);
        w.league.as_mut().unwrap().level = "full".into();
        let n = next_mine(&w).unwrap();
        play(&mut w, &n, 16, 11);
        for _ in 0..20 {
            let Some(i) = w.league.as_ref().unwrap().queue.iter().copied().find(|i| matches!(at(*i), At::League(_))) else { break };
            season::real_done(&mut w, i, &Outcome { score: [16, 12], ..Default::default() });
        }
        let cups: Vec<usize> = w.league.as_ref().unwrap().queue.iter().copied().filter(|i| matches!(at(*i), At::Cup(..))).collect();
        for (k, i) in cups.iter().enumerate() {
            if k % 3 == 0 {
                season::real_done(&mut w, *i, &Outcome { score: [16, 7 + k as u32 % 8], ..Default::default() });
            }
        }
        let run = w.league.as_ref().unwrap().queue.iter().copied().find(|i| matches!(at(*i), At::Cup(..))).unwrap();
        w.league.as_mut().unwrap().running = Some((run, "m".into()));
        tidy(&mut w);
        put("watch", super::super::view(&w, None));
        // Premier, the wild card: you led at the cut, your semifinal is the next night
        let mut p = in_division_of(own("c-20440-3", "se"), "premier");
        let me = p.clan.id.clone();
        for pl in p.players.iter_mut().filter(|x| x.clan == tryouts::TRIAL).take(5) {
            pl.clan = me.clone();
        }
        to_week(&mut p, 4);
        tidy(&mut p);
        put("wildcard", super::super::view(&p, None));
        // Invite, the season over, through to the World Cyber Gathering and the draw waiting on two cups
        let mut i = in_division("c-20440-4", "invite");
        i.league.as_mut().unwrap().level = "full".into();
        for _ in 0..200 {
            if let Some(n) = next_mine(&i) {
                play(&mut i, &n, 16, 6);
                continue;
            }
            let q: Vec<usize> = i.league.as_ref().unwrap().queue.clone();
            let Some(x) = q.into_iter().find(|x| matches!(at(*x), At::League(_))) else { break };
            season::real_done(&mut i, x, &Outcome { score: [16, 11], ..Default::default() });
        }
        for _ in 0..12 {
            let q: Vec<usize> = i.league.as_ref().unwrap().queue.iter().copied().filter(|x| !matches!(at(*x), At::League(_))).collect();
            if q.len() <= 2 {
                break;
            }
            season::real_done(&mut i, q[0], &Outcome { score: [16, 9], ..Default::default() });
            while let Some(n) = next_mine(&i) {
                play(&mut i, &n, 16, 6);
            }
        }
        tidy(&mut i);
        put("waiting", super::super::view(&i, None));
        // the same, settled: invited
        settle_all(&mut i);
        while let Some(n) = next_mine(&i) {
            play(&mut i, &n, 16, 6);
        }
        tidy(&mut i);
        put("invited", super::super::view(&i, None));
        // Invite, the league's final forfeited (left twice) and your cup semifinal a no-show: you
        // go only if the league's champion wins the cup (U-055, U-019)
        let (mut m, _, k) = lost_top_final("c-20440-6", "forfeit");
        let mut mw = get(&m).unwrap();
        mw.cups[k].games[0].score = Some([0, 13]);
        mw.cups[k].games[0].how = "noshow".into();
        super::put(&mut m, &mw);
        tidy(&mut m);
        put("maybe", super::super::view(&m, None));
        // still in Open in a third season, the World Cyber Gathering without you begun, two seasons of history
        let mut a = premade("c-20440-5");
        season_out(&mut a, 4, 16, false);
        turn_season(&mut a).unwrap();
        season_out(&mut a, 4, 16, false);
        turn_season(&mut a).unwrap();
        a.league.as_mut().unwrap().level = "quick".into();
        to_week(&mut a, 7);
        tidy(&mut a);
        put("away", super::super::view(&a, None));
    }
}
