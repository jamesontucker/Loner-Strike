//! A mode's player-facing text in other languages (2.0): the graph keeps translations of the
//! texts its message nodes show (`translations`: AMX Mod X language code -> English text -> the
//! text in that language), and installing the mode writes them as an AMX Mod X dictionary,
//! `addons/amxmodx/data/lang/studio_<mode>.txt`, one `[<code>]` section per language with the
//! English as `[en]`. The plugin registers it and formats each translated text with `%L` for
//! the player who reads it (their game's `lang` setting, as Loner-Strike's own plugins do), so
//! a message to everyone goes to each player in their own language. A text nobody translated,
//! or a server without the file, shows the English as it always did.
//!
//! Only the texts a node itself holds (its settings, or an input's own text when nothing is
//! wired in) are translated: text built at run time (Format Text, a variable) stays as it is.

use super::graph::{Graph, Problem};
use crate::i18n::Msg;
use serde_json::Value;
use std::collections::BTreeMap;

/// The languages the game can show (gamemodes.sma LANG_VALUES without English), as AMX Mod X
/// codes. Arabic, Persian, Hebrew, Hindi, Thai, Georgian and Armenian aren't here: the GoldSrc
/// client can't draw them (ls_lang.inc ls_lang_no_game_text).
pub const LANGS: &[&str] = &[
    "ru", "ua", "pl", "de", "es", "bp", "tr", "lv", "cn", "ro", "bg", "sr", "hr", "cz", "sk", "hu", "lt", "fr", "it", "pt", "kz", "az", "uz", "vi", "id", "mn", "gr", "nl", "sv", "fi", "et", "be", "tl", "ms",
    "tw", "jp", "ko",
];

/// A language's English name, by its AMX Mod X code (for a README).
pub fn lang_name(code: &str) -> &str {
    match code {
        "ru" => "Russian", "ua" => "Ukrainian", "pl" => "Polish", "de" => "German", "es" => "Spanish", "bp" => "Portuguese (Brazil)", "tr" => "Turkish", "lv" => "Latvian",
        "cn" => "Simplified Chinese", "ro" => "Romanian", "bg" => "Bulgarian", "sr" => "Serbian", "hr" => "Croatian", "cz" => "Czech", "sk" => "Slovak", "hu" => "Hungarian",
        "lt" => "Lithuanian", "fr" => "French", "it" => "Italian", "pt" => "Portuguese (Portugal)", "kz" => "Kazakh", "az" => "Azerbaijani", "uz" => "Uzbek", "vi" => "Vietnamese",
        "id" => "Indonesian", "mn" => "Mongolian", "gr" => "Greek", "nl" => "Dutch", "sv" => "Swedish", "fi" => "Finnish", "et" => "Estonian", "be" => "Belarusian",
        "tl" => "Filipino", "ms" => "Malay", "tw" => "Traditional Chinese", "jp" => "Japanese", "ko" => "Korean",
        other => other,
    }
}

/// The node settings that are player-facing text, with the most characters each takes (as
/// nodes.json has them). Mirrored by the Studio page (translatable.ts; test below).
pub const TRANSLATABLE: &[(&str, &[(&str, usize)])] = &[
    ("msg.broadcast", &[("text", 100)]),
    ("msg.hud", &[("text", 100)]),
    ("msg.chat", &[("text", 120)]),
    ("msg.team_chat", &[("text", 100)]),
    ("msg.big_hud", &[("text", 100)]),
    ("msg.color_chat", &[("tag", 24), ("text", 120)]),
    ("msg.menu", &[("title", 40), ("o1", 40), ("o2", 40), ("o3", 40), ("o4", 40)]),
    ("msg.info_window", &[("title", 40), ("text", 900)]),
    ("timer.countdown", &[("text", 60)]),
    ("npc.say", &[("speaker", 31), ("text", 120)]),
    ("npc.choose", &[("speaker", 31), ("text", 120), ("o1", 40), ("o2", 40), ("o3", 40), ("o4", 40), ("o5", 40), ("o6", 40)]),
    ("game.start_vote", &[("question", 60), ("o1", 30), ("o2", 30), ("o3", 30), ("o4", 30), ("o5", 30), ("o6", 30), ("o7", 30), ("o8", 30)]),
    ("player.kick", &[("reason", 60)]),
];

/// R-062: the most bytes (UTF-8, as the plugin's buffers count them) each translatable setting
/// can show in the game: a buffer's size less its end, and less what's added on the same line.
/// A Russian or Chinese text takes 2-3 bytes a letter, so it fits fewer letters than English.
/// Mirrored by the Studio page (translatable.ts BYTES; test below).
///  - Broadcast and Big HUD Text: the director HUD's 128 (ls_announce, show_dhudmessage)
///  - HUD Text: lsgH and g_lsgHudTxt, 128
///  - Chat and Team Chat: a chat line is 192 with the [Server] tag and colors
///  - Color Chat: its tag's buffer (48) and the line's 192 shared with the tag
///  - Menu: the game shows a menu of 512 at most, title and options together
///  - Info Window: what the 1536 page leaves after its own HTML; its title 64
///  - Countdown: ls_hud's 480, less the seconds
///  - NPC Say and Choose: the line is "speaker: text" in 192; each reply 48 and all six in 256
///  - Start Vote: the menu's 512 for the question and eight answers with their numbers
///  - Kick: lsg_kick's 181
pub const BYTES: &[(&str, &[(&str, usize)])] = &[
    ("msg.broadcast", &[("text", 127)]),
    ("msg.hud", &[("text", 127)]),
    ("msg.chat", &[("text", 170)]),
    ("msg.team_chat", &[("text", 170)]),
    ("msg.big_hud", &[("text", 127)]),
    ("msg.color_chat", &[("tag", 47), ("text", 140)]),
    ("msg.menu", &[("title", 100), ("o1", 100), ("o2", 100), ("o3", 100), ("o4", 100)]),
    ("msg.info_window", &[("title", 63), ("text", 1023)]),
    ("timer.countdown", &[("text", 470)]),
    ("npc.say", &[("speaker", 31), ("text", 150)]),
    ("npc.choose", &[("speaker", 31), ("text", 150), ("o1", 41), ("o2", 41), ("o3", 41), ("o4", 41), ("o5", 41), ("o6", 41)]),
    ("game.start_vote", &[("question", 120), ("o1", 40), ("o2", 40), ("o3", 40), ("o4", 40), ("o5", 40), ("o6", 40), ("o7", 40), ("o8", 40)]),
    ("player.kick", &[("reason", 180)]),
];

/// The most bytes a translatable setting shows (None: not one).
pub fn bytes_of(kind: &str, param: &str) -> Option<usize> {
    BYTES.iter().find(|(k, _)| *k == kind).and_then(|(_, ps)| ps.iter().find(|(p, _)| *p == param)).map(|(_, m)| *m)
}

/// Bytes a dictionary text takes once it's shown (`%%` in the file is one `%` on screen).
fn shown_bytes(s: &str) -> usize {
    s.len() - s.matches("%%").count()
}

/// Most languages and texts a graph keeps, and the most characters a translation has.
pub const MAX_LANGS: usize = 40;
pub const MAX_TEXTS: usize = 600;
pub const MAX_CHARS: usize = 900;

/// The most characters a translatable setting takes (None: not one).
pub fn max_of(kind: &str, param: &str) -> Option<usize> {
    TRANSLATABLE.iter().find(|(k, _)| *k == kind).and_then(|(_, ps)| ps.iter().find(|(p, _)| *p == param)).map(|(_, m)| *m)
}

/// One translatable text in use: the English, and where (node id, setting).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct TextUse {
    pub text: String,
    pub node: String,
    pub param: String,
    pub max: usize,
    /// the most bytes it shows (BYTES)
    pub bytes: usize,
}

/// Every translatable text the graph's nodes show (each English text once per node and setting,
/// in graph order; empty ones and inputs with a wire left out).
pub fn texts_in(g: &Graph) -> Vec<TextUse> {
    let reg = super::graph::registry();
    let mut out: Vec<TextUse> = Vec::new();
    for n in &g.nodes {
        let Some((kind, params)) = TRANSLATABLE.iter().find(|(k, _)| *k == n.kind) else { continue };
        let def = reg.get(&n.kind);
        for (p, max) in params.iter() {
            // (an input with a wire into it shows what's wired, not its own text)
            if g.edges.iter().any(|e| e.to.node == n.id && e.to.pin == *p) {
                continue;
            }
            let raw = n.params.get(*p).and_then(Value::as_str).map(str::to_string).or_else(|| def.and_then(|d| d.param(p)).and_then(|d| d.default.as_str().map(str::to_string))).unwrap_or_default();
            if raw.trim().is_empty() {
                continue;
            }
            out.push(TextUse { text: raw, node: n.id.clone(), param: p.to_string(), max: *max, bytes: bytes_of(kind, p).unwrap_or(*max) });
        }
    }
    out
}

/// The dictionary key of an English text in a mode: `LSG_<MODE>_<8 hex of its SHA-256>`, so
/// the same text shares one line and keys never clash with another plugin's.
pub fn key(mode: &str, text: &str) -> String {
    use sha2::Digest;
    let h = sha2::Sha256::digest(text.as_bytes());
    let id: String = mode.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(24).collect::<String>().to_ascii_uppercase();
    format!("LSG_{id}_{:02X}{:02X}{:02X}{:02X}", h[0], h[1], h[2], h[3])
}

/// Whether some language has a translation of `text`.
pub fn translated(g: &Graph, text: &str) -> bool {
    g.translations.values().any(|m| m.get(text).is_some_and(|t| !t.trim().is_empty()))
}

/// A dictionary value: one line, no control characters, quotes, carets or backslashes (the text
/// reaches chat, menus and a kick's reason), `%` doubled (AMX Mod X formats a dictionary line),
/// at most `max` characters and `bytes` bytes as it's shown, cut at a whole character (R-062:
/// the plugin's buffers would cut a letter in half).
pub fn dict_text(s: &str, max: usize, bytes: usize) -> String {
    let mut o = String::new();
    let mut used = 0;
    for c in s.chars().filter(|c| !c.is_control() && !matches!(c, '"' | '^' | '\\')).take(max) {
        used += c.len_utf8();
        if used > bytes {
            break;
        }
        if c == '%' {
            o.push_str("%%");
        } else {
            o.push(c);
        }
    }
    o.trim().to_string()
}

/// The mode's dictionary (`studio_<mode>.txt`), None when nothing is translated: `[en]` with every
/// translated text's English (as the plugin shows it), then each language with its translations.
pub fn dictionary(g: &Graph, mode: &str) -> Option<String> {
    let mut uses = texts_in(&super::graph::flatten(g));
    // (a text shown in two places is one dictionary line: it fits the smaller of them)
    let tightest: Vec<(String, usize, usize)> = uses.iter().map(|u| (u.text.clone(), u.max, u.bytes)).collect();
    for u in uses.iter_mut() {
        for (t, max, bytes) in &tightest {
            if *t == u.text {
                u.max = u.max.min(*max);
                u.bytes = u.bytes.min(*bytes);
            }
        }
    }
    let mut en: BTreeMap<String, String> = BTreeMap::new();
    for u in &uses {
        if translated(g, &u.text) {
            en.insert(key(mode, &u.text), dict_text(&super::gen::safe_text(&u.text, u.max), u.max, u.bytes));
        }
    }
    if en.is_empty() {
        return None;
    }
    let mut out = String::from("[en]\n");
    for (k, v) in &en {
        out.push_str(&format!("{k} = {v}\n"));
    }
    for (code, map) in &g.translations {
        if !LANGS.contains(&code.as_str()) {
            continue;
        }
        let mut lines: Vec<String> = Vec::new();
        for u in &uses {
            let Some(t) = map.get(&u.text).map(|t| dict_text(t, u.max, u.bytes)).filter(|t| !t.is_empty()) else { continue };
            let line = format!("{} = {t}\n", key(mode, &u.text));
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
        if !lines.is_empty() {
            out.push_str(&format!("\n[{code}]\n"));
            lines.sort();
            lines.iter().for_each(|l| out.push_str(l));
        }
    }
    Some(out)
}

/// The dictionary's place under the game folder.
pub fn dictionary_rel(mode: &str) -> String {
    format!("addons/amxmodx/data/lang/{}.txt", super::gen::plugin_name(mode))
}

/// What's wrong with a graph's translations (each an error: the graph isn't saved with them).
pub fn problems(g: &Graph) -> Vec<Problem> {
    let mut p = Vec::new();
    let mut err = |m: String| p.push(Problem { level: "error", node: None, pin: None, edge: None, message: m });
    if g.translations.len() > MAX_LANGS {
        err(Msg::new("studio.check.texts.tooManyLangs", "At most {{max}} languages.").arg("max", &MAX_LANGS).en());
    }
    for (code, map) in &g.translations {
        if !LANGS.contains(&code.as_str()) {
            err(Msg::new("studio.check.texts.badLang", "{{code}} isn't a language the game can show.").arg("code", &code.chars().filter(char::is_ascii_alphanumeric).take(8).collect::<String>()).en());
        }
        if map.len() > MAX_TEXTS {
            err(Msg::new("studio.check.texts.tooManyTexts", "At most {{max}} texts per language.").arg("max", &MAX_TEXTS).en());
        }
        if map.iter().any(|(k, v)| k.chars().count() > MAX_CHARS || v.chars().count() > MAX_CHARS) {
            err(Msg::new("studio.check.texts.tooLong", "A translation is over {{max}} characters.").arg("max", &MAX_CHARS).en());
        }
    }
    // R-062: a translation longer than the game shows where it's used (bytes: a letter of Russian
    // or Chinese takes 2-3), one error per language naming the first
    if g.translations.values().any(|m| !m.is_empty()) {
        let uses = texts_in(&super::graph::flatten(g));
        for (code, map) in &g.translations {
            if !LANGS.contains(&code.as_str()) {
                continue;
            }
            // (each English text once: (English, bytes, the most it can be))
            let mut over: Vec<(&str, usize, usize)> = Vec::new();
            for u in &uses {
                let Some(t) = map.get(&u.text) else { continue };
                let n = shown_bytes(&dict_text(t, u.max, usize::MAX));
                if n > u.bytes && !over.iter().any(|(e, _, _)| *e == u.text) {
                    over.push((&u.text, n, u.bytes));
                }
            }
            if let Some((english, n, max)) = over.first() {
                let english: String = english.chars().take(40).collect();
                err(Msg::plural("studio.check.texts.tooManyBytes", "The {{lang}} text for \"{{text}}\" is too long for the game to show: {{bytes}} bytes of {{max}} (letters of some languages take 2 or 3). Shorten it.", "{{count}} {{lang}} texts are too long for the game to show, the first for \"{{text}}\": {{bytes}} bytes of {{max}} (letters of some languages take 2 or 3). Shorten them.")
                    .count(over.len())
                    .arg("lang", lang_name(code))
                    .arg("text", english)
                    .arg("bytes", n)
                    .arg("max", max)
                    .en());
            }
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph(v: serde_json::Value) -> Graph {
        super::super::graph::parse(&v.to_string()).unwrap()
    }

    fn sample() -> Graph {
        graph(serde_json::json!({
            "schema": "loner-strike/graph", "version": 3,
            "mode": {"id": "tr_test", "name": "Translated", "description": ""},
            "nodes": [
                {"id": "e", "type": "event.round_started", "pos": {"x": 0, "y": 0}, "params": {}},
                {"id": "c", "type": "msg.chat", "pos": {"x": 0, "y": 0}, "params": {"text": "Round on, 100% fun"}},
                {"id": "h", "type": "msg.hud", "pos": {"x": 0, "y": 0}, "params": {"text": "Score:"}},
                {"id": "m", "type": "msg.menu", "pos": {"x": 0, "y": 0}, "params": {"title": "Pick one", "o1": "Red", "o2": "Blue"}}
            ],
            "edges": [{"id": "w1", "from": {"node": "e", "pin": "then"}, "to": {"node": "c", "pin": "exec"}}],
            "translations": {"de": {"Round on, 100% fun": "Runde läuft, 100% Spaß", "Pick one": "Wähle\"^ eins"}, "ru": {"Round on, 100% fun": "Раунд пошёл"}}
        }))
    }

    #[test]
    fn texts_and_keys() {
        let g = sample();
        let t: Vec<(String, String)> = texts_in(&g).into_iter().map(|u| (u.node, u.text)).collect();
        assert!(t.contains(&("c".into(), "Round on, 100% fun".into())) && t.contains(&("m".into(), "Red".into())) && t.contains(&("h".into(), "Score:".into())));
        // (msg.menu's empty o3/o4 aren't texts)
        assert_eq!(t.iter().filter(|(n, _)| n == "m").count(), 3);
        assert_eq!(key("tr_test", "Red"), key("tr_test", "Red"));
        assert_ne!(key("tr_test", "Red"), key("tr_test", "Blue"));
        assert!(key("tr_test", "Red").starts_with("LSG_TR_TEST_"));
    }

    #[test]
    fn dictionary_has_english_and_each_language() {
        let g = sample();
        let d = dictionary(&g, "tr_test").unwrap();
        let k = key("tr_test", "Round on, 100% fun");
        assert!(d.starts_with("[en]\n"));
        assert!(d.contains(&format!("{k} = Round on, 100%% fun\n")), "{d}");
        assert!(d.contains(&format!("[de]\n")) && d.contains("Runde läuft, 100%% Spaß"));
        assert!(d.contains("[ru]\n") && d.contains("Раунд пошёл"));
        // (quotes and carets never reach the file)
        assert!(d.contains("Wähle eins") && !d.contains('"') && !d.contains('^'));
        // (untranslated texts aren't in it)
        assert!(!d.contains(&key("tr_test", "Score:")));
        assert!(problems(&g).is_empty());
    }

    /// R-062: a translation's length counts in bytes, as the plugin's buffers do: one that's
    /// over the setting's budget is an error naming the language, and the dictionary cuts at a
    /// whole letter, never in the middle of one.
    #[test]
    fn translations_fit_the_plugins_buffers_in_bytes() {
        let mut g = sample();
        assert!(problems(&g).is_empty());
        // 100 letters of Russian: under Chat's 120 letters, but 200 bytes of its 170
        let long = "ж".repeat(100);
        g.translations.get_mut("ru").unwrap().insert("Round on, 100% fun".into(), long.clone());
        let p = problems(&g);
        assert_eq!(p.len(), 1, "{p:?}");
        assert!(p[0].message.contains("Russian") && p[0].message.contains("200 bytes of 170") && p[0].message.contains("Round on, 100% fun"), "{}", p[0].message);
        assert!(super::super::graph::has_errors(&super::super::graph::validate(&g)));
        // the same in German letters fits
        g.translations.get_mut("ru").unwrap().remove("Round on, 100% fun");
        g.translations.get_mut("de").unwrap().insert("Round on, 100% fun".into(), "ü".repeat(85));
        assert!(problems(&g).is_empty(), "{:?}", problems(&g));
        // cut at a whole letter: 127 bytes hold 63 two-byte letters, not 63 and a half
        let cut = dict_text(&long, 120, 127);
        assert_eq!((cut.chars().count(), cut.len()), (63, 126));
        assert_eq!(dict_text("100% fun", 120, 4), "100%%");
        assert_eq!(shown_bytes(&dict_text("100% fun", 120, 4)), 4);
        // every translatable setting has a budget, at least its letters in English
        for (kind, params) in TRANSLATABLE {
            for (p, max) in params.iter() {
                let b = bytes_of(kind, p).unwrap_or_else(|| panic!("{kind} {p} has no byte budget"));
                assert!(b >= *max, "{kind} {p}: {b} bytes for {max} letters");
            }
        }
    }

    #[test]
    fn nothing_translated_no_dictionary() {
        let mut g = sample();
        g.translations.clear();
        assert!(dictionary(&g, "tr_test").is_none());
    }

    #[test]
    fn bad_languages_are_refused() {
        let mut g = sample();
        g.translations.insert("xx".into(), BTreeMap::new());
        g.translations.insert("ar".into(), BTreeMap::new());
        assert_eq!(problems(&g).len(), 2);
        assert!(super::super::graph::has_errors(&super::super::graph::validate(&g)));
    }

    /// The plugin: the dictionary registered, each translated text formatted for the player who
    /// reads it (a message to everyone: one per player), untranslated ones as they were.
    #[test]
    fn the_plugin_reads_each_player_their_language() {
        let mut g = sample();
        g.nodes.push(serde_json::from_value(serde_json::json!({"id": "v", "type": "game.start_vote", "pos": {"x": 0, "y": 0}, "params": {"question": "Next round?", "count": 2, "o1": "Knives", "o2": "Pistols"}})).unwrap());
        g.edges.push(serde_json::from_value(serde_json::json!({"id": "w2", "from": {"node": "c", "pin": "then"}, "to": {"node": "v", "pin": "exec"}})).unwrap());
        g.translations.get_mut("de").unwrap().insert("Knives".into(), "Messer".into());
        let src = super::super::gen::generate(&g, false).source;
        let k = key("tr_test", "Round on, 100% fun");
        assert!(src.contains("g_lsgTrOk = register_dictionary(\"studio_tr_test.txt\") != 0"), "{src}");
        assert!(src.contains("stock lsg_tr(who, const key[], const en[])"));
        assert!(src.contains(&format!("ls_chat(lsgP, \"%s\", lsg_tr(lsgP, \"{k}\", \"Round on, 100% fun\"))")), "{src}");
        assert!(src.contains("for (new lsgP = 1; lsgP <= MaxClients; lsgP++)"));
        // (the vote: its title and answers per player as it's shown)
        assert!(src.contains("lsg_ec_vote_tr(m, p)\n\t\tmenu_display(p, m, 0, floatround(secs))") && src.contains("menu_item_setname(m, 0, lsg_tr(p,"), "{src}");
        // nothing translated: no dictionary code, the texts as they were
        g.translations.clear();
        let plain = super::super::gen::generate(&g, false).source;
        assert!(!plain.contains("lsg_tr(") && !plain.contains("register_dictionary") && !plain.contains("lsg_ec_vote_tr"));
        assert!(plain.contains("ls_chat(0, \"%s\", \"Round on, 100% fun\")"), "{plain}");
    }

    /// Installing the mode writes its dictionary; installing it untranslated or removing it takes
    /// the file away.
    #[test]
    fn install_writes_and_uninstall_removes_the_dictionary() {
        let game = std::env::temp_dir().join(format!("ls-texts-{}", std::process::id())).join("cstrike");
        let _ = std::fs::remove_dir_all(&game);
        let gm = game.join("addons/amxmodx/configs/gamemodes");
        std::fs::create_dir_all(&gm).unwrap();
        std::fs::write(gm.join("modes.ini"), "classic \"Classic\" \"\" \"\" \"\"\n").unwrap();
        std::fs::create_dir_all(game.join("addons/amxmodx/plugins")).unwrap();
        let mut g = sample();
        let cfg = game.join("addons/amxmodx/configs");
        super::super::register_mode(&cfg, &g, "studio_tr_test").unwrap();
        let d = game.join(dictionary_rel("tr_test"));
        assert!(std::fs::read_to_string(&d).unwrap().contains("[ru]"));
        g.translations.clear();
        super::super::register_mode(&cfg, &g, "studio_tr_test").unwrap();
        assert!(!d.exists());
        g = sample();
        super::super::register_mode(&cfg, &g, "studio_tr_test").unwrap();
        std::fs::write(game.join("addons/amxmodx/plugins/studio_tr_test.amxx"), b"x").unwrap();
        super::super::uninstall(&game, "tr_test").unwrap();
        assert!(!d.exists());
        let _ = std::fs::remove_dir_all(game.parent().unwrap());
    }

    /// The languages are the Server language list's (gamemodes.sma), without English.
    #[test]
    fn every_language_has_a_name() {
        assert!(LANGS.iter().all(|c| lang_name(c) != *c));
    }

    #[test]
    fn langs_match_the_game_mode_menu() {
        let sma = include_str!("../../../../../plugins/scripting/gamemodes.sma");
        let line = sma.lines().find(|l| l.starts_with("new const LANG_VALUES[]")).unwrap();
        let list: Vec<&str> = line.split('"').nth(1).unwrap().split_whitespace().filter(|c| *c != "en").collect();
        assert_eq!(list, LANGS);
    }

    /// The Studio page lists the same settings (translatable.ts), and the same byte budgets.
    #[test]
    fn the_page_has_the_same_list() {
        let ts = include_str!("../../../../../app/ui/src/views/tools/studio/translatable.ts");
        let bytes = &ts[ts.find("export const BYTES").expect("translatable.ts has BYTES")..];
        for (kind, params) in BYTES {
            let line = bytes.lines().find(|l| l.contains(&format!("\"{kind}\":"))).unwrap_or_else(|| panic!("{kind} isn't in translatable.ts BYTES"));
            for (p, max) in params.iter() {
                assert!(line.contains(&format!("[\"{p}\", {max}]")), "{kind} {p} {max} bytes: {line}");
            }
        }
        for (kind, params) in TRANSLATABLE {
            let line = ts.lines().find(|l| l.contains(&format!("\"{kind}\":"))).unwrap_or_else(|| panic!("{kind} isn't in translatable.ts"));
            for (p, max) in params.iter() {
                assert!(line.contains(&format!("[\"{p}\", {max}]")), "{kind} {p} {max}: {line}");
            }
        }
        // (each list once: TRANSLATABLE's before BYTES, BYTES' after)
        let (names, _) = ts.split_at(ts.find("export const BYTES").unwrap());
        assert_eq!(names.matches("\": [[").count(), TRANSLATABLE.len());
        assert_eq!(bytes.matches("\": [[").count(), BYTES.len());
        let langs = ts.lines().find(|l| l.contains("export const GAME_LANGS")).unwrap();
        for l in LANGS {
            assert!(langs.contains(&format!("\"{l}\"")), "{l}");
        }
        // every translatable setting is a text setting of that node
        let reg = super::super::graph::registry();
        for (kind, params) in TRANSLATABLE {
            let d = reg.get(*kind).unwrap_or_else(|| panic!("{kind}"));
            for (p, max) in params.iter() {
                let pd = d.param(p).unwrap_or_else(|| panic!("{kind} {p}"));
                assert_eq!(pd.kind, "text", "{kind} {p}");
                assert_eq!(pd.max.map(|m| m as usize), Some(*max), "{kind} {p}");
            }
        }
    }
}
