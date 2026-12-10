//! The era playbooks (tools/tactics/era/<map>.lsp, made from the CS 1.6 team-tactics research and the 2008 league
//! demos): every game gets them beside the maps as maps/<map>.era.lsp (setup core-configs). The brain plays one only
//! where bot_ls_plans_fallback is "era" (gm_humanbots sets it for the top bot styles, Locked In and Gods) and the map has
//! no maps/<map>.lsp of the person's own: their Tactics always win. Career builds its own files from the same books.

/// (map, the book)
pub const BOOKS: &[(&str, &str)] = &[
    ("de_aztec", include_str!("era/de_aztec.lsp")),
    ("de_cbble", include_str!("era/de_cbble.lsp")),
    ("de_clan1_mill", include_str!("era/de_clan1_mill.lsp")),
    ("de_contra", include_str!("era/de_contra.lsp")),
    ("de_cpl_fire", include_str!("era/de_cpl_fire.lsp")),
    ("de_cpl_mill", include_str!("era/de_cpl_mill.lsp")),
    ("de_cpl_strike", include_str!("era/de_cpl_strike.lsp")),
    ("de_dust", include_str!("era/de_dust.lsp")),
    ("de_dust2", include_str!("era/de_dust2.lsp")),
    ("de_forge", include_str!("era/de_forge.lsp")),
    ("de_inferno", include_str!("era/de_inferno.lsp")),
    ("de_mirage", include_str!("era/de_mirage.lsp")),
    ("de_nuke", include_str!("era/de_nuke.lsp")),
    ("de_piranesi", include_str!("era/de_piranesi.lsp")),
    ("de_prodigy", include_str!("era/de_prodigy.lsp")),
    ("de_russka", include_str!("era/de_russka.lsp")),
    ("de_train", include_str!("era/de_train.lsp")),
    ("de_tuscan", include_str!("era/de_tuscan.lsp")),
];

/// The file name beside the map
pub fn file_name(map: &str) -> String {
    format!("maps/{map}.era.lsp")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_era_book_is_a_good_tactics_file() {
        assert!(BOOKS.len() >= 18);
        for (map, text) in BOOKS {
            let (t, _) = crate::tools::tactics::format::parse(text).unwrap_or_else(|e| panic!("{map}: {e}"));
            assert!(crate::tools::tactics::format::problem(&t).is_none(), "{map}: {:?}", crate::tools::tactics::format::problem(&t));
            assert!(t.books.iter().any(|b| b.side == "t") && t.books.iter().any(|b| b.side == "ct"), "{map}");
            assert!(text.is_ascii());
        }
        assert_eq!(file_name("de_dust2"), "maps/de_dust2.era.lsp");
    }
}
