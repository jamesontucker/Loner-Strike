//! The pre-made world of Career's first slice: your clan (the mockup's cast), the rival you
//! meet on match night (Night Shift) and the clan you scrim first (Sauna Rush). Invented
//! people only (CAREER-PLAN.md 9.1). Text about them (bios, lines) lives in the panel's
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

/// Basement Heroes: you and five (one on the bench).
pub const HOME: ClanSeed = ClanSeed {
    id: "bh",
    name: "Basement Heroes",
    tag: "bH",
    region: "us",
    players: &[
        p("leek", "Leek", "entry", [78, 74, 52, 52, 82, 50], "ak47", 19, "us", "-", "talk=chatty humor=goofy age=teen hobby=music", 2, 105),
        p("nap", "Nap", "awp", [84, 80, 56, 58, 45, 48], "awp", 22, "uk", "-", "talk=quiet humor=dry age=adult hobby=sleep hobby=work", 1, 95),
        p("celery", "Celery", "support", [62, 60, 74, 88, 35, 80], "m4a1", 31, "us", "helpful_vet", "warmth=warm age=adult hobby=work", 3, 90),
        p("squishy", "Squishy", "lurk", [68, 70, 66, 60, 50, 55], "ak47", 18, "us", "-", "style=lurker warmth=cold talk=quiet age=teen", 2, 110),
        p("ethan", "Ethan007", "support", [64, 58, 70, 74, 40, 72], "mp5", 43, "us", "-", "age=old humor=dry talk=normal hobby=work", 0, 85),
    ],
};

/// Night Shift: the league's unbeaten side, the rival on match night. About even with your five on
/// paper (a first match night should be winnable): real nights at 5v5 went 4-16 and 1-16 when they
/// were 3-4 skill points better, so a small gap on paper is a big one in the game.
pub const RIVAL: ClanSeed = ClanSeed {
    id: "ns",
    name: "Night Shift",
    tag: "NS",
    region: "us",
    players: &[
        p("lawnchair", "lawnchair", "awp", [78, 76, 70, 64, 48, 52], "awp", 20, "us", "clutch_player", "ego=showoff", -1, 100),
        p("clamp", "clamp", "entry", [70, 72, 54, 60, 80, 50], "ak47", 21, "us", "-", "humor=troll hobby=wrestling", 0, 95),
        p("kevin", "Kevin", "support", [66, 64, 68, 78, 42, 76], "m4a1", 26, "us", "-", "warmth=neutral talk=quiet", 0, 100),
        p("radiator", "radiator", "anchor", [66, 64, 74, 72, 34, 64], "m4a1", 24, "us", "patient_holder", "", 0, 90),
        p("soggy", "soggy", "lurk", [62, 66, 60, 58, 56, 54], "ak47", 17, "us", "-", "age=teen humor=goofy hobby=skatepark", 0, 110),
    ],
};

/// Sauna Rush: a friendly clan from the Night Bus League for the first scrim.
pub const SPARRING: ClanSeed = ClanSeed {
    id: "sr",
    name: "Sauna Rush",
    tag: "SR",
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
    name: "Dial-Up Heroes",
    tag: "DUH",
    region: "us",
    players: &[
        p("modem", "m0d3m", "entry", [58, 60, 52, 54, 74, 48], "ak47", 16, "us", "-", "age=teen humor=goofy hobby=runescape", 0, 110),
        p("handshake", "hndshk", "awp", [60, 56, 58, 50, 40, 44], "awp", 19, "us", "-", "talk=quiet", 0, 100),
        p("busysignal", "busys1gnal", "support", [52, 54, 60, 62, 38, 60], "m4a1", 24, "us", "-", "warmth=warm", 0, 95),
        p("aol", "aOl_kw", "lurk", [54, 58, 50, 48, 52, 46], "ak47", 15, "us", "-", "age=kid hobby=pokemon", 0, 115),
        p("baud", "baudr8", "anchor", [56, 52, 62, 58, 32, 52], "m4a1", 31, "us", "-", "age=adult hobby=linux", 0, 90),
    ],
};

pub const NO_SCOPE: ClanSeed = ClanSeed {
    id: "nsn",
    name: "No Scope Needed",
    tag: "NSN",
    region: "us",
    players: &[
        p("quickscope", "qu1ckscope", "awp", [68, 70, 58, 54, 56, 46], "awp", 18, "us", "awp_whore", "", 0, 100),
        p("hardscope", "H4rdscope", "entry", [64, 66, 56, 56, 76, 48], "ak47", 20, "us", "-", "ego=showoff", 0, 105),
        p("crosshair", "xhair", "support", [58, 60, 62, 66, 40, 64], "m4a1", 22, "us", "-", "", 0, 95),
        p("flick", "fl1ck", "lurk", [62, 66, 54, 56, 54, 50], "ak47", 17, "us", "-", "age=teen", 0, 110),
        p("tapdance", "tapd4nce", "anchor", [60, 58, 64, 62, 34, 56], "m4a1", 26, "us", "-", "humor=dry", 0, 90),
    ],
};

pub const WARRIORS_56K: ClanSeed = ClanSeed {
    id: "56k",
    name: "56k Warriors",
    tag: "56k",
    region: "us",
    players: &[
        p("packetloss", "pktl0ss", "entry", [54, 56, 48, 50, 72, 44], "ak47", 17, "us", "-", "humor=troll", 0, 110),
        p("chokepoint", "ch0kept", "anchor", [52, 50, 58, 56, 30, 50], "m4a1", 29, "us", "-", "", 0, 90),
        p("lagswitch", "L4gSw1tch", "lurk", [50, 54, 46, 46, 56, 42], "galil", 16, "us", "blames_lag", "", 0, 115),
        p("dialtone", "d1altone", "support", [48, 50, 56, 60, 36, 58], "mp5", 35, "us", "-", "age=adult hobby=nfl", 0, 85),
        p("sixtyping", "60p1ng", "awp", [56, 52, 52, 48, 42, 40], "awp", 21, "us", "-", "", 0, 100),
    ],
};

pub const LAST_BULLET: ClanSeed = ClanSeed {
    id: "lb",
    name: "Last Bullet",
    tag: "LB",
    region: "us",
    players: &[
        p("magdump", "m4gdump", "entry", [70, 72, 60, 62, 78, 50], "ak47", 21, "us", "-", "", 0, 105),
        p("chamber", "Ch4mber", "awp", [74, 70, 66, 60, 44, 48], "awp", 23, "us", "quiet_good_player", "", 0, 95),
        p("reload", "r3load", "support", [64, 62, 68, 74, 40, 72], "m4a1", 27, "us", "-", "warmth=warm", 0, 90),
        p("tracer", "tr4cer", "lurk", [68, 70, 62, 60, 54, 52], "ak47", 19, "us", "-", "talk=silent", 0, 110),
        p("casing", "c4sing", "anchor", [66, 64, 72, 68, 32, 60], "m4a1", 30, "us", "patient_holder", "", 0, 85),
    ],
};

pub const CTRL_ALT: ClanSeed = ClanSeed {
    id: "cad",
    name: "Ctrl Alt Defeat",
    tag: "CAD",
    region: "us",
    players: &[
        p("escape", "EscKey", "entry", [66, 68, 56, 58, 76, 48], "ak47", 20, "us", "-", "", 0, 105),
        p("bluescreen", "blu3screen", "awp", [68, 64, 60, 56, 42, 46], "awp", 24, "us", "-", "humor=dry hobby=overclocking", 0, 95),
        p("alttab", "alttab", "lurk", [62, 66, 56, 56, 52, 50], "ak47", 18, "us", "afk_er", "", 0, 110),
        p("sysrq", "SysRq", "support", [58, 58, 64, 70, 38, 68], "m4a1", 33, "us", "stats_nerd", "", 0, 90),
        p("taskmgr", "taskmgr", "anchor", [62, 60, 66, 64, 30, 56], "m4a1", 28, "us", "-", "", 0, 85),
    ],
};

pub const PIXEL_REAPERS: ClanSeed = ClanSeed {
    id: "pr",
    name: "Pixel Reapers",
    tag: "PR",
    region: "us",
    players: &[
        p("deadpixel", "d3adpixel", "entry", [70, 70, 54, 60, 78, 48], "ak47", 19, "us", "-", "", 0, 105),
        p("scythe", "scythe", "awp", [72, 68, 62, 58, 44, 46], "awp", 22, "us", "backline_awper", "", 0, 95),
        p("moire", "moire", "support", [62, 62, 66, 70, 38, 70], "m4a1", 25, "us", "-", "", 0, 90),
        p("aliasing", "aliasing", "lurk", [66, 68, 58, 58, 56, 50], "galil", 17, "us", "-", "age=teen", 0, 110),
        p("vsync", "vsync", "anchor", [64, 62, 70, 66, 32, 58], "m4a1", 29, "us", "-", "", 0, 85),
    ],
};

/// The league's clans besides yours (the order the calendar seeds from; Night Shift last, so it's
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
