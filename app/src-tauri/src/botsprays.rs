//! Bot sprays: the pictures bots spray on walls (gm_humanbots, Bots > Habits > Bots spray).
//!
//! A bot has no spray of its own (a player's is their tempdecal.wad, sent to the server as they
//! join), so the server does it: each picture is an oriented sprite (.spr) gm_humanbots lays flat
//! on the wall, facing out. They live in the server's game folder under
//! `sprites/lonerstrike/sprays/`, so players download them like any other sprite (Fast downloads
//! takes everything under sprites/). Loner-Strike's logo (`sprites/lonerstrike/spray.spr`) and a
//! few of its own sample sprays come with the plugins; the host adds their own pictures here
//! and each becomes a 64x64 sprite (`u_<id>.spr`).
//!
//! `botsprays.ini` in the server's data folder names the ones in use (one path a line; without
//! the file the plugin uses all of them). Each takes one model slot of the engine's 512, so at
//! most MAX_ON are in use. The plugin loads them as a map starts: a change takes effect on the
//! next map. `botsprays.json` beside it keeps the names of the host's own.

use crate::game::Game;
use crate::goldsrc::spr::{self, TexFormat};
use crate::goldsrc::sprwrite::{self, Fit, Options};
use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::Path;

/// Where the sprays are, in the game folder.
pub const DIR: &str = "sprites/lonerstrike/sprays";
/// Loner-Strike's logo, the first spray bots had.
pub const LOGO: &str = "sprites/lonerstrike/spray.spr";
/// The most in use at once (gm_humanbots loads no more).
pub const MAX_ON: usize = 12;
/// The most of the host's own kept.
pub const MAX_OWN: usize = 48;
/// A spray's side in pixels (a sprite pixel is one unit on the wall: about a player's spray).
pub const SIDE: u32 = 64;
/// The biggest picture upload (base64 included).
const MAX_BODY: usize = 16 << 20;

const LIST: &str = "botsprays.ini";
const NAMES: &str = "botsprays.json";

/// The sample sprays that come with the plugins (file stem, name).
const SAMPLES: &[(&str, &str)] = &[("ls_crosshair", "Crosshair"), ("ls_gg", "GG"), ("ls_heart", "Heart"), ("ls_skull", "Pixel skull"), ("ls_star", "Star")];

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// relative to the game folder
    pub file: String,
    pub name: String,
    pub sample: bool,
    pub on: bool,
}

/// A file name the plugin and this module accept: one of ours under DIR, or the logo.
pub fn valid_file(f: &str) -> bool {
    if f == LOGO {
        return true;
    }
    let Some(stem) = f.strip_prefix(DIR).and_then(|r| r.strip_prefix('/')).and_then(|r| r.strip_suffix(".spr")) else { return false };
    !stem.is_empty() && stem.len() <= 40 && stem.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn own(f: &str) -> bool {
    valid_file(f) && f.starts_with(&format!("{DIR}/u_"))
}

fn names(g: &Game) -> serde_json::Map<String, Value> {
    std::fs::read(g.data.join(NAMES)).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| v.as_object().cloned()).unwrap_or_default()
}

/// The ini's paths, or None when there's no ini (all in use).
pub fn parse_list(text: &str) -> Vec<String> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//") && !l.starts_with(';')).filter(|l| valid_file(l)).map(String::from).collect()
}

pub fn list_text(on: &[String]) -> String {
    let mut t = String::from("// The sprays bots use (Loner-Strike's Bots page writes this; at most 12, read as a map starts)\r\n");
    for f in on {
        t.push_str(f);
        t.push_str("\r\n");
    }
    t
}

/// Every spray the server has, in order: the logo, the samples, then the host's own (oldest first).
pub fn items(game_dir: &Path, data_dir: &Path, own_names: &serde_json::Map<String, Value>) -> Vec<Item> {
    let listed = std::fs::read_to_string(data_dir.join(LIST)).ok().map(|t| parse_list(&t));
    let is_on = |f: &str| listed.as_ref().map_or(true, |l| l.iter().any(|x| x == f));
    let mut out = Vec::new();
    if game_dir.join(LOGO).is_file() {
        out.push(Item { file: LOGO.into(), name: "Loner-Strike logo".into(), sample: true, on: is_on(LOGO) });
    }
    for (stem, name) in SAMPLES {
        let f = format!("{DIR}/{stem}.spr");
        if game_dir.join(&f).is_file() {
            out.push(Item { on: is_on(&f), file: f, name: (*name).into(), sample: true });
        }
    }
    let mut mine: Vec<(std::time::SystemTime, Item)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(game_dir.join(DIR)) {
        for e in rd.flatten() {
            let f = format!("{DIR}/{}", e.file_name().to_string_lossy());
            if !own(&f) {
                continue;
            }
            let when = e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
            let name = own_names.get(&f).and_then(Value::as_str).unwrap_or("Spray").to_string();
            mine.push((when, Item { on: is_on(&f), file: f, name, sample: false }));
        }
    }
    mine.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.file.cmp(&b.1.file)));
    out.extend(mine.into_iter().map(|m| m.1));
    out
}

/// A picture as a bot spray: SIDE square, oriented (flat on the wall), alpha-tested (clear parts
/// see-through), the picture whole in the middle.
pub fn make_spray(img: &image::RgbaImage) -> Result<Vec<u8>, String> {
    let o = Options { width: SIDE, height: SIDE, orientation: 3, format: TexFormat::AlphaTest, fit: Fit::Contain, key: None, tint: [0, 0, 255] };
    Ok(sprwrite::make(std::slice::from_ref(img), &o)?.bytes)
}

/// A sprite file's first frame as a PNG data URL (the file read back: what the game shows).
fn preview(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.len() > 1 << 20 {
        return None;
    }
    let s = spr::parse(&bytes, true).ok()?;
    let (w, h, px) = s.rgba(0)?;
    let png = crate::goldsrc::png(w, h, &px, true).ok()?;
    Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
}

fn write_list(g: &Game, on: &[String]) -> Result<(), String> {
    std::fs::create_dir_all(&g.data).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&g.data.join(LIST), list_text(on).as_bytes()).map_err(|e| e.to_string())
}

fn on_list(list: &[Item]) -> Vec<String> {
    list.iter().filter(|i| i.on).map(|i| i.file.clone()).collect()
}

/// A dedicated server's files changed: the next start or map takes them (the server list says so).
fn changed(g: &Game) {
    if let Some(id) = crate::servers::id_of(g) {
        crate::servers::set_pending_restart(&id, crate::servers::Pending::Files);
    }
}

fn listing(g: &Game) -> Value {
    let list = items(&g.dir, &g.data, &names(g));
    let rows: Vec<Value> = list.iter().map(|i| json!({"file": i.file, "name": i.name, "sample": i.sample, "on": i.on, "preview": preview(&g.dir.join(&i.file))})).collect();
    json!({"items": rows, "max": MAX_ON, "maxOwn": MAX_OWN, "side": SIDE, "server": g.dedicated})
}

pub fn add(g: &Game, name: &str, image: &str) -> Result<Value, String> {
    let name: String = name.trim().chars().filter(|c| !c.is_control()).take(32).collect();
    let name = if name.is_empty() { "Spray".to_string() } else { name };
    let list = items(&g.dir, &g.data, &names(g));
    if list.iter().filter(|i| !i.sample).count() >= MAX_OWN {
        return Err(crate::i18n::Msg::new("botsprays.tooMany", "That's {{max}} sprays of your own already. Remove one first.").arg("max", &MAX_OWN).en());
    }
    let img = crate::tools::spritemaker::picture(image)?;
    let bytes = make_spray(&img)?;
    let id: String = {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(&bytes);
        h.update(name.as_bytes());
        h.update(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0).to_le_bytes());
        h.finalize().iter().take(5).map(|b| format!("{b:02x}")).collect()
    };
    let file = format!("{DIR}/u_{id}.spr");
    let path = g.dir.join(&file);
    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&path, &bytes).map_err(|e| e.to_string())?;
    let mut n = names(g);
    n.insert(file.clone(), json!(name));
    std::fs::create_dir_all(&g.data).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&g.data.join(NAMES), serde_json::to_string_pretty(&Value::Object(n)).unwrap_or_default().as_bytes()).map_err(|e| e.to_string())?;
    // in use when there's room
    let mut on = on_list(&list);
    let in_use = on.len() < MAX_ON;
    if in_use {
        on.push(file.clone());
    }
    write_list(g, &on)?;
    changed(g);
    Ok(json!({"ok": true, "file": file, "on": in_use}))
}

pub fn set(g: &Game, file: &str, on: bool) -> Result<Value, String> {
    let list = items(&g.dir, &g.data, &names(g));
    if !list.iter().any(|i| i.file == file) {
        return Err(crate::i18n::Msg::new("botsprays.notThere", "That spray isn't on this server.").en());
    }
    let mut now = on_list(&list);
    now.retain(|f| f != file);
    if on {
        if now.len() >= MAX_ON {
            return Err(crate::i18n::Msg::new("botsprays.full", "Bots use up to {{max}} sprays at once. Turn one off first.").arg("max", &MAX_ON).en());
        }
        // in the listed order
        now = list.iter().filter(|i| i.file == file || now.contains(&i.file)).map(|i| i.file.clone()).collect();
    }
    write_list(g, &now)?;
    changed(g);
    Ok(json!({"ok": true}))
}

pub fn remove(g: &Game, file: &str) -> Result<Value, String> {
    if !own(file) {
        return Err(crate::i18n::Msg::new("botsprays.onlyOwn", "Only your own sprays can be removed. Turn a sample off instead.").en());
    }
    let list = items(&g.dir, &g.data, &names(g));
    if !list.iter().any(|i| i.file == file) {
        return Err(crate::i18n::Msg::new("botsprays.notThere", "That spray isn't on this server.").en());
    }
    let on: Vec<String> = on_list(&list).into_iter().filter(|f| f != file).collect();
    write_list(g, &on)?;
    let _ = std::fs::remove_file(g.dir.join(file));
    let mut n = names(g);
    if n.remove(file).is_some() {
        let _ = crate::sys::write_atomic(&g.data.join(NAMES), serde_json::to_string_pretty(&Value::Object(n)).unwrap_or_default().as_bytes());
    }
    changed(g);
    Ok(json!({"ok": true}))
}

// ---- routes -------------------------------------------------------------------------------

fn no_game() -> String {
    crate::i18n::Msg::new("botsprays.noGame", "Set up the game first.").en()
}

async fn api_list(State(st): State<Shared>) -> Json<Value> {
    let Some(g) = st.game() else { return Json(json!({"items": [], "error": no_game()})) };
    Json(tokio::task::spawn_blocking(move || listing(&g)).await.unwrap_or_else(|_| json!({"items": []})))
}

async fn run(st: Shared, headers: HeaderMap, f: impl FnOnce(&Game) -> Result<Value, String> + Send + 'static) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(g) = st.game() else { return (StatusCode::OK, Json(json!({"error": no_game()}))) };
    let r = tokio::task::spawn_blocking(move || f(&g)).await.unwrap_or_else(|_| Err(crate::i18n::Msg::new("browser.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again.").en()));
    (StatusCode::OK, Json(r.unwrap_or_else(|e| json!({"error": e}))))
}

#[derive(Deserialize)]
struct AddReq {
    #[serde(default)]
    name: String,
    image: String,
}

#[derive(Deserialize)]
struct SetReq {
    file: String,
    #[serde(default)]
    on: Option<bool>,
}

async fn api_add(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<AddReq>) -> (StatusCode, Json<Value>) {
    run(st, headers, move |g| add(g, &req.name, &req.image)).await
}

async fn api_set(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<SetReq>) -> (StatusCode, Json<Value>) {
    run(st, headers, move |g| set(g, &req.file, req.on.unwrap_or(true))).await
}

async fn api_remove(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<SetReq>) -> (StatusCode, Json<Value>) {
    run(st, headers, move |g| remove(g, &req.file)).await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/botsprays", get(api_list))
        .route("/api/botsprays/add", post(api_add).layer(DefaultBodyLimit::max(MAX_BODY)))
        .route("/api/botsprays/set", post(api_set))
        .route("/api/botsprays/remove", post(api_remove))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names() {
        assert!(valid_file(LOGO));
        assert!(valid_file("sprites/lonerstrike/sprays/ls_gg.spr"));
        assert!(valid_file("sprites/lonerstrike/sprays/u_0a1b2c3d4e.spr"));
        for no in ["sprites/lonerstrike/sprays/../x.spr", "sprites/lonerstrike/sprays/.spr", "sprites/lonerstrike/sprays/A.spr", "sprites/x.spr", "sprites/lonerstrike/sprays/x.mdl", "sprites/lonerstrike/sprays/a/b.spr"] {
            assert!(!valid_file(no), "{no}");
        }
        assert!(own("sprites/lonerstrike/sprays/u_ab.spr") && !own("sprites/lonerstrike/sprays/ls_gg.spr") && !own(LOGO));
        assert_eq!(parse_list("// x\r\nsprites/lonerstrike/spray.spr\r\n../evil.spr\r\n\r\nsprites/lonerstrike/sprays/ls_gg.spr\n"), [LOGO, "sprites/lonerstrike/sprays/ls_gg.spr"]);
    }

    #[test]
    fn a_picture_becomes_a_flat_spray() {
        let mut img = image::RgbaImage::new(200, 100);
        for (x, _, p) in img.enumerate_pixels_mut() {
            *p = if x < 100 { image::Rgba([255, 0, 0, 255]) } else { image::Rgba([0, 0, 0, 0]) };
        }
        let bytes = make_spray(&img).unwrap();
        let s = spr::parse(&bytes, false).unwrap();
        assert_eq!((s.orientation, s.width, s.height, s.frames.len()), (3, SIDE, SIDE, 1));
        assert_eq!(s.format, TexFormat::AlphaTest);
        let (_, _, px) = s.rgba(0).unwrap();
        // the top rows are clear (the picture is wider than tall, centered), the middle-left red
        assert_eq!(px[3], 0, "clear above the picture");
        let mid = ((SIDE / 2 * SIDE + 4) * 4) as usize;
        assert_eq!(&px[mid..mid + 4], &[255, 0, 0, 255]);
    }

    #[test]
    fn fast_downloads_take_them() {
        let present = vec![("sprites/lonerstrike/sprays/u_ab.spr".to_string(), 4926u64), (LOGO.to_string(), 4926), ("sprites/lonerstrike/sprays/ls_gg.spr".to_string(), 4926)];
        let picked = crate::fastdl::select(&present, &Default::default());
        assert_eq!(picked.len(), 3, "{picked:?}");
        assert!(crate::fastdl::wanted("sprites/lonerstrike/sprays/u_ab.spr", "czero") && crate::fastdl::wanted("sprites/lonerstrike/sprays/u_ab.spr", "cstrike"));
    }

    #[test]
    fn add_turn_off_and_remove() {
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "botsprays-").unwrap();
        let game = dir.join("cstrike");
        let data = game.join("addons/amxmodx/data/gamemodes");
        std::fs::create_dir_all(game.join(DIR)).unwrap();
        std::fs::write(game.join(LOGO), spr::tests::sample(3, 1, false)).unwrap();
        std::fs::write(game.join(DIR).join("ls_gg.spr"), spr::tests::sample(3, 1, false)).unwrap();
        let none = serde_json::Map::new();
        let all = items(&game, &data, &none);
        assert_eq!(all.iter().map(|i| (i.file.as_str(), i.on)).collect::<Vec<_>>(), [(LOGO, true), ("sprites/lonerstrike/sprays/ls_gg.spr", true)], "no list: all in use");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join(LIST), list_text(&["sprites/lonerstrike/sprays/ls_gg.spr".into()])).unwrap();
        let all = items(&game, &data, &none);
        assert!(!all[0].on && all[1].on);
        std::fs::write(game.join(DIR).join("u_ab.spr"), b"x").unwrap();
        let mut n = serde_json::Map::new();
        n.insert("sprites/lonerstrike/sprays/u_ab.spr".into(), json!("Mine"));
        let all = items(&game, &data, &n);
        assert_eq!((all[2].name.as_str(), all[2].sample, all[2].on), ("Mine", false, false));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
