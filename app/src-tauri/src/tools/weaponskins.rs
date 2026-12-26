//! Weapon skins (2.0): new textures on a weapon's models, nothing else changed.
//!
//! A skin is a set of replaced textures for one weapon's first-person (v_), in-hand (p_) and
//! on-the-ground (w_) models: stock weapons, and Weapon Studio's custom weapons (their own
//! model files, or the base's). Pictures become 8-bit textures in texquant.rs; the model file
//! is the game's own with only those textures' pixels and palettes rewritten in place
//! (mdl::write_texture), so its sequences, bones and attributes stay exactly the game's.
//!
//! Skins are kept in <app>/weaponskins/<id>.lsskin, the same JSON file people share
//! ("loner-strike-skin": the weapon, each model's path and its replaced textures as PNGs of 256
//! colours or fewer; version 2 adds each model's stickers, `layers`, kept editable: a picture
//! and its place on the model, baked into the textures under it when the skin is applied,
//! goldsrc/decal.rs; and each texture's `look`, the colors and part recolors it was made with, so
//! Skin Studio changes them again instead of painting over the baked PNG. Version 1 files, and
//! version 2 ones without looks, read as before).
//!
//! 2.0 also: player models (`player:<name>`, models/player/<name>/<name>.mdl, the same editor)
//! and the first-person hands (`hands`: the hand textures of every view model, which go into
//! each v_ model, merged with that weapon's own skin when it has one). A skin can go to a server
//! of yours under its own names (servercontent.rs, gm_content.amxx), so players download it. Applying one writes the changed models into the game folder
//! the player plays (czero or cstrike) through Get more's installer (content.rs), which backs
//! up what it replaces and puts it back on Revert. Client-side files only: no code, nothing
//! injected, the same as any downloaded skin (VAC-safe). A server only uses a skin if its owner
//! puts the models on it (and FastDL to send them), which this page doesn't do.
//!
//! The base a skin is made on is the game's original model: when a download replaced the file,
//! the installer's backup of what was there first (Start from "What you have now" uses the file
//! as it is, a GameBanana skin included).

use crate::server::Shared;
use crate::goldsrc::{self, mdl, texquant};
use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const NO_GAME: &str = "Set up the game on this computer first.";
const FORMAT: &str = "loner-strike-skin";
/// A skin file at most (PNGs of a weapon's textures are well under 1 MB).
const MAX_SKIN: u64 = 16 << 20;
const MAX_TEXTURES: usize = 64;
const MAX_NAME: usize = 40;
const SLOTS: [&str; 4] = ["v", "p", "w", "m"];
/// Stickers per model at most, and a sticker's picture at most this big a side.
const MAX_LAYERS: usize = 16;
/// The skin file version this app writes (it reads 1 and 2).
pub const VERSION: i64 = 2;

/// The stock player models: (name, label, team). Condition Zero has two more.
pub const PLAYERS: &[(&str, &str, &str)] = &[
    ("urban", "SEAL Team 6", "ct"), ("gsg9", "GSG-9", "ct"), ("sas", "SAS", "ct"), ("gign", "GIGN", "ct"), ("spetsnaz", "Spetsnaz", "ct"),
    ("terror", "Phoenix Connexion", "t"), ("leet", "Elite Crew", "t"), ("arctic", "Arctic Avengers", "t"), ("guerilla", "Guerilla Warfare", "t"), ("militia", "Midwest Militia", "t"),
    ("vip", "VIP", "vip"),
];
/// The hands skin's own id in the weapon list.
pub const HANDS: &str = "hands";
/// The view model the hands are shown on while editing.
const HANDS_SHOWN: &str = "models/v_ak47.mdl";

/// A first-person hand texture (gloves, skin, fingers, sleeves; not a gun's forearm).
pub fn is_hand_texture(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    ["glove", "finger", "hand", "sleeve", "wrist", "view_skin"].iter().any(|k| n.contains(k)) && !n.contains("forearm") && !n.contains("handle")
}

/// A player model path: models/player/<name>/<name>.mdl.
pub fn player_rel(name: &str) -> String {
    format!("models/player/{name}/{name}.mdl")
}

/// What a skin is for: a weapon (stock or custom), a player model, or the hands.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    Weapon(String),
    Player(String),
    Hands,
}

pub fn target_of(id: &str) -> Option<Target> {
    if id == HANDS {
        return Some(Target::Hands);
    }
    if let Some(p) = id.strip_prefix("player:") {
        return PLAYERS.iter().any(|(n, _, _)| *n == p).then(|| Target::Player(p.to_string()));
    }
    let ok = STOCK.iter().any(|(w, _)| *w == id) || id.strip_prefix("custom:").is_some_and(super::weapons::valid_name);
    ok.then(|| Target::Weapon(id.to_string()))
}
const SECTION: &str = "weaponskin";

/// Stock weapons with a look to change (Weapon Studio's bases, the knife, grenades and C4).
const STOCK: &[(&str, &str)] = &[
    ("ak47", "AK-47"), ("m4a1", "M4A1"), ("galil", "Galil"), ("famas", "FAMAS"), ("aug", "AUG"), ("sg552", "SG 552"),
    ("mp5", "MP5"), ("p90", "P90"), ("ump45", "UMP45"), ("mac10", "MAC-10"), ("tmp", "TMP"), ("m249", "M249"),
    ("m3", "M3"), ("xm1014", "XM1014"), ("awp", "AWP"), ("scout", "Scout"), ("g3sg1", "G3SG1"), ("sg550", "SG 550"),
    ("deagle", "Desert Eagle"), ("usp", "USP"), ("glock18", "Glock-18"), ("p228", "P228"), ("fiveseven", "Five-SeveN"), ("elite", "Dual Elites"),
    ("knife", "Knife"), ("hegrenade", "HE grenade"), ("flashbang", "Flashbang"), ("smokegrenade", "Smoke grenade"), ("c4", "C4"),
];

fn ok(v: Value) -> Response {
    (StatusCode::OK, Json(v)).into_response()
}
fn fail(msg: impl Into<String>) -> Response {
    ok(json!({"error": msg.into()}))
}
fn answer(r: Result<Value, String>) -> Response {
    match r {
        Ok(v) => ok(v),
        Err(e) => fail(e),
    }
}
async fn blocking(f: impl FnOnce() -> Result<Value, String> + Send + 'static) -> Response {
    answer(tokio::task::spawn_blocking(f).await.unwrap_or_else(|_| Err(crate::i18n::Msg::new("tools.skins.lonerStrikeHitInternal", "Loner-Strike hit an internal error in Weapon skins. Try again.").en().into())))
}
fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))).into_response()
}

type Game = std::sync::Arc<crate::game::Game>;

fn game(st: &Shared) -> Result<Game, String> {
    st.local_game().ok_or_else(|| NO_GAME.to_string())
}

// ---- names and places -----------------------------------------------------------------------

/// A model path the editor may read and write: models/<plain parts>.mdl, at most 3 deep.
pub fn model_rel(p: &str) -> Option<String> {
    let p = p.replace('\\', "/");
    let parts: Vec<&str> = p.split('/').collect();
    let ok = (2..=4).contains(&parts.len())
        && parts[0].eq_ignore_ascii_case("models")
        && parts.iter().all(|x| crate::content::safe_part(x))
        && parts.last().is_some_and(|l| l.to_ascii_lowercase().ends_with(".mdl") && l.len() > 4);
    ok.then_some(p)
}

/// The folders a model is looked for in: the player's game, then cstrike (Condition Zero reads
/// cstrike's models where it has none of its own).
fn search_dirs(g: &crate::game::Game) -> Vec<PathBuf> {
    let mut v = vec![g.dir.clone()];
    let cs = g.hl.join("cstrike");
    if cs != g.dir && cs.is_dir() {
        v.push(cs);
    }
    v
}

fn find_current(g: &crate::game::Game, rel: &str) -> Option<PathBuf> {
    search_dirs(g).into_iter().find_map(|d| {
        let (p, _, exists) = crate::content::resolve(&d, rel);
        (exists && p.is_file()).then_some(p)
    })
}

/// The game's own model before any download replaced it (the installer's oldest backup), else
/// the file as it is. `current`: always the file as it is.
pub(super) fn base_file(g: &crate::game::Game, rel: &str, current: bool) -> Option<PathBuf> {
    if !current {
        let recs = &g.store.content;
        let mut list: Vec<(String, Value)> = recs.for_game(&g.dir).into_iter().collect();
        list.sort_by_key(|(_, r)| r["seq"].as_i64().unwrap_or(0));
        for (_, r) in &list {
            let Some(f) = r["files"].as_array().and_then(|fs| fs.iter().find(|f| f["path"].as_str().is_some_and(|p| p.eq_ignore_ascii_case(rel)))) else { continue };
            match f["backup"].as_str() {
                Some(b) if b.split('/').all(crate::content::safe_part) => {
                    let p = recs.dir.join("backup").join(b);
                    if p.is_file() {
                        return Some(p);
                    }
                }
                // the download added it: the game's own is cstrike's (Condition Zero), if any
                _ => {
                    let cs = g.hl.join("cstrike");
                    if cs != g.dir {
                        let (p, _, exists) = crate::content::resolve(&cs, rel);
                        if exists {
                            return Some(p);
                        }
                    }
                }
            }
            break;
        }
    }
    find_current(g, rel)
}

/// A model file and its texture file (`<name>T.mdl`) when its textures live there.
pub(super) struct Loaded {
    pub(super) model: mdl::Model,
    /// the file the textures are in (the model, or its T file), and its bytes
    tex_path: PathBuf,
    tex_bytes: Vec<u8>,
}

pub(super) fn load(path: &Path) -> Result<Loaded, String> {
    let bytes = goldsrc::read_capped(path, "model file", mdl::MAX_MDL).map_err(|e| e.to_string())?;
    let mut model = mdl::Model::parse(bytes.clone()).map_err(|e| e.to_string())?;
    if model.textures.is_empty() {
        if let (Some(dir), Some(stem)) = (path.parent(), path.file_stem()) {
            let t = format!("{}t.mdl", stem.to_string_lossy());
            if let Some(tp) = crate::mapcopy::Finder::default().find(dir, &t) {
                let tb = goldsrc::read_capped(&tp, "model file", mdl::MAX_MDL).map_err(|e| e.to_string())?;
                model.take_textures(mdl::Model::parse(tb.clone()).map_err(|e| e.to_string())?);
                return Ok(Loaded { model, tex_path: tp, tex_bytes: tb });
            }
        }
    }
    Ok(Loaded { model, tex_path: path.to_path_buf(), tex_bytes: bytes })
}

// ---- the weapons -----------------------------------------------------------------------------

fn slot_models(g: &crate::game::Game, rels: [String; 3]) -> Vec<Value> {
    SLOTS
        .iter()
        .zip(rels)
        .filter(|(_, r)| !r.is_empty())
        .map(|(s, r)| json!({"slot": s, "path": r, "exists": find_current(g, &r).is_some()}))
        .collect()
}

fn stock_rels(id: &str) -> [String; 3] {
    [format!("models/v_{id}.mdl"), format!("models/p_{id}.mdl"), format!("models/w_{id}.mdl")]
}

fn weapons(g: &crate::game::Game) -> Value {
    let mut list: Vec<Value> = STOCK.iter().map(|(id, label)| json!({"id": id, "label": label, "custom": false, "models": slot_models(g, stock_rels(id))})).collect();
    // Weapon Studio's weapons: their own models, or their base's
    let ini = g.dir.join(super::weapons::FILE_REL);
    if let Ok(Some(text)) = super::weapons::read_text(&ini) {
        for w in super::weapons::parse(&text) {
            let base = super::weapons::pick_base(&w).0.name;
            let stock = stock_rels(if base == "mp5navy" { "mp5" } else { base });
            let pick = |own: &str, i: usize| model_rel(own).unwrap_or_else(|| stock[i].clone());
            let rels = [pick(&w.model_v, 0), pick(&w.model_p, 1), pick(&w.model_w, 2)];
            list.push(json!({"id": format!("custom:{}", w.name), "label": w.name, "custom": true, "base": base, "models": slot_models(g, rels)}));
        }
    }
    for v in list.iter_mut() {
        v["kind"] = json!("weapon");
    }
    // the player models this game has, and the hands
    for (name, label, team) in PLAYERS {
        let rel = player_rel(name);
        if find_current(g, &rel).is_some() {
            list.push(json!({"id": format!("player:{name}"), "label": label, "custom": false, "kind": "player", "team": team, "models": [{"slot": "m", "path": rel, "exists": true}]}));
        }
    }
    if find_current(g, HANDS_SHOWN).is_some() {
        list.push(json!({"id": HANDS, "label": "Hands", "custom": false, "kind": "hands", "models": [{"slot": "v", "path": HANDS_SHOWN, "exists": true}]}));
    }
    json!({"game": g.name, "weapons": list})
}

/// The weapon a skin is for, and the model paths it may write (refused otherwise: a shared
/// skin can't write anything but that weapon's models).
fn weapon_paths(g: &crate::game::Game, weapon: &str) -> Option<Vec<String>> {
    if weapon == HANDS {
        return Some(view_models(g).into_iter().map(|(_, p)| p).collect());
    }
    let w = weapons(g);
    let found = w["weapons"].as_array()?.iter().find(|x| x["id"] == weapon)?.clone();
    Some(found["models"].as_array()?.iter().filter_map(|m| m["path"].as_str().map(str::to_string)).collect())
}

/// A weapon's models: (slot, path, in the game).
#[allow(dead_code)] // (playerskins::make_skin, for Career)
pub fn weapon_models(g: &crate::game::Game, weapon: &str) -> Option<Vec<(String, String, bool)>> {
    let w = weapons(g);
    let found = w["weapons"].as_array()?.iter().find(|x| x["id"] == weapon && x["kind"] == "weapon")?.clone();
    Some(found["models"].as_array()?.iter().filter_map(|m| Some((m["slot"].as_str()?.to_string(), m["path"].as_str()?.to_string(), m["exists"] == true))).collect())
}

/// The models of anything Skin Studio skins (a weapon, a player model, the hands): (slot, path,
/// in the game).
pub fn target_models(g: &crate::game::Game, id: &str) -> Option<Vec<(String, String, bool)>> {
    let w = weapons(g);
    let found = w["weapons"].as_array()?.iter().find(|x| x["id"] == id)?.clone();
    Some(found["models"].as_array()?.iter().filter_map(|m| Some((m["slot"].as_str()?.to_string(), m["path"].as_str()?.to_string(), m["exists"] == true))).collect())
}

/// The stock weapons: (id, label).
pub fn stock() -> &'static [(&'static str, &'static str)] {
    STOCK
}

/// Each weapon's first-person model that's in the game: (weapon id, path), one weapon per file
/// (a custom weapon on its base's model shares it).
fn view_models(g: &crate::game::Game) -> Vec<(String, String)> {
    let w = weapons(g);
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for x in w["weapons"].as_array().into_iter().flatten().filter(|x| x["kind"] == "weapon") {
        for m in x["models"].as_array().into_iter().flatten() {
            if m["slot"] == "v" && m["exists"] == true {
                if let Some(p) = m["path"].as_str() {
                    if seen.insert(p.to_ascii_lowercase()) {
                        out.push((x["id"].as_str().unwrap_or("").to_string(), p.to_string()));
                    }
                }
            }
        }
    }
    out
}

// ---- UV islands (Fill by part) ----------------------------------------------------------------

/// Texel visits allowed per texture when filling triangles (× its size), and at most this many
/// overall: a crafted model with many huge triangles can't stall the page. Past the budget,
/// triangles only mark their corners.
const FILL_BUDGET_X: u64 = 8;
const FILL_BUDGET_MAX: u64 = 16 << 20;
/// Triangles per texture that are filled at all (stock weapons have a few thousand).
const MAX_FILLED_TRIS: usize = 200_000;

/// For each texture: a label per texel, the connected piece of the model's UV map drawn there
/// (0 = no triangle). Triangles that share a texture corner are one piece.
pub(super) fn islands(m: &mdl::Model) -> Vec<Vec<u16>> {
    let mut tris: Vec<Vec<[(i32, i32); 3]>> = vec![Vec::new(); m.textures.len()];
    for bp in &m.bodyparts {
        for sm in &bp.models {
            for mesh in &sm.meshes {
                let Some(ti) = m.texture_for(0, mesh.skin_ref) else { continue };
                for t in &mesh.tris {
                    tris[ti].push(t.map(|c| (c.s as i32, c.t as i32)));
                }
            }
        }
    }
    m.textures.iter().zip(&tris).map(|(t, list)| islands_of(t.width, t.height, list)).collect()
}

fn islands_of(w: u32, h: u32, list: &[[(i32, i32); 3]]) -> Vec<u16> {
    let (w, h) = (w as i32, h as i32);
    let mut px = vec![0u16; (w * h) as usize];
    // union-find over triangles, joined by shared corners
    let mut parent: Vec<usize> = (0..list.len()).collect();
    fn root(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    let mut first: std::collections::HashMap<(i32, i32), usize> = std::collections::HashMap::new();
    for (i, t) in list.iter().enumerate() {
        for c in t {
            if let Some(&j) = first.get(c) {
                let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                parent[a] = b;
            } else {
                first.insert(*c, i);
            }
        }
    }
    let mut budget = (FILL_BUDGET_X * (w as u64) * (h as u64)).min(FILL_BUDGET_MAX);
    let mut ids: std::collections::HashMap<usize, u16> = std::collections::HashMap::new();
    for (i, t) in list.iter().enumerate() {
        let r = root(&mut parent, i);
        let n = ids.len();
        let id = *ids.entry(r).or_insert((n + 1).min(u16::MAX as usize) as u16);
        let mut put = |x: i32, y: i32| {
            let (x, y) = (x.rem_euclid(w), y.rem_euclid(h));
            px[(y * w + x) as usize] = id;
        };
        // texel centers inside the triangle (within the budget), and its corners (tiny triangles)
        let (xs, ys) = (t.map(|c| c.0), t.map(|c| c.1));
        let (x0, x1) = (*xs.iter().min().unwrap(), *xs.iter().max().unwrap());
        let (y0, y1) = (*ys.iter().min().unwrap(), *ys.iter().max().unwrap());
        let area = (x1 - x0 + 1) as u64 * (y1 - y0 + 1) as u64;
        if i < MAX_FILLED_TRIS && area <= budget {
            budget -= area;
            let e = |a: (i32, i32), b: (i32, i32), px: f32, py: f32| (b.0 - a.0) as f32 * (py - a.1 as f32) - (b.1 - a.1) as f32 * (px - a.0 as f32);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
                    let (d0, d1, d2) = (e(t[0], t[1], cx, cy), e(t[1], t[2], cx, cy), e(t[2], t[0], cx, cy));
                    if (d0 >= 0.0 && d1 >= 0.0 && d2 >= 0.0) || (d0 <= 0.0 && d1 <= 0.0 && d2 <= 0.0) {
                        put(x, y);
                    }
                }
            }
        }
        for c in t {
            put(c.0, c.1);
        }
    }
    px
}

pub(super) fn data_png(w: u32, h: u32, rgba: &[u8]) -> Result<String, String> {
    let png = goldsrc::png(w, h, rgba, true).map_err(|e| e.to_string())?;
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
}

/// A sticker's picture: a PNG of any size up to 1024 a side.
pub fn decode_any_png(s: &str) -> Result<image::RgbaImage, String> {
    let b64 = s.strip_prefix("data:image/png;base64,").unwrap_or(s);
    if b64.len() > (MAX_SKIN as usize) {
        return Err(crate::i18n::Msg::new("tools.skins.pictureTooBig", "That picture is too big.").en().into());
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim()).map_err(|_| crate::i18n::Msg::new("tools.skins.pictureIsntReadable", "That picture isn't readable.").en())?;
    png_bytes(&bytes)
}

/// PNG bytes to RGBA, at most 1024 pixels a side (a sticker).
pub fn png_bytes(bytes: &[u8]) -> Result<image::RgbaImage, String> {
    let mut r = image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
    let mut lim = image::Limits::default();
    lim.max_image_width = Some(goldsrc::decal::MAX_IMAGE);
    lim.max_image_height = Some(goldsrc::decal::MAX_IMAGE);
    lim.max_alloc = Some(32 << 20);
    r.limits(lim);
    let img = r.decode().map_err(|_| crate::i18n::Msg::new("tools.skins.pictureIsntReadablePng", "That picture isn't a readable PNG (at most 1024×1024).").en())?.to_rgba8();
    if img.width() == 0 || img.height() == 0 {
        return Err(crate::i18n::Msg::new("tools.skins.pictureEmpty", "That picture is empty.").en().into());
    }
    Ok(img)
}

pub(super) fn decode_png(s: &str, w: u32, h: u32) -> Result<image::RgbaImage, String> {
    let b64 = s.strip_prefix("data:image/png;base64,").unwrap_or(s);
    if b64.len() > (MAX_SKIN as usize) {
        return Err(crate::i18n::Msg::new("tools.skins.pictureTooBig", "That picture is too big.").en().into());
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim()).map_err(|_| crate::i18n::Msg::new("tools.skins.pictureIsntReadable", "That picture isn't readable.").en())?;
    let mut r = image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
    let mut lim = image::Limits::default();
    lim.max_image_width = Some(2048);
    lim.max_image_height = Some(2048);
    lim.max_alloc = Some(64 << 20);
    r.limits(lim);
    let img = r.decode().map_err(|_| crate::i18n::Msg::new("tools.skins.pictureIsntReadablePngPlain", "That picture isn't a readable PNG.").en())?.to_rgba8();
    if img.width() != w || img.height() != h {
        return Err(crate::i18n::Msg::new("tools.skins.pictureTexture", "The picture is {{width}}×{{height}}, the texture {{w}}×{{h}}.").arg("width", img.width()).arg("height", img.height()).arg("w", &w).arg("h", &h).en());
    }
    Ok(img)
}

#[derive(Deserialize)]
struct ModelQ {
    path: String,
    #[serde(default)]
    current: bool,
    /// what it's a model of (ak47, custom:<name>, player:<name>, hands): names its parts
    #[serde(default)]
    weapon: Option<String>,
}

/// A model's textures, with each texture's UV pieces (`islands`, u16 per texel) and its parts
/// (`parts`, u8 per texel: 0 none, k = the model's `parts`[k - 1], skinparts.rs).
fn model_info(g: &crate::game::Game, q: &ModelQ) -> Result<Value, String> {
    let rel = model_rel(&q.path).ok_or_else(|| crate::i18n::Msg::new("tools.skins.isntWeaponModel", "That isn't a weapon model.").en())?;
    let path = base_file(g, &rel, q.current).ok_or_else(|| crate::i18n::Msg::new("tools.skins.modelIsntGameFolder", "That model isn't in the game folder.").en())?;
    let l = load(&path)?;
    let isl = islands(&l.model);
    let parts = super::skinparts::part_map(&l.model, super::skinparts::shape_for(Some(g), &rel, q.weapon.as_deref()));
    let b64 = base64::engine::general_purpose::STANDARD;
    let mut tex = Vec::new();
    for (i, t) in l.model.textures.iter().enumerate() {
        let masked = t.flags & mdl::TEX_MASKED != 0;
        let rgba = mdl::texture_rgba(t).pixels;
        let labels: Vec<u8> = isl[i].iter().flat_map(|v| v.to_le_bytes()).collect();
        tex.push(json!({
            "index": i, "name": t.name, "width": t.width, "height": t.height, "flags": t.flags, "masked": masked,
            "chrome": t.flags & mdl::TEX_CHROME != 0, "png": data_png(t.width, t.height, &rgba)?,
            "islands": b64.encode(labels), "parts": b64.encode(&parts.labels[i]),
        }));
    }
    Ok(json!({"path": rel, "name": l.model.name, "textures": tex, "parts": parts.json()}))
}

/// A model's parts in plain words, for agents: [{id, name, textures: [{index, name}], texels}].
fn model_parts(g: &crate::game::Game, q: &ModelQ) -> Result<Value, String> {
    let rel = model_rel(&q.path).ok_or_else(|| crate::i18n::Msg::new("tools.skins.isntWeaponModel", "That isn't a weapon model.").en())?;
    let path = base_file(g, &rel, q.current).ok_or_else(|| crate::i18n::Msg::new("tools.skins.modelIsntGameFolder", "That model isn't in the game folder.").en())?;
    let l = load(&path)?;
    let map = super::skinparts::part_map(&l.model, super::skinparts::shape_for(Some(g), &rel, q.weapon.as_deref()));
    let parts: Vec<Value> = map
        .parts
        .iter()
        .enumerate()
        .map(|(i, (id, texs))| {
            let texels: usize = map.labels.iter().map(|l| l.iter().filter(|x| **x as usize == i + 1).count()).sum();
            let textures: Vec<Value> = texs.iter().map(|&t| json!({"index": t, "name": l.model.textures[t].name})).collect();
            json!({"id": id, "name": super::skinparts::name_of(id), "textures": textures, "texels": texels})
        })
        .collect();
    Ok(json!({"path": rel, "parts": parts}))
}

async fn api_parts(State(st): State<Shared>, Query(q): Query<ModelQ>) -> Response {
    match game(&st) {
        Ok(g) => blocking(move || model_parts(&g, &q)).await,
        Err(e) => fail(e),
    }
}

/// Recolors one part (agents; the page does it live and saves the skin): skinparts::recolor_part.
#[derive(Deserialize)]
struct RecolorReq {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    weapon: Option<String>,
    #[serde(default)]
    slot: Option<String>,
    part: String,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    color: Option<String>,
    #[serde(default)]
    hue: Option<f64>,
    #[serde(default)]
    amount: Option<f64>,
}

async fn api_recolor_part(State(st): State<Shared>, h: HeaderMap, Json(q): Json<RecolorReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let v = json!({"id": q.id, "name": q.name, "weapon": q.weapon, "slot": q.slot, "part": q.part, "mode": q.mode, "color": q.color, "hue": q.hue, "amount": q.amount});
    match game(&st) {
        Ok(g) => blocking(move || super::skinparts::recolor_part(&g, &v)).await,
        Err(e) => fail(e),
    }
}

async fn api_weapons(State(st): State<Shared>) -> Response {
    match game(&st) {
        Ok(g) => blocking(move || Ok(weapons(&g))).await,
        Err(e) => fail(e),
    }
}

async fn api_model(State(st): State<Shared>, Query(q): Query<ModelQ>) -> Response {
    match game(&st) {
        Ok(g) => blocking(move || model_info(&g, &q)).await,
        Err(e) => fail(e),
    }
}

/// The base model's 3D data (the Content Browser's bundle), for the preview.
async fn api_bundle(State(st): State<Shared>, Query(q): Query<ModelQ>) -> Response {
    let Ok(g) = game(&st) else { return (StatusCode::CONFLICT, Json(json!({"error": NO_GAME}))).into_response() };
    let r = tokio::task::spawn_blocking(move || -> Result<Vec<u8>, String> {
        let rel = model_rel(&q.path).ok_or_else(|| crate::i18n::Msg::new("tools.skins.isntWeaponModel", "That isn't a weapon model.").en())?;
        let path = base_file(&g, &rel, q.current).ok_or_else(|| crate::i18n::Msg::new("tools.skins.modelIsntGameFolder", "That model isn't in the game folder.").en())?;
        Ok(super::assets::model_bundle(&load(&path)?.model))
    })
    .await
    .unwrap_or_else(|_| Err("internal error".into()));
    match r {
        Ok(b) => ([(header::CONTENT_TYPE, "application/octet-stream")], b).into_response(),
        Err(e) => (StatusCode::NOT_FOUND, Json(json!({"error": e}))).into_response(),
    }
}

#[derive(Deserialize)]
struct QuantReq {
    png: String,
    width: u32,
    height: u32,
    #[serde(default)]
    masked: bool,
    #[serde(default)]
    dither: bool,
}

/// What a picture looks like as the 8-bit texture (the preview shows exactly what the game will).
async fn api_quantize(h: HeaderMap, Json(q): Json<QuantReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    blocking(move || {
        let img = decode_png(&q.png, q.width, q.height)?;
        let t = texquant::quantize(&img, q.masked, q.dither);
        Ok(json!({"png": data_png(t.width, t.height, &t.rgba(q.masked))?, "colors": t.colours_used()}))
    })
    .await
}

// ---- saved skins ------------------------------------------------------------------------------

fn store(g: &crate::game::Game) -> PathBuf {
    store_dir(&g.app)
}

/// Where the skins are kept (backups take them from here: creations.rs).
pub fn store_dir(app: &Path) -> PathBuf {
    crate::localdata::join(app, "weaponskins")
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

pub(crate) fn skin_path(g: &crate::game::Game, id: &str) -> Result<PathBuf, String> {
    if !valid_id(id) {
        return Err(crate::i18n::Msg::new("tools.skins.isntSavedSkin", "That isn't a saved skin.").en().into());
    }
    Ok(store(g).join(format!("{id}.lsskin")))
}

fn clean_name(n: &str) -> Result<String, String> {
    let n: String = n.trim().chars().filter(|c| !c.is_control()).take(MAX_NAME).collect();
    if n.is_empty() {
        return Err(crate::i18n::Msg::new("tools.skins.giveYourSkinName", "Give your skin a name.").en().into());
    }
    Ok(n)
}

/// A sticker's text settings, kept so the text can be changed later (the picture is what's baked).
const FONTS: &[&str] = &["cs", "stencil", "tech", "block"];
const SHAPES: &[&str] = &["stripe", "stripes", "circle", "star", "chevron", "tag"];

fn num(v: &Value, lo: f64, hi: f64) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite() && *x >= lo && *x <= hi)
}
fn vec3_of(v: &Value, lim: f64) -> Option<[f32; 3]> {
    let a = v.as_array().filter(|a| a.len() == 3)?;
    Some([num(&a[0], -lim, lim)? as f32, num(&a[1], -lim, lim)? as f32, num(&a[2], -lim, lim)? as f32])
}
fn color_of(v: &Value) -> Option<String> {
    let c = v.as_str()?;
    (c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())).then(|| c.to_ascii_lowercase())
}

/// A sticker checked and tidied: its picture (any size up to 1024 a side), place, size, turn,
/// mirror, opacity, and how it was made (picture, text or shape, with those settings).
pub fn check_layer(l: &Value) -> Result<Value, String> {
    let bad = || crate::i18n::Msg::new("tools.skins.stickerUnreadable", "That skin has a sticker that isn't readable.").en();
    let kind = l["kind"].as_str().filter(|k| ["image", "text", "shape"].contains(k)).ok_or_else(bad)?;
    let png = l["png"].as_str().ok_or_else(bad)?;
    decode_any_png(png)?;
    let point = vec3_of(&l["point"], 1e5).ok_or_else(bad)?;
    let normal = vec3_of(&l["normal"], 1e3).ok_or_else(bad)?;
    goldsrc::decal::norm(normal).ok_or_else(bad)?;
    let width = num(&l["width"], 0.01, 1024.0).ok_or_else(bad)?;
    let height = num(&l["height"], 0.01, 1024.0).ok_or_else(bad)?;
    let name: String = l["name"].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(MAX_NAME).collect();
    let mut out = json!({
        "kind": kind, "name": name, "png": png, "point": point, "normal": normal,
        "angle": num(&l["angle"], -3600.0, 3600.0).unwrap_or(0.0), "width": width, "height": height,
        "mirror": l["mirror"].as_bool().unwrap_or(false), "opacity": num(&l["opacity"], 0.0, 1.0).unwrap_or(1.0),
        "body": l["body"].as_u64().unwrap_or(0).min(4096),
    });
    if kind == "text" {
        let t = &l["text"];
        let text: String = t["text"].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(MAX_NAME).collect();
        out["text"] = json!({
            "text": text, "font": t["font"].as_str().filter(|f| FONTS.contains(f)).unwrap_or("cs"),
            "color": color_of(&t["color"]).unwrap_or_else(|| "#ffffff".into()), "outline": color_of(&t["outline"]),
        });
    }
    if kind == "shape" {
        let t = &l["shape"];
        out["shape"] = json!({"shape": t["shape"].as_str().filter(|f| SHAPES.contains(f)).unwrap_or("stripe"), "color": color_of(&t["color"]).unwrap_or_else(|| "#ffffff".into()), "color2": color_of(&t["color2"])});
    }
    Ok(out)
}

/// A texture's editable look (2.0), kept beside its baked PNG so Skin Studio can open the skin and
/// change it again instead of painting over the baked colors: hue / saturation / brightness, a
/// tint, each recolored part (by the model's part id: grip, barrel...), the picture it was given
/// and the texture it started from when that wasn't the game's own ("Start from what I have now"),
/// both the texture's size. `baked`: a skin saved before looks were kept, its colors in the picture.
/// None: no look (a 1.x or early 2.0 skin), which still opens with its colors baked in.
pub fn check_look(l: &Value, w: u32, h: u32) -> Result<Option<Value>, String> {
    if l.is_null() {
        return Ok(None);
    }
    let bad = || crate::i18n::Msg::new("tools.skins.lookUnreadable", "That skin has a texture look that isn't readable.").en();
    if !l.is_object() {
        return Err(bad());
    }
    let int = |k: &str, lim: f64| -> Result<i64, String> {
        match &l[k] {
            Value::Null => Ok(0),
            v => num(v, -lim, lim).map(|x| x.round() as i64).ok_or_else(bad),
        }
    };
    let mut out = json!({"hue": int("hue", 180.0)?, "saturation": int("saturation", 100.0)?, "brightness": int("brightness", 100.0)?, "fills": []});
    if !l["tint"].is_null() {
        let t = &l["tint"];
        out["tint"] = json!({"color": color_of(&t["color"]).ok_or_else(bad)?, "amount": num(&t["amount"], 0.0, 100.0).ok_or_else(bad)?.round() as i64});
    }
    let mut fills = Vec::new();
    for f in l["fills"].as_array().into_iter().flatten() {
        if fills.len() >= 64 {
            return Err(bad());
        }
        let part = f["part"].as_str().filter(|p| (1..=48).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')).ok_or_else(bad)?;
        let mode = f["mode"].as_str().filter(|m| ["tint", "hue", "color"].contains(m)).ok_or_else(bad)?;
        fills.push(json!({
            "part": part, "mode": mode, "color": color_of(&f["color"]).ok_or_else(bad)?,
            "hue": num(&f["hue"], -180.0, 180.0).ok_or_else(bad)?.round() as i64, "amount": num(&f["amount"], 0.0, 100.0).ok_or_else(bad)?.round() as i64,
        }));
    }
    out["fills"] = json!(fills);
    for k in ["picture", "base"] {
        if l[k].is_null() {
            continue;
        }
        let png = l[k].as_str().ok_or_else(bad)?;
        decode_png(png, w, h)?;
        out[k] = json!(png);
    }
    if l["baked"].as_bool() == Some(true) {
        out["baked"] = json!(true);
    }
    Ok(Some(out))
}

/// A skin file checked: format, version (1 or 2), name, what it's for, and each model's path,
/// textures (PNG data the right size) and stickers. Returns it tidied as version 2 (unknown
/// fields dropped).
pub fn check_skin(v: &Value) -> Result<Value, String> {
    let version = v["version"].as_i64().unwrap_or(0);
    if v["format"] != FORMAT || !(1..=VERSION).contains(&version) {
        return Err(crate::i18n::Msg::new("tools.skins.isntLonerStrikeSkin", "That isn't a Loner-Strike skin file (or it's from a newer version).").en().into());
    }
    let name = clean_name(v["name"].as_str().unwrap_or(""))?;
    let weapon = v["weapon"].as_str().unwrap_or("");
    let Some(target) = target_of(weapon) else {
        return Err(crate::i18n::Msg::new("tools.skins.skinWeaponLonerStrike", "That skin is for a weapon Loner-Strike doesn't know.").en().into());
    };
    let mut models = Vec::new();
    let mut n = 0;
    for m in v["models"].as_array().ok_or_else(|| crate::i18n::Msg::new("tools.skins.skinHasNoModels", "That skin has no models.").en())? {
        let slot = m["slot"].as_str().unwrap_or("");
        let path = m["path"].as_str().and_then(model_rel).ok_or_else(|| crate::i18n::Msg::new("tools.skins.skinNamesFileIsnt", "That skin names a file that isn't a weapon model.").en())?;
        let slot_ok = match &target {
            Target::Weapon(_) => ["v", "p", "w"].contains(&slot),
            Target::Player(p) => slot == "m" && path.eq_ignore_ascii_case(&player_rel(p)),
            Target::Hands => slot == "v",
        };
        if !SLOTS.contains(&slot) || !slot_ok {
            return Err(crate::i18n::Msg::new("tools.skins.skinHasModelUnknown", "That skin has a model in an unknown place.").en().into());
        }
        let mut tex = Vec::new();
        for t in m["textures"].as_array().into_iter().flatten() {
            n += 1;
            if n > MAX_TEXTURES {
                return Err(crate::i18n::Msg::new("tools.skins.skinHasTooMany", "That skin has too many textures.").en().into());
            }
            let (w, h) = (t["width"].as_u64().unwrap_or(0) as u32, t["height"].as_u64().unwrap_or(0) as u32);
            if !(1..=2048).contains(&w) || !(1..=2048).contains(&h) {
                return Err(crate::i18n::Msg::new("tools.skins.skinHasTextureImpossible", "That skin has a texture of an impossible size.").en().into());
            }
            let png = t["png"].as_str().ok_or_else(|| crate::i18n::Msg::new("tools.skins.skinHasTextureWithout", "That skin has a texture without its picture.").en())?;
            decode_png(png, w, h)?;
            let tname: String = t["name"].as_str().unwrap_or("").chars().filter(|c| c.is_ascii_graphic()).take(64).collect();
            if target == Target::Hands && !is_hand_texture(&tname) {
                return Err(crate::i18n::Msg::new("tools.skins.handsSkinCanOnly", "A hands skin can only change hand textures.").en().into());
            }
            let mut row = json!({"index": t["index"].as_u64().unwrap_or(0).min(511), "name": tname, "width": w, "height": h, "masked": t["masked"].as_bool().unwrap_or(false), "png": png});
            if let Some(look) = check_look(&t["look"], w, h)? {
                row["look"] = look;
            }
            tex.push(row);
        }
        let mut layers = Vec::new();
        if target != Target::Hands {
            for l in m["layers"].as_array().into_iter().flatten() {
                if layers.len() >= MAX_LAYERS {
                    return Err(crate::i18n::Msg::new("tools.skins.modelCanHaveMost", "A model can have at most {{max}} stickers.").arg("max", MAX_LAYERS).en());
                }
                layers.push(check_layer(l)?);
            }
        }
        if !tex.is_empty() || !layers.is_empty() {
            models.push(json!({"slot": slot, "path": path, "textures": tex, "layers": layers}));
        }
    }
    if models.is_empty() {
        return Err(crate::i18n::Msg::new("tools.skins.skinDoesntChangeAny", "That skin doesn't change any texture.").en().into());
    }
    let mut out = json!({"format": FORMAT, "version": VERSION, "name": name, "weapon": weapon, "game": v["game"].as_str().unwrap_or(""), "dither": v["dither"].as_bool().unwrap_or(true),
              "created": v["created"].as_i64().unwrap_or(0), "models": models});
    // made by Career (an earned look): kept as a label
    if let Some(e) = v["earned"].as_object() {
        let txt = |k: &str| -> String { e.get(k).and_then(|x| x.as_str()).unwrap_or("").chars().filter(|c| !c.is_control()).take(80).collect() };
        out["earned"] = json!({"source": txt("source"), "unlock": txt("unlock"), "label": txt("label"), "career": txt("career")});
    }
    Ok(out)
}

pub(crate) fn read_skin(path: &Path) -> Result<Value, String> {
    let bytes = goldsrc::read_capped(path, "skin file", MAX_SKIN).map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_slice(&bytes).map_err(|_| crate::i18n::Msg::new("tools.skins.skinFileDamaged", "That skin file is damaged.").en())?;
    check_skin(&v)
}

fn applied_key(g: &crate::game::Game, id: &str) -> String {
    format!("WSkin:{id}:{}", crate::sounds::folder_tag(&g.dir))
}

/// Skins applied to this game: skin id → weapon.
fn applied(g: &crate::game::Game) -> std::collections::HashMap<String, String> {
    g.store
        .content
        .for_game(&g.dir)
        .into_iter()
        .filter(|(_, r)| r["section"] == SECTION)
        .filter_map(|(k, r)| Some((k.split(':').nth(1)?.to_string(), r["weapon"].as_str()?.to_string())))
        .collect()
}

fn list(g: &crate::game::Game) -> Value {
    let mut on = applied(g);
    if let Some(h) = hands_applied(g) {
        on.insert(h, HANDS.to_string());
    }
    let mut out: Vec<Value> = std::fs::read_dir(store(g))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let id = p.file_name()?.to_str()?.strip_suffix(".lsskin")?.to_string();
            if !valid_id(&id) {
                return None;
            }
            let s = read_skin(&p).ok()?;
            // a picture for the card: the first texture
            let first = &s["models"][0];
            let thumb = if first["textures"][0]["png"].is_string() { first["textures"][0]["png"].clone() } else { first["layers"][0]["png"].clone() };
            let count: usize = s["models"].as_array().map(|m| m.iter().map(|x| x["textures"].as_array().map_or(0, |t| t.len())).sum()).unwrap_or(0);
            let stickers: usize = s["models"].as_array().map(|m| m.iter().map(|x| x["layers"].as_array().map_or(0, |t| t.len())).sum()).unwrap_or(0);
            Some(json!({"id": id, "name": s["name"], "weapon": s["weapon"], "created": s["created"], "applied": on.contains_key(&id), "textures": count, "stickers": stickers, "thumb": thumb, "earned": s["earned"]}))
        })
        .collect();
    out.sort_by_key(|v| std::cmp::Reverse(v["created"].as_i64().unwrap_or(0)));
    json!({"skins": out, "game": g.name})
}

fn new_id(name: &str) -> String {
    let slug: String = name.to_ascii_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect::<String>().split('-').filter(|s| !s.is_empty()).collect::<Vec<_>>().join("-");
    let slug: String = slug.chars().take(30).collect();
    format!("{}-{:x}", if slug.is_empty() { "skin" } else { &slug }, (crate::sys::now() * 1000.0) as u64 & 0xffffff_ffff)
}

pub(super) fn save(g: &crate::game::Game, mut v: Value) -> Result<Value, String> {
    let id = match v["id"].as_str() {
        Some(id) if valid_id(id) => id.to_string(),
        _ => new_id(v["name"].as_str().unwrap_or("")),
    };
    // an earned look (Career's MVP gold trim...) changed in the studio (a part recolored, a
    // sticker) stays that earned look: the page doesn't send the mark back
    if v.get("earned").is_none_or(Value::is_null) {
        if let Ok(old) = skin_path(g, &id).and_then(|p| read_skin(&p)) {
            if old["earned"].is_object() && old["weapon"] == v["weapon"] {
                v["earned"] = old["earned"].clone();
            }
        }
    }
    v["format"] = json!(FORMAT);
    v["version"] = json!(VERSION);
    v["game"] = json!(g.name);
    if v["created"].as_i64().unwrap_or(0) == 0 {
        v["created"] = json!(crate::sys::now() as i64);
    }
    let s = check_skin(&v)?;
    let dir = store(g);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&skin_path(g, &id)?, serde_json::to_string(&s).unwrap_or_default().as_bytes()).map_err(|e| crate::i18n::Msg::new("tools.skins.couldntSaveSkin", "Couldn't save the skin: {{reason}}").arg("reason", &e).en())?;
    let reapplied = if is_applied(g, &id) { apply(g, &id).is_ok() } else { false };
    Ok(json!({"ok": true, "id": id, "reapplied": reapplied}))
}

/// A sticker ready to bake: its picture and place, and the body number it's placed on.
pub struct Sticker {
    pub picture: std::sync::Arc<goldsrc::decal::Picture>,
    pub place: goldsrc::decal::Place,
    pub body: u32,
}

/// A checked sticker (check_layer) made ready to bake.
pub fn sticker_of(l: &Value) -> Result<Sticker, String> {
    let png = l["png"].as_str().unwrap_or("");
    let picture = picture_cached(png)?;
    let f = |k: &str| l[k].as_f64().unwrap_or(0.0) as f32;
    let v3 = |k: &str| vec3_of(&l[k], 1e5).unwrap_or([0.0, 0.0, 1.0]);
    let place = goldsrc::decal::Place { point: v3("point"), normal: v3("normal"), angle: f("angle"), width: f("width"), height: f("height"), mirror: l["mirror"].as_bool().unwrap_or(false), opacity: l["opacity"].as_f64().unwrap_or(1.0) as f32 };
    Ok(Sticker { picture, place, body: l["body"].as_u64().unwrap_or(0) as u32 })
}

/// Decoded sticker pictures by their PNG text (the preview sends the same ones while dragging).
fn picture_cached(png: &str) -> Result<std::sync::Arc<goldsrc::decal::Picture>, String> {
    use std::hash::{Hash, Hasher};
    static CACHE: std::sync::Mutex<Vec<(u64, std::sync::Arc<goldsrc::decal::Picture>)>> = std::sync::Mutex::new(Vec::new());
    let mut h = std::collections::hash_map::DefaultHasher::new();
    png.hash(&mut h);
    let key = h.finish() ^ png.len() as u64;
    if let Some((_, p)) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(k, _)| *k == key) {
        return Ok(p.clone());
    }
    let p = std::sync::Arc::new(goldsrc::decal::Picture::new(&decode_any_png(png)?));
    let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    // (8-bit pictures with their levels: under 6 MB each, 12 kept)
    if c.len() >= 12 {
        c.remove(0);
    }
    c.push((key, p.clone()));
    Ok(p)
}

/// The stickers' overlays on a model, per texture (chrome textures get none: their look comes
/// from the light, not their UVs).
pub fn sticker_overlays(m: &mdl::Model, stickers: &[Sticker]) -> Result<Vec<Option<goldsrc::decal::Overlay>>, String> {
    let sizes: Vec<(u32, u32)> = m.textures.iter().map(|t| (t.width, t.height)).collect();
    let mut out: Vec<Option<goldsrc::decal::Overlay>> = vec![None; sizes.len()];
    // stickers placed on different body numbers (rare): each group on its own triangles, in order
    let mut bodies: Vec<u32> = stickers.iter().map(|s| s.body).collect();
    bodies.dedup();
    for body in bodies {
        let tris: Vec<goldsrc::decal::Tri> = goldsrc::decal::mesh_tris(m, body).into_iter().filter(|t| m.textures[t.tex].flags & mdl::TEX_CHROME == 0).collect();
        let layers: Vec<goldsrc::decal::Layer> = stickers.iter().filter(|s| s.body == body).map(|s| goldsrc::decal::Layer { picture: &s.picture, place: s.place }).collect();
        for (k, o) in goldsrc::decal::overlays(&tris, &sizes, &layers)?.into_iter().enumerate() {
            let Some(o) = o else { continue };
            match &mut out[k] {
                None => out[k] = Some(o),
                Some(prev) => {
                    for (d, s) in prev.px.iter_mut().zip(&o.px) {
                        *d = std::array::from_fn(|c| s[c] + d[c] * (1.0 - s[3]));
                    }
                    prev.bbox = match (prev.bbox, o.bbox) {
                        (Some(a), Some(b)) => Some((a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))),
                        (a, b) => a.or(b),
                    };
                }
            }
        }
    }
    Ok(out)
}

/// One model of a skin made from `base` (the game's original file): its painted textures
/// (matched by place and name, else by name, always the same size), then its stickers baked
/// over them, each changed texture through the quantizer and written in place. Returns the
/// bytes of the file the textures are in (the model, or its T file) and that file's path in
/// the game, None when nothing changed. `skipped` gets what didn't fit.
pub fn build_model(base: &Path, rel: &str, textures: &[&Value], stickers: &[Sticker], dither: bool, skipped: &mut Vec<String>) -> Result<Option<(Vec<u8>, String)>, String> {
    build_loaded(load(base)?, base, rel, textures, stickers, dither, skipped)
}

/// `build_model` on a model file's bytes whose textures are inside it (stock player models):
/// the changed file's bytes, None when nothing changed.
pub fn build_model_bytes(bytes: Vec<u8>, rel: &str, textures: &[&Value], stickers: &[Sticker], dither: bool, skipped: &mut Vec<String>) -> Result<Option<Vec<u8>>, String> {
    let model = mdl::Model::parse(bytes.clone()).map_err(|e| e.to_string())?;
    if model.textures.is_empty() {
        return Err(crate::i18n::Msg::new("tools.skins.modelKeepsTexturesAnother", "That model keeps its textures in another file.").en().into());
    }
    let here = PathBuf::from("model.mdl");
    Ok(build_loaded(Loaded { model, tex_path: here.clone(), tex_bytes: bytes }, &here, rel, textures, stickers, dither, skipped)?.map(|r| r.0))
}

fn build_loaded(l: Loaded, base: &Path, rel: &str, textures: &[&Value], stickers: &[Sticker], dither: bool, skipped: &mut Vec<String>) -> Result<Option<(Vec<u8>, String)>, String> {
    let mut bytes = l.tex_bytes.clone();
    let mut look: std::collections::BTreeMap<usize, image::RgbaImage> = std::collections::BTreeMap::new();
    for t in textures {
        let (w, h) = (t["width"].as_u64().unwrap_or(0) as u32, t["height"].as_u64().unwrap_or(0) as u32);
        let name = t["name"].as_str().unwrap_or("");
        let idx = t["index"].as_u64().unwrap_or(0) as usize;
        let fits = |i: usize| l.model.textures.get(i).is_some_and(|x| x.width == w && x.height == h);
        let at = if fits(idx) && l.model.textures[idx].name.eq_ignore_ascii_case(name) {
            Some(idx)
        } else {
            l.model.textures.iter().position(|x| x.name.eq_ignore_ascii_case(name) && x.width == w && x.height == h)
        };
        let Some(at) = at else {
            skipped.push(crate::i18n::Msg::new("tools.skins.skippedTexture", "{{name}} in {{path}} (your game's model has no texture like it)").arg("name", name).arg("path", &rel).en());
            continue;
        };
        look.entry(at).or_insert(decode_png(t["png"].as_str().unwrap_or(""), w, h)?);
    }
    if !stickers.is_empty() {
        for (k, o) in sticker_overlays(&l.model, stickers)?.into_iter().enumerate() {
            let Some(o) = o else { continue };
            let masked = l.model.textures[k].flags & mdl::TEX_MASKED != 0;
            let img = look.entry(k).or_insert_with(|| {
                let r = mdl::texture_rgba(&l.model.textures[k]);
                image::RgbaImage::from_raw(r.width, r.height, r.pixels).unwrap_or_default()
            });
            goldsrc::decal::bake(img, &o, masked);
        }
    }
    if look.is_empty() {
        return Ok(None);
    }
    for (at, img) in &look {
        let masked = l.model.textures[*at].flags & mdl::TEX_MASKED != 0;
        let q = texquant::quantize(img, masked, dither);
        mdl::write_texture(&mut bytes, *at, &q.pixels, &q.palette).map_err(|e| e.to_string())?;
    }
    // the file the textures are in: the model, or its T file beside it
    let tex_rel = if l.tex_path == base {
        rel.to_string()
    } else {
        let tname = l.tex_path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        match rel.rsplit_once('/') {
            Some((d, _)) => format!("{d}/{tname}"),
            None => tname,
        }
    };
    // the result must still be a model the game reads
    mdl::Model::parse(bytes.clone()).map_err(|e| crate::i18n::Msg::new("tools.skins.changedDidntReadBack", "The changed {{path}} didn't read back: {{reason}}").arg("path", &tex_rel).arg("reason", &e).en())?;
    Ok(Some((bytes, tex_rel)))
}

/// The applied hands skin's textures, for merging into view models (none when it's off).
fn hands_textures(g: &crate::game::Game) -> Vec<Value> {
    let Some(id) = hands_applied(g) else { return Vec::new() };
    let Ok(s) = read_skin(&skin_path(g, &id).unwrap_or_default()) else { return Vec::new() };
    s["models"].as_array().into_iter().flatten().flat_map(|m| m["textures"].as_array().cloned().unwrap_or_default()).collect()
}

/// The skin's models made from the game's originals (in a temporary folder), with the textures
/// that didn't fit said plainly. A weapon's view model also gets the applied hands skin's
/// textures (where the weapon's skin doesn't change them), even when the skin itself has no view
/// model. A hands skin (`only` = that weapon's view model path) goes on one view model.
fn build(g: &crate::game::Game, s: &Value, tmp: &Path, only: Option<&str>) -> Result<(Vec<(PathBuf, String)>, Vec<String>), String> {
    let weapon = s["weapon"].as_str().unwrap_or("");
    let target = target_of(weapon).ok_or_else(|| crate::i18n::Msg::new("tools.skins.skinWeaponLonerStrike", "That skin is for a weapon Loner-Strike doesn't know.").en())?;
    let allowed: Vec<String> = match &target {
        Target::Player(p) => vec![player_rel(p)],
        Target::Hands => only.map(|o| vec![o.to_string()]).unwrap_or_default(),
        Target::Weapon(_) => weapon_paths(g, weapon).ok_or_else(|| crate::i18n::Msg::new("tools.skins.skinsWeaponIsntYour", "That skin's weapon isn't in your game (a Weapon Studio weapon that was removed?).").en())?,
    };
    let dither = s["dither"].as_bool().unwrap_or(true);
    let hands = if matches!(target, Target::Weapon(_)) { hands_textures(g) } else { Vec::new() };
    let mut models: Vec<Value> = s["models"].as_array().cloned().unwrap_or_default();
    if let Target::Hands = target {
        // the hand textures, on this one view model
        let tex: Vec<Value> = models.iter().flat_map(|m| m["textures"].as_array().cloned().unwrap_or_default()).collect();
        models = allowed.iter().map(|p| json!({"slot": "v", "path": p, "textures": tex, "layers": []})).collect();
    } else if !hands.is_empty() {
        let v = weapon_paths(g, weapon).unwrap_or_default().into_iter().find(|p| p.rsplit('/').next().is_some_and(|f| f.to_ascii_lowercase().starts_with("v_")));
        if let Some(v) = v {
            if !models.iter().any(|m| m["slot"] == "v") {
                models.push(json!({"slot": "v", "path": v, "textures": [], "layers": []}));
            }
        }
    }
    let mut files = Vec::new();
    let mut skipped = Vec::new();
    for (k, m) in models.iter().enumerate() {
        let rel = m["path"].as_str().unwrap_or("").to_string();
        if !allowed.iter().any(|a| a.eq_ignore_ascii_case(&rel)) {
            skipped.push(crate::i18n::Msg::new("tools.skins.skippedNotWeapons", "{{path}} (not one of this weapon's models)").arg("path", &rel).en());
            continue;
        }
        let Some(base) = base_file(g, &rel, false) else {
            skipped.push(crate::i18n::Msg::new("tools.skins.skippedNotInGame", "{{path}} (not in your game)").arg("path", &rel).en());
            continue;
        };
        let mut textures: Vec<&Value> = m["textures"].as_array().into_iter().flatten().collect();
        if m["slot"] == "v" && !matches!(target, Target::Hands) {
            let own: Vec<String> = textures.iter().filter_map(|t| t["name"].as_str().map(str::to_ascii_lowercase)).collect();
            textures.extend(hands.iter().filter(|t| !own.contains(&t["name"].as_str().unwrap_or("").to_ascii_lowercase())));
        }
        let stickers: Vec<Sticker> = m["layers"].as_array().into_iter().flatten().map(sticker_of).collect::<Result<_, _>>()?;
        // (a hands texture another view model doesn't have isn't worth a line)
        let mut quiet = Vec::new();
        let r = build_model(&base, &rel, &textures, &stickers, dither, if matches!(target, Target::Hands) || m["textures"].as_array().is_none_or(|t| t.is_empty()) { &mut quiet } else { &mut skipped })?;
        if let Some((bytes, tex_rel)) = r {
            let out = tmp.join(format!("{k}.mdl"));
            std::fs::write(&out, &bytes).map_err(|e| e.to_string())?;
            files.push((out, tex_rel));
        }
    }
    Ok((files, skipped))
}

fn revert_weapon(g: &crate::game::Game, weapon: &str, except: Option<&str>) -> Result<usize, String> {
    let mut n = 0;
    for (id, w) in applied(g) {
        if w == weapon && Some(id.as_str()) != except {
            g.store.content.uninstall(&applied_key(g, &id))?;
            n += 1;
        }
    }
    Ok(n)
}

/// Installs built files as one record (one skin per weapon: what's on it now comes off first).
fn install(g: &crate::game::Game, key_id: &str, name: &Value, weapon: &str, skin: &str, files: &[(PathBuf, String)]) -> Result<(), String> {
    revert_weapon(g, weapon, None)?;
    let key = applied_key(g, key_id);
    let (entries, _) = g.store.content.install(&g.dir, &key, files)?;
    let mut rec = g.store.content.load();
    let seq = rec.values().filter_map(|r| r["seq"].as_i64()).max().unwrap_or(0) + 1;
    rec.insert(key.clone(), json!({"section": SECTION, "name": name, "weapon": weapon, "skin": skin, "date": crate::sys::now() as i64, "seq": seq, "game": g.dir.to_string_lossy(), "files": entries}));
    if let Err(e) = g.store.content.save(&rec) {
        let _ = g.store.content.uninstall_entry(&g.dir, &rec[&key]);
        return Err(e.to_string());
    }
    Ok(())
}

fn work_dir(g: &crate::game::Game) -> Result<PathBuf, String> {
    let work = crate::localdata::join(&g.app, "cache").join("weaponskins");
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    crate::sys::make_temp_dir(&work, "ws-").map_err(|e| e.to_string())
}

/// Applies a saved skin to the player's own game (client-side model files).
pub fn apply(g: &crate::game::Game, id: &str) -> Result<Value, String> {
    let s = read_skin(&skin_path(g, id)?)?;
    let weapon = s["weapon"].as_str().unwrap_or("").to_string();
    if weapon == HANDS {
        return apply_hands(g, id);
    }
    let tmp = work_dir(g)?;
    let r = (|| {
        let (files, skipped) = build(g, &s, &tmp, None)?;
        if files.is_empty() {
            return Err(crate::i18n::Msg::new("tools.skins.nothingSkinFitsYour", "Nothing of that skin fits your game's models. {{details}}").arg("details", skipped.join("; ")).en());
        }
        let _lock = crate::gamebanana::RECORDS.lock().unwrap_or_else(|e| e.into_inner());
        install(g, id, &s["name"], &weapon, id, &files)?;
        let mut v = json!({"ok": true, "files": files.len(), "skipped": skipped});
        super::community::list_keys(&mut v, &["skipped"]);
        Ok(v)
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    r
}

// ---- the hands: on every view model ------------------------------------------------------------

fn hands_file(g: &crate::game::Game) -> PathBuf {
    store(g).join("hands-applied.json")
}

/// The hands skin applied to this game, if any.
pub fn hands_applied(g: &crate::game::Game) -> Option<String> {
    let v: Value = serde_json::from_slice(&std::fs::read(hands_file(g)).ok()?).ok()?;
    v[crate::sounds::folder_tag(&g.dir)].as_str().filter(|id| valid_id(id)).map(str::to_string)
}

fn set_hands_applied(g: &crate::game::Game, id: Option<&str>) -> Result<(), String> {
    let mut v: Value = std::fs::read(hands_file(g)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_else(|| json!({}));
    let tag = crate::sounds::folder_tag(&g.dir);
    match id {
        Some(id) => v[&tag] = json!(id),
        None => {
            if let Some(o) = v.as_object_mut() {
                o.remove(&tag);
            }
        }
    }
    std::fs::create_dir_all(store(g)).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&hands_file(g), v.to_string().as_bytes()).map_err(|e| e.to_string())
}

/// The record key of the hands on one weapon's view model (no ':' in the id part).
fn hands_key_id(hands: &str, weapon: &str) -> String {
    format!("{hands}@{}", weapon.replace(':', "~"))
}

/// Puts each view model back in step with the hands: a weapon with its own skin applied gets
/// that skin again (which merges the hands in), the others the hands alone (or nothing, when
/// the hands are off).
fn refresh_view_models(g: &crate::game::Game, only: Option<&str>) -> Result<(usize, Vec<String>), String> {
    let mut hands = hands_applied(g);
    // (R-023: a hands skin whose file is gone can't be put on again: it's off, and every view
    // model gets its own hands back below)
    if hands.as_deref().is_some_and(|hid| !skin_path(g, hid).is_ok_and(|p| p.is_file())) {
        set_hands_applied(g, None)?;
        hands = None;
    }
    let on = applied(g);
    let mut n = 0;
    let mut skipped = Vec::new();
    for (weapon, path) in view_models(g).into_iter().filter(|(w, _)| only.is_none_or(|o| o == w)) {
        let own: Vec<String> = on.iter().filter(|(id, w)| **w == weapon && !id.contains('@')).map(|(id, _)| id.clone()).collect();
        if let Some(own) = own.first() {
            if let Err(e) = apply(g, own) {
                skipped.push(format!("{weapon}: {e}"));
            }
            n += 1;
            continue;
        }
        let _lock = crate::gamebanana::RECORDS.lock().unwrap_or_else(|e| e.into_inner());
        let Some(hid) = &hands else {
            revert_weapon(g, &weapon, None)?;
            continue;
        };
        let s = read_skin(&skin_path(g, hid)?)?;
        let tmp = work_dir(g)?;
        let r = build(g, &s, &tmp, Some(&path)).and_then(|(files, _)| {
            if files.is_empty() {
                // (a view model without these hand textures: left as it is)
                return Ok(());
            }
            n += 1;
            install(g, &hands_key_id(hid, &weapon), &s["name"], &weapon, hid, &files)
        });
        let _ = std::fs::remove_dir_all(&tmp);
        if let Err(e) = r {
            skipped.push(format!("{weapon}: {e}"));
        }
    }
    Ok((n, skipped))
}

fn apply_hands(g: &crate::game::Game, id: &str) -> Result<Value, String> {
    read_skin(&skin_path(g, id)?)?;
    set_hands_applied(g, Some(id))?;
    let (n, skipped) = refresh_view_models(g, None)?;
    if n == 0 {
        set_hands_applied(g, None)?;
        return Err(crate::i18n::Msg::new("tools.skins.noneYourGamesView", "None of your game's view models has those hand textures.").en().into());
    }
    let mut v = json!({"ok": true, "files": n, "skipped": skipped});
    super::community::list_keys(&mut v, &["skipped"]);
    Ok(v)
}

fn revert_hands(g: &crate::game::Game) -> Result<usize, String> {
    if hands_applied(g).is_none() {
        return Ok(0);
    }
    set_hands_applied(g, None)?;
    refresh_view_models(g, None)?;
    Ok(1)
}

/// Takes one applied skin off (the hands come back on its view model, if they're on).
pub fn revert(g: &crate::game::Game, id: &str) -> Result<usize, String> {
    if hands_applied(g).as_deref() == Some(id) {
        return revert_hands(g);
    }
    let Some(weapon) = applied(g).get(id).cloned() else { return Err(crate::i18n::Msg::new("tools.skins.skinIsnt", "That skin isn't on.").en().into()) };
    {
        let _lock = crate::gamebanana::RECORDS.lock().unwrap_or_else(|e| e.into_inner());
        g.store.content.uninstall(&applied_key(g, id))?;
    }
    if hands_applied(g).is_some() && target_of(&weapon).is_some_and(|t| matches!(t, Target::Weapon(_))) {
        refresh_view_models(g, Some(&weapon))?;
    }
    Ok(1)
}

/// Whether a saved skin is on in this game.
pub fn is_applied(g: &crate::game::Game, id: &str) -> bool {
    applied(g).contains_key(id) || hands_applied(g).as_deref() == Some(id)
}

#[derive(Deserialize)]
struct IdReq {
    #[serde(default)]
    id: String,
    #[serde(default)]
    weapon: String,
}

async fn api_list(State(st): State<Shared>) -> Response {
    match game(&st) {
        Ok(g) => blocking(move || Ok(list(&g))).await,
        Err(e) => fail(e),
    }
}

async fn api_get(State(st): State<Shared>, Query(q): Query<IdReq>) -> Response {
    match game(&st) {
        Ok(g) => blocking(move || {
            let mut s = read_skin(&skin_path(&g, &q.id)?)?;
            s["id"] = json!(q.id);
            Ok(s)
        })
        .await,
        Err(e) => fail(e),
    }
}

async fn api_save(State(st): State<Shared>, h: HeaderMap, body: Bytes) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    if body.len() as u64 > MAX_SKIN {
        return fail(crate::i18n::Msg::new("tools.skins.skinTooBig", "That skin is too big.").en());
    }
    let Ok(v) = serde_json::from_slice::<Value>(&body) else { return fail("bad request") };
    match game(&st) {
        Ok(g) => blocking(move || save(&g, v)).await,
        Err(e) => fail(e),
    }
}

async fn api_apply(State(st): State<Shared>, h: HeaderMap, Json(q): Json<IdReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    match game(&st) {
        Ok(g) => blocking(move || apply(&g, &q.id)).await,
        Err(e) => fail(e),
    }
}

async fn api_revert(State(st): State<Shared>, h: HeaderMap, Json(q): Json<IdReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    match game(&st) {
        Ok(g) => blocking(move || {
            let n = if !q.id.is_empty() {
                revert(&g, &q.id)?
            } else if q.weapon == HANDS {
                revert_hands(&g)?
            } else {
                let mine: Vec<String> = applied(&g).into_iter().filter(|(id, w)| *w == q.weapon && !id.contains('@')).map(|(id, _)| id).collect();
                let mut n = 0;
                for id in mine {
                    n += revert(&g, &id)?;
                }
                n
            };
            Ok(json!({"ok": true, "reverted": n}))
        })
        .await,
        Err(e) => fail(e),
    }
}

async fn api_delete(State(st): State<Shared>, h: HeaderMap, Json(q): Json<IdReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    match game(&st) {
        Ok(g) => blocking(move || {
            let p = skin_path(&g, &q.id)?;
            if is_applied(&g, &q.id) {
                revert(&g, &q.id)?;
            }
            std::fs::remove_file(&p).map_err(|e| e.to_string())?;
            Ok(json!({"ok": true}))
        })
        .await,
        Err(e) => fail(e),
    }
}

fn file_name_for(name: &str, ext: &str) -> String {
    let n: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
    format!("{}.{ext}", if n.is_empty() { "skin" } else { &n })
}

/// Saves a skin as a file to share (the system's Save dialog).
async fn api_export(State(st): State<Shared>, h: HeaderMap, Json(q): Json<IdReq>) -> Response {
    use tauri_plugin_dialog::DialogExt;
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (Ok(g), Some(app)) = (game(&st), st.app.get().cloned()) else { return fail(NO_GAME) };
    blocking(move || {
        let s = read_skin(&skin_path(&g, &q.id)?)?;
        let Some(dest) = app.dialog().file().set_title("Save the skin to share").set_file_name(file_name_for(s["name"].as_str().unwrap_or(""), "lsskin")).add_filter("Loner-Strike skin", &["lsskin"]).blocking_save_file() else {
            return Ok(json!({"cancelled": true}));
        };
        let dest = dest.into_path().map_err(|e| e.to_string())?;
        crate::sys::write_atomic(&dest, serde_json::to_string(&s).unwrap_or_default().as_bytes()).map_err(|e| crate::i18n::Msg::new("tools.assets.couldntSaveWhy", "Couldn't save it: {{reason}}").arg("reason", &e).en())?;
        Ok(json!({"ok": true, "file": dest.file_name().map(|n| n.to_string_lossy().to_string())}))
    })
    .await
}

/// Opens a shared skin file (the system's Open dialog), checked, then kept with your skins.
async fn api_import(State(st): State<Shared>, h: HeaderMap) -> Response {
    use tauri_plugin_dialog::DialogExt;
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (Ok(g), Some(app)) = (game(&st), st.app.get().cloned()) else { return fail(NO_GAME) };
    blocking(move || {
        let Some(p) = app.dialog().file().set_title("Open a Loner-Strike skin").add_filter("Loner-Strike skin", &["lsskin"]).blocking_pick_file() else {
            return Ok(json!({"cancelled": true}));
        };
        let p = p.into_path().map_err(|e| e.to_string())?;
        let mut s = read_skin(&p)?;
        s["created"] = json!(crate::sys::now() as i64);
        save(&g, s)
    })
    .await
}

#[derive(Deserialize)]
struct PngExport {
    png: String,
    width: u32,
    height: u32,
    name: String,
}

/// Saves one texture as a PNG for editing in an image editor.
async fn api_export_texture(State(st): State<Shared>, h: HeaderMap, Json(q): Json<PngExport>) -> Response {
    use tauri_plugin_dialog::DialogExt;
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let Some(app) = st.app.get().cloned() else { return fail("internal error") };
    blocking(move || {
        let img = decode_png(&q.png, q.width, q.height)?;
        let png = goldsrc::png(img.width(), img.height(), img.as_raw(), true).map_err(|e| e.to_string())?;
        let stem = q.name.rsplit_once('.').map(|x| x.0).unwrap_or(&q.name).to_string();
        let Some(dest) = app.dialog().file().set_title("Save the texture as a picture").set_file_name(file_name_for(&stem, "png")).add_filter("PNG picture", &["png"]).blocking_save_file() else {
            return Ok(json!({"cancelled": true}));
        };
        let dest = dest.into_path().map_err(|e| e.to_string())?;
        crate::sys::write_atomic(&dest, &png).map_err(|e| crate::i18n::Msg::new("tools.assets.couldntSaveWhy", "Couldn't save it: {{reason}}").arg("reason", &e).en())?;
        Ok(json!({"ok": true, "file": dest.file_name().map(|n| n.to_string_lossy().to_string())}))
    })
    .await
}

// ---- Community: the "skin" kind ---------------------------------------------------------------
//
// Package: skins/skin.lsskin (the skin file, the same one Share saves), skins/preview.png|jpg,
// loner-strike.json, README.txt. Nothing else. Get puts the skin with your skins (checked like a
// file you open, check_skin); you apply it in Skin Studio. A skin of a shared custom weapon
// (`custom:gb<id>_<name>`) needs that weapon: Get fetches it first (needs_weapons), like a mode's.

pub const MAX_ZIP: u64 = 24 << 20;
const PKG_SKIN: &str = "skins/skin.lsskin";
const PKG_PREVIEW: &str = "skins/preview";

/// A shared skin as the community list shows it (`skin` on an entry).
#[derive(Debug, Clone, serde::Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct ItemSkin {
    pub weapon: String,
    pub textures: u32,
    pub models: u32,
}

#[derive(Deserialize)]
pub struct SkinPublishReq {
    #[serde(flatten)]
    pub publish: super::community::PublishReq,
    /// the preview picture (PNG or JPEG, base64): Skin Studio's 3D view
    pub preview: super::community::Shot,
}

/// The id a skin from Community has among your skins (its Community key).
pub fn shared_id(key: &str) -> String {
    let k: String = key.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).take(56).collect();
    format!("cm-{k}")
}

/// What a skin changes: its textures and stickers (Community shows it as one count).
fn tex_count(s: &Value) -> usize {
    s["models"].as_array().map(|m| m.iter().map(|x| x["textures"].as_array().map_or(0, |t| t.len()) + x["layers"].as_array().map_or(0, |t| t.len())).sum()).unwrap_or(0)
}

/// A skin target's name for people: the weapon's, the player model's, or "Hands".
pub fn target_label(w: &str) -> String {
    if w == HANDS {
        return "Hands".into();
    }
    if let Some(p) = w.strip_prefix("player:") {
        return PLAYERS.iter().find(|x| x.0 == p).map(|x| x.1.to_string()).unwrap_or_else(|| p.to_string());
    }
    STOCK.iter().find(|(i, _)| *i == w).map(|(_, l)| l.to_string()).unwrap_or_else(|| w.trim_start_matches("custom:").to_string())
}

/// Where a skin's weapon goes in Community's weapon list: stock weapons in Skin Studio's order,
/// then the player models, the hands, and Weapon Studio weapons ("custom") last.
pub fn facet_order(w: &str) -> usize {
    if let Some(i) = STOCK.iter().position(|(id, _)| *id == w) {
        return i;
    }
    if let Some(i) = w.strip_prefix("player:").and_then(|p| PLAYERS.iter().position(|x| x.0 == p)) {
        return 100 + i;
    }
    if w == HANDS { 200 } else { 300 }
}

/// What publishing this skin would need fixed first.
fn skin_blockers(s: &Value) -> (Vec<String>, Vec<String>) {
    let weapon = s["weapon"].as_str().unwrap_or("");
    let mut blockers = Vec::new();
    let mut needs = Vec::new();
    if let Some(n) = weapon.strip_prefix("custom:") {
        if super::weaponkind::is_shared_name(n) {
            needs.push(n.to_string());
        } else {
            blockers.push(crate::i18n::Msg::new("tools.skins.ownWeaponSkin", "It's a skin of {{name}}, your own Weapon Studio weapon: others don't have that weapon. Share the weapon in Weapon Studio first, or share skins of game weapons and of weapons from Community.").arg("name", n).en());
        }
    }
    (blockers, needs)
}

pub fn readiness(g: &crate::game::Game, id: &str) -> Result<Value, String> {
    let s = read_skin(&skin_path(g, id)?)?;
    let (blockers, needs) = skin_blockers(&s);
    let paths: Vec<String> = s["models"].as_array().into_iter().flatten().filter_map(|m| m["path"].as_str().map(str::to_string)).collect();
    let w = s["weapon"].as_str().unwrap_or("");
    let label = target_label(w);
    let mut v = json!({"id": id, "name": s["name"], "weapon": s["weapon"], "label": label, "textures": tex_count(&s), "models": paths, "needs": needs, "blockers": blockers, "member": super::community::known_member()});
    // (each blocker's key, for Publish to show it translated)
    super::community::list_keys(&mut v, &["blockers"]);
    Ok(v)
}

pub fn build_package(g: &crate::game::Game, id: &str, req: &SkinPublishReq, out_dir: &Path) -> Result<super::community::Package, String> {
    use super::community::{decode_shot, md5_hex, package_refusal, Item, Kind, Package, SCHEMA};
    use sha2::Digest;
    use std::io::Write;
    let s = read_skin(&skin_path(g, id)?)?;
    let (blockers, needs) = skin_blockers(&s);
    if let Some(b) = blockers.first() {
        return Err(b.clone());
    }
    let one = |t: &str, n: usize| t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(n).collect::<String>();
    let title = one(&req.publish.title, 80);
    let author = one(&req.publish.author, 40);
    if title.is_empty() || author.is_empty() {
        return Err(crate::i18n::Msg::new("tools.community.giveNameSayMade", "Give it a name and say who made it (your GameBanana name).").en().into());
    }
    let member = if req.publish.member > 0 { req.publish.member } else { super::community::known_member() };
    if super::creaturepack::namespace_of(member).is_none() {
        return Err(crate::i18n::Msg::new("tools.skins.addYourGamebananaProfile", "Add your GameBanana profile link: Community lists what you share under your GameBanana account.").en().into());
    }
    let (pic, ext) = if req.preview.data.is_empty() { return Err(crate::i18n::Msg::new("tools.creaturekind.addPreviewPictureD", "Add a preview picture (the 3D view).").en().into()) } else { decode_shot(&req.preview)? };
    let weapon = s["weapon"].as_str().unwrap_or("").to_string();
    let now = crate::sys::now() as u64;
    let item = Item {
        kind: Kind::Skin,
        name: title.clone(),
        author: author.clone(),
        summary: one(&req.publish.summary, 400),
        skin: Some(ItemSkin { weapon: weapon.clone(), textures: tex_count(&s) as u32, models: s["models"].as_array().map_or(0, |m| m.len()) as u32 }),
        needs_weapons: needs.clone(),
        added: now,
        updated: now,
        ..Default::default()
    };
    let label = target_label(&weapon);
    let mut readme = format!(
        "{title}\r\nby {author}\r\n\r\n{}\r\n\r\nA weapon skin for the {label} in Counter-Strike 1.6 and Condition Zero, made with Loner-Strike's Skin Studio (lonerstrike.com).\r\nIn the app: Community, Get, then apply it in Skin Studio. Only the look changes, on your own computer.\r\n",
        item.summary
    );
    if !needs.is_empty() {
        readme.push_str(&format!("\r\nNeeds the custom weapon {} (Weapon Studio, from Community): Get fetches it.\r\n", needs.join(", ")));
    }
    let mut file = s.clone();
    file["name"] = json!(title);
    file["created"] = json!(0);
    let manifest = json!({"schema": SCHEMA, "app": env!("CARGO_PKG_VERSION"), "item": item});
    let entries: Vec<(String, Vec<u8>)> = vec![
        ("README.txt".into(), readme.into_bytes()),
        ("loner-strike.json".into(), serde_json::to_vec_pretty(&manifest).unwrap_or_default()),
        (format!("{PKG_PREVIEW}.{ext}"), pic.clone()),
        (PKG_SKIN.into(), serde_json::to_vec(&file).unwrap_or_default()),
    ];
    let contents: Vec<String> = entries.iter().map(|e| e.0.clone()).collect();
    if let Some(why) = package_refusal(&item, &contents) {
        return Err(why);
    }
    std::fs::create_dir_all(out_dir).map_err(|e| crate::i18n::Msg::new("tools.classes.share.noFolder", "Couldn't make the packages folder ({{reason}}).").arg("reason", &e).en())?;
    let stem = format!("{}-skin-loner-strike", file_name_for(&title, "x").trim_end_matches(".x").to_ascii_lowercase());
    let mut buf = std::io::Cursor::new(Vec::new());
    {
        let mut z = zip::ZipWriter::new(&mut buf);
        let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (path, body) in &entries {
            z.start_file(path.as_str(), opts).map_err(|e| e.to_string())?;
            z.write_all(body).map_err(|e| e.to_string())?;
        }
        z.finish().map_err(|e| e.to_string())?;
    }
    let bytes = buf.into_inner();
    if bytes.len() as u64 > MAX_ZIP {
        return Err(crate::i18n::Msg::new("tools.skins.skinTooBigShare", "The skin is too big to share.").en().into());
    }
    crate::sys::write_atomic(&out_dir.join(format!("{stem}.zip")), &bytes).map_err(|e| crate::i18n::Msg::new("tools.classes.share.cantSave", "Couldn't save the package ({{reason}}).").arg("reason", &e).en())?;
    let shot_dir = out_dir.join(format!("{stem}-screenshots"));
    let _ = std::fs::remove_dir_all(&shot_dir);
    std::fs::create_dir_all(&shot_dir).map_err(|e| crate::i18n::Msg::new("tools.classes.share.cantSavePreview", "Couldn't save the preview ({{reason}}).").arg("reason", &e).en())?;
    let shot = format!("{stem}-1.{ext}");
    std::fs::write(shot_dir.join(&shot), &pic).map_err(|e| crate::i18n::Msg::new("tools.classes.share.cantSavePreview", "Couldn't save the preview ({{reason}}).").arg("reason", &e).en())?;
    let pkg = Package {
        file: format!("{stem}.zip"),
        size: bytes.len() as u64,
        md5: md5_hex(&bytes),
        sha256: sha2::Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect(),
        contents,
        screenshots: vec![shot],
        item,
        warnings: vec![],
    };
    let _ = std::fs::write(out_dir.join(format!("{stem}.json")), serde_json::to_vec_pretty(&pkg).unwrap_or_default());
    Ok(pkg)
}

/// What to type into GameBanana's submit form (weapon skins go among the game's weapon skins).
pub fn gamebanana_form(p: &super::community::Package) -> Value {
    let it = &p.item;
    let weapon = it.skin.as_ref().map(|s| s.weapon.as_str()).unwrap_or("");
    let label = target_label(&weapon);
    let mut text = format!(
        "{}\n\nA weapon skin for the {label}, made with Loner-Strike's Skin Studio (lonerstrike.com): open Community in the app, click Get, then apply it in Skin Studio. Only the look changes, on your own computer: the download is a skin file (pictures for the weapon's textures) that the app turns into the game's model files. No client mod, nothing runs code.\n",
        it.summary
    );
    if !it.needs_weapons.is_empty() {
        text.push_str(&format!("\n- Needs the custom weapon {} from Community (the app fetches it).", it.needs_weapons.join(", ")));
    }
    json!({
        "submitUrl": "https://gamebanana.com/mods/add", "game": "Counter-Strike 1.6", "category": "Skins > Weapons",
        "title": it.name, "text": text, "tag": {"title": super::community::TAG_TITLE, "value": super::community::TAG_VALUE}, "file": p.file, "md5": p.md5,
    })
}

/// The files a skin package may hold (anything else: refused, nothing kept).
pub fn package_files_ok(names: &[String]) -> Result<(), String> {
    for n in names {
        let low = n.to_ascii_lowercase();
        let preview = low.strip_prefix("skins/preview.").is_some_and(|e| ["png", "jpg", "jpeg"].contains(&e));
        if !(low == PKG_SKIN || preview || low == "loner-strike.json" || low == "readme.txt") {
            return Err(crate::i18n::Msg::new("tools.skins.skinsDownloadHasFile", "The skin's download has a file a skin doesn't (\"{{name}}\"), so it wasn't added.").arg("name", &n).en());
        }
    }
    if !names.iter().any(|n| n.eq_ignore_ascii_case(PKG_SKIN)) {
        return Err(crate::i18n::Msg::new("tools.skins.downloadHasNoSkin", "The download has no skin in it.").en().into());
    }
    Ok(())
}

/// Get: the skin goes in with your skins under its Community key (an update replaces it, and a
/// skin that was on your game is applied again).
pub fn install_shared(g: &crate::game::Game, src: &Path, mut note: super::communitylib::Installed, item: Option<&super::community::Item>) -> Result<Value, String> {
    let names: Vec<String> = crate::archive::walk(src).iter().filter_map(|p| p.strip_prefix(src).ok().map(|r| r.to_string_lossy().replace('\\', "/"))).collect();
    package_files_ok(&names)?;
    let path = names.iter().find(|n| n.eq_ignore_ascii_case(PKG_SKIN)).map(|n| src.join(n)).ok_or_else(|| crate::i18n::Msg::new("tools.skins.downloadHasNoSkin", "The download has no skin in it.").en())?;
    let mut s = read_skin(&path)?;
    // the list's entry and the file agree on the weapon
    if let Some(w) = item.and_then(|i| i.skin.as_ref()).map(|k| k.weapon.as_str()) {
        if w != s["weapon"].as_str().unwrap_or("") {
            return Err(crate::i18n::Msg::new("tools.skins.skinDownloadAnotherWeapon", "The skin in the download is for another weapon than its Community page says, so it wasn't added.").en().into());
        }
    }
    let id = shared_id(&note.key());
    if !note.name.is_empty() {
        s["name"] = json!(clean_name(&note.name).unwrap_or_else(|_| s["name"].as_str().unwrap_or("").to_string()));
    }
    s["created"] = json!(crate::sys::now() as i64);
    s["id"] = json!(id);
    let r = save(g, s)?;
    note.installed = crate::sys::now() as u64;
    note.pending = 0;
    if let Err(e) = super::communitylib::save(&super::communitylib::lib_dir(), &note) {
        let _ = std::fs::remove_file(skin_path(g, &id)?);
        return Err(e);
    }
    let msg = if r["reapplied"] == json!(true) { crate::i18n::Msg::new("tools.skins.installedUpdated", "Updated the skin, and in your game too.") } else { crate::i18n::Msg::new("tools.skins.installedAdded", "Added the skin to Skin Studio. Apply it there to see it in your game.") }.en();
    Ok(json!({"ok": true, "kind": "skin", "skin": id, "message": msg}))
}

/// Remove: off your game if it's on, then out of your skins.
pub fn uninstall_shared(g: &crate::game::Game, key: &str) -> Result<(), String> {
    let id = shared_id(key);
    // (R-023: taken off the way Revert does, hands skins included, while its file is still here
    // to say what it changed; revert takes the records lock itself)
    if is_applied(g, &id) {
        revert(g, &id)?;
    }
    let p = skin_path(g, &id)?;
    if p.exists() {
        std::fs::remove_file(&p).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn packages_dir() -> PathBuf {
    crate::localdata::join(&crate::sys::app_dir().join("tools").join("community"), "packages")
}

async fn api_publish_ready(State(st): State<Shared>, axum::extract::Path(id): axum::extract::Path<String>) -> Response {
    match game(&st) {
        Ok(g) => blocking(move || readiness(&g, &id)).await,
        Err(e) => fail(e),
    }
}

async fn api_publish(State(st): State<Shared>, h: HeaderMap, axum::extract::Path(id): axum::extract::Path<String>, Json(req): Json<SkinPublishReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    match game(&st) {
        Ok(g) => blocking(move || {
            let pkg = build_package(&g, &id, &req, &packages_dir())?;
            Ok(json!({"package": pkg, "form": super::community::publish_form(&pkg, req.publish.member)}))
        })
        .await,
        Err(e) => fail(e),
    }
}

// ---- stickers in the editor ---------------------------------------------------------------------

/// Parsed models the sticker preview works on (it asks many times while a sticker is dragged).
fn model_cached(path: &Path) -> Result<std::sync::Arc<mdl::Model>, String> {
    static CACHE: std::sync::Mutex<Vec<(PathBuf, u64, std::time::SystemTime, std::sync::Arc<mdl::Model>)>> = std::sync::Mutex::new(Vec::new());
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    let (len, time) = (meta.len(), meta.modified().unwrap_or(std::time::UNIX_EPOCH));
    if let Some(m) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|c| c.0 == path && c.1 == len && c.2 == time).map(|c| c.3.clone()) {
        return Ok(m);
    }
    let m = std::sync::Arc::new(load(path)?.model);
    let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if c.len() >= 4 {
        c.remove(0);
    }
    c.push((path.to_path_buf(), len, time, m.clone()));
    Ok(m)
}

#[derive(Deserialize)]
struct DecalReq {
    path: String,
    #[serde(default)]
    current: bool,
    #[serde(default)]
    layers: Vec<Value>,
}

/// The stickers' overlays on a model's textures, for the editor to lay over its painted
/// textures: per texture that got any, the painted rectangle as a PNG (straight alpha) and where
/// it goes; and each sticker's outline on the model.
fn decals(g: &crate::game::Game, q: &DecalReq) -> Result<Value, String> {
    let rel = model_rel(&q.path).ok_or_else(|| crate::i18n::Msg::new("tools.skins.isntWeaponModel", "That isn't a weapon model.").en())?;
    let path = base_file(g, &rel, q.current).ok_or_else(|| crate::i18n::Msg::new("tools.skins.modelIsntGameFolder", "That model isn't in the game folder.").en())?;
    let m = model_cached(&path)?;
    if q.layers.len() > MAX_LAYERS {
        return Err(crate::i18n::Msg::new("tools.skins.modelCanHaveMost", "A model can have at most {{max}} stickers.").arg("max", MAX_LAYERS).en());
    }
    let stickers: Vec<Sticker> = q.layers.iter().map(|l| check_layer(l).and_then(|l| sticker_of(&l))).collect::<Result<_, _>>()?;
    let mut tex = Vec::new();
    for (k, o) in sticker_overlays(&m, &stickers)?.into_iter().enumerate() {
        let Some(o) = o else { continue };
        let Some((x0, y0, x1, y1)) = o.bbox else { continue };
        let full = o.rgba();
        let crop = image::imageops::crop_imm(&full, x0, y0, x1 - x0, y1 - y0).to_image();
        tex.push(json!({"index": k, "x": x0, "y": y0, "w": x1 - x0, "h": y1 - y0, "png": data_png(crop.width(), crop.height(), crop.as_raw())?}));
    }
    let outlines: Vec<Value> = stickers.iter().map(|s| goldsrc::decal::frame(&s.place).map(|f| json!(f.corners())).unwrap_or(Value::Null)).collect();
    Ok(json!({"textures": tex, "outlines": outlines}))
}

async fn api_decals(State(st): State<Shared>, h: HeaderMap, Json(q): Json<DecalReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    match game(&st) {
        Ok(g) => blocking(move || decals(&g, &q)).await,
        Err(e) => fail(e),
    }
}

#[derive(Deserialize)]
struct SpotQ {
    path: String,
    #[serde(default)]
    current: bool,
    spot: String,
}

/// A ready-made place for a sticker (chest, back, arm on a player; either side of a weapon).
async fn api_spot(State(st): State<Shared>, Query(q): Query<SpotQ>) -> Response {
    match game(&st) {
        Ok(g) => blocking(move || {
            let rel = model_rel(&q.path).ok_or_else(|| crate::i18n::Msg::new("tools.skins.isntWeaponModel", "That isn't a weapon model.").en())?;
            let path = base_file(&g, &rel, q.current).ok_or_else(|| crate::i18n::Msg::new("tools.skins.modelIsntGameFolder", "That model isn't in the game folder.").en())?;
            let m = model_cached(&path)?;
            let spot = super::playerskins::Spot::parse(&q.spot).ok_or_else(|| crate::i18n::Msg::new("tools.skins.unknownPlace", "Unknown place.").en())?;
            let p = super::playerskins::preset(&m, spot).ok_or_else(|| crate::i18n::Msg::new("tools.skins.couldntFindPlaceModel", "Couldn't find that place on this model.").en())?;
            Ok(json!({"point": p.point, "normal": p.normal, "width": p.width, "height": p.height, "angle": p.angle}))
        })
        .await,
        Err(e) => fail(e),
    }
}

// ---- to a server of yours -----------------------------------------------------------------------

/// The id a skin has in a server's content list (servercontent.rs): out of GameBanana's range,
/// so its folder name (ls<id>) never meets a download's.
pub fn server_mod_id(skin: &str) -> i64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in skin.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    9_000_000_000 + (h % 900_000_000) as i64
}

fn server_section(s: &Value) -> Result<&'static str, String> {
    match target_of(s["weapon"].as_str().unwrap_or("")) {
        Some(Target::Weapon(w)) if !w.starts_with("custom:") => Ok("skins"),
        Some(Target::Player(p)) if p != "vip" => Ok("players"),
        Some(Target::Weapon(_)) => Err(crate::i18n::Msg::new("tools.skins.weaponStudioWeaponsSkin", "A Weapon Studio weapon's skin goes to a server with the weapon (Send my weapons in Weapon Studio).").en().into()),
        Some(Target::Player(_)) => Err(crate::i18n::Msg::new("tools.skins.vipsModelCantGo", "The VIP's model can't go to a server on its own.").en().into()),
        _ => Err(crate::i18n::Msg::new("tools.skins.handsGoServerInside", "Hands go to a server inside each weapon's view model: send a weapon skin.").en().into()),
    }
}

/// Puts a skin on a server of yours (its folder here; a server on another computer gets its copy
/// here, then the upload): the skin's models under their own names, swapped in by gm_content for
/// everyone (weapons) or the players of the model's class (player models: a GIGN skin on GIGN only). Players download them when they join
/// (and from FastDL when it's set up). `remove`: takes it off again.
pub fn send_to_server(g: &crate::game::Game, id: &str, game_dir: &Path, remove: bool) -> Result<Value, String> {
    let s = read_skin(&skin_path(g, id)?)?;
    let section = server_section(&s)?;
    let mod_id = server_mod_id(id);
    let on = crate::servercontent::load(game_dir).iter().any(|i| i["mod"].as_i64() == Some(mod_id) && i["section"] == section);
    if !remove {
        if let Some(Target::Player(p)) = target_of(s["weapon"].as_str().unwrap_or("")) {
            if !crate::servercontent::classes_for(game_dir).contains(&p.as_str()) {
                return Err(crate::i18n::Msg::new("tools.skins.nobodyPlaysServerCondition", "Nobody plays {{name}} on that server: it's a Condition Zero class, and the server runs Counter-Strike 1.6.").arg("name", target_label(&format!("player:{p}"))).en());
            }
        }
    }
    if on {
        crate::servercontent::remove(game_dir, section, mod_id)?;
    }
    if remove {
        return Ok(json!({"ok": true, "removed": on}));
    }
    let tmp = work_dir(g)?;
    let r = (|| {
        let (files, skipped) = build(g, &s, &tmp, None)?;
        // under the game's own file names (the content list names them from those)
        let named = tmp.join("named");
        std::fs::create_dir_all(&named).map_err(|e| e.to_string())?;
        let mut list = Vec::new();
        for (f, rel) in &files {
            let n = rel.rsplit('/').next().unwrap_or(rel);
            let dest = named.join(n.to_ascii_lowercase());
            std::fs::copy(f, &dest).map_err(|e| e.to_string())?;
            list.push(dest);
        }
        if list.is_empty() {
            return Err(crate::i18n::Msg::new("tools.skins.nothingSkinFitsYour", "Nothing of that skin fits your game's models. {{details}}").arg("details", skipped.join("; ")).en());
        }
        let info = json!({"name": s["name"], "author": "", "url": ""});
        let placed = crate::servercontent::add(game_dir, section, mod_id, &info, &list)?;
        if let Some(Target::Player(p)) = target_of(s["weapon"].as_str().unwrap_or("")) {
            // a skin of one class's model is worn by that class only (gm_content reads the class
            // each player picked); its team is who
            let mut items = crate::servercontent::load(game_dir);
            if let Some(it) = items.iter_mut().find(|i| i["mod"].as_i64() == Some(mod_id) && i["section"] == section) {
                crate::servercontent::set_who(it, None, Some(&p), game_dir)?;
            }
            crate::servercontent::save(game_dir, &items)?;
        }
        let mut v = json!({"ok": true, "files": placed, "skipped": skipped});
        super::community::list_keys(&mut v, &["skipped"]);
        Ok(v)
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    r
}

fn server_targets(g: &crate::game::Game) -> Vec<crate::servers::Entry> {
    crate::servers::load().into_iter().filter(|e| e.ready && !crate::steam::same_dir(&e.dir.join(&e.game), &g.dir)).collect()
}

async fn api_servers(State(st): State<Shared>, Query(q): Query<IdReq>) -> Response {
    match game(&st) {
        Ok(g) => blocking(move || {
            let mod_id = server_mod_id(&q.id);
            // a player skin's class: a Condition Zero class has no one playing it on a 1.6 server
            let class = skin_path(&g, &q.id).ok().and_then(|p| read_skin(&p).ok()).and_then(|s| match target_of(s["weapon"].as_str().unwrap_or("")) {
                Some(Target::Player(p)) => Some(p),
                _ => None,
            });
            let list: Vec<Value> = server_targets(&g)
                .iter()
                .map(|e| {
                    let dir = e.dir.join(&e.game);
                    let on = crate::servercontent::load(&dir).iter().any(|i| i["mod"].as_i64() == Some(mod_id));
                    let fits = class.as_deref().is_none_or(|c| crate::servercontent::classes_for(&dir).contains(&c));
                    json!({"id": e.id, "name": e.name, "remote": e.remote.is_some(), "game": e.game, "on": on, "fits": fits})
                })
                .collect();
            Ok(json!({"servers": list}))
        })
        .await,
        Err(e) => fail(e),
    }
}

#[derive(Deserialize)]
struct SendReq {
    id: String,
    server: String,
    #[serde(default)]
    remove: bool,
}

async fn api_send(State(st): State<Shared>, h: HeaderMap, Json(q): Json<SendReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    match game(&st) {
        Ok(g) => blocking(move || {
            let e = server_targets(&g).into_iter().find(|e| e.id == q.server).ok_or_else(|| crate::i18n::Msg::new("tools.classes.send.gone", "That server isn't in your list any more.").en())?;
            let mut v = send_to_server(&g, &q.id, &e.dir.join(&e.game), q.remove)?;
            crate::servers::mark_changed(&e.id);
            if e.remote.is_some() {
                if let Err(err) = crate::servers::sync(&e, false) {
                    v["warning"] = json!(crate::i18n::Msg::new("tools.classes.send.uploadFailed", "Saved in its copy here, but the upload failed ({{reason}}). It goes up with the next upload.").arg("reason", err).en());
                }
            }
            Ok(v)
        })
        .await,
        Err(e) => fail(e),
    }
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/skins/weapons", get(api_weapons))
        .route("/api/tools/skins/model", get(api_model))
        .route("/api/tools/skins/parts", get(api_parts))
        .route("/api/tools/skins/recolor-part", post(api_recolor_part))
        .route("/api/tools/skins/bundle", get(api_bundle))
        .route("/api/tools/skins/quantize", post(api_quantize))
        .route("/api/tools/skins/list", get(api_list))
        .route("/api/tools/skins/get", get(api_get))
        .route("/api/tools/skins/save", post(api_save).layer(axum::extract::DefaultBodyLimit::max(MAX_SKIN as usize + (1 << 20))))
        .route("/api/tools/skins/decals", post(api_decals).layer(axum::extract::DefaultBodyLimit::max(MAX_SKIN as usize + (1 << 20))))
        .route("/api/tools/skins/spot", get(api_spot))
        .route("/api/tools/skins/servers", get(api_servers))
        .route("/api/tools/skins/send", post(api_send))
        .route("/api/tools/skins/apply", post(api_apply))
        .route("/api/tools/skins/revert", post(api_revert))
        .route("/api/tools/skins/delete", post(api_delete))
        .route("/api/tools/skins/export", post(api_export))
        .route("/api/tools/skins/import", post(api_import))
        .route("/api/tools/skins/export-texture", post(api_export_texture))
        .route("/api/tools/community/publish-skin/:id", get(api_publish_ready).post(api_publish).layer(axum::extract::DefaultBodyLimit::max(16 << 20)))
}

#[cfg(test)]
const DATA_REL: &str = "addons/amxmodx/data/gamemodes";

#[cfg(test)]
mod tests {
    use super::*;

    fn png_of(w: u32, h: u32, c: [u8; 4]) -> String {
        data_png(w, h, &[c; 1].iter().cycle().take((w * h) as usize).flatten().copied().collect::<Vec<u8>>()).unwrap()
    }

    #[test]
    fn model_paths() {
        assert_eq!(model_rel("models/v_ak47.mdl").as_deref(), Some("models/v_ak47.mdl"));
        assert_eq!(model_rel("models\\custom\\v_x.mdl").as_deref(), Some("models/custom/v_x.mdl"));
        for bad in ["v_ak47.mdl", "models/../liblist.gam", "models/v_ak47.dll", "sound/x.mdl", "models/a/b/c/d.mdl", "models/.mdl", "/models/x.mdl"] {
            assert!(model_rel(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn skin_files_are_checked() {
        let good = json!({"format": FORMAT, "version": 1, "name": "Pink AK", "weapon": "ak47", "models": [
            {"slot": "v", "path": "models/v_ak47.mdl", "textures": [{"index": 0, "name": "skin.bmp", "width": 8, "height": 8, "png": png_of(8, 8, [255, 105, 180, 255])}]}
        ]});
        let s = check_skin(&good).unwrap();
        assert_eq!(s["name"], "Pink AK");
        let mut b = good.clone();
        b["models"][0]["path"] = json!("../../hl.exe");
        assert!(check_skin(&b).is_err());
        let mut b = good.clone();
        b["weapon"] = json!("bfg");
        assert!(check_skin(&b).is_err());
        let mut b = good.clone();
        b["models"][0]["textures"][0]["width"] = json!(16);
        assert!(check_skin(&b).is_err(), "picture size must match");
        let mut b = good.clone();
        b["format"] = json!("other");
        assert!(check_skin(&b).is_err());
        let mut b = good;
        b["name"] = json!("   ");
        assert!(check_skin(&b).is_err());
    }

    fn layer(png: &str) -> Value {
        json!({"kind": "text", "name": "Tag", "png": png, "point": [10.0, 1.5, 3.0], "normal": [0.0, 1.0, 0.0], "angle": 15.0, "width": 6.0, "height": 2.0,
               "mirror": true, "opacity": 0.75, "body": 0, "text": {"text": "LONER", "font": "stencil", "color": "#FF5FB8", "outline": "#000000"}, "junk": 1})
    }

    /// Version 2 keeps stickers (as layers you can edit again), reads version 1 as before, and
    /// round-trips through the file unchanged.
    #[test]
    fn layers_round_trip_in_the_skin_file() {
        let pic = png_of(32, 16, [255, 255, 255, 255]);
        let v2 = json!({"format": FORMAT, "version": 2, "name": "Pink AK", "weapon": "ak47", "dither": true, "models": [
            {"slot": "v", "path": "models/v_ak47.mdl", "textures": [{"index": 0, "name": "skin.bmp", "width": 8, "height": 8, "png": png_of(8, 8, [255, 105, 180, 255])}], "layers": [layer(&pic)]},
            {"slot": "w", "path": "models/w_ak47.mdl", "layers": [layer(&pic)]}
        ]});
        let a = check_skin(&v2).unwrap();
        assert_eq!(a["version"], 2);
        let l = &a["models"][0]["layers"][0];
        assert_eq!(l["text"]["text"], "LONER");
        assert_eq!(l["text"]["color"], "#ff5fb8");
        assert_eq!(l["mirror"], true);
        assert!(l.get("junk").is_none());
        // a stickers-only model is kept
        assert_eq!(a["models"][1]["textures"].as_array().unwrap().len(), 0);
        let text = serde_json::to_string(&a).unwrap();
        let b = check_skin(&serde_json::from_str(&text).unwrap()).unwrap();
        assert_eq!(a, b, "round trip");
        // the sticker bakes as written
        let st = sticker_of(l).unwrap();
        assert_eq!(st.place.point, [10.0, 1.5, 3.0]);
        assert!(st.place.mirror && (st.place.opacity - 0.75).abs() < 1e-6 && (st.place.angle - 15.0).abs() < 1e-6);
        // version 1 reads, and comes out as version 2 with no stickers
        let v1 = json!({"format": FORMAT, "version": 1, "name": "Old", "weapon": "ak47", "models": [
            {"slot": "v", "path": "models/v_ak47.mdl", "textures": [{"index": 0, "name": "skin.bmp", "width": 8, "height": 8, "png": png_of(8, 8, [1, 2, 3, 255])}]}]});
        let o = check_skin(&v1).unwrap();
        assert_eq!(o["version"], VERSION);
        assert_eq!(o["models"][0]["layers"].as_array().unwrap().len(), 0);
        // newer than this app: refused
        let mut v3 = v2.clone();
        v3["version"] = json!(3);
        assert!(check_skin(&v3).is_err());
        // bad stickers
        for (k, bad) in [("point", json!([1, 2])), ("normal", json!([0, 0, 0])), ("width", json!(0)), ("kind", json!("script")), ("png", json!("!!"))] {
            let mut b = v2.clone();
            b["models"][1]["layers"][0][k] = bad;
            assert!(check_skin(&b).is_err(), "{k}");
        }
        let mut b = v2.clone();
        b["models"][1]["layers"] = json!(vec![layer(&pic); MAX_LAYERS + 1]);
        assert!(check_skin(&b).is_err(), "too many stickers");
        // a picture bigger than 1024: refused
        let mut b = v2.clone();
        b["models"][1]["layers"][0]["png"] = json!(png_of(1100, 4, [0, 0, 0, 255]));
        assert!(check_skin(&b).is_err());
    }

    /// A texture's look (its colors and part recolors) is kept in the file so the skin opens
    /// editable; skins without one still read; a bad look is refused like a bad sticker.
    #[test]
    fn looks_round_trip_in_the_skin_file() {
        let tex = |look: Value| json!({"index": 0, "name": "skin.bmp", "width": 8, "height": 8, "png": png_of(8, 8, [255, 105, 180, 255]), "look": look});
        let skin = |look: Value| json!({"format": FORMAT, "version": 2, "name": "Grip", "weapon": "ak47", "models": [{"slot": "v", "path": "models/v_ak47.mdl", "textures": [tex(look)]}]});
        let look = json!({"hue": 30, "saturation": -20, "brightness": 5, "tint": {"color": "#C2A36B", "amount": 70},
            "fills": [{"part": "grip", "mode": "hue", "color": "#c2a36b", "hue": 60, "amount": 100, "junk": 1}],
            "picture": png_of(8, 8, [1, 2, 3, 255]), "base": png_of(8, 8, [4, 5, 6, 255]), "baked": true, "junk": 2});
        let a = check_skin(&skin(look)).unwrap();
        let l = &a["models"][0]["textures"][0]["look"];
        assert_eq!(l["hue"], 30);
        assert_eq!(l["tint"]["color"], "#c2a36b");
        assert_eq!(l["fills"][0]["part"], "grip");
        assert_eq!(l["fills"][0]["hue"], 60);
        assert!(l["fills"][0].get("junk").is_none() && l.get("junk").is_none());
        assert!(l["picture"].is_string() && l["base"].is_string() && l["baked"] == true);
        let b = check_skin(&serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap()).unwrap();
        assert_eq!(a, b, "round trip");
        // only the fields given: the rest as plain
        let a = check_skin(&skin(json!({"fills": [{"part": "barrel", "mode": "color", "color": "#1d1d1f", "hue": 0, "amount": 40}]}))).unwrap();
        let l = &a["models"][0]["textures"][0]["look"];
        assert_eq!((l["hue"].clone(), l["saturation"].clone()), (json!(0), json!(0)));
        assert!(l.get("tint").is_none() && l.get("picture").is_none() && l.get("baked").is_none());
        // no look (a skin saved before looks were kept): reads as before, without one
        let a = check_skin(&skin(Value::Null)).unwrap();
        assert!(a["models"][0]["textures"][0].get("look").is_none());
        // bad looks
        for bad in [
            json!("hue"),
            json!({"hue": 999}),
            json!({"tint": {"color": "red", "amount": 50}}),
            json!({"fills": [{"part": "../grip", "mode": "hue", "color": "#000000", "hue": 0, "amount": 1}]}),
            json!({"fills": [{"part": "grip", "mode": "paint", "color": "#000000", "hue": 0, "amount": 1}]}),
            json!({"fills": [{"part": "grip", "mode": "tint", "color": "#000000", "hue": 0, "amount": 101}]}),
            json!({"picture": png_of(16, 8, [0, 0, 0, 255])}),
            json!({"base": "!!"}),
        ] {
            assert!(check_skin(&skin(bad.clone())).is_err(), "{bad}");
        }
    }

    #[test]
    fn player_and_hands_targets() {
        assert_eq!(target_of("player:gign"), Some(Target::Player("gign".into())));
        assert_eq!(target_of("hands"), Some(Target::Hands));
        assert!(target_of("player:zombie").is_none() && target_of("player:../x").is_none());
        let pic = png_of(4, 4, [0, 0, 0, 255]);
        let p = json!({"format": FORMAT, "version": 2, "name": "CT logo", "weapon": "player:gign", "models": [{"slot": "m", "path": "models/player/gign/gign.mdl", "layers": [layer(&pic)]}]});
        assert!(check_skin(&p).is_ok());
        // a player skin can't write another file
        let mut b = p.clone();
        b["models"][0]["path"] = json!("models/player/sas/sas.mdl");
        assert!(check_skin(&b).is_err());
        let mut b = p.clone();
        b["models"][0]["slot"] = json!("v");
        assert!(check_skin(&b).is_err());
        // hands: hand textures only, and no stickers
        let tex = |n: &str| json!({"index": 0, "name": n, "width": 8, "height": 8, "png": png_of(8, 8, [200, 150, 120, 255])});
        let h = json!({"format": FORMAT, "version": 2, "name": "Gloves", "weapon": "hands", "models": [{"slot": "v", "path": "models/v_ak47.mdl", "textures": [tex("view_glove.bmp")], "layers": [layer(&pic)]}]});
        let c = check_skin(&h).unwrap();
        assert_eq!(c["models"][0]["layers"].as_array().unwrap().len(), 0);
        let mut b = h.clone();
        b["models"][0]["textures"] = json!([tex("barrel.bmp")]);
        assert!(check_skin(&b).is_err());
        assert!(is_hand_texture("view_glove.bmp") && is_hand_texture("handfinal256.bmp") && is_hand_texture("view_skin.BMP"));
        assert!(!is_hand_texture("forearm.bmp") && !is_hand_texture("barrel.bmp") && !is_hand_texture("handle.bmp"));
        assert_eq!(target_label("player:leet"), "Elite Crew");
        // a server's content id stays clear of GameBanana's and fits the plugin's names
        let id = server_mod_id("pink-ak-1234");
        assert!(id >= 9_000_000_000 && format!("ls{id}").len() <= 31);
        assert_eq!(id, server_mod_id("pink-ak-1234"));
        assert_ne!(id, server_mod_id("pink-ak-1235"));
    }

    /// A sticker baked on the real v_ak47 from the test copy of the game: the textures under it
    /// change, nothing else in the file, and the result reads back.
    #[test]
    #[ignore]
    fn real_model_takes_a_sticker() {
        let Ok(hl) = std::env::var("LS_TEST_GAME") else { return };
        let p = Path::new(&hl).join("cstrike/models/w_ak47.mdl");
        let good = std::fs::read(&p).unwrap();
        let m = mdl::Model::parse(good.clone()).unwrap();
        let place = super::super::playerskins::preset(&m, super::super::playerskins::Spot::WeaponSide).expect("a side");
        let pic = png_of(64, 32, [255, 255, 255, 255]);
        let l = json!({"kind": "image", "png": pic, "point": place.point, "normal": place.normal, "width": place.width, "height": place.width / 2.0});
        let st = vec![sticker_of(&check_layer(&l).unwrap()).unwrap()];
        let ov = sticker_overlays(&m, &st).unwrap();
        assert!(ov.iter().any(|o| o.is_some()), "the sticker landed");
        let mut skipped = Vec::new();
        let out = build_model_bytes(good.clone(), "models/w_ak47.mdl", &[], &st, true, &mut skipped).unwrap().unwrap();
        let slots = mdl::texture_slots(&good).unwrap();
        let inside = |k: usize| slots.iter().any(|s| k >= s.at && k < s.at + (s.width * s.height) as usize + s.palette_len);
        assert!(good.iter().zip(&out).enumerate().all(|(k, (x, y))| x == y || inside(k)));
        assert_ne!(good, out);
        mdl::Model::parse(out).unwrap();
    }

    #[test]
    fn islands_of_the_fixture() {
        let m = mdl::Model::parse(mdl::fixture::build(false)).unwrap();
        let isl = islands(&m);
        assert_eq!(isl.len(), m.textures.len());
        assert_eq!(isl[0].len(), (m.textures[0].width * m.textures[0].height) as usize);
        // the strip's two triangles share corners: one piece
        let ids: std::collections::BTreeSet<u16> = isl[0].iter().copied().filter(|&v| v > 0).collect();
        assert_eq!(ids.len(), 1, "{ids:?}");
    }

    /// A real stock model (LS_TEST_GAME=<Half-Life folder>): every texture rewritten with a
    /// quantized pink picture loads back, and every byte outside the textures is the game's.
    #[test]
    #[ignore]
    fn real_model_round_trip() {
        let Ok(hl) = std::env::var("LS_TEST_GAME") else { return };
        for f in ["v_ak47.mdl", "p_ak47.mdl", "w_ak47.mdl"] {
            let p = Path::new(&hl).join("cstrike/models").join(f);
            let good = std::fs::read(&p).unwrap();
            let m = mdl::Model::parse(good.clone()).unwrap();
            let slots = mdl::texture_slots(&good).unwrap();
            let mut b = good.clone();
            let mut want = Vec::new();
            for (i, t) in m.textures.iter().enumerate() {
                let img = image::RgbaImage::from_fn(t.width, t.height, |x, y| image::Rgba([255, (95 + x % 40) as u8, (184 - y % 50) as u8, 255]));
                let q = texquant::quantize(&img, t.flags & mdl::TEX_MASKED != 0, true);
                mdl::write_texture(&mut b, i, &q.pixels, &q.palette).unwrap();
                want.push(q.pixels);
            }
            let m2 = mdl::Model::parse(b.clone()).unwrap();
            for (i, t) in m2.textures.iter().enumerate() {
                assert_eq!(t.pixels, want[i], "{f} texture {i}");
            }
            assert_eq!(m2.bones, m.bones);
            assert_eq!(m2.sequences, m.sequences);
            let inside = |k: usize| slots.iter().any(|s| k >= s.at && k < s.at + (s.width * s.height) as usize + s.palette_len);
            assert_eq!(b.len(), good.len());
            assert!(good.iter().zip(&b).enumerate().all(|(k, (x, y))| x == y || inside(k)), "{f}: only texture bytes change");
        }
    }

    #[test]
    fn hostile_uvs_finish_quickly() {
        // a million triangles, each spanning far past a 2048×2048 texture, all disconnected
        let list: Vec<[(i32, i32); 3]> = (0..1_000_000).map(|i| [(-30000 + (i % 7), -30000), (30000, -30000 + (i % 11)), (0, 30000 + (i % 13))]).collect();
        let t = std::time::Instant::now();
        let px = islands_of(2048, 2048, &list);
        assert_eq!(px.len(), 2048 * 2048);
        assert!(t.elapsed() < std::time::Duration::from_secs(20), "took {:?}", t.elapsed());
        // and a normal one still fills: a triangle over the top-left half of an 8×8 texture
        let px = islands_of(8, 8, &[[(0, 0), (8, 0), (0, 8)]]);
        assert!(px.iter().filter(|&&v| v == 1).count() >= 28);
    }

    #[test]
    fn community_skin_kind() {
        // the package may only hold the skin, its preview, the manifest and the readme
        let ok = |v: &[&str]| package_files_ok(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert!(ok(&["skins/skin.lsskin", "skins/preview.png", "loner-strike.json", "README.txt"]).is_ok());
        assert!(ok(&["skins/preview.png"]).is_err(), "no skin");
        for bad in ["models/v_ak47.mdl", "skins/x.amxx", "skins/other.lsskin", "addons/metamod/x.dll"] {
            assert!(ok(&["skins/skin.lsskin", bad]).is_err(), "{bad}");
        }
        assert_eq!(shared_id("mod-123"), "cm-mod-123");
        assert!(valid_id(&shared_id("mod/../123")));
        // a stock weapon's skin needs nothing; a shared weapon's needs it; your own weapon's can't go
        let s = |w: &str| json!({"weapon": w});
        assert_eq!(skin_blockers(&s("ak47")), (vec![], vec![]));
        assert_eq!(skin_blockers(&s("custom:gb7_disc")), (vec![], vec!["gb7_disc".to_string()]));
        assert_eq!(skin_blockers(&s("custom:disc")).0.len(), 1);
        // an index entry of the kind reads back with its weapon
        let it: super::super::community::Item = serde_json::from_value(json!({"kind": "skin", "gb": 5, "name": "Pink AK", "skin": {"weapon": "ak47", "textures": 3, "models": 2}})).unwrap();
        assert_eq!(it.kind, super::super::community::Kind::Skin);
        assert_eq!(it.skin.unwrap().weapon, "ak47");
        assert!(super::super::community::Kind::Skin.can_install());
    }

    #[test]
    fn a_skin_package_round_trip() {
        let root = std::env::temp_dir().join(format!("ls-skinpkg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("hl/cstrike/models")).unwrap();
        std::fs::create_dir_all(root.join("app")).unwrap();
        let g = crate::game::Game::with_app_dir(&root.join("hl"), "cstrike", &root.join("app"));
        let v = json!({"format": FORMAT, "version": 1, "name": "Pink AK", "weapon": "ak47", "models": [
            {"slot": "v", "path": "models/v_ak47.mdl", "textures": [{"index": 0, "name": "wood.bmp", "width": 8, "height": 4, "png": png_of(8, 4, [255, 95, 184, 255])}]}]});
        let id = save(&g, v).unwrap()["id"].as_str().unwrap().to_string();
        let mut req = SkinPublishReq { publish: Default::default(), preview: super::super::community::Shot { name: "p.png".into(), data: png_of(4, 4, [1, 2, 3, 255]) } };
        req.publish.title = "Pink AK".into();
        req.publish.author = "jam".into();
        req.publish.member = 42;
        let pkg = build_package(&g, &id, &req, &root.join("out")).unwrap();
        assert_eq!(pkg.item.kind, super::super::community::Kind::Skin);
        assert_eq!(pkg.item.skin.as_ref().unwrap().weapon, "ak47");
        assert!(pkg.item.needs_weapons.is_empty());
        package_files_ok(&pkg.contents).unwrap();
        // the zip holds exactly that, and its skin file passes the open check
        let f = std::fs::File::open(root.join("out").join(&pkg.file)).unwrap();
        let mut z = zip::ZipArchive::new(f).unwrap();
        let mut body = String::new();
        std::io::Read::read_to_string(&mut z.by_name(PKG_SKIN).unwrap(), &mut body).unwrap();
        let back = check_skin(&serde_json::from_str(&body).unwrap()).unwrap();
        assert_eq!(back["weapon"], "ak47");
        // no profile, no name: refused; your own Weapon Studio weapon's skin: refused
        req.publish.member = 0;
        req.publish.title = String::new();
        assert!(build_package(&g, &id, &req, &root.join("out")).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Per-class player skins on real test servers (LS_TEST_GAME = a folder with the game's
    /// cstrike and czero models; LS_TEST_SERVERS = test servers' game folders, ";" between):
    /// Skin Studio skins of single classes go on each server through send_to_server, plus an older
    /// team-wide Get more player model on Counter-Strike's. The servers are then run by hand
    /// (gm_content + a class check plugin) to see who wears what.
    #[test]
    #[ignore]
    fn per_class_player_skins_on_test_servers() {
        let (Ok(hl), Ok(servers)) = (std::env::var("LS_TEST_GAME"), std::env::var("LS_TEST_SERVERS")) else { return };
        let hl = Path::new(&hl);
        let app = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "perclass-").unwrap();
        let mut png = Vec::new();
        image::RgbaImage::from_pixel(64, 64, image::Rgba([255, 95, 184, 255])).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let sticker = super::super::playerskins::StickerSpec { png, spot: super::super::playerskins::Spot::Chest, size: 2.0, opacity: 1.0 };
        for dir in servers.split(';').filter(|s| !s.is_empty()) {
            let dir = Path::new(dir);
            let game = dir.file_name().unwrap().to_string_lossy().to_lowercase();
            for it in crate::servercontent::load(dir) {
                crate::servercontent::remove(dir, it["section"].as_str().unwrap(), it["mod"].as_i64().unwrap()).unwrap();
            }
            let g = crate::game::Game::with_app_dir(hl, &game, &app);
            let classes: &[&str] = if game == "czero" { &["gign", "spetsnaz", "militia"] } else { &["gign", "leet"] };
            for c in classes {
                let id = super::super::playerskins::make_skin(&g, &format!("player:{c}"), &format!("Pink {c}"), std::slice::from_ref(&sticker), None).unwrap();
                let r = send_to_server(&g, &id, dir, false).unwrap();
                eprintln!("{game}: {c} -> {r}");
            }
            if game == "cstrike" {
                // an older setup: a Get more player model for the whole CT team (no class)
                let urban = hl.join("cstrike/models/player/urban/urban.mdl");
                crate::servercontent::add(dir, "players", 5, &json!({"name": "Old CT model"}), &[urban]).unwrap();
                let mut items = crate::servercontent::load(dir);
                crate::servercontent::set_who(items.iter_mut().find(|i| i["mod"] == 5).unwrap(), Some("ct"), None, dir).unwrap();
                crate::servercontent::save(dir, &items).unwrap();
                // a Condition Zero class's skin can't go to a 1.6 server
                let cz = crate::game::Game::with_app_dir(hl, "czero", &app);
                let id = super::super::playerskins::make_skin(&cz, "player:spetsnaz", "Pink spetsnaz", std::slice::from_ref(&sticker), None).unwrap();
                let e = send_to_server(&cz, &id, dir, false).unwrap_err();
                assert!(e.contains("Condition Zero"), "{e}");
            }
            let ini = std::fs::read_to_string(dir.join(DATA_REL).join("content.ini")).unwrap();
            eprintln!("{game} content.ini:\n{ini}");
            for c in classes {
                assert!(ini.lines().any(|l| l.starts_with("player ") && l.ends_with(&format!(" {c}"))), "{c}");
            }
        }
        let _ = std::fs::remove_dir_all(&app);
    }

    /// Your own game (LS_TEST_GAME = a copy of the game's cstrike and czero models; changed and
    /// put back): a skin applied for one class rewrites that class's model file only, so in a
    /// game only players of that class wear it, Condition Zero's own classes included.
    #[test]
    #[ignore]
    fn a_class_skin_in_your_own_game_changes_that_class_only() {
        let Ok(hl) = std::env::var("LS_TEST_GAME") else { return };
        let hl = Path::new(&hl);
        let app = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "ownclass-").unwrap();
        let mut png = Vec::new();
        image::RgbaImage::from_pixel(64, 64, image::Rgba([255, 95, 184, 255])).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let sticker = super::super::playerskins::StickerSpec { png, spot: super::super::playerskins::Spot::Chest, size: 2.0, opacity: 1.0 };
        let read_all = |dir: &Path| -> std::collections::BTreeMap<String, Vec<u8>> {
            std::fs::read_dir(dir.join("models/player")).unwrap().flatten().filter_map(|e| {
                let n = e.file_name().to_string_lossy().to_string();
                std::fs::read(e.path().join(format!("{n}.mdl"))).ok().map(|b| (n, b))
            }).collect()
        };
        for (game, class) in [("cstrike", "gign"), ("czero", "spetsnaz"), ("czero", "militia")] {
            let g = crate::game::Game::with_app_dir(hl, game, &app);
            let before = read_all(&g.dir);
            let id = super::super::playerskins::make_skin(&g, &format!("player:{class}"), &format!("Pink {class}"), std::slice::from_ref(&sticker), None).unwrap();
            apply(&g, &id).unwrap();
            let after = read_all(&g.dir);
            let changed: Vec<&String> = before.keys().filter(|k| before[*k] != after[*k]).collect();
            eprintln!("{game}: applied {class}: changed {changed:?} of {} class models", before.len());
            assert_eq!(changed, [class], "{game}: only {class}'s model file");
            revert(&g, &id).unwrap();
            assert_eq!(read_all(&g.dir), before, "{game}: put back");
        }
        let _ = std::fs::remove_dir_all(&app);
    }

    /// R-023: removing a Community hands skin takes the hands off first (like Revert); a hands
    /// skin whose file is gone is turned off when the view models are refreshed, and the
    /// refresh carries on instead of failing.
    #[test]
    fn removing_a_shared_hands_skin_takes_the_hands_off() {
        let root = std::env::temp_dir().join(format!("ls-skinhands-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("hl/cstrike/models")).unwrap();
        std::fs::create_dir_all(root.join("app")).unwrap();
        let g = crate::game::Game::with_app_dir(&root.join("hl"), "cstrike", &root.join("app"));
        let key = "mod-77";
        let id = shared_id(key);
        let p = skin_path(&g, &id).unwrap();
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "{}").unwrap();
        set_hands_applied(&g, Some(&id)).unwrap();
        assert!(is_applied(&g, &id));
        uninstall_shared(&g, key).unwrap();
        assert_eq!(hands_applied(&g), None, "the hands came off with it");
        assert!(!p.exists());
        // (an older removal left the hands on with no file: the next refresh turns them off)
        std::fs::write(g.dir.join("models/v_ak47.mdl"), b"IDST").unwrap();
        set_hands_applied(&g, Some(&id)).unwrap();
        refresh_view_models(&g, None).unwrap();
        assert_eq!(hands_applied(&g), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn ids() {
        let id = new_id("My Pink AK!!");
        assert!(id.starts_with("my-pink-ak-"), "{id}");
        assert!(valid_id(&id));
        assert!(!valid_id("../x"));
        assert!(!valid_id(""));
    }
}
