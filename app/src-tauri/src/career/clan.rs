// The Clan tab (mockup v5 17-clan): your clan's crest, name, tag and how you wear it, the logo
// on your players; every clan's crest picture (crests/<clan id>.png in the career's folder);
// the clan tags on the bots' in-game names on a Career night.

use super::save::{Career, Player};
use super::tryouts::{styled_tag, OWN, TAG_STYLES, TRIAL};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The crest pictures' folder (the PNGs the page makes with crestPng: 512 x 512, transparent).
/// These are what the Skin Studio puts on a clan's player models (write_clan_model, branch
/// skins-120) and what a clan's bots spray (the bot spray pool, branch community-120).
pub fn crest_dir(career_dir: &Path) -> PathBuf {
    career_dir.join("crests")
}

/// A clan's crest picture, when the page has made it
pub fn crest_file(career_dir: &Path, clan: &str) -> Option<PathBuf> {
    safe_id(clan).then(|| crest_dir(career_dir).join(format!("{clan}.png"))).filter(|p| p.is_file())
}

/// The clans whose crest picture is there
pub fn crests(career_dir: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(crest_dir(career_dir))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_suffix(".png").map(String::from))
        .filter(|id| safe_id(id))
        .collect();
    out.sort();
    out
}

/// A clan id as a file name can carry it
fn safe_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// The crest picture size the page makes
pub const CREST_PX: u32 = 512;

/// Checks a crest picture (a PNG, CREST_PX square, not too big) and saves it as the clan's
pub fn save_crest(c: &Career, career_dir: &Path, clan: &str, png: &[u8]) -> Result<PathBuf, String> {
    if !safe_id(clan) || (clan != c.clan.id && !c.others.iter().any(|o| o.id == clan)) {
        return Err(crate::i18n::Msg::new("career.crestNoClan", "There's no such clan in this career.").en());
    }
    let bad = || crate::i18n::Msg::new("career.crestBad", "The crest picture isn't a 512 x 512 PNG.").en();
    if png.len() < 24 || png.len() > 4 << 20 || &png[..8] != b"\x89PNG\r\n\x1a\n" || &png[12..16] != b"IHDR" {
        return Err(bad());
    }
    let w = u32::from_be_bytes([png[16], png[17], png[18], png[19]]);
    let h = u32::from_be_bytes([png[20], png[21], png[22], png[23]]);
    if w != CREST_PX || h != CREST_PX {
        return Err(bad());
    }
    let dir = crest_dir(career_dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join(format!("{clan}.png"));
    crate::sys::write_atomic(&file, png).map_err(|e| e.to_string())?;
    Ok(file)
}

/// Whether your clan's logo goes on your players' models on a Career night
pub fn logo_on_players(c: &Career) -> bool {
    c.clan.extra.get("logoOnPlayers").and_then(|v| v.as_bool()).unwrap_or(false)
}

/// The Clan tab's save: any of the crest (art.tsx Logo), the name, the tag, how you wear the
/// tag, the logo on your players. Checked; what isn't sent stays.
pub fn set(c: &mut Career, req: &Value) -> Result<(), String> {
    if let Some(l) = req.get("logo").filter(|v| !v.is_null()) {
        let logo = clean_logo(l).ok_or_else(|| crate::i18n::Msg::new("career.logoBad", "That crest can't be saved.").en())?;
        c.clan.extra.insert("logo".into(), logo);
    }
    if let Some(s) = req.get("tagStyle").and_then(|v| v.as_str()) {
        if !TAG_STYLES.contains(&s) {
            return Err(crate::i18n::Msg::new("career.tagStyleBad", "That's not a way to wear a tag.").en());
        }
        c.clan.extra.insert("tagStyle".into(), json!(s));
    }
    if let Some(b) = req.get("logoOnPlayers").and_then(|v| v.as_bool()) {
        c.clan.extra.insert("logoOnPlayers".into(), json!(b));
    }
    // (the name and tag: as the creation form cleans them)
    let name = req.get("name").and_then(|v| v.as_str());
    let tag = req.get("tag").and_then(|v| v.as_str());
    if name.is_some() || tag.is_some() {
        let style = c.clan.extra.get("tagStyle").and_then(|v| v.as_str()).unwrap_or(TAG_STYLES[0]).to_string();
        let cleaned = super::tryouts::own_clan(name.unwrap_or(&c.clan.name), tag.unwrap_or(&c.clan.tag), &style, &c.clan.region, &[])?;
        c.clan.name = cleaned.name;
        c.clan.tag = cleaned.tag;
        c.name = c.clan.name.clone();
    }
    Ok(())
}

/// A crest as the page's art.tsx Logo: { sh, pat, sym, c1, c2, c3 } (indices and #rrggbb)
pub(crate) fn clean_logo(v: &Value) -> Option<Value> {
    let n = |k: &str, max: u64| v.get(k)?.as_u64().filter(|&x| x < max);
    let hex = |k: &str| v.get(k)?.as_str().filter(|s| s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())).map(|s| s.to_lowercase());
    // (the editor's counts: 8 shapes, 8 patterns, 18 symbols; a little room for more)
    Some(json!({"sh": n("sh", 32)?, "pat": n("pat", 32)?, "sym": n("sym", 64)?, "c1": hex("c1")?, "c2": hex("c2")?, "c3": hex("c3")?}))
}

/// A clan's look as a file brought it (an imported career, a roster, a career folder): a crest
/// that isn't a whole, clean one is dropped (the page draws one from the name), colors are
/// #rrggbb only, a tag style must be one of the era's, and the tag and name lose markup and
/// control characters. The page escapes too; this keeps a hostile file from carrying anything.
pub fn sanitize(clan: &mut super::save::Clan) {
    if let Some(l) = clan.extra.get("logo").cloned() {
        match clean_logo(&l) {
            Some(ok) => {
                clan.extra.insert("logo".into(), ok);
            }
            None => {
                clan.extra.remove("logo");
            }
        }
    }
    if let Some(cols) = clan.extra.get("colors").cloned() {
        let hex = |s: &str| s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit());
        let ok: Vec<String> = cols.as_array().map(|a| a.iter().filter_map(|v| v.as_str()).filter(|s| hex(s)).map(|s| s.to_lowercase()).take(3).collect()).unwrap_or_default();
        if ok.len() == 3 {
            clan.extra.insert("colors".into(), json!(ok));
        } else {
            clan.extra.remove("colors");
        }
    }
    if clan.extra.get("tagStyle").is_some_and(|v| !v.as_str().is_some_and(|s| TAG_STYLES.contains(&s))) {
        clan.extra.remove("tagStyle");
    }
    let clean = |s: &str, max: usize| s.chars().filter(|ch| !ch.is_control() && !matches!(ch, '<' | '>' | '"' | '`')).take(max).collect::<String>();
    clan.tag = clean(&clan.tag, 8);
    clan.name = clean(&clan.name, 40);
}

// ---- tags on the bots' in-game names ---------------------------------------------------------

/// The longest name the game keeps
pub const NAME_MAX: usize = 31;

/// How a clan wears its tag: yours as you set it; another clan's as saved, else one of the era's
/// picked from its id (the same clan, the same style, every night)
pub fn style_of(c: &Career, clan: &str) -> String {
    let saved = |x: &super::save::Clan| x.extra.get("tagStyle").and_then(|v| v.as_str()).filter(|s| TAG_STYLES.contains(s)).map(String::from);
    if clan == c.clan.id {
        return saved(&c.clan).unwrap_or_else(|| TAG_STYLES[0].into());
    }
    let o = c.others.iter().find(|o| o.id == clan);
    o.and_then(saved).unwrap_or_else(|| {
        let mut h: u32 = 2166136261;
        for b in clan.bytes() {
            h = (h ^ b as u32).wrapping_mul(16777619);
        }
        TAG_STYLES[(h ^ (h >> 13)) as usize % TAG_STYLES.len()].into()
    })
}

/// A tag as a name in the game can carry it: letters and digits and a few marks (no quotes,
/// separators of the night's files, or two dots in a row, which the engine refuses)
fn game_tag(tag: &str) -> String {
    tag.chars().filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '!' | '#' | '$' | '*' | '+' | '-' | '_' | '^' | '@')).take(5).collect()
}

/// The clan tag a player wears tonight, styled ("[bH]", "bH|"...): "" for a candidate on
/// tryout, a free agent, or a clan without a tag
pub fn worn_tag(c: &Career, p: &Player) -> String {
    if p.clan.is_empty() || p.clan == TRIAL {
        return String::new();
    }
    let tag = if p.clan == c.clan.id || p.clan == OWN { &c.clan.tag } else { match c.others.iter().find(|o| o.id == p.clan) { Some(o) => &o.tag, None => return String::new() } };
    let tag = game_tag(tag);
    if tag.is_empty() {
        return String::new();
    }
    styled_tag(&tag, &style_of(c, &p.clan))
}

/// A player's name in the game on a Career night: his clan's tag the way the clan wears it, then
/// his name ("[bH]Leek", "bH|Leek", "-=bH=-Leek"), within the game's 31 characters (the name
/// gives way, never the tag). Every file of the night uses it; results map it back (bare_of).
pub fn game_name(c: &Career, p: &Player) -> String {
    let bare = super::night::safe_name(&p.name);
    let tag = worn_tag(c, p);
    if tag.is_empty() {
        return bare;
    }
    // (in bytes, as the engine counts: L-13)
    let tag = super::night::cut_bytes(&tag, NAME_MAX).to_string();
    let room = NAME_MAX.saturating_sub(tag.len());
    let mut name: String = super::night::cut_bytes(&bare, room).to_string();
    // ("bH." + ".x" would be two dots: the engine refuses the name)
    while tag.ends_with('.') && name.starts_with('.') {
        name.remove(0);
    }
    format!("{tag}{}", name.trim())
}

/// The player a name from the game is, among tonight's: by the name as it was given (tagged),
/// else by his bare name (a result written before tags, or a night resumed across a change)
pub fn who<'a>(c: &Career, known: &[&'a Player], name: &str) -> Option<&'a Player> {
    known.iter().find(|k| game_name(c, k) == name).or_else(|| known.iter().find(|k| super::night::safe_name(&k.name) == name)).copied()
}

// ---- the hooks for what other branches add ------------------------------------------------

/// The crest pictures a Career night hands on: per clan playing tonight, (clan id, its tag, the
/// crest PNG), for the clans whose logo goes on their players: yours when logoOnPlayers is on
/// and your five wear jerseys (looks::jersey_patch: bought, or free in a Custom world). night.rs
/// write_files puts them on the clan's player models (clan_models, the Skin Studio's
/// write_clan_model) and gm_scrim precaches and sets them ("models0=" in career_match.ini).
///
/// (Bot sprays: the bot spray pool, botsprays.rs, is one list for the whole server that every bot
/// sprays from, with no picture per bot or clan, and a change only takes effect on the next map.
/// A clan's bots spraying its crest needs a per-bot spray in gm_humanbots first; not wired.)
pub fn night_crests(c: &Career, career_dir: &Path, clans: &[&str]) -> Vec<(String, String, PathBuf)> {
    clans
        .iter()
        .filter(|id| **id == c.clan.id && logo_on_players(c) && super::looks::jersey_patch(c))
        .filter_map(|id| crest_file(career_dir, id).map(|f| (id.to_string(), c.clan.tag.clone(), f)))
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn hostile_looks_are_cleaned() {
        let mut k = super::super::save::Clan { id: "x".into(), name: "Evil<script>alert(1)</script>".into(), tag: "a\"><img src=x onerror=1>".into(), region: "na".into(), ..Default::default() };
        k.extra.insert("logo".into(), serde_json::json!({"sh": 1, "pat": 2, "sym": 3, "c1": "red\"/><script>", "c2": "#000000", "c3": "#ffffff"}));
        k.extra.insert("colors".into(), serde_json::json!(["#112233", "url(javascript:x)", "#445566"]));
        k.extra.insert("tagStyle".into(), serde_json::json!("<b>tag</b>"));
        super::sanitize(&mut k);
        assert!(k.extra.get("logo").is_none(), "a crest with a bad color is dropped");
        assert!(k.extra.get("colors").is_none(), "colors need three clean ones");
        assert!(k.extra.get("tagStyle").is_none());
        assert!(!k.name.contains('<') && !k.tag.contains('<') && !k.tag.contains('"'));
        assert!(k.tag.chars().count() <= 8);
        let mut ok = super::super::save::Clan { id: "y".into(), name: "Kevin's & Co".into(), tag: "bH".into(), region: "na".into(), ..Default::default() };
        ok.extra.insert("logo".into(), serde_json::json!({"sh": 1, "pat": 2, "sym": 3, "c1": "#AABBCC", "c2": "#000000", "c3": "#ffffff"}));
        super::sanitize(&mut ok);
        assert_eq!(ok.name, "Kevin's & Co");
        assert_eq!(ok.extra["logo"]["c1"], "#aabbcc");
        // (an index past the editor's counts)
        ok.extra.insert("logo".into(), serde_json::json!({"sh": 999, "pat": 2, "sym": 3, "c1": "#aabbcc", "c2": "#000000", "c3": "#ffffff"}));
        super::sanitize(&mut ok);
        assert!(ok.extra.get("logo").is_none());
    }

    use super::*;

    fn career() -> Career {
        super::super::new_career("c-clan", "cstrike", 1)
    }

    #[test]
    fn names_wear_the_tag() {
        let mut c = career();
        let leek = c.players.iter().find(|p| p.name == "Leek").unwrap().clone();
        assert_eq!(game_name(&c, &leek), "[bH]Leek");
        for (style, want) in [("tag|", "bH|Leek"), ("-=tag=-", "-=bH=-Leek"), ("tag.", "bH.Leek"), ("{tag}", "{bH}Leek"), ("~tag~", "~bH~Leek"), ("(tag)", "(bH)Leek")] {
            set(&mut c, &json!({"tagStyle": style})).unwrap();
            assert_eq!(game_name(&c, &leek), want);
        }
        // a candidate on tryout has no tag yet
        let mut t = leek.clone();
        t.clan = TRIAL.into();
        assert_eq!(game_name(&c, &t), "Leek");
        // another clan wears its own tag, the same way every night
        let o = c.others[0].clone();
        let theirs = c.players.iter().find(|p| p.clan == o.id).unwrap();
        let n = game_name(&c, theirs);
        assert!(n.contains(&o.tag) && n.ends_with(&theirs.name), "{n}");
        assert_eq!(n, game_name(&c, theirs));
        assert!(TAG_STYLES.contains(&style_of(&c, &o.id).as_str()));
    }

    #[test]
    fn names_stay_within_the_game_limit() {
        let mut c = career();
        c.clan.tag = "ABCDE".into();
        set(&mut c, &json!({"tagStyle": "-=tag=-"})).unwrap();
        let mut p = c.players.iter().find(|p| p.clan == c.clan.id).unwrap().clone();
        p.name = "x".repeat(40);
        let n = game_name(&c, &p);
        assert_eq!(n.chars().count(), NAME_MAX);
        assert!(n.starts_with("-=ABCDE=-"));
        // marks the files or the engine can't carry leave the tag
        c.clan.tag = "a\"b,c".into();
        p.name = "Leek".into();
        assert_eq!(game_name(&c, &p), "-=abc=-Leek");
        c.clan.tag = "..".into();
        assert_eq!(game_name(&c, &p), "Leek");
    }

    #[test]
    fn results_map_back_to_players() {
        let mut c = career();
        set(&mut c, &json!({"tagStyle": "tag|"})).unwrap();
        let known: Vec<&Player> = c.players.iter().filter(|p| p.clan == c.clan.id || p.clan == c.others[0].id).collect();
        for p in &known {
            assert_eq!(who(&c, &known, &game_name(&c, p)).map(|x| &x.id), Some(&p.id), "{}", game_name(&c, p));
            // (a result from before tags: the bare name)
            assert_eq!(who(&c, &known, &p.name).map(|x| &x.id), Some(&p.id));
        }
        assert!(who(&c, &known, "nobody").is_none());
    }

    #[test]
    fn the_clan_tab_saves() {
        let mut c = career();
        set(&mut c, &json!({"logo": {"sh": 1, "pat": 2, "sym": 3, "c1": "#24395C", "c2": "#1a2740", "c3": "#d9cf8d"}, "logoOnPlayers": true})).unwrap();
        assert_eq!(c.clan.extra["logo"], json!({"sh": 1, "pat": 2, "sym": 3, "c1": "#24395c", "c2": "#1a2740", "c3": "#d9cf8d"}));
        assert!(logo_on_players(&c));
        assert!(set(&mut c, &json!({"logo": {"sh": 1, "pat": 2, "sym": 3, "c1": "red", "c2": "#1a2740", "c3": "#d9cf8d"}})).is_err());
        assert!(set(&mut c, &json!({"tagStyle": "<tag>"})).is_err());
        set(&mut c, &json!({"name": "  Attic Kings ", "tag": "a K"})).unwrap();
        assert_eq!((c.clan.name.as_str(), c.clan.tag.as_str(), c.name.as_str()), ("Attic Kings", "aK", "Attic Kings"));
        assert!(set(&mut c, &json!({"tag": " "})).is_err());
        // (what wasn't sent stayed)
        assert_eq!(c.clan.extra["logo"]["sh"], 1);
    }

    #[test]
    fn crest_pictures() {
        let c = career();
        let dir = std::env::temp_dir().join(format!("ls-crest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        png.extend(512u32.to_be_bytes());
        png.extend(512u32.to_be_bytes());
        png.extend([8, 6, 0, 0, 0]);
        let me = c.clan.id.clone();
        save_crest(&c, &dir, &me, &png).unwrap();
        save_crest(&c, &dir, &c.others[0].id, &png).unwrap();
        assert!(save_crest(&c, &dir, "../x", &png).is_err());
        assert!(save_crest(&c, &dir, "nobody", &png).is_err());
        let mut small = png.clone();
        small[18] = 1; // 512 wide -> 256
        assert!(save_crest(&c, &dir, &me, &small).is_err());
        assert!(save_crest(&c, &dir, &me, b"GIF89a").is_err());
        let mut want = vec![me.clone(), c.others[0].id.clone()];
        want.sort();
        assert_eq!(crests(&dir), want);
        // the hook a night hands on: yours only when the logo goes on your players
        assert!(night_crests(&c, &dir, &[&me]).is_empty());
        let mut on = c.clone();
        set(&mut on, &json!({"logoOnPlayers": true})).unwrap();
        assert!(night_crests(&on, &dir, &[&me]).is_empty(), "and only with jerseys");
        super::super::looks::earn(&mut on, "jerseys", "jersey_patch", "", json!({}));
        assert_eq!(night_crests(&on, &dir, &[&me, &c.others[0].id]).len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
