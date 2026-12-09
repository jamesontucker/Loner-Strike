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

/// Night Shift: the league's unbeaten side, the rival on match night.
pub const RIVAL: ClanSeed = ClanSeed {
    id: "ns",
    name: "Night Shift",
    tag: "NS",
    region: "us",
    players: &[
        p("lawnchair", "lawnchair", "awp", [86, 82, 70, 64, 48, 52], "awp", 20, "us", "clutch_player", "ego=showoff", -1, 100),
        p("clamp", "clamp", "entry", [76, 78, 54, 60, 80, 50], "ak47", 21, "us", "-", "humor=troll", 0, 95),
        p("kevin", "Kevin", "support", [70, 66, 68, 78, 42, 76], "m4a1", 26, "us", "-", "warmth=neutral talk=quiet", 0, 100),
        p("radiator", "radiator", "anchor", [72, 68, 76, 72, 34, 64], "m4a1", 24, "us", "patient_holder", "", 0, 90),
        p("soggy", "soggy", "lurk", [68, 72, 62, 58, 56, 54], "ak47", 17, "us", "-", "age=teen humor=goofy", 0, 110),
    ],
};

/// Sauna Rush: a friendly clan from the Night Bus League for the first scrim.
pub const SPARRING: ClanSeed = ClanSeed {
    id: "sr",
    name: "Sauna Rush",
    tag: "SR",
    region: "fi",
    players: &[
        p("kiuas", "kiuas", "entry", [70, 72, 62, 64, 74, 52], "ak47", 23, "fi", "-", "talk=quiet humor=dry", 0, 95),
        p("loyly", "loyly", "awp", [74, 70, 66, 60, 40, 50], "awp", 25, "fi", "-", "talk=silent", 0, 90),
        p("sisu", "sisu", "anchor", [66, 62, 80, 70, 30, 60], "m4a1", 29, "fi", "-", "", 0, 85),
        p("vihta", "vihta", "support", [62, 60, 66, 78, 40, 74], "m4a1", 22, "fi", "-", "warmth=warm", 0, 100),
        p("tonttu", "tonttu", "lurk", [64, 68, 60, 58, 56, 50], "galil", 19, "fi", "-", "humor=goofy age=teen", 0, 110),
    ],
};

/// Your own starting position and the slot you take in the five.
pub const YOU_POS: &str = "anchor";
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
    NightSeed { id: "match1", kind: "match", vs: "ns", map: "de_dust2", maxrounds: 30, playall: false, knife: true, overtime: true },
];
