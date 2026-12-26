//! The spray maker: a picture from this computer becomes the player's spray in
//! Counter-Strike 1.6 and Condition Zero (`tempdecal.wad` in cstrike/ and czero/).
//!
//! The page never names a path: the picture comes from the system's file dialog and is
//! kept here until the next one. The game rewrites tempdecal.wad when the player picks a
//! spray in Options > Multiplayer, so (like the community does) the file is made read-only
//! unless the player says not to. The file it replaces is kept in the app's folder
//! (sprays/backups) and "Put back" brings it back.
//!
//! The page's composer (layers of pictures, words and stickers) draws the spray itself and
//! hands the result over with `POST /use` (a PNG), so preview and install work the same as for
//! a picture from the dialog. Compositions are kept as JSON in the app's folder
//! (sprays/designs) so they can be opened and changed later.
//!
//! App window only (merged into tools::local_routes). Errors are `{error}` with status 200,
//! like the rest of the app; POSTs need the panel header.

use crate::goldsrc::wadwrite::{self, Clear, Look, Options, Spray};
use crate::server::Shared;
use axum::extract::{DefaultBodyLimit, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use image::RgbaImage;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[path = "spray_fonts.rs"]
pub mod fonts;

const NO_GAME: &str = "Set up the game on this computer first.";
/// (the panel gets these translated)
fn no_picture() -> String {
    crate::i18n::Msg::new("tools.assets.noPicture", "Choose a picture first.").en()
}
fn internal() -> String {
    crate::i18n::Msg::new("tools.spray.internalError", "Loner-Strike hit an internal error making the spray. Try again, and copy the diagnostics from Settings if it keeps happening.").en()
}
/// The biggest picture file we open, and its biggest side.
const MAX_FILE: u64 = 40 << 20;
const MAX_SIDE: u32 = 8192;
/// Backups kept per game.
const KEEP: usize = 10;
pub const FILE: &str = "tempdecal.wad";
pub const GAMES: [(&str, &str); 2] = [("cstrike", "Counter-Strike 1.6"), ("czero", "Condition Zero")];

/// The biggest drawn spray the page may hand over (a PNG data URL), and the biggest saved composition.
const MAX_USE: usize = 8 << 20;
const MAX_DESIGN: usize = 24 << 20;
/// Saved compositions kept at most.

/// The picture the player chose (its file name and pixels).
struct Picked {
    name: String,
    img: RgbaImage,
}

static PICKED: Mutex<Option<Picked>> = Mutex::new(None);

fn picked<T>(f: impl FnOnce(&Picked) -> T) -> Option<T> {
    PICKED.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(f)
}

/// Opens a picture file (PNG, JPEG, BMP, TGA, WebP), refusing huge ones.
pub fn load_picture(path: &Path) -> Result<RgbaImage, String> {
    let size = std::fs::metadata(path).map_err(|e| crate::i18n::Msg::new("tools.spray.couldntOpenThatFile", "Couldn't open that file: {{reason}}").arg("reason", &e).en())?.len();
    if size > MAX_FILE {
        return Err(crate::i18n::Msg::new("tools.spray.thatPictureIsTooBig", "That picture is too big ({{size}} MB). Pick one under {{maxMb}} MB.").arg("size", &(size >> 20)).arg("maxMb", &(MAX_FILE >> 20)).en());
    }
    let mut r = image::ImageReader::open(path).map_err(|e| crate::i18n::Msg::new("tools.spray.couldntOpenThatFile", "Couldn't open that file: {{reason}}").arg("reason", &e).en())?.with_guessed_format().map_err(|e| crate::i18n::Msg::new("tools.spray.couldntOpenThatFile", "Couldn't open that file: {{reason}}").arg("reason", &e).en())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    r.limits(limits);
    if r.format().is_none() {
        return Err(crate::i18n::Msg::new("caps.thatIsntAPictureLoner", "That isn't a picture Loner-Strike can read. Use a PNG, JPEG, BMP, TGA or WebP file.").en().into());
    }
    let img = r.decode().map_err(|e| match e {
        image::ImageError::Limits(_) => crate::i18n::Msg::new("tools.spray.pictureTooManyPixels", "That picture is too big. Pick one under {{max}}x{{max}} pixels.").arg("max", MAX_SIDE).en(),
        image::ImageError::Unsupported(_) => crate::i18n::Msg::new("caps.thatIsntAPictureLoner", "That isn't a picture Loner-Strike can read. Use a PNG, JPEG, BMP, TGA or WebP file.").en(),
        _ => crate::i18n::Msg::new("caps.pictureDamaged", "That picture looks damaged. Try saving it again, or pick another.").en(),
    })?;
    Ok(img.to_rgba8())
}

/// The spray choices from the page, with sensible defaults for anything left out.
#[derive(Debug, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Choice {
    /// "small" | "medium" | "large" (default)
    pub size: String,
    /// "colour" (default) | "mono"
    pub look: String,
    /// The paint colour for "mono", "#rrggbb" (default orange, like the game's).
    pub paint: String,
    pub invert: bool,
    /// "alpha" (default) | "background" | "none"
    pub clear: String,
    pub dither: bool,
}

impl Choice {
    pub fn options(&self) -> Options {
        let max_pixels = match self.size.as_str() {
            "small" => 4096,
            "medium" => 8192,
            _ => wadwrite::MAX_PIXELS,
        };
        let look = match self.look.as_str() {
            "mono" => Look::Mono { paint: hex_colour(&self.paint).unwrap_or([255, 120, 24]), invert: self.invert },
            _ => Look::Colour,
        };
        let clear = match self.clear.as_str() {
            "background" => Clear::Background,
            "none" => Clear::None,
            _ => Clear::Alpha,
        };
        Options { max_pixels, look, clear, dither: self.dither }
    }
}

fn hex_colour(s: &str) -> Option<[u8; 3]> {
    let h = s.strip_prefix('#')?;
    if h.len() != 6 || !h.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

fn png_data_url(s: &Spray) -> Result<String, String> {
    let png = crate::goldsrc::png(s.width, s.height, &s.to_rgba(), true).map_err(|e| e.to_string())?;
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
}

/// What the page shows for a spray: the picture as the game draws it, its size and colours.
fn describe(s: &Spray) -> Result<Value, String> {
    Ok(json!({
        "png": png_data_url(s)?,
        "width": s.width,
        "height": s.height,
        "colour": s.is_colour(),
        "colours": s.colours_used(),
    }))
}

// ---- files -----------------------------------------------------------------------------

/// The game folders a spray goes in (those that exist), as (folder name, label, path).
pub fn game_dirs(hl: &Path) -> Vec<(&'static str, &'static str, PathBuf)> {
    GAMES.iter().map(|&(g, label)| (g, label, hl.join(g))).filter(|(_, _, d)| d.is_dir()).collect()
}

fn backup_dir(app: &Path) -> PathBuf {
    app.join("sprays").join("backups")
}

/// Backups for one game, newest first.
fn backups(app: &Path, game: &str) -> Vec<PathBuf> {
    let prefix = format!("{game}-");
    let mut v: Vec<PathBuf> = std::fs::read_dir(backup_dir(app))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(&prefix) && n.ends_with(".wad")))
        .collect();
    // names carry a zero-padded time, so the name order is the time order
    v.sort();
    v.reverse();
    v
}

fn is_read_only(p: &Path) -> bool {
    std::fs::metadata(p).is_ok_and(|m| m.permissions().readonly())
}

fn set_read_only(p: &Path, on: bool) -> std::io::Result<()> {
    let mut perm = std::fs::metadata(p)?.permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        perm.set_mode(if on { 0o444 } else { 0o644 });
    }
    #[cfg(not(unix))]
    perm.set_readonly(on);
    std::fs::set_permissions(p, perm)
}

/// Writes tempdecal.wad in a game folder: the old one kept (when `backup`), the new one
/// written beside it and moved over, then made read-only when `lock`.
fn put(app: &Path, game: &str, dir: &Path, bytes: &[u8], lock: bool, backup: bool) -> Result<(), String> {
    let target = dir.join(FILE);
    crate::safety::before("Spray maker", &(if backup { crate::i18n::Msg::new("tools.spray.history.saved", "Saved the spray") } else { crate::i18n::Msg::new("tools.spray.history.putBack", "Put back the previous spray") }).en(), &target);
    let words = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::PermissionDenied => crate::i18n::Msg::new("tools.playercfg.notAllowed", "Loner-Strike isn't allowed to change files in the {{game}} folder.").arg("game", game).en(),
        _ => crate::i18n::Msg::new("tools.spray.couldntSave", "Couldn't save the spray in the {{game}} folder: {{reason}}").arg("game", game).arg("reason", &e).en(),
    };
    if target.is_file() {
        if backup {
            let b = backup_dir(app);
            std::fs::create_dir_all(&b).map_err(|e| crate::i18n::Msg::new("tools.spray.couldntKeepCopyOld", "Couldn't keep a copy of your old spray: {{reason}}").arg("reason", &e).en())?;
            let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
            std::fs::copy(&target, b.join(format!("{game}-{ms:015}.wad"))).map_err(|e| crate::i18n::Msg::new("tools.spray.couldntKeepCopyOld", "Couldn't keep a copy of your old spray: {{reason}}").arg("reason", &e).en())?;
            for old in backups(app, game).into_iter().skip(KEEP) {
                let _ = std::fs::remove_file(old);
            }
        }
        if is_read_only(&target) {
            set_read_only(&target, false).map_err(words)?;
        }
    }
    let tmp = dir.join(format!("{FILE}.new"));
    std::fs::write(&tmp, bytes).map_err(words)?;
    if let Err(e) = std::fs::rename(&tmp, &target) {
        let _ = std::fs::remove_file(&tmp);
        return Err(words(e));
    }
    if lock {
        set_read_only(&target, true).map_err(words)?;
    }
    Ok(())
}

/// The spray now in each game folder, and whether there's one to put back.
pub fn status(hl: &Path, app: &Path) -> Value {
    let games: Vec<Value> = game_dirs(hl)
        .into_iter()
        .map(|(g, label, dir)| {
            let p = dir.join(FILE);
            let current = std::fs::read(&p).ok().map(|b| match wadwrite::read_wad(&b).map_err(|e| e.to_string()).and_then(|s| describe(&s)) {
                Ok(v) => v,
                Err(e) => json!({"error": e}),
            });
            json!({
                "game": g,
                "label": label,
                "current": current,
                "readOnly": p.is_file() && is_read_only(&p),
                "canRestore": !backups(app, g).is_empty(),
            })
        })
        .collect();
    json!({
        "games": games,
        "picked": picked(|p| json!({"name": p.name, "width": p.img.width(), "height": p.img.height()})),
    })
}

/// Makes the spray from the chosen picture and installs it in `games` (empty: every game
/// folder there is). Returns the success words.
pub fn install(hl: &Path, app: &Path, img: &RgbaImage, choice: &Choice, games: &[String], lock: bool) -> Result<Value, String> {
    let spray = wadwrite::make(img, &choice.options());
    let bytes = wadwrite::write_wad(&spray).map_err(|e| e.to_string())?;
    let dirs: Vec<_> = game_dirs(hl).into_iter().filter(|(g, ..)| games.is_empty() || games.iter().any(|w| w == g)).collect();
    if dirs.is_empty() {
        return Err(crate::i18n::Msg::new("tools.spray.couldntFindCounterStrike", "Couldn't find Counter-Strike 1.6 or Condition Zero on this computer.").en().into());
    }
    let mut done = Vec::new();
    for (g, label, dir) in dirs {
        put(app, g, &dir, &bytes, lock, true)?;
        done.push(label);
    }
    Ok(json!({"ok": true, "installed": done, "message": crate::i18n::Msg::new("tools.spray.sprayInstalledPressGame", "Spray installed. Press T in game to spray it.").en()}))
}

/// Puts the newest kept spray back in one game folder (and forgets that copy, so doing it
/// again goes one further back).
pub fn restore(hl: &Path, app: &Path, game: &str) -> Result<Value, String> {
    let Some((g, label, dir)) = game_dirs(hl).into_iter().find(|(g, ..)| *g == game) else {
        return Err(crate::i18n::Msg::new("tools.playercfg.gameNotHere", "That game isn't on this computer.").en().into());
    };
    let Some(newest) = backups(app, g).into_iter().next() else {
        return Err(crate::i18n::Msg::new("tools.spray.theresNoEarlierSprayKept", "There's no earlier spray kept for {{label}}.").arg("label", &label).en());
    };
    let bytes = std::fs::read(&newest).map_err(|e| crate::i18n::Msg::new("tools.spray.couldntReadCopyOld", "Couldn't read the copy of your old spray: {{reason}}").arg("reason", &e).en())?;
    // the old file as it was, writable too (QA4-T2 F3: a read-only one left behind made picking
    // a spray in the game's Options fail without a word); the copy keeps the old file's mode
    let lock = is_read_only(&newest);
    put(app, g, &dir, &bytes, lock, false)?;
    if lock {
        let _ = set_read_only(&newest, false);
    }
    let _ = std::fs::remove_file(&newest);
    Ok(json!({"ok": true, "message": crate::i18n::Msg::new("tools.spray.yourPreviousSprayIsBack", "Your previous spray is back in {{label}}.").arg("label", &label).en()}))
}

// ---- the composer: a drawn spray, saved compositions -----------------------------------

/// Takes the page's drawn spray (a PNG data URL) as the picture to preview and install.
pub fn use_drawn(name: &str, data_url: &str) -> Result<Value, String> {
    let b64 = data_url.strip_prefix("data:image/png;base64,").ok_or_else(|| crate::i18n::Msg::new("tools.spray.drawnSprayWasntPNG", "The drawn spray wasn't a PNG.").en())?;
    if b64.len() > MAX_USE {
        return Err(crate::i18n::Msg::new("tools.spray.theDrawnSprayIsToo", "The drawn spray is too big.").en().into());
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim()).map_err(|_| crate::i18n::Msg::new("tools.spray.theDrawnSprayWasDamaged", "The drawn spray was damaged.").en())?;
    let mut r = image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(2048);
    limits.max_image_height = Some(2048);
    r.limits(limits);
    let img = r
        .decode()
        .map_err(|e| match e {
            // QA4-T2 L4: too big isn't damaged
            image::ImageError::Limits(_) => crate::i18n::Msg::new("tools.spray.drawnTooManyPixels", "The drawn spray is too big: 2048 pixels each way at most.").en(),
            _ => crate::i18n::Msg::new("tools.spray.theDrawnSprayWasDamaged", "The drawn spray was damaged.").en(),
        })?
        .to_rgba8();
    let name: String = name.chars().filter(|c| !c.is_control()).take(60).collect();
    let name = if name.trim().is_empty() { "Your design".to_string() } else { name };
    let v = json!({"name": name, "width": img.width(), "height": img.height()});
    *PICKED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Picked { name, img });
    Ok(v)
}

fn designs_dir(app: &Path) -> PathBuf {
    app.join("sprays").join("designs")
}

/// A composition's id: letters, digits, - and _ only (it's its file name).
fn design_id_ok(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

fn design_path(app: &Path, id: &str) -> Result<PathBuf, String> {
    if !design_id_ok(id) {
        return Err(crate::i18n::Msg::new("tools.spray.designIsntMore", "That design isn't there any more.").en().into());
    }
    Ok(designs_dir(app).join(format!("{id}.json")))
}

/// The saved compositions, newest first: id, name, when, and a small picture.
pub fn designs(app: &Path) -> Value {
    let mut v: Vec<Value> = std::fs::read_dir(designs_dir(app))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let id = p.file_name()?.to_str()?.strip_suffix(".json")?.to_string();
            if !design_id_ok(&id) || e.metadata().ok()?.len() as usize > MAX_DESIGN {
                return None;
            }
            let d: Value = serde_json::from_slice(&std::fs::read(&p).ok()?).ok()?;
            Some(json!({"id": id, "name": d["name"].as_str().unwrap_or("Untitled"), "updated": d["updated"].as_u64().unwrap_or(0), "thumb": d["thumb"].as_str().filter(|t| t.starts_with("data:image/png;base64,"))}))
        })
        .collect();
    v.sort_by_key(|d| std::cmp::Reverse(d["updated"].as_u64().unwrap_or(0)));
    json!({"designs": v})
}

pub fn open_design(app: &Path, id: &str) -> Result<Value, String> {
    let p = design_path(app, id)?;
    // [Caps] never bigger than save_design lets through
    let bytes = crate::caps::read_file(&p, "design", MAX_DESIGN as u64 + 4096).map_err(|e| if e.contains("too big") { e } else { crate::i18n::Msg::new("tools.spray.designIsntMore", "That design isn't there any more.").en() })?;
    let mut d: Value = serde_json::from_slice(&bytes).map_err(|_| crate::i18n::Msg::new("tools.spray.thatDesignsFileIsDamaged", "That design's file is damaged.").en())?;
    d["id"] = json!(id);
    Ok(d)
}

/// Bytes the designs folder may hold in all. [Caps] (user: no count limit, 512 MB in all)
const MAX_DESIGNS_BYTES: u64 = 512 << 20;

fn designs_bytes(dir: &Path, except: Option<&Path>) -> (usize, u64) {
    let mut n = 0;
    let mut bytes = 0;
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "json") && Some(p.as_path()) != except {
            n += 1;
            bytes += e.metadata().map(|m| m.len()).unwrap_or(0);
        }
    }
    (n, bytes)
}

/// Saves a composition and returns its id. An id from the page is only taken to update a
/// design that's already there; a new design always gets an id from here, within the caps
/// (MAX_DESIGN bytes each with its pictures, MAX_DESIGNS_BYTES in all; any number of designs).
pub fn save_design(app: &Path, id: Option<&str>, name: &str, doc: Value, thumb: Option<&str>) -> Result<Value, String> {
    if !doc.is_object() {
        return Err(crate::i18n::Msg::new("tools.spray.nothingToSave", "Nothing to save.").en().into());
    }
    let dir = designs_dir(app);
    let id = match id {
        Some(i) => {
            if !design_path(app, i)?.is_file() {
                return Err(crate::i18n::Msg::new("tools.spray.designIsntMoreSave", "That design isn't there any more. Save it as a new one.").en().into());
            }
            i.to_string()
        }
        None => {
            let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
            let mut i = format!("d{ms}");
            let mut k = 0;
            while dir.join(format!("{i}.json")).exists() {
                k += 1;
                i = format!("d{ms}_{k}");
            }
            i
        }
    };
    let p = design_path(app, &id)?;
    let name: String = name.chars().filter(|c| !c.is_control()).take(60).collect();
    let name = if name.trim().is_empty() { "Untitled".to_string() } else { name.trim().to_string() };
    let updated = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let thumb = thumb.filter(|t| t.starts_with("data:image/png;base64,") && t.len() < 512 << 10);
    let body = serde_json::to_vec(&json!({"name": name, "updated": updated, "thumb": thumb, "doc": doc})).map_err(|e| e.to_string())?;
    if body.len() > MAX_DESIGN {
        return Err(crate::i18n::Msg::new("tools.spray.thisDesignIsTooBig", "This design is too big to save ({{body}} MB). Use smaller pictures.").arg("body", &(body.len() >> 20)).en());
    }
    let (_, bytes) = designs_bytes(&dir, Some(&p));
    if bytes + body.len() as u64 > MAX_DESIGNS_BYTES {
        return Err(crate::i18n::Msg::new("tools.spray.savedDesignsTakeMb", "Your saved designs take up {{maxMb}} MB, the most kept. Delete some first.").arg("maxMb", &(MAX_DESIGNS_BYTES >> 20)).en());
    }
    std::fs::create_dir_all(&dir).map_err(|e| crate::i18n::Msg::new("tools.spray.couldntSaveTheDesign", "Couldn't save the design: {{reason}}").arg("reason", &e).en())?;
    let tmp = dir.join(format!("{id}.json.new"));
    std::fs::write(&tmp, &body).map_err(|e| crate::i18n::Msg::new("tools.spray.couldntSaveTheDesign", "Couldn't save the design: {{reason}}").arg("reason", &e).en())?;
    if let Err(e) = std::fs::rename(&tmp, &p) {
        let _ = std::fs::remove_file(&tmp);
        return Err(crate::i18n::Msg::new("tools.spray.couldntSaveTheDesign", "Couldn't save the design: {{reason}}").arg("reason", &e).en());
    }
    Ok(json!({"ok": true, "id": id, "name": name, "updated": updated}))
}

pub fn delete_design(app: &Path, id: &str) -> Result<Value, String> {
    let p = design_path(app, id)?;
    std::fs::remove_file(&p).map_err(|_| crate::i18n::Msg::new("tools.spray.designIsntMore", "That design isn't there any more.").en())?;
    Ok(json!({"ok": true}))
}

// ---- routes ----------------------------------------------------------------------------

fn answer(r: Result<Value, String>) -> Response {
    match r {
        Ok(v) => Json(v).into_response(),
        Err(e) => Json(json!({"error": e})).into_response(),
    }
}

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))).into_response()
}

async fn blocking(f: impl FnOnce() -> Result<Value, String> + Send + 'static) -> Response {
    answer(tokio::task::spawn_blocking(f).await.unwrap_or_else(|_| Err(internal())))
}

fn folders(st: &Shared) -> Result<(PathBuf, PathBuf), String> {
    let g = st.local_game().ok_or(NO_GAME)?;
    Ok((g.hl.clone(), g.app.clone()))
}

async fn api_status(State(st): State<Shared>) -> Response {
    let (hl, app) = match folders(&st) {
        Ok(f) => f,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || Ok(status(&hl, &app))).await
}

async fn api_pick(State(st): State<Shared>, h: HeaderMap) -> Response {
    use tauri_plugin_dialog::DialogExt;
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let Some(app) = st.app.get().cloned() else { return answer(Err(internal())) };
    blocking(move || {
        let Some(path) = app.dialog().file().set_title("Choose a picture for your spray").add_filter("Pictures", &["png", "jpg", "jpeg", "bmp", "tga", "webp"]).blocking_pick_file() else {
            return Ok(json!({"cancelled": true}));
        };
        let path = path.into_path().map_err(|e| e.to_string())?;
        let img = load_picture(&path)?;
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let v = json!({"name": name, "width": img.width(), "height": img.height()});
        *PICKED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Picked { name, img });
        Ok(v)
    })
    .await
}

async fn api_preview(h: HeaderMap, Json(c): Json<Choice>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    blocking(move || {
        let img = picked(|p| p.img.clone()).ok_or_else(no_picture)?;
        describe(&wadwrite::make(&img, &c.options()))
    })
    .await
}

#[derive(Deserialize)]
struct InstallReq {
    #[serde(default)]
    choice: Choice,
    #[serde(default)]
    games: Vec<String>,
    #[serde(default = "yes")]
    lock: bool,
}

fn yes() -> bool {
    true
}

async fn api_install(State(st): State<Shared>, h: HeaderMap, Json(req): Json<InstallReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (hl, app) = match folders(&st) {
        Ok(f) => f,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || {
        let img = picked(|p| p.img.clone()).ok_or_else(no_picture)?;
        install(&hl, &app, &img, &req.choice, &req.games, req.lock)
    })
    .await
}

#[derive(Deserialize)]
struct RestoreReq {
    game: String,
}

async fn api_restore(State(st): State<Shared>, h: HeaderMap, Json(req): Json<RestoreReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (hl, app) = match folders(&st) {
        Ok(f) => f,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || restore(&hl, &app, &req.game)).await
}

#[derive(Deserialize)]
struct UseReq {
    #[serde(default)]
    name: String,
    png: String,
}

async fn api_use(h: HeaderMap, Json(req): Json<UseReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    blocking(move || use_drawn(&req.name, &req.png)).await
}

async fn api_designs(State(st): State<Shared>) -> Response {
    let (_, app) = match folders(&st) {
        Ok(f) => f,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || Ok(designs(&app))).await
}

#[derive(Deserialize)]
struct DesignQ {
    #[serde(default)]
    id: String,
}

async fn api_design(State(st): State<Shared>, Query(q): Query<DesignQ>) -> Response {
    let (_, app) = match folders(&st) {
        Ok(f) => f,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || open_design(&app, &q.id)).await
}

#[derive(Deserialize)]
struct SaveDesignReq {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    name: String,
    doc: Value,
    #[serde(default)]
    thumb: Option<String>,
}

async fn api_design_save(State(st): State<Shared>, h: HeaderMap, Json(req): Json<SaveDesignReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (_, app) = match folders(&st) {
        Ok(f) => f,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || save_design(&app, req.id.as_deref(), &req.name, req.doc, req.thumb.as_deref())).await
}

async fn api_design_delete(State(st): State<Shared>, h: HeaderMap, Json(q): Json<DesignQ>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (_, app) = match folders(&st) {
        Ok(f) => f,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || delete_design(&app, &q.id)).await
}

/// The fonts installed on this computer (families and their styles) for the lettering picker.
async fn api_fonts() -> Response {
    blocking(|| {
        let all = fonts::faces();
        let list: Vec<Value> = fonts::families(&all).into_iter().map(|(family, styles)| json!({"family": family, "styles": styles})).collect();
        Ok(json!({"fonts": list}))
    })
    .await
}

#[derive(Deserialize)]
struct FontQ {
    family: String,
}

/// One installed family's regular face, as a font file the page loads into a FontFace.
async fn api_font(Query(q): Query<FontQ>) -> Response {
    let r = tokio::task::spawn_blocking(move || {
        let all = fonts::faces();
        let face = fonts::regular(&all, &q.family).ok_or_else(|| crate::i18n::Msg::new("tools.spray.fontNotInstalled", "{{name}} isn't installed on this computer.").arg("name", &q.family).en())?;
        fonts::face_bytes(face)
    })
    .await
    .unwrap_or_else(|_| Err(internal()));
    match r {
        Ok(bytes) => ([(axum::http::header::CONTENT_TYPE, "font/sfnt"), (axum::http::header::CACHE_CONTROL, "private, max-age=3600")], bytes).into_response(),
        Err(e) => (StatusCode::NOT_FOUND, Json(json!({"error": e}))).into_response(),
    }
}

/// The app window's listener only (merged into tools::local_routes).
pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/spray", get(api_status))
        .route("/api/tools/spray/pick", post(api_pick))
        .route("/api/tools/spray/preview", post(api_preview))
        .route("/api/tools/spray/install", post(api_install))
        .route("/api/tools/spray/restore", post(api_restore))
        .route("/api/tools/spray/use", post(api_use).layer(DefaultBodyLimit::max(MAX_USE + 4096)))
        .route("/api/tools/spray/designs", get(api_designs))
        .route("/api/tools/spray/design", get(api_design))
        .route("/api/tools/spray/design/save", post(api_design_save).layer(DefaultBodyLimit::max(MAX_DESIGN + 4096)))
        .route("/api/tools/spray/design/delete", post(api_design_delete))
        .route("/api/tools/spray/fonts", get(api_fonts))
        .route("/api/tools/spray/font", get(api_font))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("ls-spray-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let hl = root.join("Half-Life");
        std::fs::create_dir_all(hl.join("cstrike")).unwrap();
        std::fs::create_dir_all(hl.join("czero")).unwrap();
        (root.clone(), hl, root.join("app"))
    }

    fn photo() -> RgbaImage {
        RgbaImage::from_fn(300, 200, |x, y| image::Rgba([(x % 256) as u8, (y % 256) as u8, 120, if x < 20 { 0 } else { 255 }]))
    }

    #[test]
    fn choices_have_defaults() {
        let o = Choice::default().options();
        assert_eq!(o, Options { max_pixels: wadwrite::MAX_PIXELS, look: Look::Colour, clear: Clear::Alpha, dither: false });
        let c: Choice = serde_json::from_value(json!({"size": "small", "look": "mono", "paint": "#00ff80", "clear": "background"})).unwrap();
        let o = c.options();
        assert_eq!(o.max_pixels, 4096);
        assert_eq!(o.look, Look::Mono { paint: [0, 255, 128], invert: false });
        assert_eq!(o.clear, Clear::Background);
        assert_eq!(hex_colour("#zzzzzz"), None);
        assert_eq!(hex_colour("ff0000"), None);
    }

    #[test]
    fn install_backup_lock_and_restore() {
        let (root, hl, app) = temp("install");
        // the game's own spray is there already, and read-only
        let old = b"old spray".to_vec();
        std::fs::write(hl.join("cstrike").join(FILE), &old).unwrap();
        set_read_only(&hl.join("cstrike").join(FILE), true).unwrap();

        let v = install(&hl, &app, &photo(), &Choice::default(), &[], true).unwrap();
        assert_eq!(v["message"], "Spray installed. Press T in game to spray it.");
        assert_eq!(v["installed"], json!(["Counter-Strike 1.6", "Condition Zero"]));
        for g in ["cstrike", "czero"] {
            let p = hl.join(g).join(FILE);
            let s = wadwrite::read_wad(&std::fs::read(&p).unwrap()).unwrap();
            assert!(s.is_colour() && wadwrite::valid_size(s.width, s.height));
            assert!(is_read_only(&p), "{g} not read-only");
            assert!(!hl.join(g).join(format!("{FILE}.new")).exists());
        }
        // the old one was kept (czero had none)
        assert_eq!(backups(&app, "cstrike").len(), 1);
        assert!(backups(&app, "czero").is_empty());

        let st = status(&hl, &app);
        assert_eq!(st["games"][0]["readOnly"], true);
        assert_eq!(st["games"][0]["canRestore"], true);
        assert!(st["games"][0]["current"]["png"].as_str().unwrap().starts_with("data:image/png;base64,"));
        assert_eq!(st["games"][1]["canRestore"], false);

        // only one game, not locked
        let mono: Choice = serde_json::from_value(json!({"look": "mono"})).unwrap();
        install(&hl, &app, &photo(), &mono, &["czero".into()], false).unwrap();
        assert!(!is_read_only(&hl.join("czero").join(FILE)));
        assert!(!wadwrite::read_wad(&std::fs::read(hl.join("czero").join(FILE)).unwrap()).unwrap().is_colour());
        assert_eq!(backups(&app, "czero").len(), 1);

        // put back: the game's file returns, still read-only, and the copy is used up
        let v = restore(&hl, &app, "cstrike").unwrap();
        assert_eq!(v["ok"], true);
        assert_eq!(std::fs::read(hl.join("cstrike").join(FILE)).unwrap(), old);
        assert!(is_read_only(&hl.join("cstrike").join(FILE)));
        assert!(restore(&hl, &app, "cstrike").unwrap_err().contains("no earlier spray"));
        assert!(restore(&hl, &app, "valve").is_err());
        // a damaged file shows as an error in the status, not a failure
        let st = status(&hl, &app);
        assert!(st["games"][0]["current"]["error"].is_string());

        for g in ["cstrike", "czero"] {
            let _ = set_read_only(&hl.join(g).join(FILE), false);
        }
        std::fs::remove_dir_all(&root).ok();
    }

    /// QA4-T2 F3: Put back gives the old file back as it was: a writable spray stays writable
    /// after a read-only install, so the game's Options can change it again.
    #[test]
    fn put_back_restores_a_writable_spray_writable() {
        let (root, hl, app) = temp("putback");
        let p = hl.join("cstrike").join(FILE);
        std::fs::write(&p, b"old spray").unwrap();
        assert!(!is_read_only(&p));
        install(&hl, &app, &photo(), &Choice::default(), &["cstrike".into()], true).unwrap();
        assert!(is_read_only(&p));
        restore(&hl, &app, "cstrike").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"old spray");
        assert!(!is_read_only(&p), "the old spray must be writable again");
        assert!(backups(&app, "cstrike").is_empty(), "the kept copy is used up");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn backups_are_capped() {
        let (root, hl, app) = temp("cap");
        for _ in 0..(KEEP + 3) {
            install(&hl, &app, &photo(), &Choice::default(), &["cstrike".into()], false).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(backups(&app, "cstrike").len(), KEEP);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn no_game_folders() {
        let root = std::env::temp_dir().join(format!("ls-spray-none-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let e = install(&root, &root.join("app"), &photo(), &Choice::default(), &[], true).unwrap_err();
        assert!(e.contains("Couldn't find"), "{e}");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn pictures_load_or_say_why() {
        let (root, ..) = temp("load");
        let png = root.join("a.png");
        std::fs::write(&png, crate::goldsrc::png(2, 2, &[255; 16], true).unwrap()).unwrap();
        assert_eq!(load_picture(&png).unwrap().dimensions(), (2, 2));
        let txt = root.join("b.png");
        std::fs::write(&txt, b"not a picture at all").unwrap();
        let e = load_picture(&txt).unwrap_err();
        assert!(e.contains("isn't a picture") || e.contains("damaged"), "{e}");
        assert!(load_picture(&root.join("missing.png")).unwrap_err().starts_with("Couldn't open"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn drawn_sprays_and_designs() {
        let (root, hl, app) = temp("designs");
        // a drawn spray goes in like a picture from the dialog
        let png = crate::goldsrc::png(64, 48, &[200; 64 * 48 * 4], true).unwrap();
        let url = format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(&png));
        let v = use_drawn("My design", &url).unwrap();
        assert_eq!((v["width"].as_u64(), v["height"].as_u64()), (Some(64), Some(48)));
        assert!(use_drawn("x", "data:image/jpeg;base64,AAAA").is_err());
        assert!(use_drawn("x", "data:image/png;base64,!!!!").is_err());
        // QA4-T2 L4: too wide says too big, not damaged
        let wide = crate::goldsrc::png(3000, 2, &[200; 3000 * 2 * 4], true).unwrap();
        let e = use_drawn("x", &format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(&wide))).unwrap_err();
        assert!(e.contains("too big"), "{e}");
        // the good one is still the picked picture
        use_drawn("My design", &url).unwrap();
        install(&hl, &app, &picked(|p| p.img.clone()).unwrap(), &Choice::default(), &["cstrike".into()], false).unwrap();

        // save, list, open, save again under the same id, delete
        assert_eq!(designs(&app)["designs"], json!([]));
        let s = save_design(&app, None, "  Skull  ", json!({"layers": []}), Some(&url)).unwrap();
        let id = s["id"].as_str().unwrap().to_string();
        assert_eq!(s["name"], "Skull");
        let list = designs(&app);
        assert_eq!(list["designs"][0]["id"], id.as_str());
        assert!(list["designs"][0]["thumb"].as_str().unwrap().starts_with("data:image/png"));
        let d = open_design(&app, &id).unwrap();
        assert_eq!(d["doc"], json!({"layers": []}));
        save_design(&app, Some(&id), "Skull 2", json!({"layers": [1]}), None).unwrap();
        assert_eq!(open_design(&app, &id).unwrap()["name"], "Skull 2");
        assert_eq!(designs(&app)["designs"].as_array().unwrap().len(), 1);
        // ids are file names: nothing outside the folder
        for bad in ["../x", "a/b", "", "a.json", &"x".repeat(41)] {
            assert!(open_design(&app, bad).is_err(), "{bad}");
            assert!(save_design(&app, Some(bad), "x", json!({}), None).is_err(), "{bad}");
            assert!(delete_design(&app, bad).is_err(), "{bad}");
        }
        assert!(save_design(&app, None, "x", json!("not a doc"), None).is_err());
        // an id the page makes up doesn't make a new file (so it can't get round the caps)
        assert!(save_design(&app, Some("made_up"), "x", json!({}), None).is_err());
        assert!(!designs_dir(&app).join("made_up.json").exists());
        // too big, alone or in all
        let big = json!({"layers": [{"src": "x".repeat(MAX_DESIGN)}]});
        assert!(save_design(&app, None, "big", big, None).unwrap_err().contains("too big"));
        assert_eq!(designs(&app)["designs"].as_array().unwrap().len(), 1);
        delete_design(&app, &id).unwrap();
        assert!(open_design(&app, &id).is_err());
        // [Caps] no count cap: hundreds of small designs are fine
        let mut last = String::new();
        for _ in 0..300 {
            last = save_design(&app, None, "n", json!({}), None).unwrap()["id"].as_str().unwrap().to_string();
        }
        save_design(&app, Some(&last), "updated", json!({}), None).unwrap();
        // the total cap: a (sparse) design file filling MAX_DESIGNS_BYTES leaves no room for a new one
        std::fs::File::create(designs_dir(&app).join("filler.json")).unwrap().set_len(MAX_DESIGNS_BYTES).unwrap();
        assert!(save_design(&app, None, "one more", json!({}), None).unwrap_err().contains("512 MB"));
        std::fs::remove_dir_all(&root).ok();
    }
}
