//! The pre-made world of Career's first slice: your clan (the mockup's cast), the rival you
//! meet on match night (Rampage Gaming) and the clan you scrim first (Hiisi). Invented
//! people only (CAREER-PLAN.md 9.1); the World Cyber Gathering's clans and players are
//! affectionate parodies of the 2000s scene (regions.rs top, PROS below). Text about them (bios, lines) lives in the panel's
//! "career" namespace under the player's id, so it translates; names stay as they are.

/// The five starting positions (CAREER-PLAN.md 9.3), as Tactics' group roles name them.
pub const POSITIONS: &[&str] = &["entry", "awp", "lurk", "support", "anchor"];

/// A player as the world starts them. Stats are 0-100 (plan 2.2); each one feeds a real
/// bot setting when the player is in a match (night.rs).
pub struct Seed {
    pub id: &'static str,
    pub name: &'static str,
    /// starting position (POSITIONS)
    pub pos: &'static str,
    pub aim: u8,
    pub reflexes: u8,
    pub nerve: u8,
    pub teamwork: u8,
    pub aggression: u8,
    pub utility: u8,
    /// the gun the bot reaches for first
    pub gun: &'static str,
    pub age: u8,
    /// home, as gm_people's region values (us uk se ...)
    pub region: &'static str,
    /// gm_people archetype ("-": rolled from the name)
    pub arch: &'static str,
    /// gm_people traits fixed for this person (trait=value, space separated; not temper,
    /// which comes from nerve)
    pub traits: &'static str,
    /// -5..5: how they feel about you at the start
    pub feel: i8,
    pub pitch: u8,
}

pub struct ClanSeed {
    pub id: &'static str,
    pub name: &'static str,
    pub tag: &'static str,
    pub region: &'static str,
    pub players: &'static [Seed],
}

const fn p(id: &'static str, name: &'static str, pos: &'static str, s: [u8; 6], gun: &'static str, age: u8, region: &'static str, arch: &'static str, traits: &'static str, feel: i8, pitch: u8) -> Seed {
    Seed { id, name, pos, aim: s[0], reflexes: s[1], nerve: s[2], teamwork: s[3], aggression: s[4], utility: s[5], gun, age, region, arch, traits, feel, pitch }
}

/// Ascension: you and five (one on the bench).
pub const HOME: ClanSeed = ClanSeed {
    id: "bh",
    name: "Ascension",
    tag: "aSc",
    region: "us",
    players: &[
        p("leek", "Vex", "entry", [78, 74, 52, 52, 82, 50], "ak47", 19, "us", "-", "talk=chatty humor=goofy age=teen hobby=music", 2, 105),
        p("nap", "Sable", "awp", [84, 80, 56, 58, 45, 48], "awp", 22, "uk", "-", "talk=quiet humor=dry age=adult hobby=sleep hobby=work", 1, 95),
        p("celery", "Mara", "support", [62, 60, 74, 88, 35, 80], "m4a1", 31, "us", "helpful_vet", "warmth=warm age=adult hobby=work", 3, 90),
        p("squishy", "Jace", "lurk", [68, 70, 66, 60, 50, 55], "ak47", 18, "us", "-", "style=lurker warmth=cold talk=quiet age=teen", 2, 110),
        p("ethan", "Ethan007", "support", [64, 58, 70, 74, 40, 72], "mp5", 43, "us", "-", "age=old humor=dry talk=normal hobby=work", 0, 85),
    ],
};

/// Rampage Gaming: the league's unbeaten side, the rival on match night. About even with your five on
/// paper (a first match night should be winnable): real nights at 5v5 went 4-16 and 1-16 when they
/// were 3-4 skill points better, so a small gap on paper is a big one in the game.
pub const RIVAL: ClanSeed = ClanSeed {
    id: "ns",
    name: "Rampage Gaming",
    tag: "rmp",
    region: "us",
    players: &[
        p("lawnchair", "Riot", "awp", [78, 76, 70, 64, 48, 52], "awp", 20, "us", "clutch_player", "ego=showoff", -1, 100),
        p("clamp", "Brock", "entry", [70, 72, 54, 60, 80, 50], "ak47", 21, "us", "-", "humor=troll hobby=wrestling", 0, 95),
        p("kevin", "Kevin", "support", [66, 64, 68, 78, 42, 76], "m4a1", 26, "us", "-", "warmth=neutral talk=quiet", 0, 100),
        p("radiator", "Talon", "anchor", [66, 64, 74, 72, 34, 64], "m4a1", 24, "us", "patient_holder", "", 0, 90),
        p("soggy", "Jinx", "lurk", [62, 66, 60, 58, 56, 54], "ak47", 17, "us", "-", "age=teen humor=goofy hobby=skatepark", 0, 110),
    ],
};

/// Hiisi: a friendly Finnish clan from the ClanHub EuroLeague for the first scrim.
pub const SPARRING: ClanSeed = ClanSeed {
    id: "sr",
    name: "Hiisi",
    tag: "hii",
    region: "fi",
    players: &[
        p("kiuas", "kiuas", "entry", [70, 72, 62, 64, 74, 52], "ak47", 23, "fi", "-", "talk=quiet humor=dry hobby=hockey", 0, 95),
        p("loyly", "loyly", "awp", [74, 70, 66, 60, 40, 50], "awp", 25, "fi", "-", "talk=silent", 0, 90),
        p("sisu", "sisu", "anchor", [66, 62, 80, 70, 30, 60], "m4a1", 29, "fi", "-", "", 0, 85),
        p("vihta", "vihta", "support", [62, 60, 66, 78, 40, 74], "m4a1", 22, "fi", "-", "warmth=warm", 0, 100),
        p("tonttu", "tonttu", "lurk", [64, 68, 60, 58, 56, 50], "galil", 19, "fi", "-", "humor=goofy age=teen hobby=snowboarding", 0, 110),
    ],
};

/// The CXL, North America's league (CAREER-PLAN.md 2.5: made-up names, the mockup's strengths):
/// you, Rampage Gaming and six more. Each clan's players sit around its strength.
pub const LEAGUE_NAME: &str = "CXL – Cyberstrike Amateur League";

/// Career extra "worldNames": 2 in a career made with 2.0's names (this file, regions.rs, cups.rs).
/// A save without it was made before them and keeps the names it had (oldworld.rs).
pub const NAMES_KEY: &str = "worldNames";
pub const NAMES: u64 = 2;

/// Whether this career uses 2.0's names (a save from before keeps its own: oldworld.rs)
pub fn new_names(c: &super::save::Career) -> bool {
    c.extra.get(NAMES_KEY).and_then(|v| v.as_u64()).is_some_and(|n| n >= NAMES)
}

/// The LAN at the end of the season: the World Cyber Gathering (an old save: the World Cyber Gathering)
pub fn lan_name(c: &super::save::Career) -> &'static str {
    if new_names(c) {
        LAN
    } else {
        super::oldworld::LAN
    }
}
pub const LAN: &str = "World Cyber Gathering";

pub const DIAL_UP: ClanSeed = ClanSeed {
    id: "duh",
    name: "Velocity Gaming",
    tag: "vG",
    region: "us",
    players: &[
        p("modem", "Zane", "entry", [58, 60, 52, 54, 74, 48], "ak47", 16, "us", "-", "age=teen humor=goofy hobby=runescape", 0, 110),
        p("handshake", "Hawk", "awp", [60, 56, 58, 50, 40, 44], "awp", 19, "us", "-", "talk=quiet", 0, 100),
        p("busysignal", "Benji", "support", [52, 54, 60, 62, 38, 60], "m4a1", 24, "us", "-", "warmth=warm", 0, 95),
        p("aol", "Milo", "lurk", [54, 58, 50, 48, 52, 46], "ak47", 15, "us", "-", "age=kid hobby=pokemon", 0, 115),
        p("baud", "Ozzy", "anchor", [56, 52, 62, 58, 32, 52], "m4a1", 31, "us", "-", "age=adult hobby=linux", 0, 90),
    ],
};

pub const NO_SCOPE: ClanSeed = ClanSeed {
    id: "nsn",
    name: "Absolute Zero",
    tag: "a0",
    region: "us",
    players: &[
        p("quickscope", "Kelvin", "awp", [68, 70, 58, 54, 56, 46], "awp", 18, "us", "awp_whore", "", 0, 100),
        p("hardscope", "Blitz", "entry", [64, 66, 56, 56, 76, 48], "ak47", 20, "us", "-", "ego=showoff", 0, 105),
        p("crosshair", "Arlo", "support", [58, 60, 62, 66, 40, 64], "m4a1", 22, "us", "-", "", 0, 95),
        p("flick", "Nix", "lurk", [62, 66, 54, 56, 54, 50], "ak47", 17, "us", "-", "age=teen", 0, 110),
        p("tapdance", "Dune", "anchor", [60, 58, 64, 62, 34, 56], "m4a1", 26, "us", "-", "humor=dry", 0, 90),
    ],
};

pub const WARRIORS_56K: ClanSeed = ClanSeed {
    id: "56k",
    name: "Lethal Injection",
    tag: "LI",
    region: "us",
    players: &[
        p("packetloss", "Dex", "entry", [54, 56, 48, 50, 72, 44], "ak47", 17, "us", "-", "humor=troll", 0, 110),
        p("chokepoint", "Graves", "anchor", [52, 50, 58, 56, 30, 50], "m4a1", 29, "us", "-", "", 0, 90),
        p("lagswitch", "Shiv", "lurk", [50, 54, 46, 46, 56, 42], "galil", 16, "us", "blames_lag", "", 0, 115),
        p("dialtone", "Hank", "support", [48, 50, 56, 60, 36, 58], "mp5", 35, "us", "-", "age=adult hobby=nfl", 0, 85),
        p("sixtyping", "Kestrel", "awp", [56, 52, 52, 48, 42, 40], "awp", 21, "us", "-", "", 0, 100),
    ],
};

pub const LAST_BULLET: ClanSeed = ClanSeed {
    id: "lb",
    name: "Syndicate",
    tag: "SyN",
    region: "us",
    players: &[
        p("magdump", "Dutch", "entry", [70, 72, 60, 62, 78, 50], "ak47", 21, "us", "-", "", 0, 105),
        p("chamber", "Vaughn", "awp", [74, 70, 66, 60, 44, 48], "awp", 23, "us", "quiet_good_player", "", 0, 95),
        p("reload", "Lex", "support", [64, 62, 68, 74, 40, 72], "m4a1", 27, "us", "-", "warmth=warm", 0, 90),
        p("tracer", "Wraith", "lurk", [68, 70, 62, 60, 54, 52], "ak47", 19, "us", "-", "talk=silent", 0, 110),
        p("casing", "Marlow", "anchor", [66, 64, 72, 68, 32, 60], "m4a1", 30, "us", "patient_holder", "", 0, 85),
    ],
};

pub const CTRL_ALT: ClanSeed = ClanSeed {
    id: "cad",
    name: "Kinetic",
    tag: "kNt",
    region: "us",
    players: &[
        p("escape", "Kai", "entry", [66, 68, 56, 58, 76, 48], "ak47", 20, "us", "-", "", 0, 105),
        p("bluescreen", "Ash", "awp", [68, 64, 60, 56, 42, 46], "awp", 24, "us", "-", "humor=dry hobby=overclocking", 0, 95),
        p("alttab", "Silas", "lurk", [62, 66, 56, 56, 52, 50], "ak47", 18, "us", "afk_er", "", 0, 110),
        p("sysrq", "Quinn", "support", [58, 58, 64, 70, 38, 68], "m4a1", 33, "us", "stats_nerd", "", 0, 90),
        p("taskmgr", "Bram", "anchor", [62, 60, 66, 64, 30, 56], "m4a1", 28, "us", "-", "", 0, 85),
    ],
};

pub const PIXEL_REAPERS: ClanSeed = ClanSeed {
    id: "pr",
    name: "Outlaws",
    tag: "OL",
    region: "us",
    players: &[
        p("deadpixel", "Reno", "entry", [70, 70, 54, 60, 78, 48], "ak47", 19, "us", "-", "", 0, 105),
        p("scythe", "scythe", "awp", [72, 68, 62, 58, 44, 46], "awp", 22, "us", "backline_awper", "", 0, 95),
        p("moire", "Rowan", "support", [62, 62, 66, 70, 38, 70], "m4a1", 25, "us", "-", "", 0, 90),
        p("aliasing", "Shade", "lurk", [66, 68, 58, 58, 56, 50], "galil", 17, "us", "-", "age=teen", 0, 110),
        p("vsync", "Boone", "anchor", [64, 62, 70, 66, 32, 58], "m4a1", 29, "us", "-", "", 0, 85),
    ],
};

/// The league's clans besides yours (the order the calendar seeds from; Rampage Gaming last, so it's
/// week 1's opponent)
pub const LEAGUE: &[&ClanSeed] = &[&WARRIORS_56K, &DIAL_UP, &NO_SCOPE, &CTRL_ALT, &PIXEL_REAPERS, &LAST_BULLET, &RIVAL];

/// The maps of the season's weeks (the era's pool, each with its own bot nav in both games)
pub const MAP_POOL: &[&str] = &["de_dust2", "de_inferno", "de_aztec", "de_cbble", "de_dust2", "de_inferno", "de_dust", "de_aztec"];

/// Your own starting position and the slot you take in the five.
pub const YOU_POS: &str = "anchor";
/// The people with written bios and lines keep the gender they were written with (people.rs)
pub const WRITTEN: &[(&str, &str)] = &[
    ("leek", "m"), ("nap", "m"), ("celery", "f"), ("squishy", "m"), ("ethan", "m"),
    ("lawnchair", "m"), ("clamp", "m"), ("kevin", "m"), ("radiator", "m"), ("soggy", "m"),
    ("kiuas", "m"), ("loyly", "m"), ("sisu", "m"), ("vihta", "m"), ("tonttu", "m"),
];
/// Who sits out when you play: the bench player (Ethan007 at the start).
pub const BENCH: &str = "ethan";

/// The two nights of the first slice.
pub struct NightSeed {
    pub id: &'static str,
    pub kind: &'static str,
    pub vs: &'static str,
    pub map: &'static str,
    pub maxrounds: u32,
    pub playall: bool,
    pub knife: bool,
    pub overtime: bool,
}

pub const NIGHTS: &[NightSeed] = &[
    NightSeed { id: "scrim1", kind: "scrim", vs: "sr", map: "de_dust2", maxrounds: 12, playall: true, knife: false, overtime: false },
];

/// The crests of 2.0's clans, as the Clan tab's editor makes them (art.tsx Logo: shape, pattern,
/// symbol; field, pattern and symbol colors; crestArt.ts has the pieces). The World Cyber
/// Gathering's parody clans echo the colors of the teams they nod to, with a twist on their motif
/// made from the editor's own pieces (never a real logo's artwork); the clans you can take over get
/// plain, serious ones; none draws letters (the tag is beside the crest wherever it shows). A clan
/// not listed gets one picked from its name.
pub const LOGOS: &[(&str, [u8; 3], [&str; 3])] = &[
    // (symbols: 0 lamp, 1 bolt, 2 crosshair, 3 skull, 5 monitor, 6 spade, 7 crown, 8 bomb, 10 headset,
    // 11 star, 13 moon, 14 fox, 15 knife, 18 duck, 19 rat, 20 pirate, 21 wolf, 22 cube, 23 hexstar,
    // 24 globe, 25 trophy, 26 rewind, 27 antibody, 28 snowflake, 29 swirl, 30 cloud, 31 sun, 32 wave,
    // 33 flame, 34 snake, 35 spider, 36 kiwi, 37 hammer, 38 peak, 39 chevrons, 40 gear, 41 eagle, 42 four;
    // no symbol on more than three clans, never two in one league table)
    // the World Cyber Gathering
    ("simpLicity", [0, 2, 2], ["#1d1f19", "#c2452d", "#e9e6d8"]),
    ("Team 4D", [1, 1, 22], ["#1a2740", "#24395c", "#e9e6d8"]),
    ("Evil Masterminds", [7, 0, 0], ["#24395c", "#1a2740", "#e9e6d8"]),
    ("United 6", [0, 5, 11], ["#24395c", "#c2452d", "#e9e6d8"]),
    ("Pirates in Pyjamas", [0, 0, 20], ["#e3b02b", "#b5891c", "#1d1f19"]),
    ("SX Esports", [5, 0, 15], ["#1d1f19", "#2d3126", "#4b93b8"]),
    ("ratsports", [1, 0, 19], ["#c2452d", "#8f3020", "#e9e6d8"]),
    ("Frantic", [3, 2, 1], ["#e0912e", "#1d1f19", "#e9e6d8"]),
    ("Vortex.pro", [1, 6, 29], ["#1d1f19", "#e0912e", "#e9e6d8"]),
    ("Hexagram", [1, 0, 23], ["#1d1f19", "#2d3126", "#c2452d"]),
    ("freeZe", [5, 0, 28], ["#1a2740", "#24395c", "#4b93b8"]),
    ("h3k", [5, 0, 10], ["#4b93b8", "#357292", "#1d1f19"]),
    ("Feito no Rio", [0, 0, 11], ["#2f6b4f", "#22513b", "#e3b02b"]),
    ("g4x", [3, 0, 1], ["#1d1f19", "#2d3126", "#e3b02b"]),
    ("Curious Aim", [0, 7, 31], ["#4b93b8", "#e9e6d8", "#b5891c"]),
    ("WeMade WOLF", [0, 0, 21], ["#e0912e", "#b5701f", "#1d1f19"]),
    ("Prototype_kr", [5, 0, 5], ["#24395c", "#1a2740", "#e9e6d8"]),
    ("wNw", [1, 0, 6], ["#1d1f19", "#2d3126", "#e9e6d8"]),
    ("Packer Gaming", [3, 0, 22], ["#c2452d", "#8f3020", "#e3b02b"]),
    ("Desperado Gaming", [7, 0, 6], ["#1d1f19", "#2d3126", "#e3b02b"]),
    ("Dark Corridor", [0, 0, 13], ["#1a2740", "#1d1f19", "#c2452d"]),
    ("Sequel Gaming", [1, 0, 10], ["#e9e6d8", "#c9c5b0", "#24395c"]),
    ("junction zer0", [6, 2, 40], ["#1d1f19", "#c2452d", "#e9e6d8"]),
    // North America (the CXL)
    ("Ascension", [0, 3, 38], ["#6b4a86", "#4d3463", "#d9cf8d"]),
    ("Rampage Gaming", [6, 2, 3], ["#1d1f19", "#c2452d", "#e9e6d8"]),
    ("Lethal Injection", [1, 0, 2], ["#1d1f19", "#333828", "#8fae4f"]),
    ("Velocity Gaming", [3, 2, 39], ["#24395c", "#4b93b8", "#e9e6d8"]),
    ("Absolute Zero", [1, 0, 28], ["#4b93b8", "#357292", "#e9e6d8"]),
    ("Kinetic", [5, 0, 40], ["#e0912e", "#b5701f", "#1d1f19"]),
    ("Outlaws", [0, 0, 6], ["#7c2a2a", "#541d1d", "#e9e6d8"]),
    ("Syndicate", [7, 0, 23], ["#1d1f19", "#2d3126", "#d9cf8d"]),
    // the first scrim's clan
    ("Hiisi", [7, 0, 38], ["#2f6b4f", "#22513b", "#e9e6d8"]),
    // Western Europe (the ClanHub EuroLeague)
    ("Team Insanity", [0, 2, 29], ["#6b4a86", "#1d1f19", "#e9e6d8"]),
    ("aXiom", [0, 0, 10], ["#24395c", "#1a2740", "#e9e6d8"]),
    ("Les Furieux", [0, 1, 33], ["#24395c", "#c2452d", "#e9e6d8"]),
    ("Squadra Rossa", [7, 0, 39], ["#c2452d", "#8f3020", "#e9e6d8"]),
    ("dynamiX", [0, 7, 8], ["#1d1f19", "#c2452d", "#e3b02b"]),
    ("Nordic Wolves", [0, 0, 21], ["#24395c", "#1a2740", "#e9e6d8"]),
    ("eXcellence", [6, 3, 7], ["#1d1f19", "#b5891c", "#e3b02b"]),
    // Eastern Europe (the Eastern Cyber League)
    ("Arsenal", [0, 0, 37], ["#7c2a2a", "#541d1d", "#e9e6d8"]),
    ("Delirium", [1, 0, 29], ["#6b4a86", "#4d3463", "#d9cf8d"]),
    ("Legion", [6, 0, 41], ["#7c2a2a", "#541d1d", "#d9cf8d"]),
    ("Zenith", [3, 0, 38], ["#4b93b8", "#357292", "#e9e6d8"]),
    ("Dynamo", [1, 0, 40], ["#24395c", "#1a2740", "#e9e6d8"]),
    ("Kometa", [1, 6, 24], ["#1a2740", "#24395c", "#e3b02b"]),
    ("Red Star", [0, 0, 11], ["#c2452d", "#8f3020", "#e9e6d8"]),
    // South America (the Liga Latina de Clanes)
    ("Tormenta", [6, 0, 30], ["#1a2740", "#24395c", "#e3b02b"]),
    ("Os Brabos", [0, 0, 37], ["#2f6b4f", "#22513b", "#e3b02b"]),
    ("Guerreiros", [7, 0, 15], ["#7c2a2a", "#541d1d", "#e9e6d8"]),
    ("Los Lobos", [0, 0, 21], ["#24395c", "#1a2740", "#e9e6d8"]),
    ("Relâmpago", [3, 0, 1], ["#2f6b4f", "#22513b", "#e3b02b"]),
    ("Caçadores", [1, 2, 2], ["#1d1f19", "#2f6b4f", "#e9e6d8"]),
    ("Bala Perdida", [6, 0, 3], ["#c2452d", "#8f3020", "#1d1f19"]),
    // Asia (the PC Bang Pro League)
    ("Phantom", [7, 0, 3], ["#6b4a86", "#4d3463", "#e9e6d8"]),
    ("Storm", [1, 0, 30], ["#4b93b8", "#357292", "#1d1f19"]),
    ("Red Dragon", [0, 6, 33], ["#c2452d", "#7c2a2a", "#e3b02b"]),
    ("Ronin", [2, 0, 15], ["#1d1f19", "#2d3126", "#e9e6d8"]),
    ("Eclipse", [1, 0, 13], ["#1a2740", "#24395c", "#e3b02b"]),
    ("Thunder", [3, 0, 37], ["#e3b02b", "#b5891c", "#1d1f19"]),
    ("Black Tiger", [0, 5, 14], ["#1d1f19", "#e0912e", "#e9e6d8"]),
    // Africa and the Middle East (the NetWeb Gaming League)
    ("Sahara Storm", [0, 3, 31], ["#d9cf8d", "#e0912e", "#7c2a2a"]),
    ("Saqr", [1, 0, 41], ["#2f6b4f", "#22513b", "#e9e6d8"]),
    ("Lions of Cairo", [0, 0, 14], ["#e3b02b", "#b5891c", "#7c2a2a"]),
    ("Anatolia", [0, 0, 13], ["#c2452d", "#8f3020", "#e9e6d8"]),
    ("Desert Eagles", [7, 2, 34], ["#d9cf8d", "#e0912e", "#1d1f19"]),
    ("Springbok Gaming", [0, 3, 39], ["#2f6b4f", "#b5891c", "#e3b02b"]),
    ("Jozi Kings", [6, 2, 7], ["#1d1f19", "#2f6b4f", "#e3b02b"]),
    // Oceania (the CyberFragger League)
    ("Outback", [3, 0, 31], ["#e0912e", "#b5701f", "#1d1f19"]),
    ("Southern Lights", [0, 6, 24], ["#1a2740", "#2f6b4f", "#e9e6d8"]),
    ("Riptide", [0, 3, 32], ["#4b93b8", "#24395c", "#e9e6d8"]),
    ("Kiwi Strike", [7, 0, 36], ["#1d1f19", "#2d3126", "#e9e6d8"]),
    ("Bushfire", [6, 3, 33], ["#e0912e", "#c2452d", "#1d1f19"]),
    ("Redback", [0, 0, 35], ["#1d1f19", "#2d3126", "#c2452d"]),
    ("Taipan", [0, 0, 34], ["#7c2a2a", "#541d1d", "#d9cf8d"]),
];

/// A 2.0 clan's crest by its name (art.tsx Logo), when it has one written
pub fn logo_for(name: &str) -> Option<serde_json::Value> {
    LOGOS.iter().find(|(n, _, _)| *n == name).map(|(_, [sh, pat, sym], [c1, c2, c3])| serde_json::json!({"sh": sh, "pat": pat, "sym": sym, "c1": c1, "c2": c2, "c3": c3}))
}

/// One of a World Cyber Gathering clan's five: a parody handle of a player of the 2003-07 lineup
/// the clan nods to (handles only: no real names, no likenesses) and whether they called the
/// team's game
pub struct Pro {
    pub handle: &'static str,
    pub igl: bool,
}

const fn pro(handle: &'static str) -> Pro {
    Pro { handle, igl: false }
}

const fn igl(handle: &'static str) -> Pro {
    Pro { handle, igl: true }
}

/// The parody clans' fives by clan id (regions.rs top), in the made clan's order of positions:
/// entry, AWP, support, lurk, anchor (ladder.rs POS). The AWPer parody holds the AWP, the in-game
/// leader's parody calls (more teamwork and utility, regions.rs top_clans). The kept clans (Los
/// Tranquilos, Nile Delay, Braai Squad, Drop Bears, Kiwi Flick) have no era lineup: made handles.
pub const PROS: &[(&str, [Pro; 5])] = &[
    // simpLicity: compLexity, 2005-06
    ("wna1", [pro("tr1pod"), pro("fRaD"), pro("Stormy"), pro("sunburn"), igl("Wardrobe")]),
    // Team 4D: Team 3D, WCG 2005
    ("wna2", [pro("Lambo"), pro("KFlat"), pro("mythod"), igl("Dominoz"), pro("Volcanic")]),
    // Evil Masterminds: Evil Geniuses, 2005
    ("wna3", [pro("shaPuma"), pro("pinkpanther"), pro("LoRi"), pro("In_Embers"), igl("Stevensong")]),
    // United 6: United5, 2005
    ("wna4", [pro("CatMaN"), pro("hanez"), igl("PaTyoJoE"), pro("kmood"), pro("DeRose")]),
    // Pirates in Pyjamas: Ninjas in Pyjamas, 2006
    ("wf1", [pro("SpawnZ"), pro("wally"), igl("RobbiN"), pro("zeta"), pro("outs")]),
    // SX Esports: SK Gaming, 2003
    ("wf2", [pro("Potty"), pro("fisher"), pro("elemoNt"), pro("aww"), igl("HeatOff")]),
    // ratsports: mousesports, 2005
    ("wf4", [pro("goro"), pro("Wizzard"), pro("PopsT"), pro("neon"), igl("RoaminR")]),
    // Frantic: fnatic, 2006
    ("weu4", [pro("fl0rist"), pro("dns"), igl("cOrn"), pro("Arky"), pro("Tentpeg")]),
    // Vortex.pro: Virtus.pro, 2005
    ("wf6", [pro("TeX"), pro("F1SH"), igl("gruuve"), pro("Snoozy"), pro("Sully")]),
    // Hexagram: Pentagram's golden five, 2006-07
    ("wee2", [pro("TaS"), pro("LUp"), igl("Lourd"), pro("NERO"), pro("kubek")]),
    // freeZe: forZe, ESWC 2005
    ("wee3", [pro("XomBa"), pro("brrr"), igl("Flatbread"), pro("Zenitron"), pro("exe")]),
    // h3k: k23, WCG 2005
    ("wee4", [pro("yeAst"), pro("anv1l"), igl("AdreNalin"), pro("Nurtle"), pro("Polaar")]),
    // Feito no Rio: mibr, 2006
    ("wf3", [pro("fax"), pro("cugo"), igl("KOKO"), pro("brunin"), pro("nuk")]),
    // g4x: g3nerationX, 2006
    ("wsa2", [pro("Lancer"), pro("jimbo"), igl("gAuLeZ"), pro("alishe"), pro("mazon")]),
    // Curious Aim: FA ("Furious Aim"), Argentina's WCG 2005 five
    ("wsa4", [pro("Frog"), pro("PasteK"), igl("M0cktel"), pro("mesitas"), pro("chapeau")]),
    // WeMade WOLF: the Korean five of ESWC 2006
    ("wf5", [pro("BaBa"), pro("clapper"), igl("frenemy"), pro("loky"), pro("mel")]),
    // Prototype_kr: project_kr, 2006
    ("was2", [pro("Heeyo"), pro("duo"), igl("termy"), pro("bale"), pro("Muffy")]),
    // wNw: wNv, 2005-06
    ("was3", [pro("Jingle"), pro("sakulo"), igl("alecs"), pro("milk"), pro("tKo")]),
    // Packer Gaming: Hacker Gaming, CPL Winter 2006
    ("was4", [pro("BBQ"), pro("Qu3enZ"), pro("bassulki"), igl("Kozy"), pro("foreva")]),
    // Desperado Gaming: Bravado Gaming
    ("wme1", [pro("VamoosE"), pro("racoon"), igl("pence"), pro("incaN"), pro("Detrona")]),
    // Dark Corridor: Dark Passage, 2006
    ("wme2", [pro("chill"), pro("xylo"), igl("Rumel"), pro("vanza"), pro("hodj")]),
    // Sequel Gaming: Sequential, WCG 2007 (later Team Immunity)
    ("woc3", [pro("Messy"), pro("sunrizE"), pro("Apocalypso"), igl("puppyjoN"), pro("sOdA")]),
    // junction zer0: function zer0, ESWC 2006
    ("woc4", [pro("fizz"), pro("Currandus"), igl("dav1nci"), pro("Skeez"), pro("Doggity")]),
];

/// A parody clan's five (PROS), by clan id
pub fn pros(id: &str) -> Option<&'static [Pro; 5]> {
    PROS.iter().find(|(k, _)| *k == id).map(|(_, five)| five)
}
