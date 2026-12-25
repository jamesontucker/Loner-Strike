//! The mode plan books (tools/tactics/modebooks/<map>.lsp): plans for the modes that play their own way, each one
//! A/B tested on the PC against no plan (docs/notes/Tactics.md has the numbers):
//! - hns_floppytown: hiders "Spread roofs" (hiders +9 to +17 points) and seekers "Two up top" (55% against 42%);
//! - hns_2k12: seekers "South sweep" (stops where the hiders hold since gm_botnav's hold fix - the lower floor, the
//!   hiders' spawn floors, the south upper corridor - and climb=40: hidenseek.sma lets 40% of its seekers go up ladders
//!   instead of the 25% everyone draws; 41% against 11% with the old book);
//! - jail_rehab: prisoners "Armory break" (prisoners won 32% against 11%);
//! - br_valley: squads "Spread drops" (squads land on the map's drops and follow their routes; neutral). Its 8 drops
//!   are more groups than the Tactics editor makes: gm_battleroyale reads squads plans itself (16 groups at most).
//! - br_port: squads "Spread drops" (the harbor map's own drops, maps-src/br_port/br_port.mode.lsp; the same squads
//!   plan shape as br_valley's).
//!
//! Setup (core-configs) writes each one beside the maps as maps/<map>.mode.lsp, in the core's hash, so it comes with
//! updates like the era playbooks. The brain plays it where bot_ls_plans_fallback is "mode" (gm_tactics sets that on a
//! map that has one) and the map has no maps/<map>.lsp of the person's own: their Tactics always win. Each plan's
//! modes= keeps it to its mode.

/// (map, the book)
pub const BOOKS: &[(&str, &str)] = &[
    ("br_port", include_str!("modebooks/br_port.lsp")),
    ("br_valley", include_str!("modebooks/br_valley.lsp")),
    ("hns_2k12", include_str!("modebooks/hns_2k12.lsp")),
    ("hns_floppytown", include_str!("modebooks/hns_floppytown.lsp")),
    ("jail_rehab", include_str!("modebooks/jail_rehab.lsp")),
];

/// bot_ls_plans_fallback's value that plays them (gm_tactics.sma MODE_BOOK)
pub const SUFFIX: &str = "mode";

/// The file name beside the map
pub fn file_name(map: &str) -> String {
    format!("maps/{map}.{SUFFIX}.lsp")
}

/// Whether a game file (relative to the game folder) is one of these books, by its name: setup releases one
/// a newer app no longer ships
pub fn is_book_file(rel: &str) -> bool {
    rel.strip_prefix("maps/").and_then(|r| r.strip_suffix(&format!(".{SUFFIX}.lsp"))).is_some_and(|m| !m.is_empty() && !m.contains('/'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::tactics::format;

    #[test]
    fn every_mode_book_is_a_good_tactics_file_for_its_mode() {
        assert_eq!(BOOKS.len(), 6);
        for (map, text) in BOOKS {
            assert!(text.is_ascii(), "{map}");
            let (t, skipped) = format::parse(text).unwrap_or_else(|e| panic!("{map}: {e}"));
            assert!(skipped.is_empty(), "{map}: {skipped:?}");
            // (the groups as the brain takes them, 5 at most - "Spread roofs" has five; Battle Royale's squads plans
            // have a group a drop, which gm_battleroyale reads itself, 16 at most; the rest is checked as the Tactics
            // editor would, up to its own groups)
            let mut t = t;
            for p in t.plans.iter_mut() {
                assert!(p.groups.len() <= if map.starts_with("br_") { 16 } else { 5 }, "{map} {}", p.name);
                p.groups.truncate(format::MAX_GROUPS);
            }
            assert!(format::problem(&t).is_none(), "{map}: {:?}", format::problem(&t));
            assert!(!t.plans.is_empty(), "{map}");
            // (a plan without modes= would also play in classic rounds on the map)
            let mode = match &map[..map.find('_').unwrap()] {
                "hns" => "hns",
                "jail" => "jailbreak",
                "bb" => "basebuilder",
                "br" => "br_squads",
                m => panic!("{m}"),
            };
            for p in &t.plans {
                let modes = p.opts.get("modes").unwrap_or_else(|| panic!("{map} {}: no modes=", p.name));
                assert!(modes.split(',').any(|m| m == mode), "{map} {}: {modes}", p.name);
            }
        }
        let sides = |m: &str| format::parse(BOOKS.iter().find(|b| b.0 == m).unwrap().1).unwrap().0.plans.iter().map(|p| p.side.clone()).collect::<Vec<_>>();
        assert_eq!(sides("hns_floppytown"), ["hiders", "seekers"]);
        assert_eq!(sides("hns_2k12"), ["seekers"]);
        // (hns_2k12's seekers climb more than the draw: hidenseek.sma reads the plan line's climb= itself; floppytown's keep it)
        let climb = |m: &str| format::parse(BOOKS.iter().find(|b| b.0 == m).unwrap().1).unwrap().0.plans.iter().filter_map(|p| p.opts.get("climb").cloned()).collect::<Vec<_>>();
        assert_eq!(climb("hns_2k12"), ["40"]);
        assert!(climb("hns_floppytown").is_empty());
        assert_eq!(sides("jail_rehab"), ["prisoners"]);
        // (bb_aztec's "West base" went in 2.0.1: it put the bots' base in the same place every round, for no gain - 57%
        // against 49%, both in the band - and it was walled shut less often; gm_botbuild picks among its own bases)
        assert!(BOOKS.iter().all(|b| b.0 != "bb_aztec"));
        assert_eq!(sides("br_valley"), ["squads"]);
        assert_eq!(sides("br_port"), ["squads"]);
        assert_eq!(file_name("hns_2k12"), "maps/hns_2k12.mode.lsp");
        assert!(is_book_file("maps/hns_2k12.mode.lsp"));
        assert!(!is_book_file("maps/hns_2k12.lsp") && !is_book_file("maps/de_dust2.era.lsp") && !is_book_file("maps/.mode.lsp") && !is_book_file("addons/maps/x.mode.lsp"));
    }
}
