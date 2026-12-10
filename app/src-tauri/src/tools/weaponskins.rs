//! Weapon skins (2.0): new textures on a weapon's models, nothing else changed.
//!
//! A skin is a set of replaced textures for one weapon's first-person (v_), in-hand (p_) and
//! on-the-ground (w_) models: stock weapons, and Weapon Studio's custom weapons (their own
//! model files, or the base's). Pictures become 8-bit textures in texquant.rs; the model file
//! is the game's own with only those textures' pixels and palettes rewritten in place
//! (mdl::write_texture), so its sequences, bones and attributes stay exactly the game's.
//!
//! Skins are kept in <app>/weaponskins/<id>.lsskin, the same JSON file people share
//! ("loner-strike-skin", version 1: the weapon, each model's path and its replaced textures as
//! PNGs of 256 colours or fewer). Applying one writes the changed models into the game folder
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
const SLOTS: [&str; 3] = ["v", "p", "w"];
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
    answer(tokio::task::spawn_blocking(f).await.unwrap_or_else(|_| Err("Loner-Strike hit an internal error in Weapon skins. Try again.".into())))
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
fn base_file(g: &crate::game::Game, rel: &str, current: bool) -> Option<PathBuf> {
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
struct Loaded {
    model: mdl::Model,
    /// the file the textures are in (the model, or its T file), and its bytes
    tex_path: PathBuf,
    tex_bytes: Vec<u8>,
}

fn load(path: &Path) -> Result<Loaded, String> {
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
    json!({"game": g.name, "weapons": list})
}

/// The weapon a skin is for, and the model paths it may write (refused otherwise: a shared
/// skin can't write anything but that weapon's models).
fn weapon_paths(g: &crate::game::Game, weapon: &str) -> Option<Vec<String>> {
    let w = weapons(g);
    let found = w["weapons"].as_array()?.iter().find(|x| x["id"] == weapon)?.clone();
    Some(found["models"].as_array()?.iter().filter_map(|m| m["path"].as_str().map(str::to_string)).collect())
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
fn islands(m: &mdl::Model) -> Vec<Vec<u16>> {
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

fn data_png(w: u32, h: u32, rgba: &[u8]) -> Result<String, String> {
    let png = goldsrc::png(w, h, rgba, true).map_err(|e| e.to_string())?;
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
}

fn decode_png(s: &str, w: u32, h: u32) -> Result<image::RgbaImage, String> {
    let b64 = s.strip_prefix("data:image/png;base64,").unwrap_or(s);
    if b64.len() > (MAX_SKIN as usize) {
        return Err("That picture is too big.".into());
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim()).map_err(|_| "That picture isn't readable.".to_string())?;
    let mut r = image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
    let mut lim = image::Limits::default();
    lim.max_image_width = Some(2048);
    lim.max_image_height = Some(2048);
    lim.max_alloc = Some(64 << 20);
    r.limits(lim);
    let img = r.decode().map_err(|_| "That picture isn't a readable PNG.".to_string())?.to_rgba8();
    if img.width() != w || img.height() != h {
        return Err(format!("The picture is {}×{}, the texture {w}×{h}.", img.width(), img.height()));
    }
    Ok(img)
}

#[derive(Deserialize)]
struct ModelQ {
    path: String,
    #[serde(default)]
    current: bool,
}

fn model_info(g: &crate::game::Game, q: &ModelQ) -> Result<Value, String> {
    let rel = model_rel(&q.path).ok_or("That isn't a weapon model.")?;
    let path = base_file(g, &rel, q.current).ok_or("That model isn't in the game folder.")?;
    let l = load(&path)?;
    let isl = islands(&l.model);
    let mut tex = Vec::new();
    for (i, t) in l.model.textures.iter().enumerate() {
        let masked = t.flags & mdl::TEX_MASKED != 0;
        let rgba = mdl::texture_rgba(t).pixels;
        let labels: Vec<u8> = isl[i].iter().flat_map(|v| v.to_le_bytes()).collect();
        tex.push(json!({
            "index": i, "name": t.name, "width": t.width, "height": t.height, "flags": t.flags, "masked": masked,
            "chrome": t.flags & mdl::TEX_CHROME != 0, "png": data_png(t.width, t.height, &rgba)?,
            "islands": base64::engine::general_purpose::STANDARD.encode(labels),
        }));
    }
    Ok(json!({"path": rel, "name": l.model.name, "textures": tex}))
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
        let rel = model_rel(&q.path).ok_or("That isn't a weapon model.")?;
        let path = base_file(&g, &rel, q.current).ok_or("That model isn't in the game folder.")?;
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

fn skin_path(g: &crate::game::Game, id: &str) -> Result<PathBuf, String> {
    if !valid_id(id) {
        return Err("That isn't a saved skin.".into());
    }
    Ok(store(g).join(format!("{id}.lsskin")))
}

fn clean_name(n: &str) -> Result<String, String> {
    let n: String = n.trim().chars().filter(|c| !c.is_control()).take(MAX_NAME).collect();
    if n.is_empty() {
        return Err("Give your skin a name.".into());
    }
    Ok(n)
}

/// A skin file checked: format, version, name, weapon, and each model's path and textures
/// (PNG data the right size). Returns it tidied (unknown fields dropped).
pub fn check_skin(v: &Value) -> Result<Value, String> {
    if v["format"] != FORMAT || v["version"].as_i64() != Some(1) {
        return Err("That isn't a Loner-Strike skin file (or it's from a newer version).".into());
    }
    let name = clean_name(v["name"].as_str().unwrap_or(""))?;
    let weapon = v["weapon"].as_str().unwrap_or("");
    let weapon_ok = STOCK.iter().any(|(id, _)| *id == weapon) || weapon.strip_prefix("custom:").is_some_and(super::weapons::valid_name);
    if !weapon_ok {
        return Err("That skin is for a weapon Loner-Strike doesn't know.".into());
    }
    let mut models = Vec::new();
    let mut n = 0;
    for m in v["models"].as_array().ok_or("That skin has no models.")? {
        let slot = m["slot"].as_str().unwrap_or("");
        let path = m["path"].as_str().and_then(model_rel).ok_or("That skin names a file that isn't a weapon model.")?;
        if !SLOTS.contains(&slot) {
            return Err("That skin has a model in an unknown place.".into());
        }
        let mut tex = Vec::new();
        for t in m["textures"].as_array().into_iter().flatten() {
            n += 1;
            if n > MAX_TEXTURES {
                return Err("That skin has too many textures.".into());
            }
            let (w, h) = (t["width"].as_u64().unwrap_or(0) as u32, t["height"].as_u64().unwrap_or(0) as u32);
            if !(1..=2048).contains(&w) || !(1..=2048).contains(&h) {
                return Err("That skin has a texture of an impossible size.".into());
            }
            let png = t["png"].as_str().ok_or("That skin has a texture without its picture.")?;
            decode_png(png, w, h)?;
            let tname: String = t["name"].as_str().unwrap_or("").chars().filter(|c| c.is_ascii_graphic()).take(64).collect();
            tex.push(json!({"index": t["index"].as_u64().unwrap_or(0).min(511), "name": tname, "width": w, "height": h, "masked": t["masked"].as_bool().unwrap_or(false), "png": png}));
        }
        if !tex.is_empty() {
            models.push(json!({"slot": slot, "path": path, "textures": tex}));
        }
    }
    if models.is_empty() {
        return Err("That skin doesn't change any texture.".into());
    }
    Ok(json!({"format": FORMAT, "version": 1, "name": name, "weapon": weapon, "game": v["game"].as_str().unwrap_or(""), "dither": v["dither"].as_bool().unwrap_or(true),
              "created": v["created"].as_i64().unwrap_or(0), "models": models}))
}

fn read_skin(path: &Path) -> Result<Value, String> {
    let bytes = goldsrc::read_capped(path, "skin file", MAX_SKIN).map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_slice(&bytes).map_err(|_| "That skin file is damaged.".to_string())?;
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
    let on = applied(g);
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
            let thumb = s["models"][0]["textures"][0]["png"].clone();
            let count: usize = s["models"].as_array().map(|m| m.iter().map(|x| x["textures"].as_array().map_or(0, |t| t.len())).sum()).unwrap_or(0);
            Some(json!({"id": id, "name": s["name"], "weapon": s["weapon"], "created": s["created"], "applied": on.contains_key(&id), "textures": count, "thumb": thumb}))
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

fn save(g: &crate::game::Game, mut v: Value) -> Result<Value, String> {
    let id = match v["id"].as_str() {
        Some(id) if valid_id(id) => id.to_string(),
        _ => new_id(v["name"].as_str().unwrap_or("")),
    };
    v["format"] = json!(FORMAT);
    v["version"] = json!(1);
    v["game"] = json!(g.name);
    if v["created"].as_i64().unwrap_or(0) == 0 {
        v["created"] = json!(crate::sys::now() as i64);
    }
    let s = check_skin(&v)?;
    let dir = store(g);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&skin_path(g, &id)?, serde_json::to_string(&s).unwrap_or_default().as_bytes()).map_err(|e| format!("Couldn't save the skin: {e}"))?;
    let reapplied = if applied(g).contains_key(&id) { apply(g, &id).is_ok() } else { false };
    Ok(json!({"ok": true, "id": id, "reapplied": reapplied}))
}

/// The skin's models made from the game's originals (in a temporary folder), with the textures
/// that didn't fit said plainly.
fn build(g: &crate::game::Game, s: &Value, tmp: &Path) -> Result<(Vec<(PathBuf, String)>, Vec<String>), String> {
    let weapon = s["weapon"].as_str().unwrap_or("");
    let allowed = weapon_paths(g, weapon).ok_or("That skin's weapon isn't in your game (a Weapon Studio weapon that was removed?).")?;
    let dither = s["dither"].as_bool().unwrap_or(true);
    let mut files = Vec::new();
    let mut skipped = Vec::new();
    for (k, m) in s["models"].as_array().into_iter().flatten().enumerate() {
        let rel = m["path"].as_str().unwrap_or("").to_string();
        if !allowed.iter().any(|a| a.eq_ignore_ascii_case(&rel)) {
            skipped.push(format!("{rel} (not one of this weapon's models)"));
            continue;
        }
        let Some(base) = base_file(g, &rel, false) else {
            skipped.push(format!("{rel} (not in your game)"));
            continue;
        };
        let l = load(&base)?;
        let mut bytes = l.tex_bytes.clone();
        let mut changed = 0;
        for t in m["textures"].as_array().into_iter().flatten() {
            let (w, h) = (t["width"].as_u64().unwrap_or(0) as u32, t["height"].as_u64().unwrap_or(0) as u32);
            let name = t["name"].as_str().unwrap_or("");
            // the same texture: by its place and name, else by name, and always the same size
            let idx = t["index"].as_u64().unwrap_or(0) as usize;
            let fits = |i: usize| l.model.textures.get(i).is_some_and(|x| x.width == w && x.height == h);
            let at = if fits(idx) && l.model.textures[idx].name.eq_ignore_ascii_case(name) {
                Some(idx)
            } else {
                l.model.textures.iter().position(|x| x.name.eq_ignore_ascii_case(name) && x.width == w && x.height == h)
            };
            let Some(at) = at else {
                skipped.push(format!("{name} in {rel} (your game's model has no texture like it)"));
                continue;
            };
            let masked = l.model.textures[at].flags & mdl::TEX_MASKED != 0;
            let img = decode_png(t["png"].as_str().unwrap_or(""), w, h)?;
            let q = texquant::quantize(&img, masked, dither);
            mdl::write_texture(&mut bytes, at, &q.pixels, &q.palette).map_err(|e| e.to_string())?;
            changed += 1;
        }
        if changed == 0 {
            continue;
        }
        // the file the textures are in: the model, or its T file beside it
        let tex_rel = if l.tex_path == base {
            rel.clone()
        } else {
            let tname = l.tex_path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            match rel.rsplit_once('/') {
                Some((d, _)) => format!("{d}/{tname}"),
                None => tname,
            }
        };
        // the result must still be a model the game reads
        mdl::Model::parse(bytes.clone()).map_err(|e| format!("The changed {tex_rel} didn't read back: {e}"))?;
        let out = tmp.join(format!("{k}.mdl"));
        std::fs::write(&out, &bytes).map_err(|e| e.to_string())?;
        files.push((out, tex_rel));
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

fn apply(g: &crate::game::Game, id: &str) -> Result<Value, String> {
    let s = read_skin(&skin_path(g, id)?)?;
    let weapon = s["weapon"].as_str().unwrap_or("").to_string();
    let work = crate::localdata::join(&g.app, "cache").join("weaponskins");
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let tmp = crate::sys::make_temp_dir(&work, "ws-").map_err(|e| e.to_string())?;
    let r = (|| {
        let (files, skipped) = build(g, &s, &tmp)?;
        if files.is_empty() {
            return Err(format!("Nothing of that skin fits your game's models. {}", skipped.join("; ")));
        }
        let _lock = crate::gamebanana::RECORDS.lock().unwrap_or_else(|e| e.into_inner());
        // one skin per weapon: the one on it now comes off first (this one too, to apply it again)
        revert_weapon(g, &weapon, None)?;
        let key = applied_key(g, id);
        let (entries, _) = g.store.content.install(&g.dir, &key, &files)?;
        let mut rec = g.store.content.load();
        let seq = rec.values().filter_map(|r| r["seq"].as_i64()).max().unwrap_or(0) + 1;
        rec.insert(
            key.clone(),
            json!({"section": SECTION, "name": s["name"], "weapon": weapon, "skin": id, "date": crate::sys::now() as i64, "seq": seq, "game": g.dir.to_string_lossy(), "files": entries}),
        );
        if let Err(e) = g.store.content.save(&rec) {
            let _ = g.store.content.uninstall_entry(&g.dir, &rec[&key]);
            return Err(e.to_string());
        }
        Ok(json!({"ok": true, "files": files.len(), "skipped": skipped}))
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    r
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
        return fail("That skin is too big.");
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
            let _lock = crate::gamebanana::RECORDS.lock().unwrap_or_else(|e| e.into_inner());
            let n = if !q.id.is_empty() {
                if !applied(&g).contains_key(&q.id) {
                    return Err("That skin isn't on.".into());
                }
                g.store.content.uninstall(&applied_key(&g, &q.id))?;
                1
            } else {
                revert_weapon(&g, &q.weapon, None)?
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
            if applied(&g).contains_key(&q.id) {
                let _lock = crate::gamebanana::RECORDS.lock().unwrap_or_else(|e| e.into_inner());
                g.store.content.uninstall(&applied_key(&g, &q.id))?;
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
        std::fs::write(&dest, serde_json::to_string(&s).unwrap_or_default()).map_err(|e| format!("Couldn't save it: {e}"))?;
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
        std::fs::write(&dest, png).map_err(|e| format!("Couldn't save it: {e}"))?;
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

fn tex_count(s: &Value) -> usize {
    s["models"].as_array().map(|m| m.iter().map(|x| x["textures"].as_array().map_or(0, |t| t.len())).sum()).unwrap_or(0)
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
            blockers.push(format!("It's a skin of {n}, your own Weapon Studio weapon: others don't have that weapon. Share the weapon in Weapon Studio first, or share skins of game weapons and of weapons from Community."));
        }
    }
    (blockers, needs)
}

pub fn readiness(g: &crate::game::Game, id: &str) -> Result<Value, String> {
    let s = read_skin(&skin_path(g, id)?)?;
    let (blockers, needs) = skin_blockers(&s);
    let paths: Vec<String> = s["models"].as_array().into_iter().flatten().filter_map(|m| m["path"].as_str().map(str::to_string)).collect();
    let w = s["weapon"].as_str().unwrap_or("");
    let label = STOCK.iter().find(|(i, _)| *i == w).map(|(_, l)| l.to_string()).unwrap_or_else(|| w.trim_start_matches("custom:").to_string());
    Ok(json!({"id": id, "name": s["name"], "weapon": s["weapon"], "label": label, "textures": tex_count(&s), "models": paths, "needs": needs, "blockers": blockers, "member": super::community::known_member()}))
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
        return Err("Give it a name and say who made it (your GameBanana name).".into());
    }
    let member = if req.publish.member > 0 { req.publish.member } else { super::community::known_member() };
    if super::creaturepack::namespace_of(member).is_none() {
        return Err("Add your GameBanana profile link: Community lists what you share under your GameBanana account.".into());
    }
    let (pic, ext) = if req.preview.data.is_empty() { return Err("Add a preview picture (the 3D view).".into()) } else { decode_shot(&req.preview)? };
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
    let label = STOCK.iter().find(|(i, _)| *i == weapon).map(|(_, l)| l.to_string()).unwrap_or_else(|| weapon.trim_start_matches("custom:").to_string());
    let mut readme = format!(
        "{title}\r\nby {author}\r\n\r\n{}\r\n\r\nA weapon skin for the {label} in Counter-Strike 1.6 and Condition Zero, made with Loner-Strike's Skin Studio (lonerstrike.com).\r\nIn the app: Tools > Community, Get, then apply it in Skin Studio. Only the look changes, on your own computer.\r\n",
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
    std::fs::create_dir_all(out_dir).map_err(|e| format!("Couldn't make the packages folder ({e})."))?;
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
        return Err("The skin is too big to share.".into());
    }
    crate::sys::write_atomic(&out_dir.join(format!("{stem}.zip")), &bytes).map_err(|e| format!("Couldn't save the package ({e})."))?;
    let shot_dir = out_dir.join(format!("{stem}-screenshots"));
    let _ = std::fs::remove_dir_all(&shot_dir);
    std::fs::create_dir_all(&shot_dir).map_err(|e| format!("Couldn't save the preview ({e})."))?;
    let shot = format!("{stem}-1.{ext}");
    std::fs::write(shot_dir.join(&shot), &pic).map_err(|e| format!("Couldn't save the preview ({e})."))?;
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
    let label = STOCK.iter().find(|(i, _)| *i == weapon).map(|(_, l)| l.to_string()).unwrap_or_else(|| weapon.trim_start_matches("custom:").to_string());
    let mut text = format!(
        "{}\n\nA weapon skin for the {label}, made with Loner-Strike's Skin Studio (lonerstrike.com): open Tools > Community in the app, click Get, then apply it in Skin Studio. Only the look changes, on your own computer: the download is a skin file (pictures for the weapon's textures) that the app turns into the game's model files. No client mod, nothing runs code.\n",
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
            return Err(format!("The skin's download has a file a skin doesn't (\"{n}\"), so it wasn't added."));
        }
    }
    if !names.iter().any(|n| n.eq_ignore_ascii_case(PKG_SKIN)) {
        return Err("The download has no skin in it.".into());
    }
    Ok(())
}

/// Get: the skin goes in with your skins under its Community key (an update replaces it, and a
/// skin that was on your game is applied again).
pub fn install_shared(g: &crate::game::Game, src: &Path, mut note: super::communitylib::Installed, item: Option<&super::community::Item>) -> Result<Value, String> {
    let names: Vec<String> = crate::archive::walk(src).iter().filter_map(|p| p.strip_prefix(src).ok().map(|r| r.to_string_lossy().replace('\\', "/"))).collect();
    package_files_ok(&names)?;
    let path = names.iter().find(|n| n.eq_ignore_ascii_case(PKG_SKIN)).map(|n| src.join(n)).ok_or("The download has no skin in it.")?;
    let mut s = read_skin(&path)?;
    // the list's entry and the file agree on the weapon
    if let Some(w) = item.and_then(|i| i.skin.as_ref()).map(|k| k.weapon.as_str()) {
        if w != s["weapon"].as_str().unwrap_or("") {
            return Err("The skin in the download is for another weapon than its Community page says, so it wasn't added.".into());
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
    let msg = if r["reapplied"] == json!(true) { "Updated the skin, and in your game too.".to_string() } else { "Added the skin to Skin Studio. Apply it there to see it in your game.".to_string() };
    Ok(json!({"ok": true, "kind": "skin", "skin": id, "message": msg}))
}

/// Remove: off your game if it's on, then out of your skins.
pub fn uninstall_shared(g: &crate::game::Game, key: &str) -> Result<(), String> {
    let id = shared_id(key);
    if applied(g).contains_key(&id) {
        let _lock = crate::gamebanana::RECORDS.lock().unwrap_or_else(|e| e.into_inner());
        g.store.content.uninstall(&applied_key(g, &id))?;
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

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/skins/weapons", get(api_weapons))
        .route("/api/tools/skins/model", get(api_model))
        .route("/api/tools/skins/bundle", get(api_bundle))
        .route("/api/tools/skins/quantize", post(api_quantize))
        .route("/api/tools/skins/list", get(api_list))
        .route("/api/tools/skins/get", get(api_get))
        .route("/api/tools/skins/save", post(api_save))
        .route("/api/tools/skins/apply", post(api_apply))
        .route("/api/tools/skins/revert", post(api_revert))
        .route("/api/tools/skins/delete", post(api_delete))
        .route("/api/tools/skins/export", post(api_export))
        .route("/api/tools/skins/import", post(api_import))
        .route("/api/tools/skins/export-texture", post(api_export_texture))
        .route("/api/tools/community/publish-skin/:id", get(api_publish_ready).post(api_publish).layer(axum::extract::DefaultBodyLimit::max(16 << 20)))
}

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

    #[test]
    fn ids() {
        let id = new_id("My Pink AK!!");
        assert!(id.starts_with("my-pink-ak-"), "{id}");
        assert!(valid_id(&id));
        assert!(!valid_id("../x"));
        assert!(!valid_id(""));
    }
}
