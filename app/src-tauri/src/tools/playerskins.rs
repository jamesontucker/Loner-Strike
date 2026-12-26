//! Stickers placed by code (Skin Studio 2.0): ready-made places on a model, Career's clan
//! patches, and saved skins made without the editor (Career's earned looks).
//!
//! Places are found on the model itself, so they fit every player model (CS 1.6 and Condition
//! Zero) and any weapon: on a player, a ray towards the chest or back bone (Bip01 Spine2) from in
//! front or behind, or towards the left upper arm from its outer side, in the pose the editor
//! shows (sequence 0, frame 0); on a weapon, a ray at the middle of its bounds from either side.
//! The first surface the ray meets is where the sticker goes, facing back along the ray.
//!
//! Career nights (career/night.rs) call `write_clan_model`: a stock player model with the clan's
//! logo on it, under its own name (models/player/lsc<tag><model>/…), written into the player's
//! game and the night's server alike, so both have the same file (the HL25 model sync only
//! concerns stock names; these never are). Career's gm_scrim precaches them and sets them by clan
//! and team.

#![allow(dead_code)] // (the Career calls land with career-120)

use super::weaponskins::{self as ws, Sticker, Target, PLAYERS};
use crate::goldsrc::decal::{self, Place};
use crate::goldsrc::mdl;
use serde_json::{json, Value};
use std::path::Path;

/// A ready-made place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Chest,
    Back,
    Arm,
    WeaponSide,
    WeaponSideOther,
}
/// Career's name for the places on a player.
pub type PatchSpot = Spot;

impl Spot {
    pub fn parse(s: &str) -> Option<Spot> {
        Some(match s {
            "chest" => Spot::Chest,
            "back" => Spot::Back,
            "arm" => Spot::Arm,
            "side" => Spot::WeaponSide,
            "other-side" => Spot::WeaponSideOther,
            _ => return None,
        })
    }
    /// The sticker's width there, in model units (a player is about 72 tall).
    fn width(self) -> f32 {
        match self {
            Spot::Chest => 7.0,
            Spot::Back => 10.0,
            Spot::Arm => 4.0,
            _ => 0.0,
        }
    }
}

pub const CT_MODELS: &[&str] = &["urban", "gsg9", "sas", "gign", "spetsnaz"];
pub const T_MODELS: &[&str] = &["terror", "leet", "arctic", "guerilla", "militia"];

/// Bone positions in the pose the editor shows.
fn bone_at(m: &mdl::Model, names: &[&str]) -> Option<[f32; 3]> {
    let pose = m.pose(0, 0).unwrap_or_else(|_| m.rest());
    let mats = mdl::bone_matrices(&m.bones, &pose);
    for n in names {
        if let Some(i) = m.bones.iter().position(|b| b.name.eq_ignore_ascii_case(n)) {
            let t = mats.get(i)?;
            return Some([t[0][3], t[1][3], t[2][3]]);
        }
    }
    None
}

/// The first surface along a ray, as a place facing back along it (the face's own normal,
/// leaned towards the ray so one small slanted triangle doesn't tilt the sticker much).
fn hit(tris: &[decal::Tri], from: [f32; 3], dir: [f32; 3], width: f32) -> Option<Place> {
    let (_, p, n) = decal::raycast(tris, from, dir)?;
    let back = dir.map(|x| -x);
    let normal = decal::norm([n[0] + back[0] * 2.0, n[1] + back[1] * 2.0, n[2] + back[2] * 2.0]).unwrap_or(back);
    Some(Place { point: p, normal, angle: 0.0, width, height: width, mirror: false, opacity: 1.0 })
}

/// A ready-made place on a model (the sticker square; scale its height to the picture).
pub fn preset(m: &mdl::Model, spot: Spot) -> Option<Place> {
    let tris = decal::mesh_tris(m, 0);
    if tris.is_empty() {
        return None;
    }
    match spot {
        Spot::Chest | Spot::Back => {
            let c = bone_at(m, &["Bip01 Spine2", "Bip01 Spine1", "Bip01 Spine3", "Bip01 Spine"])?;
            let s = if spot == Spot::Chest { 1.0 } else { -1.0 };
            // a little below the bone's height for the chest (where a patch sits), the middle of the back
            let z = if spot == Spot::Chest { c[2] + 1.5 } else { c[2] };
            hit(&tris, [c[0] + 60.0 * s, c[1], z], [-s, 0.0, 0.0], spot.width())
        }
        Spot::Arm => {
            let a = bone_at(m, &["Bip01 L UpperArm"])?;
            let b = bone_at(m, &["Bip01 L Forearm"]).unwrap_or([a[0], a[1], a[2] - 10.0]);
            // a third of the way down the upper arm, from its outer side (left of the model is +y)
            let mid = [a[0] + (b[0] - a[0]) * 0.35, a[1] + (b[1] - a[1]) * 0.35, a[2] + (b[2] - a[2]) * 0.35];
            let axis = decal::norm(decal::sub(b, a)).unwrap_or([0.0, 0.0, -1.0]);
            let out = [0.0, 1.0, 0.0];
            let side = decal::sub(out, axis.map(|x| x * decal::dot(out, axis)));
            let d = decal::norm(side).filter(|_| decal::dot(side, side) > 0.1).unwrap_or([0.0, 0.0, 1.0]);
            hit(&tris, [mid[0] + d[0] * 40.0, mid[1] + d[1] * 40.0, mid[2] + d[2] * 40.0], d.map(|x| -x), spot.width())
        }
        Spot::WeaponSide | Spot::WeaponSideOther => {
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            for t in &tris {
                for p in &t.p {
                    for k in 0..3 {
                        lo[k] = lo[k].min(p[k]);
                        hi[k] = hi[k].max(p[k]);
                    }
                }
            }
            let c = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0];
            let size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
            // the gun's side faces along its thinnest way across (y when held, z lying on the ground)
            let long = (0..3).max_by(|a, b| size[*a].total_cmp(&size[*b])).unwrap_or(0);
            let side = (0..3).filter(|k| *k != long).min_by(|a, b| size[*a].total_cmp(&size[*b])).unwrap_or(1);
            let up = 3 - long - side;
            let s = if spot == Spot::WeaponSide { 1.0 } else { -1.0 };
            let w = (size[long] * 0.18).clamp(1.0, 12.0);
            // the middle, else a little forward, back, up or down (a gap in the gun)
            for (dl, du) in [(0.0, 0.0), (0.12, 0.0), (-0.12, 0.0), (0.0, 0.2), (0.0, -0.2), (0.25, 0.0), (-0.25, 0.0), (0.35, 0.1), (-0.35, 0.1)] {
                let mut from = c;
                from[long] += dl * size[long];
                from[up] += du * size[up];
                from[side] += (size[side] + 20.0) * s;
                let mut dir = [0.0; 3];
                dir[side] = -s;
                if let Some(p) = hit(&tris, from, dir, w) {
                    return Some(p);
                }
            }
            None
        }
    }
}

/// A logo PNG made into a sticker picture data URL (at most 1024 a side: a bigger one is shrunk).
fn sticker_png(png: &[u8]) -> Result<(String, u32, u32), String> {
    let img = image::load_from_memory_with_format(png, image::ImageFormat::Png).map_err(|_| crate::i18n::Msg::new("tools.playerSkins.logoIsntReadablePng", "That logo isn't a readable PNG.").en())?.to_rgba8();
    let img = if img.width().max(img.height()) > decal::MAX_IMAGE {
        image::DynamicImage::ImageRgba8(img).resize(decal::MAX_IMAGE, decal::MAX_IMAGE, image::imageops::FilterType::Triangle).to_rgba8()
    } else {
        img
    };
    if img.width() == 0 || img.height() == 0 {
        return Err(crate::i18n::Msg::new("tools.playerSkins.logoEmpty", "That logo is empty.").en().into());
    }
    Ok((ws::data_png(img.width(), img.height(), img.as_raw())?, img.width(), img.height()))
}

/// A sticker layer (the .lsskin form) for a picture at a place, `size` × the place's width.
fn layer_json(png_url: &str, w: u32, h: u32, place: &Place, size: f32, opacity: f32, name: &str) -> Value {
    let width = (place.width * size.clamp(0.1, 8.0)).max(0.05);
    json!({"kind": "image", "name": name, "png": png_url, "point": place.point, "normal": place.normal, "angle": place.angle,
           "width": width, "height": width * h as f32 / w.max(1) as f32, "mirror": false, "opacity": opacity.clamp(0.0, 1.0), "body": 0})
}

/// The name of a clan's patched copy of a stock player model: "lsc" + tag + model (at most 19
/// characters, inside gm_content's and cs_set_user_model's 31). Tag: 1 to 8 of a-z, 0-9.
pub fn clan_model_name(tag: &str, model: &str) -> Option<String> {
    let tag_ok = (1..=8).contains(&tag.len()) && tag.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    (tag_ok && PLAYERS.iter().any(|(n, _, _)| *n == model)).then(|| format!("lsc{tag}{model}"))
}

/// A stock player model's file with a logo on it at a place: the textures under the logo
/// rewritten in place, its sequences, bones and everything else exactly as they were.
pub fn clan_patch_bytes(base_mdl: &[u8], model: &str, logo_png: &[u8], spot: PatchSpot) -> Result<Vec<u8>, String> {
    if !PLAYERS.iter().any(|(n, _, _)| *n == model) {
        return Err(crate::i18n::Msg::new("tools.playerSkins.isntStockPlayerModel", "That isn't a stock player model.").en().into());
    }
    let m = mdl::Model::parse(base_mdl.to_vec()).map_err(|e| e.to_string())?;
    let place = preset(&m, spot).ok_or_else(|| crate::i18n::Msg::new("tools.playerSkins.couldntFindPlaceModel", "Couldn't find that place on the model.").en())?;
    let (url, w, h) = sticker_png(logo_png)?;
    let l = layer_json(&url, w, h, &place, 1.0, 1.0, "logo");
    let stickers: Vec<Sticker> = vec![ws::sticker_of(&ws::check_layer(&l)?)?];
    let mut skipped = Vec::new();
    ws::build_model_bytes(base_mdl.to_vec(), &ws::player_rel(model), &[], &stickers, true, &mut skipped)?.ok_or_else(|| crate::i18n::Msg::new("tools.playerSkins.logoDidntLandModel", "The logo didn't land on the model.").en())
}

/// Writes a clan's patched model (`clan_model_name`) into each game folder (the player's game and
/// the night's server: the same file in both), made from the player's own stock model. Nothing is
/// written when anything fails (Career then uses the stock model). Returns the model name.
pub fn write_clan_model(g: &crate::game::Game, tag: &str, model: &str, logo_png: &[u8], spot: PatchSpot, game_dirs: &[&Path]) -> Result<String, String> {
    let name = clan_model_name(tag, model).ok_or_else(|| crate::i18n::Msg::new("tools.playerSkins.clanTagModelIsnt", "That clan tag or model isn't usable.").en())?;
    let base = ws::base_file(g, &ws::player_rel(model), false).ok_or_else(|| crate::i18n::Msg::new("tools.playerSkins.playerModelIsntYour", "That player model isn't in your game.").en())?;
    let bytes = crate::goldsrc::read_capped(&base, "model file", mdl::MAX_MDL).map_err(|e| e.to_string())?;
    let out = clan_patch_bytes(&bytes, model, logo_png, spot)?;
    let rel = format!("models/player/{name}/{name}.mdl");
    let mut written = Vec::new();
    for d in game_dirs {
        let dest = d.join(&rel);
        // (the model's folder is Loner-Strike's: in the install record, so a full removal takes it)
        crate::setup::record::note_owned(d, &format!("models/player/{name}"));
        let r = dest.parent().map_or(Ok(()), std::fs::create_dir_all).map_err(|e| e.to_string()).and_then(|_| crate::sys::write_atomic(&dest, &out).map_err(|e| e.to_string()));
        if let Err(e) = r {
            for w in &written {
                let _ = std::fs::remove_file(w);
            }
            return Err(crate::i18n::Msg::new("tools.playerSkins.couldntWrite", "Couldn't write {{path}}: {{reason}}").arg("path", &rel).arg("reason", &e).en());
        }
        written.push(dest);
    }
    Ok(name)
}

/// Skin Studio's saved player skins that Career can put on a person: (skin id, its name, the stock
/// model it's made on). The VIP's isn't one (nobody plays the VIP's class).
pub fn player_skins(g: &crate::game::Game) -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String, i64)> = std::fs::read_dir(ws::store_dir(&g.app))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let id = p.file_name()?.to_str()?.strip_suffix(".lsskin")?.to_string();
            if !ws::valid_id(&id) {
                return None;
            }
            let s = ws::read_skin(&p).ok()?;
            let Some(Target::Player(model)) = ws::target_of(s["weapon"].as_str().unwrap_or("")) else { return None };
            crate::servercontent::class_team(&model)?;
            Some((id, s["name"].as_str().unwrap_or("").to_string(), model, s["created"].as_i64().unwrap_or(0)))
        })
        .collect();
    out.sort_by_key(|x| std::cmp::Reverse(x.3));
    out.into_iter().map(|(a, b, c, _)| (a, b, c)).collect()
}

/// The name a saved player skin is worn under on a Career night: "lss" and 8 hex digits of its id
/// (inside gm_scrim's and cs_set_user_model's limits; never a stock name, never a clan's "lsc").
pub fn skin_model_name(id: &str) -> String {
    let mut h: u32 = 0x811c9dc5;
    for b in id.bytes() {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    format!("lss{h:08x}")
}

/// Writes a saved player skin into each game folder under its own name (`skin_model_name`), made
/// from the game's original model of its class the way Skin Studio applies it (its textures and
/// stickers): a joining player downloads it like any model a server uses, and the stock files are
/// never touched. Returns (the model's name, its side: "ct" or "t"). Nothing is left half written.
pub fn write_skin_model(g: &crate::game::Game, id: &str, game_dirs: &[&Path]) -> Result<(String, &'static str), String> {
    let s = ws::read_skin(&ws::skin_path(g, id)?)?;
    let Some(Target::Player(model)) = ws::target_of(s["weapon"].as_str().unwrap_or("")) else { return Err(crate::i18n::Msg::new("tools.playerSkins.skinIsntPlayerSkin", "That skin isn't a player skin.").en().into()) };
    let side = crate::servercontent::class_team(&model).ok_or_else(|| crate::i18n::Msg::new("tools.playerSkins.vipsSkinCantWorn", "The VIP's skin can't be worn on a team.").en())?;
    let rel = ws::player_rel(&model);
    let base = ws::base_file(g, &rel, false).ok_or_else(|| crate::i18n::Msg::new("tools.playerSkins.skinsModelIsntYour", "That skin's model isn't in your game.").en())?;
    let bytes = crate::goldsrc::read_capped(&base, "model file", mdl::MAX_MDL).map_err(|e| e.to_string())?;
    let m = s["models"].as_array().into_iter().flatten().find(|m| m["path"].as_str().is_some_and(|p| p.eq_ignore_ascii_case(&rel)));
    let textures: Vec<&Value> = m.and_then(|m| m["textures"].as_array()).into_iter().flatten().collect();
    let stickers: Vec<Sticker> = m.and_then(|m| m["layers"].as_array()).into_iter().flatten().map(ws::sticker_of).collect::<Result<_, _>>()?;
    let mut skipped = Vec::new();
    let out = ws::build_model_bytes(bytes.clone(), &rel, &textures, &stickers, s["dither"].as_bool().unwrap_or(true), &mut skipped)?.unwrap_or(bytes);
    let name = skin_model_name(id);
    let dest_rel = format!("models/player/{name}/{name}.mdl");
    let mut written = Vec::new();
    for d in game_dirs {
        let dest = d.join(&dest_rel);
        // (the model's folder is Loner-Strike's: in the install record, so a full removal takes it)
        crate::setup::record::note_owned(d, &format!("models/player/{name}"));
        // (the same file already there: left as it is)
        if std::fs::read(&dest).ok().as_deref() == Some(&out[..]) {
            continue;
        }
        let r = dest.parent().map_or(Ok(()), std::fs::create_dir_all).map_err(|e| e.to_string()).and_then(|_| crate::sys::write_atomic(&dest, &out).map_err(|e| e.to_string()));
        if let Err(e) = r {
            for w in &written {
                let _ = std::fs::remove_file(w);
            }
            return Err(crate::i18n::Msg::new("tools.playerSkins.couldntWrite", "Couldn't write {{path}}: {{reason}}").arg("path", &dest_rel).arg("reason", &e).en());
        }
        written.push(dest);
    }
    Ok((name, side))
}

/// A sticker for `make_skin`: a picture (PNG, any size, see-through background), its place,
/// size (1 = the place's own) and opacity.
pub struct StickerSpec {
    pub png: Vec<u8>,
    pub spot: Spot,
    pub size: f32,
    pub opacity: f32,
}

/// Makes and saves a skin from stickers at ready-made places (Career's earned looks): on a player
/// model (`player:<name>`), or a weapon (`ak47`, `custom:<name>`: on each of its models where the
/// place is found). It's a normal saved skin: in Skin Studio's list (marked with `earned`'s
/// label), editable, appliable, shareable. Returns its id.
pub fn make_skin(g: &crate::game::Game, target: &str, name: &str, stickers: &[StickerSpec], earned: Option<Value>) -> Result<String, String> {
    let t = ws::target_of(target).ok_or_else(|| crate::i18n::Msg::new("tools.playerSkins.isntWeaponPlayerModel", "That isn't a weapon or player model Skin Studio knows.").en())?;
    let paths: Vec<(String, String)> = match &t {
        Target::Player(p) => vec![("m".into(), ws::player_rel(p))],
        Target::Weapon(_) => {
            let w = super::weaponskins::weapon_models(g, target).ok_or_else(|| crate::i18n::Msg::new("tools.playerSkins.weaponIsntYourGame", "That weapon isn't in your game.").en())?;
            w.into_iter().filter(|(_, _, exists)| *exists).map(|(s, p, _)| (s, p)).collect()
        }
        Target::Hands => return Err(crate::i18n::Msg::new("tools.playerSkins.stickersDontGoHands", "Stickers don't go on the hands.").en().into()),
    };
    let pictures: Vec<(String, u32, u32)> = stickers.iter().map(|s| sticker_png(&s.png)).collect::<Result<_, _>>()?;
    let mut models = Vec::new();
    for (slot, rel) in paths {
        let Some(base) = ws::base_file(g, &rel, false) else { continue };
        let bytes = crate::goldsrc::read_capped(&base, "model file", mdl::MAX_MDL).map_err(|e| e.to_string())?;
        let m = mdl::Model::parse(bytes).map_err(|e| e.to_string())?;
        let mut layers = Vec::new();
        for (s, (url, w, h)) in stickers.iter().zip(&pictures) {
            if let Some(place) = preset(&m, s.spot) {
                layers.push(layer_json(url, *w, *h, &place, s.size, s.opacity, "sticker"));
            }
        }
        if !layers.is_empty() {
            models.push(json!({"slot": slot, "path": rel, "textures": [], "layers": layers}));
        }
    }
    if models.is_empty() {
        return Err(crate::i18n::Msg::new("tools.playerSkins.noneThosePlacesModel", "None of those places is on that model.").en().into());
    }
    let mut v = json!({"name": name, "weapon": target, "dither": true, "models": models});
    if let Some(e) = earned {
        v["earned"] = e;
    }
    let r = ws::save(g, v)?;
    r["id"].as_str().map(str::to_string).ok_or_else(|| crate::i18n::Msg::new("tools.playerSkins.couldntSaveSkin", "Couldn't save the skin.").en())
}

/// Applies a saved skin to the player's own game.
pub fn apply_skin(g: &crate::game::Game, id: &str) -> Result<Value, String> {
    ws::apply(g, id)
}

/// Deletes a saved skin (taken off the game first when it's on).
pub fn delete_skin(g: &crate::game::Game, id: &str) -> Result<(), String> {
    let p = ws::skin_path(g, id)?;
    if ws::is_applied(g, id) {
        ws::revert(g, id)?;
    }
    std::fs::remove_file(p).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clan_model_names() {
        assert_eq!(clan_model_name("ab12", "gign").as_deref(), Some("lscab12gign"));
        assert!(clan_model_name("toolongtag", "gign").is_none());
        assert!(clan_model_name("AB", "gign").is_none());
        assert!(clan_model_name("a/b", "gign").is_none());
        assert!(clan_model_name("ab", "zombie").is_none());
        for (m, _, _) in PLAYERS {
            assert!(clan_model_name("abcdefgh", m).unwrap().len() <= 31);
        }
        assert_eq!(Spot::parse("chest"), Some(Spot::Chest));
        assert!(Spot::parse("head").is_none());
    }

    /// A test logo: a shield-ish shape on a see-through background.
    pub fn logo_png() -> Vec<u8> {
        let img = image::RgbaImage::from_fn(512, 512, |x, y| {
            let (dx, dy) = (x as f32 - 256.0, y as f32 - 220.0);
            let inside = dx.abs() < 180.0 - (y as f32 - 200.0).max(0.0) * 0.55 && y > 60 && y < 470;
            let _ = dy;
            if inside {
                if (x / 64 + y / 64) % 2 == 0 { image::Rgba([255, 200, 0, 255]) } else { image::Rgba([20, 60, 200, 255]) }
            } else {
                image::Rgba([0, 0, 0, 0])
            }
        });
        crate::goldsrc::png(512, 512, img.as_raw(), true).unwrap()
    }

    /// Every stock player model in the test copy of the game (LS_TEST_GAME, never a real install):
    /// chest, back and arm found, the logo lands, and only texture bytes change.
    #[test]
    #[ignore]
    fn real_player_models_take_a_patch() {
        let Ok(hl) = std::env::var("LS_TEST_GAME") else { return };
        let logo = logo_png();
        let mut n = 0;
        for game in ["cstrike", "czero"] {
            for (model, _, _) in PLAYERS {
                let p = Path::new(&hl).join(game).join(ws::player_rel(model));
                let Ok(good) = std::fs::read(&p) else { continue };
                let m = mdl::Model::parse(good.clone()).unwrap();
                for spot in [Spot::Chest, Spot::Back, Spot::Arm] {
                    let place = preset(&m, spot).unwrap_or_else(|| panic!("{game} {model} {spot:?}: no place"));
                    match spot {
                        Spot::Chest => assert!(place.normal[0] > 0.5, "{game} {model} chest faces front: {:?}", place.normal),
                        Spot::Back => assert!(place.normal[0] < -0.5, "{game} {model} back faces back: {:?}", place.normal),
                        _ => {}
                    }
                    // a chest patch sits between the waist and the neck
                    if spot != Spot::Arm {
                        assert!(place.point[2] > 5.0 && place.point[2] < 40.0, "{game} {model} {spot:?} at {:?}", place.point);
                    }
                    let out = clan_patch_bytes(&good, model, &logo, spot).unwrap();
                    assert_eq!(out.len(), good.len());
                    let slots = mdl::texture_slots(&good).unwrap();
                    let inside = |k: usize| slots.iter().any(|s| k >= s.at && k < s.at + (s.width * s.height) as usize + s.palette_len);
                    assert!(good.iter().zip(&out).enumerate().all(|(k, (x, y))| x == y || inside(k)), "{game} {model}: only texture bytes change");
                    assert!(good != out, "{game} {model} {spot:?}: the logo changed nothing");
                    let m2 = mdl::Model::parse(out).unwrap();
                    assert_eq!(m2.bones, m.bones);
                    assert_eq!(m2.sequences, m.sequences);
                    assert_eq!(m2.bodyparts, m.bodyparts);
                }
                n += 1;
            }
        }
        assert!(n >= 9, "player models found: {n}");
    }
}
