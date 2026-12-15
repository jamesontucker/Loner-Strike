//! Career's MVP reward as a recolor, not a sticker: each stock weapon's trim (its sights, barrel,
//! bolt and the other small metal parts) in gold, from code, with Skin Studio's "color by part"
//! (the model's UV islands, weaponskins.rs `islands`).
//!
//! Which islands are trim is data, skintrim.json: per game (cstrike, czero: Condition Zero's
//! models are its own), stock weapon and model slot (v, p, w), the textures and one texel inside
//! each trim island (a seed). The islands are worked out from the player's own model file each
//! time, the same way Skin Studio does, and a seed names the island under it, so nothing depends
//! on the order islands are numbered in. A model whose textures aren't the ones the data names
//! (a replaced model, another version) is left as it is; a weapon none of whose models match, and
//! Weapon Studio weapons (no data), keep Career's sticker (looks.rs, sync_skins).
//!
//! The recolor keeps each texel's own lightness (shading, scratches, engraving) and gives it the
//! color's hue and saturation, as Skin Studio's tint and part fill do (paint.ts `colorize`); the
//! saved skin holds the recolored textures as pictures, like any skin made in the studio.

use super::weaponskins as ws;
use crate::goldsrc::mdl;
use serde_json::{json, Value};
use std::sync::OnceLock;

/// Career's gold (earnedSkins.ts STYLES.gold)
pub const MVP_GOLD: &str = "#e6b422";

fn data() -> &'static Value {
    static D: OnceLock<Value> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(include_str!("skintrim.json")).unwrap_or(Value::Null))
}

/// Whether a weapon (a skin target: ak47, awp... ; custom:<name> never) has trim data at all.
pub fn has_trim(weapon: &str) -> bool {
    ["cstrike", "czero"].iter().any(|g| data()[g][weapon].is_object())
}

fn rgb_hsl(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let (r, g, b) = (r / 255.0, g / 255.0, b / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let l = (max + min) / 2.0;
    if max == min {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h * 60.0, s, l)
}

fn hsl_rgb(h: f32, s: f32, l: f32) -> [u8; 3] {
    let h = (h.rem_euclid(360.0)) / 360.0;
    if s <= 0.0 {
        let v = (l * 255.0).round() as u8;
        return [v, v, v];
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |t: f32| {
        let t = (t + 1.0) % 1.0;
        let v = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        (v.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    [f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0)]
}

/// A pixel recolored as `color` with its own lightness, a little lifted so dark metal still shows
/// the color (paint.ts `colorize`).
pub fn colorize(px: [u8; 3], color: [u8; 3]) -> [u8; 3] {
    let (h, s, _) = rgb_hsl(color[0] as f32, color[1] as f32, color[2] as f32);
    let (_, _, l) = rgb_hsl(px[0] as f32, px[1] as f32, px[2] as f32);
    hsl_rgb(h, s, (l * 0.85 + 0.08).min(1.0))
}

fn hex(c: &str) -> Option<[u8; 3]> {
    let c = c.trim().strip_prefix('#').unwrap_or(c.trim());
    if c.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(c, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

/// The trim of one model: (texture index, labels of its trim islands), when the model's textures
/// are the ones the data names (name and size). The player's game's own data first, then the
/// other game's (Condition Zero falls back to some of Counter-Strike's files).
fn trim_of(m: &mdl::Model, labels: &[Vec<u16>], game: &str, weapon: &str, slot: &str) -> Option<Vec<(usize, Vec<u16>)>> {
    let other = if game == "czero" { "cstrike" } else { "czero" };
    for g in [game, other] {
        let Some(list) = data()[g][weapon][slot].as_array() else { continue };
        let mut out = Vec::new();
        let mut fits = !list.is_empty();
        for e in list {
            let name = e["texture"].as_str().unwrap_or("");
            let size = (e["size"][0].as_u64().unwrap_or(0) as u32, e["size"][1].as_u64().unwrap_or(0) as u32);
            let Some(ti) = m.textures.iter().position(|t| t.name.eq_ignore_ascii_case(name) && (t.width, t.height) == size) else {
                fits = false;
                break;
            };
            let w = size.0 as usize;
            let mut ids: Vec<u16> = e["seeds"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| {
                    let (x, y) = (s[0].as_u64()? as usize, s[1].as_u64()? as usize);
                    labels.get(ti)?.get(y * w + x).copied().filter(|l| *l != 0)
                })
                .collect();
            ids.sort();
            ids.dedup();
            if !ids.is_empty() {
                out.push((ti, ids));
            }
        }
        if fits && !out.is_empty() {
            return Some(out);
        }
    }
    None
}

/// The gold trim recolor of a stock weapon as Skin Studio textures, per model slot:
/// [{slot, path, textures: [{index, name, width, height, masked, png}]}]. Err when none of the
/// weapon's models in the player's game has the trim the data names.
pub fn trim_models(g: &crate::game::Game, weapon: &str, color: &str) -> Result<Vec<Value>, String> {
    let color = hex(color).ok_or("That isn't a color.")?;
    if !has_trim(weapon) {
        return Err("That weapon has no trim to recolor.".into());
    }
    let paths = ws::weapon_models(g, weapon).ok_or("That weapon isn't in your game.")?;
    let game = g.name.as_str();
    let mut models = Vec::new();
    for (slot, rel, exists) in paths {
        if !exists {
            continue;
        }
        let Some(base) = ws::base_file(g, &rel, false) else { continue };
        let Ok(l) = ws::load(&base) else { continue };
        let labels = ws::islands(&l.model);
        let Some(trim) = trim_of(&l.model, &labels, game, weapon, &slot) else { continue };
        let mut textures = Vec::new();
        for (ti, ids) in trim {
            let t = &l.model.textures[ti];
            let mut rgba = mdl::texture_rgba(t).pixels;
            for (k, lab) in labels[ti].iter().enumerate() {
                if ids.contains(lab) && rgba[k * 4 + 3] != 0 {
                    let c = colorize([rgba[k * 4], rgba[k * 4 + 1], rgba[k * 4 + 2]], color);
                    rgba[k * 4..k * 4 + 3].copy_from_slice(&c);
                }
            }
            textures.push(json!({"index": ti, "name": t.name, "width": t.width, "height": t.height, "masked": t.flags & mdl::TEX_MASKED != 0, "png": ws::data_png(t.width, t.height, &rgba)?}));
        }
        models.push(json!({"slot": slot, "path": rel, "textures": textures, "layers": []}));
    }
    if models.is_empty() {
        return Err("None of that weapon's models in your game has the trim Loner-Strike knows.".into());
    }
    Ok(models)
}

/// Makes and saves a trim skin (Career's MVP reward): the weapon's trim in `color`, marked
/// `earned`. Returns the new skin's id.
pub fn make_trim_skin(g: &crate::game::Game, weapon: &str, name: &str, color: &str, earned: Option<Value>) -> Result<String, String> {
    let models = trim_models(g, weapon, color)?;
    let mut v = json!({"name": name, "weapon": weapon, "dither": true, "models": models});
    if let Some(e) = earned {
        v["earned"] = e;
    }
    let r = ws::save(g, v)?;
    r["id"].as_str().map(str::to_string).ok_or_else(|| "Couldn't save the skin.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stock_weapon_has_its_trim() {
        // the 29 stock weapons Skin Studio knows, in both games, each with trim on its view model
        for g in ["cstrike", "czero"] {
            let d = data()[g].as_object().expect(g);
            assert_eq!(d.len(), 29, "{g}");
            for (w, v) in d {
                assert!(ws::target_of(w).is_some(), "{g} {w}: a Skin Studio weapon");
                let v_model = v["v"].as_array().unwrap_or_else(|| panic!("{g} {w}: the view model"));
                assert!(!v_model.is_empty(), "{g} {w}");
                for slot in v.as_object().unwrap().values() {
                    for e in slot.as_array().unwrap() {
                        let (sw, sh) = (e["size"][0].as_u64().unwrap(), e["size"][1].as_u64().unwrap());
                        assert!(e["texture"].as_str().is_some_and(|n| !n.is_empty()));
                        for s in e["seeds"].as_array().unwrap() {
                            assert!(s[0].as_u64().unwrap() < sw && s[1].as_u64().unwrap() < sh, "{g} {w}: a seed on its texture");
                        }
                    }
                }
            }
        }
        assert!(has_trim("ak47") && has_trim("knife") && has_trim("c4"));
        assert!(!has_trim("custom:gb7_disc") && !has_trim("player:gign") && !has_trim("hands"));
    }

    #[test]
    fn the_recolor_keeps_the_shading() {
        let gold = hex(MVP_GOLD).unwrap();
        let dark = colorize([40, 40, 40], gold);
        let light = colorize([200, 200, 200], gold);
        assert!(dark[0] > dark[2] && light[0] > light[2], "gold: more red than blue");
        assert!(light.iter().map(|c| *c as u32).sum::<u32>() > dark.iter().map(|c| *c as u32).sum::<u32>() + 150, "lighter stays lighter");
        assert_eq!(hex("#E6B422"), Some([0xe6, 0xb4, 0x22]));
        assert!(hex("gold").is_none());
    }

    /// With a copy of the game (LS_TEST_GAME = the folder with cstrike, and czero when it's
    /// there): every stock weapon gets its trim on its view model, only the trim islands change.
    #[test]
    #[ignore]
    fn real_weapons_get_their_trim() {
        let Ok(root) = std::env::var("LS_TEST_GAME") else { return };
        let app = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "trim-").unwrap();
        for game in ["cstrike", "czero"] {
            let hl = std::path::Path::new(&root);
            if !hl.join(game).join("models").is_dir() {
                continue;
            }
            let g = crate::game::Game::with_app_dir(hl, game, &app);
            for w in data()[game].as_object().unwrap().keys() {
                let models = trim_models(&g, w, MVP_GOLD).unwrap_or_else(|e| panic!("{game} {w}: {e}"));
                assert!(models.iter().any(|m| m["slot"] == "v"), "{game} {w}: the view model");
                eprintln!("{game} {w}: {}", models.iter().map(|m| format!("{}:{}", m["slot"].as_str().unwrap(), m["textures"].as_array().unwrap().len())).collect::<Vec<_>>().join(" "));
            }
        }
        let _ = std::fs::remove_dir_all(&app);
    }

    /// Makes MVP trim skins, the way Career does, into an app folder (LS_TRIM_APP: a tools dev
    /// server's LS_APP_DIR) for pictures in Skin Studio: LS_TEST_GAME, LS_TEST_MOD (cstrike or
    /// czero), LS_TRIM_WEAPONS (ak47,awp,...).
    #[test]
    #[ignore]
    fn write_trim_skins() {
        let (Ok(hl), Ok(app), Ok(list)) = (std::env::var("LS_TEST_GAME"), std::env::var("LS_TRIM_APP"), std::env::var("LS_TRIM_WEAPONS")) else { return };
        let game = std::env::var("LS_TEST_MOD").unwrap_or_else(|_| "cstrike".into());
        let g = crate::game::Game::with_app_dir(std::path::Path::new(&hl), &game, std::path::Path::new(&app));
        for w in list.split(',').filter(|w| !w.is_empty()) {
            let earned = json!({"source": "career", "unlock": format!("mvp_test_{w}"), "label": format!("Season MVP: {}", ws::target_label(w)), "career": "screens"});
            let id = make_trim_skin(&g, w, &format!("MVP gold trim {}", ws::target_label(w)), MVP_GOLD, Some(earned)).unwrap_or_else(|e| panic!("{w}: {e}"));
            eprintln!("{game} {w}: {id}");
        }
    }
}
