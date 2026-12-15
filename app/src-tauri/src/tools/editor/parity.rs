//! 2.0 (editor parity with Hammer 3.5 and J.A.C.K.): decals, the sky box, per-map texture
//! lights and path_corner chains. A child of tools/editor.rs so it shares the open session.
//!   GET  /api/tools/editor/decals            the game's decals.wad: {decals[{name,width,height}]}
//!   GET  /api/tools/editor/decal/:file       one decal as a PNG (its color, the pixels as opacity)
//!   GET  /api/tools/editor/skies             sky boxes in the game's gfx/env and the map's own
//!   GET  /api/tools/editor/sky?name=&side=   one side of a sky box as a PNG
//!   GET  /api/tools/editor/texlights         the map's texture lights (its info_texlights)
//!   POST /api/tools/editor/parity            {op: place_decal | path | set_texlights, ...}: one
//!                                            undo step each, answered like the other edit routes
//! Paths from the page are never used: decal and sky names are checked words, found only in the
//! game's folders and the map's own folders.

use super::{blocking, forbidden, miptex_size, wad_dirs, Ed, Session, NOT_UNDERSTOOD, NO_DOC};
use crate::editor::doc::{Entity, EntityId, MapDocument};
use crate::editor::history::{History, Tx};
use crate::editor::mapfile::fmt_num;
use crate::editor::math::Vec3;
use crate::goldsrc::wad;
use crate::server::Shared;
use axum::extract::{Path as UrlPath, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

// ---- decals ----------------------------------------------------------------------------------

/// The decals.wad the game uses: the mod's own first (cstrike, czero), then Half-Life's.
fn decals_wad(dirs: &[PathBuf]) -> Option<PathBuf> {
    let f = crate::mapcopy::Finder::default();
    dirs.iter().find_map(|d| f.find(d, "decals.wad"))
}

/// A decal from decals.wad as RGBA, the way the game draws it: every pixel in the palette's last
/// color, the pixel's index its opacity (0 clear, 255 solid).
pub fn decode_decal(rec: &[u8]) -> Result<wad::Rgba, String> {
    let bad = || crate::i18n::Msg::new("tools.editor.parity.decalDamaged", "That decal is damaged.").en();
    let u32_at = |o: usize| rec.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let (w, h) = (u32_at(16).ok_or_else(bad)?, u32_at(20).ok_or_else(bad)?);
    if w == 0 || h == 0 || w > 1024 || h > 1024 {
        return Err(bad());
    }
    let off0 = u32_at(24).ok_or_else(bad)?;
    let pixels = rec.get(off0..off0 + w * h).ok_or_else(bad)?;
    let off3 = u32_at(36).ok_or_else(bad)?;
    let pal_at = off3.checked_add((w / 8) * (h / 8)).filter(|a| off3 != 0 && a + 2 + 768 <= rec.len()).unwrap_or(off0 + w * h + w * h / 4 + w * h / 16 + w * h / 64) + 2;
    let pal = rec.get(pal_at..pal_at + 768).ok_or_else(bad)?;
    let c = [pal[765], pal[766], pal[767]];
    let mut out = Vec::with_capacity(w * h * 4);
    for &i in pixels {
        out.extend([c[0], c[1], c[2], i]);
    }
    Ok(wad::Rgba { width: w as u32, height: h as u32, pixels: out })
}

/// The decals in decals.wad, by name.
fn decal_list(path: &Path) -> Result<Vec<Value>, String> {
    let w = wad::Wad::open(path).map_err(|e| e.to_string())?;
    let mut names: Vec<&String> = w.entries.keys().filter(|n| w.has_texture(n)).collect();
    names.sort();
    Ok(names.into_iter().take(4096).filter_map(|n| miptex_size(&w.path, w.entries[n].offset).map(|(tw, th)| json!({"name": n, "width": tw, "height": th}))).collect())
}

/// A decal's name as infodecal's texture key and decals.wad know it (`{` and letters, digits, _ - #).
pub fn decal_name(n: &str) -> Option<String> {
    let n = n.trim();
    let ok = !n.is_empty() && n.len() <= 15 && n.chars().all(|c| c.is_ascii_alphanumeric() || "{_-#~+!".contains(c));
    ok.then(|| n.to_ascii_lowercase())
}

async fn api_parity_decals(State(st): State<Shared>) -> Response {
    let dirs = wad_dirs(&st);
    blocking(move || {
        let Some(path) = decals_wad(&dirs) else { return Ok(json!({"decals": [], "noGame": dirs.is_empty()})) };
        Ok(json!({"decals": decal_list(&path)?, "wad": path.parent().and_then(Path::file_name).map(|g| format!("{}/decals.wad", g.to_string_lossy()))}))
    })
    .await
}

async fn api_parity_decal(State(st): State<Shared>, UrlPath(file): UrlPath<String>) -> Response {
    let dirs = wad_dirs(&st);
    let Some(name) = decal_name(file.strip_suffix(".png").unwrap_or(&file)) else {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "That isn't a decal name."}))).into_response();
    };
    let r = tokio::task::spawn_blocking(move || -> Option<Vec<u8>> {
        let w = wad::Wad::open(&decals_wad(&dirs)?).ok()?;
        let rec = w.read_miptex(&name).ok()??;
        let t = decode_decal(&rec).ok()?;
        crate::goldsrc::png(t.width, t.height, &t.pixels, true).ok()
    })
    .await
    .ok()
    .flatten();
    match r {
        Some(png) => ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "max-age=300")], png).into_response(),
        None => (StatusCode::NOT_FOUND, Json(json!({"error": "That decal isn't in the game's decals.wad."}))).into_response(),
    }
}

// ---- the sky box -------------------------------------------------------------------------------

const SIDES: [&str; 6] = ["rt", "bk", "lf", "ft", "up", "dn"];

/// Where sky pictures are looked for: the map's own folders first, then the game's.
fn sky_roots(st: &Shared, s: Option<&Session>) -> Vec<(PathBuf, &'static str)> {
    let mut v: Vec<(PathBuf, &'static str)> = s.map(|s| super::assets::Places::of(st, s).beside).unwrap_or_default().into_iter().map(|d| (d, "map")).collect();
    v.extend(wad_dirs(st).into_iter().map(|d| (d, "game")));
    v
}

/// Sky boxes under the roots: name -> (where, which sides).
fn sky_list(roots: &[(PathBuf, &'static str)]) -> BTreeMap<String, (String, Vec<&'static str>)> {
    let mut out: BTreeMap<String, (String, Vec<&'static str>)> = BTreeMap::new();
    for (root, from) in roots {
        let Ok(rd) = std::fs::read_dir(root.join("gfx").join("env")) else { continue };
        let mut names: Vec<String> = rd.flatten().map(|e| e.file_name().to_string_lossy().to_ascii_lowercase()).collect();
        names.sort();
        for n in names.iter().take(20_000) {
            let Some(stem) = n.strip_suffix(".tga").or_else(|| n.strip_suffix(".bmp")) else { continue };
            let Some(side) = SIDES.iter().find(|s| stem.ends_with(**s)) else { continue };
            let sky = &stem[..stem.len() - 2];
            if !crate::tools::render::safe_sky(sky) {
                continue;
            }
            let e = out.entry(sky.to_string()).or_insert_with(|| ((*from).to_string(), Vec::new()));
            if !e.1.contains(side) {
                e.1.push(side);
            }
        }
    }
    out
}

fn sky_file(roots: &[(PathBuf, &'static str)], sky: &str, side: &str) -> Option<PathBuf> {
    let f = crate::mapcopy::Finder::default();
    roots.iter().find_map(|(d, _)| ["tga", "bmp"].iter().find_map(|ext| f.find(d, &format!("gfx/env/{sky}{side}.{ext}"))))
}

async fn api_parity_skies(State(st): State<Shared>, Extension(ed): Extension<Ed>) -> Response {
    blocking(move || {
        let roots = {
            let g = ed.lock();
            sky_roots(&st, g.as_ref())
        };
        let current = ed.lock().as_ref().and_then(|s| s.doc.world.get("skyname").map(|x| x.trim().to_string()));
        let skies: Vec<Value> = sky_list(&roots).into_iter().map(|(name, (from, sides))| json!({"name": name, "from": from, "complete": sides.len() == 6, "sides": sides})).collect();
        Ok(json!({"skies": skies, "current": current.filter(|c| !c.is_empty()).unwrap_or_else(|| "desert".into()), "noGame": wad_dirs(&st).is_empty()}))
    })
    .await
}

#[derive(Deserialize)]
struct SkyQ {
    name: String,
    side: String,
}

async fn api_sky_side(State(st): State<Shared>, Extension(ed): Extension<Ed>, Query(q): Query<SkyQ>) -> Response {
    let name = q.name.trim().to_ascii_lowercase();
    if !crate::tools::render::safe_sky(&name) || !SIDES.contains(&q.side.as_str()) {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "That isn't a sky name and side."}))).into_response();
    }
    let r = tokio::task::spawn_blocking(move || {
        let roots = {
            let g = ed.lock();
            sky_roots(&st, g.as_ref())
        };
        let path = sky_file(&roots, &name, &q.side).ok_or_else(|| crate::i18n::Msg::new("tools.editor.parity.skyNotHere", "That sky picture isn't on this computer.").en())?;
        crate::tools::render::sky_png(&path).map_err(|e| e.msg)
    })
    .await;
    match r {
        Ok(Ok(png)) => ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "max-age=300")], png).into_response(),
        Ok(Err(e)) => (StatusCode::NOT_FOUND, Json(json!({"error": e}))).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "internal"}))).into_response(),
    }
}

// ---- texture lights ------------------------------------------------------------------------------

/// A texture light's value as the compiler reads it: a brightness, or red green blue brightness.
pub fn texlight_value(v: &str) -> Option<String> {
    let n: Vec<f64> = v.split_whitespace().map(|x| x.parse::<f64>().ok().filter(|f| f.is_finite())).collect::<Option<Vec<_>>>()?;
    let ok = match n.len() {
        1 => (0.0..=1_000_000.0).contains(&n[0]),
        4 => n[..3].iter().all(|c| (0.0..=255.0).contains(c)) && (0.0..=1_000_000.0).contains(&n[3]),
        _ => false,
    };
    ok.then(|| n.iter().map(|x| fmt_num(*x)).collect::<Vec<_>>().join(" "))
}

/// The map's info_texlights (the first one) and its lights.
fn texlights_of(d: &MapDocument) -> (Option<EntityId>, Vec<(String, String)>) {
    let Some((id, e)) = d.entities.iter().find(|(_, e)| e.classname().eq_ignore_ascii_case("info_texlights")) else { return (None, Vec::new()) };
    (Some(*id), e.keys.iter().filter(|(k, _)| !matches!(k.as_str(), "classname" | "origin" | "targetname" | "spawnflags")).cloned().collect())
}

/// Sets the map's texture lights (one undo step): the info_texlights entity is made when there's
/// none, emptied lights are taken out, and it's removed when no light is left.
pub fn cmd_set_texlights(d: &mut MapDocument, h: &mut History, lights: &[(String, String)]) -> Result<usize, String> {
    if lights.len() > 512 {
        return Err(crate::i18n::Msg::new("tools.editor.parity.tooManyTexlights", "That's more texture lights than the compiler takes.").en());
    }
    let mut keep: Vec<(String, String)> = Vec::new();
    for (t, v) in lights {
        let t = super::texture_name(t)?;
        let v = texlight_value(v).ok_or_else(|| crate::i18n::Msg::new("tools.editor.parity.badTexlight", "{{texture}}: a texture light is a brightness, or red green blue (0 to 255) and a brightness.").arg("texture", &t).en())?;
        if keep.iter().any(|(k, _)| k.eq_ignore_ascii_case(&t)) {
            return Err(crate::i18n::Msg::new("tools.editor.parity.texlightTwice", "{{texture}} is there twice.").arg("texture", &t).en());
        }
        keep.push((t, v));
    }
    let (id, _) = texlights_of(d);
    let mut tx = Tx::new(d, "Texture lights");
    match (id, keep.is_empty()) {
        (Some(id), true) => {
            tx.remove_entity(id);
        }
        (None, true) => {}
        (id, false) => {
            // (no origin: it isn't drawn and can't leak; the compiler reads it from anywhere)
            let mut e = Entity::new("info_texlights");
            if let Some(old) = id.and_then(|i| tx.doc().entities.get(&i)) {
                e.group = old.group;
                if let Some(o) = old.get("origin") {
                    e.set("origin", o);
                }
            }
            for (k, v) in &keep {
                e.set(k, v);
            }
            match id {
                Some(i) => tx.set_entity(i, e),
                None => {
                    tx.add_entity(e);
                }
            }
        }
    }
    tx.commit(h);
    Ok(keep.len())
}

async fn api_parity_texlights(Extension(ed): Extension<Ed>) -> Response {
    blocking(move || {
        let g = ed.lock();
        let s = g.as_ref().ok_or(NO_DOC)?;
        let (id, lights) = texlights_of(&s.doc);
        // textures in the map that look like lights, for the picker
        let mut used: Vec<String> = s.doc.brushes.values().flat_map(|b| b.faces.iter().map(|f| f.texture.clone())).collect();
        used.sort_by_key(|t| t.to_ascii_lowercase());
        used.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        let looks_lit = |t: &str| {
            let l = t.to_ascii_lowercase();
            l.contains("light") || l.contains("lite") || l.contains("lamp") || l.starts_with('~') || l.starts_with("+0~") || l.starts_with("+a~")
        };
        let rows: Vec<Value> = lights.iter().map(|(t, v)| json!({"texture": t, "value": v, "ok": texlight_value(v).is_some()})).collect();
        Ok(json!({
            "entity": id.map(|i| i.0),
            "lights": rows,
            "suggest": used.iter().filter(|t| looks_lit(t) && !lights.iter().any(|(k, _)| k.eq_ignore_ascii_case(t))).take(64).collect::<Vec<_>>(),
            "used": used.len(),
        }))
    })
    .await
}

// ---- edits ---------------------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum Cmd3 {
    /// an infodecal on the surface at `point`
    PlaceDecal { point: [f64; 3], decal: String },
    /// path_corner / path_track chains: add_next, insert (after `entity`), reverse
    Path {
        action: String,
        entity: u64,
        #[serde(default)]
        at: Option<[f64; 3]>,
    },
    /// the map's texture lights, all of them: [[texture, "brightness" or "r g b brightness"]]
    SetTexlights { lights: Vec<(String, String)> },
}

fn v3(p: [f64; 3]) -> Result<Vec3, String> {
    if p.iter().all(|x| x.is_finite() && x.abs() <= 65536.0) {
        Ok(Vec3 { x: p[0], y: p[1], z: p[2] })
    } else {
        Err(crate::i18n::Msg::new("editor.paths.thatPlaceIsOutside", "That place is outside the map's limits.").en())
    }
}

fn run3(s: &mut Session, cmd: Cmd3, decals: Option<&[String]>) -> Result<Value, String> {
    s.drag = None;
    let (d, h) = (&mut s.doc, &mut s.history);
    Ok(match cmd {
        Cmd3::PlaceDecal { point, decal } => {
            let p = v3(point)?;
            let name = decal_name(&decal).ok_or_else(|| crate::i18n::Msg::new("tools.editor.parity.notADecalName", "That isn't a decal name.").en())?;
            if let Some(list) = decals {
                if !list.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
                    return Err(crate::i18n::Msg::new("tools.editor.parity.decalNotInWad", "{{name}} isn't in the game's decals.wad.").arg("name", &name).en());
                }
            }
            let mut e = Entity::new("infodecal");
            e.set("texture", &name);
            e.set("origin", &format!("{} {} {}", fmt_num(p.x.round()), fmt_num(p.y.round()), fmt_num(p.z.round())));
            let mut tx = Tx::new(d, "Place decal");
            let id = tx.add_entity(e);
            tx.commit(h);
            json!({"created": {"brushes": [], "entities": [id.0]}})
        }
        Cmd3::Path { action, entity, at } => {
            let id = EntityId(entity);
            match action.as_str() {
                "add_next" => {
                    let at = at.map(v3).transpose()?;
                    let n = crate::editor::paths::cmd_add_next(d, h, id, at)?;
                    json!({"created": {"brushes": [], "entities": [n.0]}})
                }
                "insert" => {
                    let n = crate::editor::paths::cmd_insert_after(d, h, id)?;
                    json!({"created": {"brushes": [], "entities": [n.0]}})
                }
                "reverse" => json!({"reversed": crate::editor::paths::cmd_reverse(d, h, id)?}),
                _ => return Err(NOT_UNDERSTOOD.into()),
            }
        }
        Cmd3::SetTexlights { lights } => json!({"lights": cmd_set_texlights(d, h, &lights)?}),
    })
}

/// Like workspace.rs `apply2`: run, then say what changed and where things are.
fn apply3(s: &mut Session, cmd: Cmd3, dirs: &[PathBuf], decals: Option<&[String]>) -> Value {
    let before = (s.doc.revision, s.doc.groups.clone(), s.doc.world.clone());
    match run3(s, cmd, decals) {
        Ok(mut v) => {
            s.learn_textures(dirs);
            let ents = !s.doc.touched.entities.is_empty();
            s.track();
            v["changed"] = json!(s.doc.revision != before.0);
            v["docChanged"] = json!(ents || s.doc.groups != before.1 || s.doc.world != before.2);
            v["state"] = s.state();
            if s.doc.revision != before.0 {
                v["changes"] = super::changes_json(s, before.0).unwrap_or(Value::Null);
            }
            v
        }
        Err(e) => {
            s.track();
            json!({"error": e, "state": s.state()})
        }
    }
}

async fn api_parity(State(st): State<Shared>, Extension(ed): Extension<Ed>, h: HeaderMap, Json(body): Json<Value>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let Ok(cmd) = serde_json::from_value::<Cmd3>(body) else { return super::bad(NOT_UNDERSTOOD) };
    let dirs = wad_dirs(&st);
    blocking(move || {
        // (the decals the game has: a placed decal must be one of them, when the game is set up)
        let decals: Option<Vec<String>> = match &cmd {
            Cmd3::PlaceDecal { .. } => decals_wad(&dirs).and_then(|p| wad::Wad::open(&p).ok()).map(|w| w.entries.keys().filter(|n| w.has_texture(n)).cloned().collect()),
            _ => None,
        };
        let mut g = ed.lock();
        let s = g.as_mut().ok_or(NO_DOC)?;
        Ok(apply3(s, cmd, &dirs, decals.as_deref()))
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/editor/decals", get(api_parity_decals))
        .route("/api/tools/editor/decal/:file", get(api_parity_decal))
        .route("/api/tools/editor/skies", get(api_parity_skies))
        .route("/api/tools/editor/sky", get(api_sky_side))
        .route("/api/tools/editor/texlights", get(api_parity_texlights))
        .route("/api/tools/editor/parity", post(api_parity))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-texture WAD with a decal-style record: palette's last color, index as opacity.
    fn decal_wad(dir: &Path) -> PathBuf {
        let (w, h) = (16u32, 16u32);
        let mut rec = vec![0u8; 16];
        rec[..6].copy_from_slice(b"{shot1");
        rec.extend(w.to_le_bytes());
        rec.extend(h.to_le_bytes());
        let base = 40u32;
        let n = (w * h) as usize;
        for k in [0, n, n + n / 4, n + n / 4 + n / 16] {
            rec.extend((base + k as u32).to_le_bytes());
        }
        rec.extend((0..n).map(|i| (i % 256) as u8));
        rec.extend(vec![0u8; n / 4 + n / 16 + n / 64]);
        rec.extend(256u16.to_le_bytes());
        let mut pal = vec![255u8; 768];
        pal[765..768].copy_from_slice(&[10, 20, 30]);
        rec.extend(pal);
        rec.extend([0, 0]);
        let p = dir.join("decals.wad");
        std::fs::write(&p, wad::build_wad(&[("{shot1", rec)])).unwrap();
        p
    }

    #[test]
    fn decals_read_as_the_game_draws_them() {
        let dir = std::env::temp_dir().join(format!("ls-decals-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("cstrike")).unwrap();
        decal_wad(&dir.join("cstrike"));
        let p = decals_wad(&[dir.join("cstrike")]).unwrap();
        let list = decal_list(&p).unwrap();
        assert_eq!(list, vec![json!({"name": "{shot1", "width": 16, "height": 16})]);
        let w = wad::Wad::open(&p).unwrap();
        let t = decode_decal(&w.read_miptex("{shot1").unwrap().unwrap()).unwrap();
        assert_eq!(&t.pixels[0..4], &[10, 20, 30, 0], "index 0: clear");
        assert_eq!(&t.pixels[200 * 4..200 * 4 + 4], &[10, 20, 30, 200], "index is opacity");
        assert_eq!(decal_name("{Shot1"), Some("{shot1".into()));
        assert_eq!(decal_name("../x"), None);
        assert_eq!(decal_name(""), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn skies_are_listed_by_name_with_their_sides() {
        let dir = std::env::temp_dir().join(format!("ls-skies-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let env = dir.join("game").join("gfx").join("env");
        std::fs::create_dir_all(&env).unwrap();
        for s in SIDES {
            std::fs::write(env.join(format!("desert{s}.tga")), b"x").unwrap();
        }
        std::fs::write(env.join("halfup.TGA"), b"x").unwrap();
        std::fs::write(env.join("notes.txt"), b"x").unwrap();
        let own = dir.join("mine").join("gfx").join("env");
        std::fs::create_dir_all(&own).unwrap();
        std::fs::write(own.join("mysky_rt.bmp"), b"x").unwrap();
        let roots = vec![(dir.join("mine"), "map"), (dir.join("game"), "game")];
        let l = sky_list(&roots);
        let mut sides = l["desert"].1.clone();
        sides.sort();
        let mut all = SIDES.to_vec();
        all.sort();
        assert_eq!((l["desert"].0.as_str(), sides), ("game", all));
        assert_eq!(l["half"].1, vec!["up"]);
        assert_eq!(l["mysky_"].0, "map");
        assert!(sky_file(&roots, "desert", "ft").is_some());
        assert!(sky_file(&roots, "desert", "zz").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn texture_lights_are_one_entity_and_one_undo_step() {
        let mut d = MapDocument::new();
        let mut h = History::new(50);
        assert_eq!(texlight_value("750"), Some("750".into()));
        assert_eq!(texlight_value(" 255 200  100 3000 "), Some("255 200 100 3000".into()));
        assert_eq!(texlight_value("255 200 100"), None);
        assert_eq!(texlight_value("300 0 0 10"), None);
        assert_eq!(texlight_value("lots"), None);
        cmd_set_texlights(&mut d, &mut h, &[("+0~LIGHT3A".into(), "10000".into()), ("~SPOTRED".into(), "255 0 0 4000".into())]).unwrap();
        let (id, lights) = texlights_of(&d);
        assert!(id.is_some());
        assert_eq!(lights, vec![("+0~LIGHT3A".to_string(), "10000".to_string()), ("~SPOTRED".to_string(), "255 0 0 4000".to_string())]);
        assert_eq!(d.entities[&id.unwrap()].get("origin"), None, "no origin: never a leak");
        // replaced as a whole, the same entity
        cmd_set_texlights(&mut d, &mut h, &[("+0~LIGHT3A".into(), "5000".into())]).unwrap();
        assert_eq!(texlights_of(&d), (id, vec![("+0~LIGHT3A".to_string(), "5000".to_string())]));
        assert!(cmd_set_texlights(&mut d, &mut h, &[("A".into(), "1".into()), ("a".into(), "2".into())]).is_err());
        assert!(cmd_set_texlights(&mut d, &mut h, &[("A".into(), "x".into())]).is_err());
        // emptied: gone
        cmd_set_texlights(&mut d, &mut h, &[]).unwrap();
        assert_eq!(texlights_of(&d).0, None);
        h.undo(&mut d);
        assert_eq!(texlights_of(&d).1.len(), 1);
    }
}
