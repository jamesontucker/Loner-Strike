
/// The regions as they were named (the same ids, countries, strength and handles)
pub const REGIONS: &[Region] = &[
    Region {
        id: "na",
        league: "Dial Tone League",
        short: "Dial Tone",
        countries: &["us", "ca"],
        bias: 0,
        open: &[],
        top: &[("wna1", "Overtime Kings", "OTK", "us", "fakes"), ("wna2", "Pizza Roll Union", "PRU", "us", "rush"), ("wna3", "Maple Lag", "MPL", "ca", "slow"), ("wna4", "Late Fee", "LF", "us", "awp")],
        handles: &["r4ccoon", "b1sc0tti", "tr4ilmix", "k0dak", "hoser", "m4ple", "fl4nnel", "dr1vethru", "p0utine", "b1gg4lp", "s0da", "ch4mp", "fr3ew4y", "m0ose", "l4ker", "sn0wplow", "c0ldbrew", "r4nch", "t1pjar", "gr1ddle"],
    },
    Region {
        id: "sa",
        league: "Corner Cafe League",
        short: "Corner Cafe",
        countries: &["br", "ar", "cl"],
        bias: -1,
        open: &[("Cafe con Lag", "CCL", 55), ("Ping 300", "P3", 58), ("Eco Eterno", "EE", 60), ("Sem Grana", "SG", 64), ("Los del Fondo", "LDF", 67), ("Ultima Moneda", "UM", 70), ("Bala Perdida", "BP", 74)],
        top: &[("wf3", "Gato Preto", "GP", "br", "rush"), ("wsa2", "Fome Zero", "FZ", "br", "plain"), ("wsa3", "Los Tranquilos", "LT", "ar", "slow"), ("wsa4", "Cobre Fino", "CF", "cl", "awp")],
        handles: &["c4ipirinha", "feij4o", "tr0vao", "c4rnaval", "m4te", "t4ngo", "r1o", "p4mpa", "g4ucho", "bolinh4", "s4udade", "p1ca", "m4laco", "c0xinha", "p4stel", "g0leiro", "b4rranco", "ch1mi", "c4lor", "f4rofa"],
    },
    Region {
        id: "eu",
        league: "Night Bus League",
        short: "Night Bus",
        countries: &["uk", "de", "fr", "nl", "se", "fi", "dk", "es"],
        bias: 2,
        open: &[("Toast Rush", "TR", 54), ("Grey Weather", "GW", 58), ("Les Campeurs", "LC", 61), ("Pasta B", "PB", 64), ("Kein Ping", "KP", 66), ("Fika Break", "FB", 69), ("Last Bus Home", "LBH", 76)],
        top: &[("wf1", "Frostbyte Five", "fb5", "se", "awp"), ("wf2", "Kebab Shop Kings", "KSK", "de", "slow"), ("wf4", "Polar Night", "PN", "fi", "rush"), ("weu4", "Tea Break Tactics", "TBT", "uk", "fakes")],
        handles: &["cuppa", "kn4ckered", "bl1ghty", "cr0issant", "b4guette", "fr1kandel", "st4mppot", "h4gel", "hygg3", "t4pas", "s1esta", "k1ppers", "drizzl3", "qu3ue", "b1scuit", "m4ckerel", "fj0rd", "g4lette", "w4ffle", "br0llie"],
    },
    Region {
        id: "ee",
        league: "Stairwell League",
        short: "Stairwell",
        countries: &["pl", "ru", "ua"],
        bias: 2,
        open: &[("Pirated Copy", "PC", 55), ("Cold Radiator", "CR", 57), ("Zero Frags", "ZF", 60), ("Balcony Snipers", "BS", 63), ("Dacha Weekend", "DW", 66), ("Kefir Power", "KFP", 70), ("Seventh Floor", "7F", 77)],
        top: &[("wf6", "Kvass", "kvs", "ru", "plain"), ("wee2", "Block Nine", "B9", "pl", "rush"), ("wee3", "Tram Depot", "TD", "ua", "slow"), ("wee4", "Samovar", "SMV", "ru", "awp")],
        handles: &["p1erogi", "b0rsch", "z4pek", "k4sza", "bl0kada", "tr4mvai", "s4lo", "v4renyky", "sm3tana", "g0pnik", "p4nelka", "k0mpot", "b4bushka", "m4rshrutka", "k1osk", "b4nya", "sl4vsquat", "p0dyezd", "s0lyanka", "kv4rtira"],
    },
    Region {
        id: "as",
        league: "Seat 14 League",
        short: "Seat 14",
        countries: &["kr", "cn", "jp"],
        bias: 1,
        open: &[("Cup Noodle Five", "CN5", 56), ("Broken Headset", "BH4", 59), ("Smoke Break", "SB", 62), ("Night Package", "NP", 65), ("One More Hour", "OMH", 68), ("Lucky Keyboard", "LK", 71), ("Row Nine", "R9", 77)],
        top: &[("wf5", "Seoul Static", "SST", "kr", "fakes"), ("was2", "PC Bang Ghosts", "PBG", "kr", "slow"), ("was3", "Instant Noodle Union", "INU", "cn", "rush"), ("was4", "Last Train", "LTR", "jp", "awp")],
        handles: &["b4ngseat", "r4myeon", "s0ju", "k1mbap", "t0kki", "g4lbi", "n0ri", "b0ba", "d1msum", "w0nton", "m4hjong", "ud0n", "t4mago", "s4kura", "k4raoke", "b3nto", "sh1nkansen", "p4chinko", "t0fu", "m0chi"],
    },
    Region {
        id: "me",
        league: "Rooftop League",
        short: "Rooftop",
        countries: &["za", "tr", "eg"],
        bias: -2,
        open: &[("Two Bar Signal", "2BS", 53), ("Satellite Delay", "SD", 57), ("Mint Tea Rush", "MTR", 60), ("Load Shedding", "LS", 63), ("Rooftop Five", "R5", 66), ("Generator Gang", "GG", 70), ("Power Cut", "PWC", 74)],
        top: &[("wme1", "Cape Lag", "CL", "za", "rush"), ("wme2", "Bosphorus Five", "B5", "tr", "fakes"), ("wme3", "Nile Delay", "ND", "eg", "slow"), ("wme4", "Braai Squad", "BRS", "za", "plain")],
        handles: &["br4ai", "b1ltong", "r00ibos", "l0adshed", "j4cana", "b4klava", "k4hve", "s1mit", "l4hmacun", "k0shari", "f4lafel", "p4pyrus", "sh1sha", "h4bibi", "s4fari", "v3ld", "b0erie", "dj3mbe", "m1ntea", "c4iro"],
    },
    Region {
        id: "oc",
        league: "High Ping League",
        short: "High Ping",
        countries: &["au", "nz"],
        bias: -1,
        open: &[("Sunburnt", "SB", 54), ("Low Tide", "LT", 57), ("Meat Pie Eco", "MPE", 60), ("Servo Run", "SR", 62), ("Tinny Rush", "TNR", 65), ("300 Ping Club", "3PC", 69), ("Magpie Season", "MS", 73)],
        top: &[("woc1", "Drop Bears", "DB", "au", "rush"), ("woc2", "Kiwi Flick", "KF", "nz", "awp"), ("woc3", "Southern Cross", "SX", "au", "slow"), ("woc4", "Arvo Rush", "AR", "au", "fakes")],
        handles: &["th0ngs", "s4nga", "v3gemite", "t1nnie", "b4rbie", "d1nkum", "str4ya", "w4llaby", "k00kaburra", "s1lverfern", "j4ndal", "p4vlova", "l4mington", "g4lah", "r00", "s3rvo", "w0mbat", "t1mtam", "b0gan", "c4ssowary"],
    },
];

/// The weekend cups' names of before (cups.rs NAMES)
pub const CUPS: &[&str] = &["Sunday Frag Cup", "PingKing Weekend Cup", "Nightshift Open", "Headshot Hut Cup", "LowFPS Invitational", "Double Door Cup", "Caffeine Clash", "Respawn Weekend Open"];

/// The LAN at the end of the season, as an old save calls it
pub const LAN: &str = "World Finals";
//! The world's names before 2.0's parody world (the 2.0 naming set: world.rs, regions.rs). A save
//! made before it (no career extra "worldNames") keeps every name it had: its clans and players are
//! stored in it, and what the game still names later (another region's best clans when they're
//! first made, the division names of a season to come, the regional cups, the weekend cups, the
//! LAN's name) comes from here, so an old career never shows old and new names side by side.

use super::regions::Region;
