//! A person's own looks in Career (2.0): a photo, a player model on each side and a voice, set on
//! their page (Team, the Locker room, Scouting: Looks) for anyone in the career (your players, the
//! candidates, the rivals, bot friends) and, photo and model, for you.
//!
//! - **Photo**: a picture the person picks (PNG, JPG or WebP), cropped to a square on the page and
//!   kept here as a PNG of at most PHOTO_SIDE pixels a side, in the career's own folder
//!   (photos/<stamp>.png, the stamp from its bytes; a person's extra "photo" holds the stamp). It
//!   goes with the career file (export: "photos", each as base64; import makes every one again
//!   from its bytes, so a file never names a path or writes anything but a fresh PNG). The page's
//!   picture of the person (models.tsx Portrait) shows it everywhere, else their model's portrait.
//! - **Model**: per side ("ct", "t"), Automatic (as before: the clan's model, with its logo patch
//!   when it has one) or one installed for that side: the game's stock models, a custom player
//!   model in the game's models/player folder (from the Library or by hand; either side), or a
//!   Skin Studio player skin (its class's side), worn under its own name (tools/playerskins.rs
//!   write_skin_model). Extra "models": {"ct": {"pick", "model"}, "t": ...}: `pick` the choice
//!   ("gign", "custom:<folder>", "skin:<id>"), `model` the folder the page draws.
//!   On a night (night.rs write_night) each person's models are made ready in the night's game
//!   folders (a skin written, a custom model copied to a co-op server's stage) and named in
//!   career_match.ini: "look=<name in the game>,<ct>,<t>" and "lookyou=<ct>,<t>"; gm_scrim
//!   precaches them (so every player who joins gets them) and sets them on each spawn. A model
//!   that isn't installed any more is never used: Automatic, and the journal says so.
//! - **Voice**: a person's extra "voice" (the card voice night.rs voice_pins pins for the game),
//!   only one of their sex and of the cast that speaks their chat language (botvoice::fitting).
//! - **Mic spam**: a person's extra "micspam": "never", "music" or "sound" (none: by personality, as for any
//!   bot). The night's people_fixed.ini carries it (micspam= on their line, night.rs), read by gm_people and
//!   gm_botvoice the same way as a Named bot's (Bot people); a Career match's live rounds keep it much rarer.

use super::save::{Career, Player};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// The person themselves
pub const YOU: &str = "you";
/// A kept photo's side at most
pub const PHOTO_SIDE: u32 = 256;
/// The picture the page sends at most (it crops and shrinks it first)
pub const PHOTO_MAX: usize = 8 << 20;
/// A picture's side at most before it's read (a bigger one is refused, not decoded)
const PHOTO_PIXELS: u32 = 8192;
const PHOTOS: &str = "photos";
pub const SIDES: [&str; 2] = ["ct", "t"];
/// Models of their own on one night at most (each is a precache, and a download for who joins)
const NIGHT_MODELS: usize = 24;

/// A person's extra fields (you: the career's "you")
pub fn looks_of<'a>(c: &'a Career, who: &str) -> Option<&'a Map<String, Value>> {
    if who == YOU {
        return c.extra.get("you").and_then(Value::as_object);
    }
    c.player(who).map(|p| &p.extra)
}

fn looks_mut<'a>(c: &'a mut Career, who: &str) -> Option<&'a mut Map<String, Value>> {
    if who == YOU {
        let you = c.extra.entry("you").or_insert_with(|| json!({}));
        if !you.is_object() {
            *you = json!({});
        }
        return you.as_object_mut();
    }
    c.player_mut(who).map(|p| &mut p.extra)
}

/// Whether someone is in the career (you always are)
fn here(c: &Career, who: &str) -> bool {
    who == YOU || c.player(who).is_some()
}

fn no_one() -> String {
    crate::i18n::Msg::new("looks.noOne", "That person isn't in this career.").en()
}

// ---- the photo --------------------------------------------------------------------------------

pub fn photo_dir(career_dir: &Path) -> PathBuf {
    career_dir.join(PHOTOS)
}

/// A photo's stamp: 16 hex digits
pub fn valid_stamp(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// A kept photo's file
pub fn photo_file(career_dir: &Path, stamp: &str) -> Option<PathBuf> {
    valid_stamp(stamp).then(|| photo_dir(career_dir).join(format!("{stamp}.png")))
}

/// A person's photo stamp ("" for none)
pub fn photo_of(c: &Career, who: &str) -> String {
    looks_of(c, who).and_then(|m| m.get("photo")).and_then(Value::as_str).filter(|s| valid_stamp(s)).unwrap_or("").to_string()
}

/// A picture as the photo that's kept: a PNG, JPG or WebP (told by its bytes, never its name), a square
/// from its middle, at most PHOTO_SIDE a side, written again as a PNG (nothing of the file but its pixels)
pub fn clean_photo(bytes: &[u8]) -> Result<Vec<u8>, String> {
    use image::ImageFormat;
    if bytes.len() > PHOTO_MAX {
        return Err(crate::i18n::Msg::new("looks.photoBig", "That picture is too big. Pick one under 8 MB.").en());
    }
    let not_one = || crate::i18n::Msg::new("looks.photoNotPicture", "That file isn't a PNG, JPG or WebP picture.").en();
    let fmt = image::guess_format(bytes).map_err(|_| not_one())?;
    if !matches!(fmt, ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP) {
        return Err(not_one());
    }
    let mut r = image::ImageReader::with_format(std::io::Cursor::new(bytes), fmt);
    let mut lim = image::Limits::default();
    lim.max_image_width = Some(PHOTO_PIXELS);
    lim.max_image_height = Some(PHOTO_PIXELS);
    lim.max_alloc = Some(512 << 20);
    r.limits(lim);
    let img = r.decode().map_err(|_| crate::i18n::Msg::new("looks.photoUnreadable", "Couldn't read that picture. It may be damaged, or bigger than 8192 pixels a side.").en())?;
    let (w, h) = (img.width(), img.height());
    if w < 16 || h < 16 {
        return Err(crate::i18n::Msg::new("looks.photoSmall", "That picture is too small. Pick one at least 16 pixels a side.").en());
    }
    let side = w.min(h);
    let mut img = img.crop_imm((w - side) / 2, (h - side) / 2, side, side);
    if side > PHOTO_SIDE {
        img = img.resize_exact(PHOTO_SIDE, PHOTO_SIDE, image::imageops::FilterType::Lanczos3);
    }
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img.to_rgba8()).write_to(&mut out, ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

fn stamp_of(png: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(png).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// Every photo stamp someone in the career has
pub fn stamps(c: &Career) -> Vec<String> {
    let mut out: Vec<String> = c.players.iter().map(|p| p.id.clone()).chain(std::iter::once(YOU.to_string())).map(|id| photo_of(c, &id)).filter(|s| !s.is_empty()).collect();
    out.sort();
    out.dedup();
    out
}

/// Photos nobody has any more go
fn prune(c: &Career, career_dir: &Path) {
    let keep = stamps(c);
    for e in std::fs::read_dir(photo_dir(career_dir)).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if n.strip_suffix(".png").is_some_and(|s| valid_stamp(s) && !keep.iter().any(|k| k == s)) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

fn write_photo(career_dir: &Path, png: &[u8]) -> Result<String, String> {
    let stamp = stamp_of(png);
    let file = photo_file(career_dir, &stamp).ok_or("bad stamp")?;
    std::fs::create_dir_all(photo_dir(career_dir)).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&file, png).map_err(|e| crate::i18n::Msg::new("looks.photoCouldntSave", "Couldn't save the photo ({{reason}}).").arg("reason", &e).en())?;
    Ok(stamp)
}

/// A person's photo from a picture's bytes (`clean_photo`); the one it replaces goes when nobody else has it
pub fn set_photo(c: &mut Career, career_dir: &Path, who: &str, bytes: &[u8]) -> Result<(), String> {
    if !here(c, who) {
        return Err(no_one());
    }
    let png = clean_photo(bytes)?;
    let stamp = write_photo(career_dir, &png)?;
    looks_mut(c, who).ok_or_else(no_one)?.insert("photo".into(), json!(stamp));
    prune(c, career_dir);
    Ok(())
}

/// Back to the default picture (their model's)
pub fn clear_photo(c: &mut Career, career_dir: &Path, who: &str) -> Result<(), String> {
    looks_mut(c, who).ok_or_else(no_one)?.remove("photo");
    prune(c, career_dir);
    Ok(())
}

/// The career file's photos (save.rs export): {stamp: base64 of the PNG}
pub fn export_photos(career_dir: &Path, c: &Career) -> Value {
    use base64::Engine;
    let mut out = Map::new();
    for s in stamps(c) {
        if let Some(bytes) = photo_file(career_dir, &s).and_then(|f| std::fs::read(f).ok()).filter(|b| b.len() <= PHOTO_MAX) {
            out.insert(s, json!(base64::engine::general_purpose::STANDARD.encode(bytes)));
        }
    }
    Value::Object(out)
}

/// A career file's photos into the career that came from it (the import route, before it's saved): each
/// made again from its bytes (`clean_photo`) under its new stamp; one the file doesn't carry, or that
/// isn't a picture, is gone (the default picture). Model picks that aren't one of ours go too.
pub fn import_photos(career_dir: &Path, c: &mut Career, photos: &Value) -> Vec<PathBuf> {
    use base64::Engine;
    let mut written = Vec::new();
    let people: Vec<String> = c.players.iter().map(|p| p.id.clone()).chain(std::iter::once(YOU.to_string())).collect();
    for who in people {
        // (nobody's looks made where there were none: an empty "you" once came in with every
        // imported career, soak S-05)
        if looks_of(c, &who).is_none() {
            continue;
        }
        let Some(m) = looks_mut(c, &who) else { continue };
        clean_models(m);
        let Some(old) = m.get("photo").and_then(Value::as_str).map(String::from) else { continue };
        let bytes = photos.get(&old).and_then(Value::as_str).and_then(|b| base64::engine::general_purpose::STANDARD.decode(b.trim()).ok());
        let stamp = bytes.and_then(|b| clean_photo(&b).ok()).and_then(|png| write_photo(career_dir, &png).ok());
        match stamp {
            Some(s) => {
                written.extend(photo_file(career_dir, &s));
                m.insert("photo".into(), json!(s));
            }
            None => {
                m.remove("photo");
            }
        }
    }
    written
}

/// Photos named in `c` that `to_dir` doesn't have, copied from `from_dir` (a career made from another:
/// the era's veteran keeps his face, STAB-C1); a stamp whose file isn't there either goes, so no
/// portrait ever points at nothing. Returns the files written
pub fn carry_photos(c: &mut Career, from_dir: &Path, to_dir: &Path) -> Vec<PathBuf> {
    let people: Vec<String> = c.players.iter().map(|p| p.id.clone()).chain(std::iter::once(YOU.to_string())).collect();
    let mut written = Vec::new();
    for who in people {
        let stamp = photo_of(c, &who);
        if stamp.is_empty() {
            continue;
        }
        let (Some(to), Some(from)) = (photo_file(to_dir, &stamp), photo_file(from_dir, &stamp)) else { continue };
        if to.is_file() {
            continue;
        }
        let ok = std::fs::read(&from).ok().is_some_and(|png| std::fs::create_dir_all(photo_dir(to_dir)).is_ok() && crate::sys::write_atomic(&to, &png).is_ok());
        if ok {
            written.push(to);
        } else if let Some(m) = looks_mut(c, &who) {
            m.remove("photo");
        }
    }
    written
}

// ---- the model on each side -------------------------------------------------------------------

/// A model folder's name as gm_scrim takes it (lsc_model_ok): a-z, 0-9 and _, at most 31
pub fn plain_model(n: &str) -> bool {
    (1..=31).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// The stock models of a side for the career's game (Condition Zero adds spetsnaz and militia)
pub fn stock(c: &Career, side: &str) -> Vec<&'static str> {
    use crate::tools::playerskins::{CT_MODELS, T_MODELS};
    let cz = c.game == "czero";
    (if side == "ct" { CT_MODELS } else { T_MODELS }).iter().copied().filter(|m| cz || !matches!(*m, "spetsnaz" | "militia")).collect()
}

/// A folder of models/player/ that's someone's custom model (not a stock one, nor one the app writes
/// under its own names: a clan's "lsc", a skin's "lss", a server's "ls<number>")
fn custom_folder(n: &str) -> bool {
    let ours = n.starts_with("lsc") || n.starts_with("lss") || n.strip_prefix("ls").is_some_and(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit()));
    plain_model(n) && !ours && n != "vip" && !crate::tools::weaponskins::PLAYERS.iter().any(|(s, _, _)| *s == n)
}

/// A pick as a career file may hold it
fn valid_pick(p: &str) -> bool {
    if let Some(n) = p.strip_prefix("custom:") {
        return plain_model(n);
    }
    if let Some(id) = p.strip_prefix("skin:") {
        return crate::tools::weaponskins::valid_id(id);
    }
    crate::tools::weaponskins::PLAYERS.iter().any(|(s, _, t)| *s == p && *t != "vip")
}

fn clean_models(m: &mut Map<String, Value>) {
    let Some(models) = m.get_mut("models").and_then(Value::as_object_mut) else {
        m.remove("models");
        return;
    };
    models.retain(|side, v| SIDES.contains(&side.as_str()) && v["pick"].as_str().is_some_and(valid_pick) && v["model"].as_str().is_some_and(plain_model));
}

/// A person's pick on a side ("" for Automatic)
pub fn pick_of(c: &Career, who: &str, side: &str) -> String {
    looks_of(c, who).and_then(|m| m.get("models")).and_then(|v| v[side]["pick"].as_str()).filter(|p| valid_pick(p)).unwrap_or("").to_string()
}

/// The custom models in a game folder: (folder, its file's path in the game)
fn custom_models(game_dir: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(game_dir.join("models/player"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().to_str()?.to_string();
            (custom_folder(&n) && e.path().join(format!("{n}.mdl")).is_file()).then_some(n)
        })
        .collect();
    out.sort();
    out
}

fn label_of(model: &str) -> String {
    crate::tools::weaponskins::PLAYERS.iter().find(|(s, _, _)| *s == model).map(|(_, l, _)| l.to_string()).unwrap_or_else(|| model.to_string())
}

/// What can be picked on each side: {"ct": [...], "t": [...]}, each {value, label, kind: stock | custom |
/// skin, model: the folder to draw}. With no game (the page on a computer without it): the stock ones.
pub fn options(g: Option<&crate::game::Game>, c: &Career) -> Value {
    let mut out = Map::new();
    let custom = g.map(|g| custom_models(&g.dir)).unwrap_or_default();
    let skins = g.map(crate::tools::playerskins::player_skins).unwrap_or_default();
    for side in SIDES {
        let mut list: Vec<Value> = stock(c, side).into_iter().map(|m| json!({"value": m, "label": label_of(m), "kind": "stock", "model": m})).collect();
        for (id, name, base) in &skins {
            if crate::servercontent::class_team(base) != Some(side) || (c.game != "czero" && matches!(base.as_str(), "spetsnaz" | "militia")) {
                continue;
            }
            let baked = crate::tools::playerskins::skin_model_name(id);
            let model = if g.is_some_and(|g| g.dir.join(format!("models/player/{baked}/{baked}.mdl")).is_file()) { baked } else { base.clone() };
            list.push(json!({"value": format!("skin:{id}"), "label": name, "kind": "skin", "base": base, "model": model}));
        }
        list.extend(custom.iter().map(|n| json!({"value": format!("custom:{n}"), "label": n, "kind": "custom", "model": n})));
        out.insert(side.into(), Value::Array(list));
    }
    Value::Object(out)
}

/// Makes a pick ready in each game folder and says which model it is: a stock one as it is, a custom one
/// copied where it isn't there yet (a co-op night's server), a skin written under its own name. An error
/// when it can't be worn (it isn't installed any more, or it's for the other side).
pub fn ready(g: Option<&crate::game::Game>, c: &Career, pick: &str, side: &str, game_dirs: &[&Path]) -> Result<String, String> {
    let gone = || crate::i18n::Msg::new("looks.modelGone", "That model isn't installed any more.").en();
    if let Some(n) = pick.strip_prefix("custom:") {
        let g = g.ok_or_else(gone)?;
        if !plain_model(n) {
            return Err(gone());
        }
        let dir = g.dir.join("models/player").join(n);
        let main = dir.join(format!("{n}.mdl"));
        if !main.is_file() {
            return Err(gone());
        }
        // (with its texture file, when it has one: …T.mdl)
        let tex = [format!("{n}T.mdl"), format!("{n}t.mdl")].into_iter().map(|f| dir.join(f)).find(|p| p.is_file());
        for d in game_dirs {
            for f in std::iter::once(&main).chain(tex.iter()) {
                let rel = format!("models/player/{n}/{}", f.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default());
                let dest = d.join(&rel);
                if dest.is_file() {
                    continue;
                }
                let r = dest.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::copy(f, &dest).map(|_| ()));
                r.map_err(|e| crate::i18n::Msg::new("tools.doctor.couldntCopy", "Couldn't copy {{path}}: {{reason}}").arg("path", &rel).arg("reason", &e).en())?;
            }
        }
        return Ok(n.to_string());
    }
    if let Some(id) = pick.strip_prefix("skin:") {
        let g = g.ok_or_else(gone)?;
        if !crate::tools::weaponskins::skin_path(g, id).is_ok_and(|p| p.is_file()) {
            return Err(gone());
        }
        let (name, s) = crate::tools::playerskins::write_skin_model(g, id, game_dirs)?;
        if s != side {
            return Err(crate::i18n::Msg::new("looks.modelOtherSide", "That model is for the other side.").en());
        }
        return Ok(name);
    }
    if stock(c, side).contains(&pick) {
        return Ok(pick.to_string());
    }
    Err(if crate::tools::weaponskins::PLAYERS.iter().any(|(s, _, _)| *s == pick) { crate::i18n::Msg::new("looks.modelOtherSide", "That model is for the other side.").en() } else { gone() })
}

/// Sets a person's model on a side ("" or "auto": Automatic). The pick is made ready in the player's own
/// game first (a skin written, so the page draws it), and refused when it can't be worn.
pub fn set_model(g: Option<&crate::game::Game>, c: &mut Career, who: &str, side: &str, pick: &str) -> Result<(), String> {
    if !SIDES.contains(&side) {
        return Err(crate::i18n::Msg::new("looks.badSide", "A model is for the CT side or the T side.").en());
    }
    if !here(c, who) {
        return Err(no_one());
    }
    if pick.is_empty() || pick == "auto" {
        let m = looks_mut(c, who).ok_or_else(no_one)?;
        if let Some(models) = m.get_mut("models").and_then(Value::as_object_mut) {
            models.remove(side);
            if models.is_empty() {
                m.remove("models");
            }
        }
        return Ok(());
    }
    if !valid_pick(pick) {
        return Err(crate::i18n::Msg::new("looks.modelGone", "That model isn't installed any more.").en());
    }
    let dirs: Vec<&Path> = g.map(|g| g.dir.as_path()).into_iter().collect();
    let model = ready(g, c, pick, side, &dirs)?;
    let m = looks_mut(c, who).ok_or_else(no_one)?;
    let models = m.entry("models").or_insert_with(|| json!({}));
    if !models.is_object() {
        *models = json!({});
    }
    models[side] = json!({"pick": pick, "model": model});
    Ok(())
}

/// career_match.ini's look lines for tonight (night.rs write_night): "look=<name in the game>,<ct>,<t>" for
/// each player with a model of his own on a side, "lookyou=<ct>,<t>" for you; each model made ready in
/// the night's game folders. A pick that can't be worn is Automatic tonight, with a note (who, the side,
/// why) for the journal.
pub fn night_lines(g: Option<&crate::game::Game>, c: &Career, players: &[&Player], game_dirs: &[&Path]) -> (Vec<String>, Vec<Value>) {
    let mut lines = Vec::new();
    let mut notes = Vec::new();
    let mut used: Vec<String> = Vec::new();
    let mut people: Vec<(String, String)> = players.iter().map(|p| (p.id.clone(), super::clan::game_name(c, p))).collect();
    people.push((YOU.to_string(), String::new()));
    for (who, name) in people {
        let mut got = ["".to_string(), "".to_string()];
        for (i, side) in SIDES.iter().enumerate() {
            let pick = pick_of(c, &who, side);
            if pick.is_empty() {
                continue;
            }
            match ready(g, c, &pick, side, game_dirs) {
                Ok(m) if used.contains(&m) || used.len() < NIGHT_MODELS => {
                    if !used.contains(&m) {
                        used.push(m.clone());
                    }
                    got[i] = m;
                }
                Ok(_) => notes.push(json!({"who": who, "side": side, "pick": pick, "why": "too many models tonight"})),
                Err(e) => notes.push(json!({"who": who, "side": side, "pick": pick, "why": e})),
            }
        }
        if got.iter().all(|m| m.is_empty()) {
            continue;
        }
        // (a name with a comma would split the line: the game's names never have one, safe_name)
        if who == YOU {
            lines.push(format!("lookyou={},{}", got[0], got[1]));
        } else if !name.is_empty() && !name.contains(',') {
            lines.push(format!("look={name},{},{}", got[0], got[1]));
        }
    }
    (lines, notes)
}

// ---- the voice --------------------------------------------------------------------------------

/// The language a Career player chats in on a night (the match mode's gm_botlang settings, the app's
/// language for "auto"): a smartchat::lang code
pub fn chat_lang(g: Option<&crate::game::Game>, c: &Career, p: &Player) -> &'static str {
    let get = |k: &str| g.and_then(|g| crate::app_api::effective(g, crate::scrim::MODE, k)).unwrap_or_default();
    let mix = get("gm_botlang_mix").trim().parse::<f32>().unwrap_or(0.0) as i32;
    crate::botvoice::chat_lang(&super::clan::game_name(c, p), get("gm_botlang").trim(), mix, get("gm_botlang_other").trim(), &crate::smartchat::reply::app_lang())
}

/// The voices that fit a person, for the page: {installed, lang (the code), sex, voices: [ids]}
pub fn voices_for(g: Option<&crate::game::Game>, c: &Career, who: &str) -> Value {
    let Some(p) = c.player(who) else { return json!({"installed": false, "voices": []}) };
    let cast = crate::botvoice::pack::list();
    let natives = crate::botvoice::pack::natives();
    let lang = chat_lang(g, c, p);
    let sex = super::people::gender(p);
    let age = crate::botvoice::age_band(&p.traits, Some(p.age));
    let fit: Vec<&str> = crate::botvoice::fitting(&cast, &natives, sex, lang, age, Some(p.age)).into_iter().map(|v| v.id.as_str()).collect();
    json!({"installed": !cast.is_empty(), "lang": lang, "langName": crate::smartchat::lang::english_name(lang), "sex": sex, "age": age.map(|a| crate::botvoice::AGES[a]), "voices": fit})
}

/// Sets a Career player's voice ("" or "auto": Automatic, the game picks one by his name). Only one of
/// his sex that the pack has; one of another chat language's cast is refused too.
pub fn set_voice(g: Option<&crate::game::Game>, c: &mut Career, who: &str, voice: &str) -> Result<(), String> {
    if who == YOU {
        return Err(crate::i18n::Msg::new("looks.youNoVoice", "Your voice is your own: it's your microphone.").en());
    }
    let p = c.player(who).ok_or_else(no_one)?;
    if voice.is_empty() || voice == "auto" {
        c.player_mut(who).ok_or_else(no_one)?.extra.remove("voice");
        return Ok(());
    }
    if !super::budget::valid_voice(voice) {
        return Err(crate::i18n::Msg::new("looks.voiceGone", "That voice isn't in the voice pack.").en());
    }
    let cast = crate::botvoice::pack::list();
    let natives = crate::botvoice::pack::natives();
    let v = cast.iter().find(|v| v.id == voice).ok_or_else(|| crate::i18n::Msg::new("looks.voiceGone", "That voice isn't in the voice pack.").en())?;
    if v.sex != super::people::gender(p) {
        return Err(crate::i18n::Msg::new("looks.voiceOtherSex", "That voice doesn't fit: pick one of the same sex.").en());
    }
    let lang = chat_lang(g, c, p);
    let age = crate::botvoice::age_band(&p.traits, Some(p.age));
    if !crate::botvoice::fitting(&cast, &natives, &v.sex, lang, None, None).iter().any(|x| x.id == voice) {
        return Err(crate::i18n::Msg::new("looks.voiceOtherLang", "That voice doesn't speak the language this player chats in.").en());
    }
    if !crate::botvoice::fitting(&cast, &natives, &v.sex, lang, age, Some(p.age)).iter().any(|x| x.id == voice) {
        return Err(crate::i18n::Msg::new("looks.voiceOtherAge", "That voice doesn't fit this player's age.").en());
    }
    c.player_mut(who).ok_or_else(no_one)?.extra.insert("voice".into(), json!(voice));
    Ok(())
}

/// Sets a Career player's mic spam: "never", "music", "sound", or "" / "auto" (by personality). Not yours:
/// your mic is your own.
pub fn set_micspam(c: &mut Career, who: &str, v: &str) -> Result<(), String> {
    if who == YOU {
        return Err(crate::i18n::Msg::new("looks.youNoVoice", "Your voice is your own: it's your microphone.").en());
    }
    let p = c.player_mut(who).ok_or_else(no_one)?;
    if v.is_empty() || v == "auto" {
        p.extra.remove("micspam");
        return Ok(());
    }
    if !crate::tools::people::MICSPAM.contains(&v) {
        return Err(crate::i18n::Msg::new("looks.badMicspam", "Mic spam is By personality, Never, Music or Sound clips.").en());
    }
    p.extra.insert("micspam".into(), json!(v));
    Ok(())
}

/// A Career player's mic spam as set ("" by personality; anything else a file brought is ignored)
pub fn micspam_of(p: &Player) -> &str {
    p.extra.get("micspam").and_then(|v| v.as_str()).filter(|v| crate::tools::people::MICSPAM.contains(v)).unwrap_or("")
}

/// The page's Looks for one person: what's set, what can be picked, and which picks can't be worn now
pub fn view(g: Option<&crate::game::Game>, c: &Career, who: &str) -> Result<Value, String> {
    if !here(c, who) {
        return Err(no_one());
    }
    let opts = options(g, c);
    let mut picks = Map::new();
    let mut missing = Map::new();
    for side in SIDES {
        let pick = pick_of(c, who, side);
        let there = pick.is_empty() || opts[side].as_array().is_some_and(|l| l.iter().any(|o| o["value"] == json!(pick)));
        missing.insert(side.into(), json!(!there));
        picks.insert(side.into(), json!(pick));
    }
    let voice = if who == YOU { Value::Null } else { voices_for(g, c, who) };
    let set_voice = c.player(who).and_then(|p| p.extra.get("voice")).cloned().unwrap_or(json!(""));
    let micspam = if who == YOU { Value::Null } else { json!(c.player(who).map(micspam_of).unwrap_or("")) };
    Ok(json!({"ok": true, "who": who, "photo": photo_of(c, who), "models": picks, "missing": missing, "options": opts, "voice": set_voice, "voices": voice, "micspam": micspam, "photoSide": PHOTO_SIDE}))
}

// ---- the routes ---------------------------------------------------------------------------------

use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::{Path as UrlPath, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};

/// The body a photo comes in at most: the picture's base64 and the rest
const LOOKS_BODY: usize = PHOTO_MAX * 4 / 3 + (64 << 10);

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/career/:id/looks", get(api_looks).post(api_set_looks).layer(axum::extract::DefaultBodyLimit::max(LOOKS_BODY)))
        .route("/api/career/:id/photo/:name", get(api_photo))
}

#[derive(serde::Deserialize)]
struct WhoQ {
    #[serde(default)]
    who: String,
}

/// The game a career's looks are worked out in: the player's own, when it's the career's
fn game(st: &Shared, c: &Career) -> Option<std::sync::Arc<crate::game::Game>> {
    super::game_for(st, c).ok()
}

/// One person's Looks (view): GET /api/career/:id/looks?who=<player id or "you">
async fn api_looks(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, Query(q): Query<WhoQ>) -> super::Reply {
    if !from_panel(&headers) {
        return super::forbidden();
    }
    super::blocking(move || {
        let c = match super::load(&id) {
            Ok(c) => c,
            Err(e) => return super::err(e),
        };
        let g = game(&st, &c);
        match view(g.as_deref(), &c, &q.who) {
            Ok(v) => super::ok(v),
            Err(e) => super::err(e),
        }
    })
    .await
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct LooksReq {
    who: String,
    /// a new photo: the picture's bytes as base64 (a data URL is fine)
    photo: Option<String>,
    /// back to the default picture
    #[serde(rename = "clearPhoto")]
    clear_photo: bool,
    /// a model on a side ("ct" or "t"): a pick from the options, or "" / "auto"
    side: Option<String>,
    model: Option<String>,
    /// a voice id, or "" / "auto"
    voice: Option<String>,
    /// mic spam: "never", "music", "sound", or "" / "auto" (by personality)
    micspam: Option<String>,
}

/// Changes one person's looks: the career's view back, with `looks` (view) for them
async fn api_set_looks(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<LooksReq>) -> super::Reply {
    use base64::Engine;
    if !from_panel(&headers) {
        return super::forbidden();
    }
    super::blocking(move || {
        let _l = super::LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match super::load_open(&id) {
            Ok(c) => c,
            Err(e) => return super::err(e),
        };
        let g = game(&st, &c);
        let dir = super::save::dir(&c.id);
        let who = req.who.clone();
        let r = (|| -> Result<&'static str, String> {
            if let Some(b64) = &req.photo {
                let b64 = b64.split_once("base64,").map_or(b64.as_str(), |(_, b)| b);
                let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim()).map_err(|_| crate::i18n::Msg::new("looks.photoNotPicture", "That file isn't a PNG, JPG or WebP picture.").en())?;
                set_photo(&mut c, &dir, &who, &bytes)?;
                return Ok("photo");
            }
            if req.clear_photo {
                clear_photo(&mut c, &dir, &who)?;
                return Ok("photo");
            }
            if let (Some(side), Some(model)) = (&req.side, &req.model) {
                set_model(g.as_deref(), &mut c, &who, side, model)?;
                return Ok("model");
            }
            if let Some(v) = &req.voice {
                set_voice(g.as_deref(), &mut c, &who, v)?;
                return Ok("voice");
            }
            if let Some(v) = &req.micspam {
                set_micspam(&mut c, &who, v)?;
                return Ok("micspam");
            }
            Err(crate::i18n::Msg::new("looks.nothing", "Nothing to change.").en())
        })();
        let what = match r {
            Ok(w) => w,
            Err(e) => return super::err(e),
        };
        super::save::journal(&dir, json!({"at": super::now(), "what": "looks", "who": who, "change": what}));
        if let Err(e) = super::save::save_to(&dir, &c) {
            return super::err(e);
        }
        let mut v = super::view(&c, None);
        v["looks"] = view(g.as_deref(), &c, &who).unwrap_or(Value::Null);
        super::ok(v)
    })
    .await
}

/// A kept photo (GET /api/career/:id/photo/<stamp>.png): a plain picture, so the page's <img> and the
/// phone page show it. Its name is its bytes' stamp, so it never changes under that name.
async fn api_photo(UrlPath((id, name)): UrlPath<(String, String)>) -> axum::response::Response {
    use axum::response::IntoResponse;
    let not_found = || (StatusCode::NOT_FOUND, "not found").into_response();
    let Some(stamp) = name.strip_suffix(".png") else { return not_found() };
    if !super::save::valid_id(&id) {
        return not_found();
    }
    let Some(path) = photo_file(&super::save::dir(&id), stamp) else { return not_found() };
    match tokio::task::spawn_blocking(move || crate::caps::read_file(&path, "photo", PHOTO_MAX as u64)).await {
        Ok(Ok(d)) => ([(axum::http::header::CONTENT_TYPE, "image/png"), (axum::http::header::CACHE_CONTROL, "max-age=86400"), (axum::http::header::X_CONTENT_TYPE_OPTIONS, "nosniff")], d).into_response(),
        _ => not_found(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbaImage::from_fn(w, h, |x, y| image::Rgba([(x % 256) as u8, (y % 256) as u8, 90, 255]));
        let mut out = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img).write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    fn career() -> Career {
        let mut c = super::super::new_career("looks-test", "cstrike", 1);
        if c.players.is_empty() {
            c.players.push(Player { id: "p1".into(), name: "Vex".into(), clan: c.clan.id.clone(), ..Default::default() });
        }
        c
    }

    /// Soak S-05: importing a career with no looks of yours keeps it without them (no empty "you")
    #[test]
    fn importing_photos_adds_no_empty_you() {
        let mut c = career();
        c.extra.remove("you");
        let before = c.clone();
        let dir = std::env::temp_dir().join(format!("ls-persona-s05-{}", std::process::id()));
        import_photos(&dir, &mut c, &serde_json::json!({}));
        assert!(c.extra.get("you").is_none());
        assert_eq!(c, before);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mic_spam_is_set_saved_loaded_and_goes_with_the_file() {
        let mut c = career();
        let who = c.players[0].id.clone();
        assert!(set_micspam(&mut c, YOU, "music").is_err(), "your mic is your own");
        assert!(set_micspam(&mut c, &who, "always").unwrap_err().contains("Mic spam is"));
        set_micspam(&mut c, &who, "sound").unwrap();
        assert_eq!(micspam_of(c.player(&who).unwrap()), "sound");
        assert_eq!(view(None, &c, &who).unwrap()["micspam"], "sound");
        // (saved and loaded back)
        let d = std::env::temp_dir().join(format!("ls-looks-micspam-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        super::super::save::save_to(&d, &c).unwrap();
        let (back, _) = super::super::save::load_from(&d).unwrap();
        assert_eq!(micspam_of(back.player(&who).unwrap()), "sound");
        // (a career file out and in again, and a player's own card)
        let file = super::super::save::export(&d, &back).to_string();
        let (again, _) = super::super::save::import(&file, "c-again").unwrap();
        assert_eq!(micspam_of(again.player(&who).unwrap()), "sound");
        let card = super::super::rosters::player_file(again.player(&who).unwrap());
        assert_eq!(card.micspam, "sound");
        let json = serde_json::to_string(&card).unwrap();
        assert!(json.contains("\"micspam\":\"sound\""), "{json}");
        // (back to by personality: nothing kept, nothing on the card)
        set_micspam(&mut c, &who, "auto").unwrap();
        assert_eq!(micspam_of(c.player(&who).unwrap()), "");
        assert!(!serde_json::to_string(&super::super::rosters::player_file(c.player(&who).unwrap())).unwrap().contains("micspam"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn photos_are_squares_of_at_most_256_kept_as_png() {
        let out = clean_photo(&png(900, 500)).unwrap();
        let img = image::load_from_memory(&out).unwrap();
        assert_eq!((img.width(), img.height()), (256, 256));
        assert_eq!(image::guess_format(&out).unwrap(), image::ImageFormat::Png);
        // a small one stays its size (square)
        let img = image::load_from_memory(&clean_photo(&png(100, 60)).unwrap()).unwrap();
        assert_eq!((img.width(), img.height()), (60, 60));
    }

    #[test]
    fn what_isnt_a_picture_is_refused_in_plain_words() {
        assert!(clean_photo(b"GIF89a....").unwrap_err().contains("isn't a PNG, JPG or WebP"));
        assert!(clean_photo(b"<svg xmlns='http://www.w3.org/2000/svg'/>").unwrap_err().contains("isn't a PNG"));
        assert!(clean_photo(&vec![0u8; PHOTO_MAX + 1]).unwrap_err().contains("too big"));
        // a PNG header with nothing behind it
        let mut bad = png(20, 20);
        bad.truncate(40);
        assert!(clean_photo(&bad).unwrap_err().contains("Couldn't read"));
        assert!(clean_photo(&png(8, 8)).unwrap_err().contains("too small"));
    }

    #[test]
    fn a_photo_is_set_kept_in_the_career_folder_and_goes_with_the_file() {
        let d = std::env::temp_dir().join(format!("ls-looks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let mut c = career();
        let who = c.players[0].id.clone();
        set_photo(&mut c, &d, &who, &png(300, 300)).unwrap();
        set_photo(&mut c, &d, YOU, &png(64, 64)).unwrap();
        let s = photo_of(&c, &who);
        assert!(valid_stamp(&s) && photo_file(&d, &s).unwrap().is_file());
        assert_eq!(stamps(&c).len(), 2);
        // a new one replaces it: the old file goes
        set_photo(&mut c, &d, &who, &png(200, 120)).unwrap();
        assert!(!photo_file(&d, &s).unwrap().exists());
        // the career file carries them, and they come back on import (made again)
        let photos = export_photos(&d, &c);
        assert_eq!(photos.as_object().unwrap().len(), 2);
        let d2 = d.join("other");
        let mut c2 = c.clone();
        import_photos(&d2, &mut c2, &photos);
        assert!(photo_file(&d2, &photo_of(&c2, &who)).unwrap().is_file());
        // a file without them (or with something that isn't a picture): the default picture
        let mut c3 = c.clone();
        import_photos(&d.join("third"), &mut c3, &json!({photo_of(&c, YOU): "PHN2Zz4="}));
        assert!(photo_of(&c3, YOU).is_empty() && photo_of(&c3, &who).is_empty());
        clear_photo(&mut c, &d, &who).unwrap();
        assert!(photo_of(&c, &who).is_empty() && stamps(&c).len() == 1);
        assert!(set_photo(&mut c, &d, "nobody", &png(30, 30)).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn models_are_picked_per_side_and_named_for_the_game() {
        let mut c = career();
        let who = c.players[0].id.clone();
        set_model(None, &mut c, &who, "ct", "gign").unwrap();
        assert!(set_model(None, &mut c, &who, "t", "gign").unwrap_err().contains("other side"));
        assert!(set_model(None, &mut c, &who, "t", "militia").is_err(), "Counter-Strike 1.6 has no militia");
        assert!(set_model(None, &mut c, &who, "t", "custom:zombie").unwrap_err().contains("isn't installed"));
        set_model(None, &mut c, YOU, "t", "leet").unwrap();
        assert_eq!(pick_of(&c, &who, "ct"), "gign");
        let p = c.players[0].clone();
        let (lines, notes) = night_lines(None, &c, &[&p], &[]);
        assert_eq!(lines, vec![format!("look={},gign,", super::super::clan::game_name(&c, &p)), "lookyou=,leet".to_string()]);
        assert!(notes.is_empty());
        // a pick that's gone since (a custom model removed): Automatic tonight, with a note
        c.players[0].extra.insert("models".into(), json!({"t": {"pick": "custom:gone", "model": "gone"}}));
        let p = c.players[0].clone();
        let (lines, notes) = night_lines(None, &c, &[&p], &[]);
        assert_eq!(lines, vec!["lookyou=,leet".to_string()]);
        assert_eq!(notes.len(), 1);
        set_model(None, &mut c, YOU, "t", "auto").unwrap();
        assert!(pick_of(&c, YOU, "t").is_empty());
        // a career file's picks: only ours
        let mut m: Map<String, Value> = serde_json::from_value(json!({"models": {"ct": {"pick": "../x", "model": "x"}, "t": {"pick": "leet", "model": "leet"}, "vip": {"pick": "vip", "model": "vip"}}})).unwrap();
        clean_models(&mut m);
        assert_eq!(m["models"], json!({"t": {"pick": "leet", "model": "leet"}}));
    }

    #[test]
    fn a_co_op_nights_stage_gets_the_custom_models_it_names() {
        // (a co-op night's files are made in a stage folder and carried to the hidden server: coop/nights.rs)
        let root = std::env::temp_dir().join(format!("ls-looks-coop-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let model = root.join("cstrike/models/player/zzguy");
        std::fs::create_dir_all(&model).unwrap();
        std::fs::write(model.join("zzguy.mdl"), b"IDST model").unwrap();
        std::fs::write(model.join("zzguyT.mdl"), b"IDST textures").unwrap();
        let stage = root.join("stage");
        std::fs::create_dir_all(&stage).unwrap();
        let g = crate::game::Game::with_app_dir(&root, "cstrike", &crate::sys::app_dir());
        let mut c = career();
        let who = c.players[0].id.clone();
        // (listed for both sides, picked here for T)
        let opts = options(Some(&g), &c);
        assert!(opts["ct"].as_array().unwrap().iter().chain(opts["t"].as_array().unwrap()).filter(|o| o["value"] == json!("custom:zzguy")).count() == 2, "{opts}");
        set_model(Some(&g), &mut c, &who, "t", "custom:zzguy").unwrap();
        let p = c.players[0].clone();
        let (lines, notes) = night_lines(Some(&g), &c, &[&p], &[stage.as_path()]);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(lines, vec![format!("look={},,zzguy", super::super::clan::game_name(&c, &p))]);
        assert_eq!(std::fs::read(stage.join("models/player/zzguy/zzguy.mdl")).unwrap(), b"IDST model");
        assert!(stage.join("models/player/zzguy/zzguyT.mdl").is_file(), "its texture file too");
        // removed from the game since: Automatic tonight, with a note
        std::fs::remove_dir_all(&model).unwrap();
        let (lines, notes) = night_lines(Some(&g), &c, &[&p], &[root.join("stage2").as_path()]);
        assert!(lines.is_empty() && notes.len() == 1, "{lines:?} {notes:?}");
        assert!(!options(Some(&g), &c)["t"].as_array().unwrap().iter().any(|o| o["value"] == json!("custom:zzguy")));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The in-game check's files (run by hand on a test server copy): LS_LOOKS_GAME is the copy's folder (with
    /// cstrike/ and models/player/lookstest/lookstest.mdl, a custom model); writes a short scrim's files into it
    /// with models of their own on both sides for one of yours, one of theirs and you, and a voice for one
    #[test]
    #[ignore]
    fn looks_night_files() {
        let root = PathBuf::from(std::env::var("LS_LOOKS_GAME").expect("LS_LOOKS_GAME"));
        let g = crate::game::Game::with_app_dir(&root, "cstrike", &crate::sys::app_dir());
        let mut c = super::super::new_career("looks-night", "cstrike", 1);
        let mut n = c.nights.iter().find(|n| n.kind == "scrim").cloned().unwrap_or_else(|| c.nights[0].clone());
        n.maxrounds = 2;
        n.knife = false;
        n.overtime = false;
        n.playall = true;
        let (a, b) = {
            let [home, away] = super::super::night::lineup(&c, &n);
            (home[0].id.clone(), away[0].id.clone())
        };
        set_model(Some(&g), &mut c, &a, "ct", "sas").unwrap();
        set_model(Some(&g), &mut c, &a, "t", "custom:lookstest").unwrap();
        set_model(Some(&g), &mut c, &b, "ct", "gign").unwrap();
        set_model(Some(&g), &mut c, &b, "t", "arctic").unwrap();
        set_model(Some(&g), &mut c, YOU, "ct", "gsg9").unwrap();
        set_model(Some(&g), &mut c, YOU, "t", "leet").unwrap();
        let voice = std::env::var("LS_LOOKS_VOICE").unwrap_or_else(|_| "lk_m22".into());
        c.player_mut(&a).unwrap().extra.insert("voice".into(), json!(voice));
        let (id, _) = super::super::night::write_night(Some(&g), &g.dir, &g.data, &c, &n).unwrap();
        println!("MATCH {id}");
        for who in [&a, &b] {
            let p = c.player(who).unwrap();
            println!("NAME {} {}", who, super::super::clan::game_name(&c, p));
        }
    }

    #[test]
    fn custom_folders_are_someone_elses_models_only() {
        for ok in ["zombie", "leet2", "my_guy"] {
            assert!(custom_folder(ok), "{ok}");
        }
        for no in ["gign", "vip", "lscbhgign", "lss1a2b3c4d", "ls9000001", "Zombie", "a-b", ""] {
            assert!(!custom_folder(no), "{no}");
        }
    }
}
