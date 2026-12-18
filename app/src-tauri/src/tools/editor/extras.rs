//! 2.0 editor extras (J.A.C.K. and Hammer features mappers asked for): background pictures behind
//! the flat views, the compiled map's portals (.prt) to see what VIS works with, the 3D view's
//! texture animation, animated textures the map uses, and .rmf/.jmf export. A child of
//! tools/editor.rs so it shares the open session.
//!   POST /api/tools/editor/background         {view, action: load | set | remove, scale?, offset?,
//!                                              opacity?, visible?}: one undo step (load without
//!                                              a picture: the file dialog, read from its path)
//!   POST /api/tools/editor/background-upload  ?view=&name=&scale=&x=&y=&opacity=, the picture
//!                                              file itself as the body (no base64): one undo step
//!   GET  /api/tools/editor/background/:key    a background picture (PNG or JPEG)
//!   GET  /api/tools/editor/portals            the open map's portals (?summary=1: counts, the biggest)
//!   POST /api/tools/editor/portals/load       a .prt picked in the file dialog
//!   POST /api/tools/editor/portals/clear
//!   GET  /api/tools/editor/view               the view settings agents can change too
//!   POST /api/tools/editor/view               {animate?, toggled?, portals?}
//!   GET  /api/tools/editor/animated           the map's animated textures, their frames and faces
//!   POST /api/tools/editor/export-other       {format: rmf | jmf}: save dialog, then the file

use super::{blocking, dialog, forbidden, wad_dirs, Ed, Pick, Session, NOT_UNDERSTOOD, NO_DOC};
use crate::editor::doc::{Background, MapDocument, Picture, MAX_PICTURE_FILE};
use crate::editor::history::Tx;
use crate::server::Shared;
use axum::body::Body;
use axum::extract::{Path as UrlPath, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

// ---- view settings ---------------------------------------------------------------------------

/// What the views show that agents can change too (the page follows `seq`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewPrefs {
    /// animated textures (+0name... ) play in the 3D view
    pub animate: bool,
    /// show the toggled set (+aname...: what a func_button or func_wall shows once it's used)
    pub toggled: bool,
    /// the portals from the last compile (or a loaded .prt) are drawn
    pub portals: bool,
    pub seq: u64,
}

static VIEW: Mutex<ViewPrefs> = Mutex::new(ViewPrefs { animate: true, toggled: false, portals: true, seq: 0 });

pub fn view() -> ViewPrefs {
    *VIEW.lock().unwrap_or_else(|e| e.into_inner())
}

fn view_json(v: ViewPrefs) -> Value {
    json!({"animate": v.animate, "toggled": v.toggled, "portals": v.portals, "seq": v.seq})
}

#[derive(Deserialize)]
struct ViewReq {
    animate: Option<bool>,
    toggled: Option<bool>,
    portals: Option<bool>,
}

async fn api_view_get() -> Response {
    Json(view_json(view())).into_response()
}

async fn api_view_set(h: HeaderMap, Json(req): Json<ViewReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let mut v = VIEW.lock().unwrap_or_else(|e| e.into_inner());
    let before = *v;
    v.animate = req.animate.unwrap_or(v.animate);
    v.toggled = req.toggled.unwrap_or(v.toggled);
    v.portals = req.portals.unwrap_or(v.portals);
    if (v.animate, v.toggled, v.portals) != (before.animate, before.toggled, before.portals) {
        v.seq += 1;
    }
    Json(view_json(*v)).into_response()
}

// ---- background pictures ------------------------------------------------------------------------

const VIEWS: [&str; 3] = ["top", "front", "side"];
/// A picture file as the project keeps it (decoded and written again as a plain PNG or JPEG:
/// `Picture::from_bytes`).
pub fn picture_from(bytes: &[u8], name: &str) -> Result<Picture, String> {
    Picture::from_bytes(bytes, name)
}

/// A picture's key: its contents' fingerprint (the same picture twice is kept once).
pub fn picture_key(p: &Picture) -> String {
    let mut a: u64 = 0xcbf2_9ce4_8422_2325;
    for x in p.data.bytes() {
        a = (a ^ x as u64).wrapping_mul(0x100_0000_01b3);
    }
    format!("{a:016x}")
}

/// The view's own across and up axes (Top: x y; Front: x z; Side: y z).
fn axes(view: &str) -> (usize, usize) {
    match view {
        "top" => (0, 1),
        "front" => (0, 2),
        _ => (1, 2),
    }
}

/// The middle of what's in the map, in a view's own coordinates (a new picture goes there).
fn map_middle(doc: &MapDocument, view: &str) -> [f64; 2] {
    let mut b = crate::editor::math::Bounds::empty();
    for br in doc.brushes.values() {
        let bb = crate::editor::geom::brush_bounds(br);
        if !bb.is_empty() {
            b = b.union(&bb);
        }
    }
    if b.is_empty() {
        return [0.0, 0.0];
    }
    let c = b.center();
    let c = [c.x, c.y, c.z];
    let (u, v) = axes(view);
    [c[u].round(), c[v].round()]
}

#[derive(Deserialize, Default)]
struct BgReq {
    view: String,
    action: String,
    /// (no longer taken: a picture's bytes go to background-upload as they are, U-003)
    data: Option<Value>,
    scale: Option<f64>,
    offset: Option<[f64; 2]>,
    opacity: Option<f64>,
    visible: Option<bool>,
    /// (test builds: the file to load instead of the dialog)
    #[cfg(test)]
    #[serde(default)]
    path: Option<String>,
}

fn check_settings(r: &BgReq) -> Result<(), String> {
    if r.scale.is_some_and(|s| !(s.is_finite() && (0.01..=64.0).contains(&s))) {
        return Err(crate::i18n::Msg::new("tools.editor.extras.scaleRange", "The scale is 0.01 to 64 map units per picture pixel.").en());
    }
    if r.offset.is_some_and(|o| o.iter().any(|x| !x.is_finite() || x.abs() > 65536.0)) {
        return Err(crate::i18n::Msg::new("tools.editor.extras.offsetRange", "The picture's middle must be within 65536 units of the map's center.").en());
    }
    if r.opacity.is_some_and(|o| !(o.is_finite() && (0.0..=1.0).contains(&o))) {
        return Err(crate::i18n::Msg::new("tools.editor.extras.opacityRange", "Opacity is 0 (not seen) to 1 (solid).").en());
    }
    Ok(())
}

/// One background edit on the open document: one undo step (a new picture itself is kept with
/// the project; only the backgrounds' settings are undone).
pub(super) fn edit_background(s: &mut Session, view: &str, action: &str, picture: Option<Picture>, r_scale: Option<f64>, r_offset: Option<[f64; 2]>, r_opacity: Option<f64>, r_visible: Option<bool>) -> Result<Value, String> {
    if !VIEWS.contains(&view) {
        return Err(crate::i18n::Msg::new("tools.editor.extras.whichView", "Say which view: top, front or side.").en());
    }
    let mut list = s.doc.editor.backgrounds.clone();
    let at = list.iter().position(|b| b.view == view);
    let label = match action {
        "load" => {
            let p = picture.ok_or_else(|| crate::i18n::Msg::new("tools.editor.extras.noPicture", "Pick a picture first.").en())?;
            let key = picture_key(&p);
            s.doc.editor.pictures.entry(key.clone()).or_insert(p);
            let middle = map_middle(&s.doc, view);
            let b = Background { view: view.into(), picture: key, scale: r_scale.unwrap_or(1.0), offset: r_offset.unwrap_or(middle), opacity: r_opacity.unwrap_or(0.5), visible: true };
            match at {
                // (a new picture keeps where the old one was and how big)
                Some(i) => list[i] = Background { scale: r_scale.unwrap_or(list[i].scale), offset: r_offset.unwrap_or(list[i].offset), opacity: r_opacity.unwrap_or(list[i].opacity), ..b },
                None => list.push(b),
            }
            "Background picture"
        }
        "set" => {
            let i = at.ok_or_else(|| crate::i18n::Msg::new("tools.editor.extras.noBackground", "That view has no background picture yet: load one first.").en())?;
            let b = &mut list[i];
            b.scale = r_scale.unwrap_or(b.scale);
            b.offset = r_offset.unwrap_or(b.offset);
            b.opacity = r_opacity.unwrap_or(b.opacity);
            b.visible = r_visible.unwrap_or(b.visible);
            "Background picture settings"
        }
        "remove" => {
            let i = at.ok_or_else(|| crate::i18n::Msg::new("tools.editor.extras.noBackground", "That view has no background picture yet: load one first.").en())?;
            list.remove(i);
            "Remove background picture"
        }
        _ => return Err(NOT_UNDERSTOOD.into()),
    };
    let mut tx = Tx::new(&mut s.doc, label);
    if action == "set" {
        // (dragging a slider is one undo step)
        tx = tx.merge_key(&format!("bg-{view}"));
    }
    tx.set_backgrounds(list);
    let changed = tx.commit(&mut s.history);
    Ok(json!({"changed": changed, "backgrounds": backgrounds_json(&s.doc), "state": s.state()}))
}

/// The backgrounds without the pictures' data (the page fetches each by key).
pub fn backgrounds_json(doc: &MapDocument) -> Value {
    Value::Array(
        doc.editor
            .backgrounds
            .iter()
            .map(|b| {
                let p = doc.editor.pictures.get(&b.picture);
                json!({"view": b.view, "picture": b.picture, "scale": b.scale, "offset": b.offset, "opacity": b.opacity, "visible": b.visible,
                    "name": p.map(|p| p.name.clone()), "width": p.map(|p| p.width), "height": p.map(|p| p.height)})
            })
            .collect(),
    )
}

async fn api_background(State(st): State<Shared>, Extension(ed): Extension<Ed>, h: HeaderMap, Json(body): Json<Value>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let Ok(req) = serde_json::from_value::<BgReq>(body) else { return super::bad(NOT_UNDERSTOOD) };
    if req.data.is_some() {
        return super::bad(crate::i18n::Msg::new("tools.editor.extras.sendTheFile", "Send the picture file itself to /api/tools/editor/background-upload (not as base64 here).").en());
    }
    blocking(move || {
        if ed.lock().is_none() {
            return Err(NO_DOC.into());
        }
        check_settings(&req)?;
        // a picture to load: the file dialog's, read from its path (off the lock)
        let picture = if req.action == "load" {
            #[cfg(test)]
            let given = req.path.clone().map(PathBuf::from);
            #[cfg(not(test))]
            let given: Option<PathBuf> = None;
            let path = match given {
                Some(p) => p,
                None => match dialog(&st, Pick::Background, "")? {
                    Some(p) => p,
                    None => return Ok(json!({"cancelled": true})),
                },
            };
            let bytes = crate::caps::read_file(&path, "picture", MAX_PICTURE_FILE as u64).map_err(|e| e.to_string())?;
            Some(picture_from(&bytes, &path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default())?)
        } else {
            None
        };
        let mut g = ed.lock();
        let s = g.as_mut().ok_or(NO_DOC)?;
        edit_background(s, &req.view, &req.action, picture, req.scale, req.offset, req.opacity, req.visible)
    })
    .await
}

#[derive(Deserialize)]
struct UploadQ {
    view: String,
    name: Option<String>,
    scale: Option<f64>,
    x: Option<f64>,
    y: Option<f64>,
    opacity: Option<f64>,
}

/// "That picture is too big (over 32 MB)." with 413.
fn picture_too_big() -> Response {
    (StatusCode::PAYLOAD_TOO_LARGE, Json(json!({"error": crate::i18n::Msg::new("tools.editor.extras.pictureTooBig", "That picture is too big (over 32 MB).").en()}))).into_response()
}

/// U-003: a picture file sent as it is (the page's file picker, an agent's picture through MCP):
/// read as it arrives and stopped at `MAX_PICTURE_FILE` (a bigger stated size is refused before
/// anything is read), then decoded and written again like any picture (`Picture::from_bytes`:
/// at most 16384 pixels a side read, kept at most 4096). No base64, so a 32 MB photo is 32 MB.
async fn api_background_upload(Extension(ed): Extension<Ed>, h: HeaderMap, q: Option<Query<UploadQ>>, body: Body) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let Some(Query(q)) = q else { return super::bad(NOT_UNDERSTOOD) };
    let said = h.get(header::CONTENT_LENGTH).and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse::<u64>().ok());
    if said.is_some_and(|n| n > MAX_PICTURE_FILE as u64) {
        return picture_too_big();
    }
    let Ok(bytes) = axum::body::to_bytes(body, MAX_PICTURE_FILE).await else { return picture_too_big() };
    blocking(move || {
        if ed.lock().is_none() {
            return Err(NO_DOC.into());
        }
        let offset = match (q.x, q.y) {
            (Some(x), Some(y)) => Some([x, y]),
            (None, None) => None,
            _ => return Err(crate::i18n::Msg::new("tools.editor.extras.offsetBoth", "Give both of the picture's middle coordinates (x and y), or neither.").en()),
        };
        let req = BgReq { view: q.view.clone(), action: "load".into(), scale: q.scale, offset, opacity: q.opacity, ..Default::default() };
        if !VIEWS.contains(&req.view.as_str()) {
            return Err(crate::i18n::Msg::new("tools.editor.extras.whichView", "Say which view: top, front or side.").en());
        }
        check_settings(&req)?;
        if bytes.is_empty() {
            return Err(crate::i18n::Msg::new("tools.editor.extras.noPicture", "Pick a picture first.").en());
        }
        let picture = picture_from(&bytes, q.name.as_deref().unwrap_or("picture"))?;
        drop(bytes);
        let mut g = ed.lock();
        let s = g.as_mut().ok_or(NO_DOC)?;
        edit_background(s, &req.view, "load", Some(picture), req.scale, req.offset, req.opacity, None)
    })
    .await
}

async fn api_background_picture(Extension(ed): Extension<Ed>, UrlPath(key): UrlPath<String>) -> Response {
    let key = key.split('.').next().unwrap_or("").to_string();
    let found = {
        let g = ed.lock();
        g.as_ref().and_then(|s| s.doc.editor.pictures.get(&key).cloned())
    };
    // only a real PNG or JPEG, never as anything the browser could run (a stored type is never
    // trusted: `Picture::image_bytes` checks it against the bytes)
    match found.as_ref().and_then(Picture::image_bytes) {
        Some((mime, b)) => picture_response(mime, b),
        None => (StatusCode::NOT_FOUND, Json(json!({"error": "That picture isn't in the open map."}))).into_response(),
    }
}

/// A picture answer: its image type, not sniffed, and sandboxed with nothing allowed to load.
pub(super) fn picture_response(mime: &'static str, bytes: Vec<u8>) -> Response {
    (
        [
            (header::CONTENT_TYPE, mime),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (header::CONTENT_SECURITY_POLICY, "sandbox; default-src 'none'"),
            (header::CACHE_CONTROL, "max-age=3600"),
        ],
        bytes,
    )
        .into_response()
}

/// U-075: a J.A.C.K. .jmf's background pictures, after it's read (`jmf`: the file): each picture
/// file is looked for where the .jmf says, then by its name beside the .jmf and in an "images"
/// folder there (J.A.C.K. on Windows writes backslashes), and put behind its view with its scale,
/// offset and strength (luminance 0-255 as opacity). One that isn't found (or can't be read) is
/// named in the notes with its settings, so it can be added again by hand.
pub fn attach_jmf_backgrounds(im: &mut crate::editor::rmf::Imported, jmf: &Path) {
    let folder = jmf.parent().map(Path::to_path_buf).unwrap_or_default();
    for bg in std::mem::take(&mut im.backgrounds) {
        let shown = match bg.view {
            "top" => "Top",
            "front" => "Front",
            _ => "Side",
        };
        let flat = bg.path.replace('\\', "/");
        let name = flat.rsplit('/').next().unwrap_or("").to_string();
        // (only picture files, and never a network path: a shared .jmf naming \\server\x.png
        // mustn't make this computer reach out to another one)
        let picture_name = Path::new(&name).extension().and_then(|e| e.to_str()).is_some_and(|e| ["png", "jpg", "jpeg", "bmp", "tga", "webp"].contains(&e.to_ascii_lowercase().as_str()));
        let mut look: Vec<PathBuf> = Vec::new();
        if picture_name {
            if !flat.starts_with("//") {
                look.push(PathBuf::from(&bg.path));
                look.push(PathBuf::from(&flat));
            }
            look.push(folder.join(&name));
            look.push(folder.join("images").join(&name));
        }
        let scale = if bg.scale.is_finite() && bg.scale > 0.0 { bg.scale.clamp(0.01, 64.0) } else { 1.0 };
        let offset = [bg.offset[0].clamp(-65536.0, 65536.0), bg.offset[1].clamp(-65536.0, 65536.0)];
        let opacity = (bg.luminance as f64 / 255.0).clamp(0.0, 1.0);
        let settings = format!("scale {}, offset {} {}", scale, offset[0], offset[1]);
        let Some(file) = look.iter().find(|p| p.is_file()) else {
            im.notes.push(crate::i18n::Msg::new("tools.editor.extras.jmfPictureMissing", "The {{view}} view's background picture ({{path}}, {{settings}}) wasn't found; add it again in View › Background pictures.").arg("view", &shown).arg("path", &bg.path).arg("settings", &settings).en());
            continue;
        };
        let picture = crate::caps::read_file(file, "picture", MAX_PICTURE_FILE as u64).and_then(|b| picture_from(&b, &name));
        match picture {
            Ok(p) => {
                let key = picture_key(&p);
                im.doc.editor.pictures.entry(key.clone()).or_insert(p);
                im.doc.editor.backgrounds.retain(|b| b.view != bg.view);
                im.doc.editor.backgrounds.push(Background { view: bg.view.into(), picture: key, scale, offset, opacity, visible: true });
            }
            Err(why) => im.notes.push(crate::i18n::Msg::new("tools.editor.extras.jmfPictureUnread", "The {{view}} view's background picture ({{path}}, {{settings}}) couldn't be used: {{reason}} Add it again in View › Background pictures.").arg("view", &shown).arg("path", &bg.path).arg("settings", &settings).arg("reason", &why).en()),
        }
    }
}

// ---- portals (.prt) -----------------------------------------------------------------------------

/// The portal file shown: what VIS works from (each portal joins two leaves of the compiled map).
#[derive(Clone, Debug, PartialEq)]
pub struct Portals {
    pub file: String,
    /// "compile" or "file"
    pub from: &'static str,
    /// U-026: the map they're from (the compiled map's name, or the loaded file's), for people
    pub map: String,
    /// U-026: the document they belong to (its uid): only that document shows them, so another
    /// map opened after a compile (or while one runs) never has them drawn over it
    pub doc: Option<String>,
    pub leafs: usize,
    /// each portal's corners, and the two leaves it joins
    pub polys: Vec<(Vec<[f64; 3]>, [i64; 2])>,
}

static PORTALS: Mutex<Option<Portals>> = Mutex::new(None);
/// Tests that use the one portal slot take turns.
#[cfg(test)]
pub static TEST_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

pub fn set_portals(p: Option<Portals>) {
    *PORTALS.lock().unwrap_or_else(|e| e.into_inner()) = p;
}
pub fn portals() -> Option<Portals> {
    PORTALS.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The most portals read (a big CS map has a few thousand).
const MAX_PORTALS: usize = 200_000;
/// U-072: the most portal corners read in all (a big CS map has some tens of thousands; this
/// keeps the page's copy to tens of MB however the file is made).
const MAX_CORNERS: usize = 2_000_000;
const MAX_PRT: u64 = 64 << 20;

/// Reads a portal file: SDHLT/ZHLT's (the leaf count, the portal count, then one portal a line:
/// corners, the two leaves, the corners in brackets), Quake's with a PRT1 line first too.
pub fn parse_prt(text: &str) -> Result<(usize, Vec<(Vec<[f64; 3]>, [i64; 2])>), String> {
    let bad = || crate::i18n::Msg::new("tools.editor.extras.notAPortalFile", "That isn't a portal file (.prt) the compiler wrote.").en();
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let mut first = lines.next().ok_or_else(bad)?;
    if first.eq_ignore_ascii_case("PRT1") {
        first = lines.next().ok_or_else(bad)?;
    } else if first.starts_with("PRT") {
        return Err(crate::i18n::Msg::new("tools.editor.extras.quakePrt", "That portal file is from another engine's compiler ({{kind}}).").arg("kind", first).en());
    }
    let leafs: usize = first.parse().map_err(|_| bad())?;
    let count: usize = lines.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;
    if count > MAX_PORTALS {
        return Err(crate::i18n::Msg::new("tools.editor.extras.tooManyPortals", "That portal file has more portals than this editor shows ({{count}}).").arg("count", &count).en());
    }
    let mut out = Vec::with_capacity(count.min(MAX_PORTALS));
    let mut corners = 0usize;
    for line in lines.take(count) {
        let flat = line.replace(['(', ')'], " ");
        let nums: Vec<&str> = flat.split_whitespace().collect();
        let n: usize = nums.first().and_then(|x| x.parse().ok()).ok_or_else(bad)?;
        if !(3..=256).contains(&n) || nums.len() < 3 + n * 3 {
            return Err(bad());
        }
        corners += n;
        if corners > MAX_CORNERS {
            return Err(crate::i18n::Msg::new("tools.editor.extras.portalFileTooBig", "That portal file is bigger than this editor shows.").en());
        }
        let l0: i64 = nums[1].parse().map_err(|_| bad())?;
        let l1: i64 = nums[2].parse().map_err(|_| bad())?;
        let mut pts = Vec::with_capacity(n);
        for k in 0..n {
            let p: Vec<f64> = nums[3 + k * 3..6 + k * 3].iter().map(|x| x.parse::<f64>()).collect::<Result<_, _>>().map_err(|_| bad())?;
            if p.iter().any(|x| !x.is_finite() || x.abs() > 1e6) {
                return Err(bad());
            }
            pts.push([p[0], p[1], p[2]]);
        }
        out.push((pts, [l0, l1]));
    }
    if out.len() != count {
        return Err(bad());
    }
    Ok((leafs, out))
}

/// The compile hands its portal file here after BSP (compile.rs), before it cleans up, with the
/// compiled document's uid and the map's name. U-026: kept only while that document is the open
/// one (another map opened while it compiled keeps what it shows).
pub fn from_compile(prt: &Path, doc: Option<&str>, map: &str) {
    if doc.is_none() || super::open_uid().as_deref() != doc {
        return;
    }
    let Ok(meta) = std::fs::metadata(prt) else { return };
    if meta.len() > MAX_PRT {
        return;
    }
    let Ok(text) = std::fs::read_to_string(prt) else { return };
    if let Ok((leafs, polys)) = parse_prt(&text) {
        let file = prt.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        set_portals(Some(Portals { file, from: "compile", map: map.to_string(), doc: doc.map(str::to_string), leafs, polys }));
    }
}

fn area(p: &[[f64; 3]]) -> f64 {
    let mut s = [0.0; 3];
    for i in 1..p.len().saturating_sub(1) {
        let (a, b) = ([p[i][0] - p[0][0], p[i][1] - p[0][1], p[i][2] - p[0][2]], [p[i + 1][0] - p[0][0], p[i + 1][1] - p[0][1], p[i + 1][2] - p[0][2]]);
        s[0] += a[1] * b[2] - a[2] * b[1];
        s[1] += a[2] * b[0] - a[0] * b[2];
        s[2] += a[0] * b[1] - a[1] * b[0];
    }
    (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt() * 0.5
}

fn middle(p: &[[f64; 3]]) -> [f64; 3] {
    let n = p.len().max(1) as f64;
    let s = p.iter().fold([0.0; 3], |a, q| [a[0] + q[0], a[1] + q[1], a[2] + q[2]]);
    [(s[0] / n).round(), (s[1] / n).round(), (s[2] / n).round()]
}

/// The portals for the page (`summary`: counts and the biggest ones, for agents), when they're
/// the open document's (`open`: its uid); U-026: another map's are `loaded: false`. Read in
/// place (U-072: a big portal set isn't copied first).
pub fn portals_json(summary: bool, open: Option<&str>) -> Value {
    let v = view();
    let g = PORTALS.lock().unwrap_or_else(|e| e.into_inner());
    match g.as_ref().filter(|p| p.doc.is_some() && p.doc.as_deref() == open) {
        None => json!({"loaded": false, "shown": v.portals}),
        Some(p) => {
            let mut big: Vec<(f64, usize)> = p.polys.iter().enumerate().map(|(i, (q, _))| (area(q), i)).collect();
            big.sort_by(|a, b| b.0.total_cmp(&a.0));
            let biggest: Vec<Value> = big.iter().take(20).map(|(a, i)| json!({"at": middle(&p.polys[*i].0), "area": a.round(), "leaves": p.polys[*i].1})).collect();
            let mut out = json!({"loaded": true, "shown": v.portals, "file": p.file, "from": p.from, "map": p.map, "leafs": p.leafs, "count": p.polys.len(), "biggest": biggest});
            if !summary {
                // (each portal's corners as one flat list, to a tenth of a unit)
                let r = |x: f64| (x * 10.0).round() / 10.0;
                out["portals"] = Value::Array(p.polys.iter().map(|(q, _)| Value::Array(q.iter().flat_map(|c| c.iter().map(|x| json!(r(*x)))).collect())).collect());
            }
            out
        }
    }
}

/// The open document's uid (None: no map open).
fn open_uid_of(ed: &Ed) -> Option<String> {
    ed.lock().as_ref().and_then(|s| s.doc.editor.uid.clone())
}

#[derive(Deserialize)]
struct PortalQ {
    summary: Option<u8>,
}

async fn api_portals(Extension(ed): Extension<Ed>, q: Option<Query<PortalQ>>) -> Response {
    let summary = q.and_then(|Query(x)| x.summary).unwrap_or(0) != 0;
    blocking(move || Ok(portals_json(summary, open_uid_of(&ed).as_deref()))).await
}

async fn api_portals_load(State(st): State<Shared>, Extension(ed): Extension<Ed>, h: HeaderMap, body: Option<Json<Value>>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    // (test builds only: the browser tests name the file instead of the dialog)
    #[cfg(test)]
    let given = body.and_then(|b| b.get("path").and_then(Value::as_str).map(PathBuf::from));
    #[cfg(not(test))]
    let given: Option<PathBuf> = {
        let _ = body;
        None
    };
    blocking(move || {
        // (they're the open map's: U-026)
        let doc = open_uid_of(&ed).ok_or(NO_DOC)?;
        let path = match given {
            Some(p) => p,
            None => match dialog(&st, Pick::Portals, "")? {
                Some(p) => p,
                None => return Ok(json!({"cancelled": true})),
            },
        };
        if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("prt")) {
            return Err(crate::i18n::Msg::new("tools.editor.extras.pickPrt", "Pick a portal file: the compiler's .prt, next to the map it compiled.").en());
        }
        let text = String::from_utf8_lossy(&crate::caps::read_file(&path, "portal file", MAX_PRT).map_err(|e| e.to_string())?).to_string();
        let (leafs, polys) = parse_prt(&text)?;
        let file = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let map = path.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        set_portals(Some(Portals { file, from: "file", map, doc: Some(doc.clone()), leafs, polys }));
        let mut v = VIEW.lock().unwrap_or_else(|e| e.into_inner());
        if !v.portals {
            v.portals = true;
            v.seq += 1;
        }
        drop(v);
        Ok(portals_json(false, Some(&doc)))
    })
    .await
}

async fn api_portals_clear(h: HeaderMap) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    set_portals(None);
    Json(json!({"loaded": false})).into_response()
}

// ---- animated textures ----------------------------------------------------------------------------

/// A texture name's animation: (frame 0-9 or 10-19 for the toggled a-j set, the base name).
pub fn anim_frame(name: &str) -> Option<(u8, String)> {
    let b = name.as_bytes();
    if b.len() < 3 || b[0] != b'+' {
        return None;
    }
    let c = b[1].to_ascii_lowercase();
    let n = match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'j' => 10 + c - b'a',
        _ => return None,
    };
    Some((n, name[2..].to_ascii_lowercase()))
}

/// The map's animated textures: each base name the map uses, its frames (+0..+9) and toggled
/// frames (+a..+j) found in the map's WADs, and how many faces show it.
pub fn animated(doc: &MapDocument, known: &[String]) -> Value {
    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    for b in doc.brushes.values() {
        for f in &b.faces {
            if let Some((_, base)) = anim_frame(&f.texture) {
                *used.entry(base).or_default() += 1;
            }
        }
    }
    let mut frames: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for t in known {
        if let Some((n, base)) = anim_frame(t) {
            if used.contains_key(&base) {
                frames.entry(base).or_default().push(n);
            }
        }
    }
    let list: Vec<Value> = used
        .iter()
        .map(|(base, faces)| {
            let mut f = frames.get(base).cloned().unwrap_or_default();
            f.sort();
            f.dedup();
            // the engine plays frames from 0 up to the first gap
            let run = |from: u8| (from..from + 10).take_while(|k| f.contains(k)).count();
            json!({"base": base, "faces": faces, "frames": run(0), "toggled": run(10),
                "names": f.iter().map(|k| format!("+{}{base}", if *k < 10 { (b'0' + k) as char } else { (b'a' + k - 10) as char })).collect::<Vec<_>>()})
        })
        .collect();
    json!({"textures": list, "framesPerSecond": 10})
}

async fn api_animated(State(st): State<Shared>, Extension(ed): Extension<Ed>) -> Response {
    let dirs = wad_dirs(&st);
    blocking(move || {
        let mut g = ed.lock();
        let s = g.as_mut().ok_or(NO_DOC)?;
        let known: Vec<String> = s.wads(&dirs).map(|set| set.wads.iter().filter_map(|(_, w)| w.as_ref().ok()).flat_map(|w| w.entries.keys().filter(|n| w.has_texture(n)).cloned().collect::<Vec<_>>()).collect()).unwrap_or_default();
        let mut v = animated(&s.doc, &known);
        let p = view();
        v["animate"] = json!(p.animate);
        v["toggled"] = json!(p.toggled);
        Ok(v)
    })
    .await
}

// ---- .rmf / .jmf export -------------------------------------------------------------------------

#[derive(Deserialize)]
struct ExportReq {
    format: String,
}

async fn api_export_other(State(st): State<Shared>, Extension(ed): Extension<Ed>, h: HeaderMap, Json(req): Json<ExportReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    blocking(move || {
        let kind = match req.format.as_str() {
            "rmf" => Pick::ExportRmf,
            "jmf" => Pick::ExportJmf,
            _ => return Err(crate::i18n::Msg::new("tools.editor.extras.whichFormat", "Say which: rmf (Hammer) or jmf (J.A.C.K.).").en()),
        };
        let name = ed.lock().as_ref().ok_or(NO_DOC)?.name.clone();
        let Some(path) = dialog(&st, kind, &name)? else { return Ok(json!({"cancelled": true})) };
        let out = {
            let g = ed.lock();
            let s = g.as_ref().ok_or(NO_DOC)?;
            if req.format == "rmf" { crate::editor::rmfwrite::write_rmf(&s.doc) } else { crate::editor::rmfwrite::write_jmf(&s.doc) }
        };
        super::write_atomic(&path, &out.bytes)?;
        Ok(json!({"exported": true, "file": path.file_name().map(|n| n.to_string_lossy().to_string()), "bytes": out.bytes.len(), "notes": out.notes}))
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/editor/background", post(api_background))
        .route("/api/tools/editor/background-upload", post(api_background_upload))
        .route("/api/tools/editor/background/:key", get(api_background_picture))
        .route("/api/tools/editor/portals", get(api_portals))
        .route("/api/tools/editor/portals/load", post(api_portals_load))
        .route("/api/tools/editor/portals/clear", post(api_portals_clear))
        .route("/api/tools/editor/view", get(api_view_get).post(api_view_set))
        .route("/api/tools/editor/animated", get(api_animated))
        .route("/api/tools/editor/export-other", post(api_export_other))
}

#[cfg(test)]
mod tests;
