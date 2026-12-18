//! The map document: the one source of truth for the brush editor. The 3D view only draws it;
//! every change goes through `history::Change` so it can be undone.
//!
//! Saved as project JSON (`to_json`/`from_json`, versioned) and exported/imported as a GoldSrc
//! Valve 220 .map (`mapfile`).

use super::math::{Plane, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Bump when the JSON layout changes; `from_json` upgrades older versions.
pub const DOC_VERSION: u32 = 1;

macro_rules! id_type {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub u64);
    };
}
id_type!(BrushId);
id_type!(EntityId);
id_type!(GroupId);

/// Valve 220 texture alignment: texture pixel coordinates are
/// `u = p . u_axis / scale_u + u_offset`, `v = p . v_axis / scale_v + v_offset`.
/// `rotation` is kept for the UI and the file (the axes already include it).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TexAlign {
    pub u_axis: Vec3,
    pub u_offset: f64,
    pub v_axis: Vec3,
    pub v_offset: f64,
    pub rotation: f64,
    pub scale_u: f64,
    pub scale_v: f64,
}

impl TexAlign {
    /// Texture pixel coordinates of a point.
    pub fn uv(&self, p: Vec3) -> (f64, f64) {
        (
            p.dot(self.u_axis) / nonzero(self.scale_u) + self.u_offset,
            p.dot(self.v_axis) / nonzero(self.scale_v) + self.v_offset,
        )
    }
}

pub(crate) fn nonzero(s: f64) -> f64 {
    if s.abs() < 1e-9 {
        1.0
    } else {
        s
    }
}

/// One side of a brush: a plane given by three points (as in a .map file, clockwise seen from
/// outside) plus its texture.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Face {
    pub points: [Vec3; 3],
    pub texture: String,
    pub align: TexAlign,
}

impl Face {
    /// The face's plane; None when its points are in a line (an invalid face).
    pub fn plane(&self) -> Option<Plane> {
        Plane::from_map_points(&self.points)
    }
}

/// A convex brush: the intersection of the back half-spaces of its faces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Brush {
    pub faces: Vec<Face>,
    /// The brush entity that owns it (func_wall, trigger_...); None = part of the world.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity: Option<EntityId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<GroupId>,
    /// Terrain: which piece of its group's terrain it is (see `terrain.rs`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terrain: Option<super::terrain::TerrainPart>,
    /// 2.0 (Triangulate): an invalid solid, as the editor that made it drew it: each face's
    /// corners (one list per face, same order as `faces`, counter-clockwise seen from outside)
    /// when some face isn't flat or the solid isn't convex (vertex editing in J.A.C.K. or
    /// Hammer, or here with "Allow invalid solids"). The views draw these corners; `faces` hold
    /// a plane per face (what Hammer writes into a .map). Triangulate splits it into valid
    /// brushes (`editor::triangulate`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<Vec<Vec<Vec3>>>,
}

/// An entity's key-values, in file order. `classname` is one of them.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Entity {
    pub keys: Vec<(String, String)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<GroupId>,
}

impl Entity {
    pub fn new(classname: &str) -> Entity {
        Entity { keys: vec![("classname".into(), classname.into())], group: None }
    }
    pub fn get(&self, key: &str) -> Option<&str> {
        self.keys.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
    pub fn classname(&self) -> &str {
        self.get("classname").unwrap_or("")
    }
    /// Set a key, keeping its place if it already exists.
    pub fn set(&mut self, key: &str, value: &str) {
        match self.keys.iter_mut().find(|(k, _)| k == key) {
            Some(kv) => kv.1 = value.to_string(),
            None => self.keys.push((key.to_string(), value.to_string())),
        }
    }
    pub fn remove(&mut self, key: &str) -> Option<String> {
        let i = self.keys.iter().position(|(k, _)| k == key)?;
        Some(self.keys.remove(i).1)
    }
    /// `origin` as a vector, when present and well formed.
    pub fn origin(&self) -> Option<Vec3> {
        let v: Vec<f64> = self.get("origin")?.split_whitespace().filter_map(|s| s.parse().ok()).collect();
        (v.len() == 3).then(|| Vec3 { x: v[0], y: v[1], z: v[2] })
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Group {
    pub name: String,
    /// P5: the prefab it was placed from (the prefab's permanent uid), when it was one
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefab: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<GroupId>,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub locked: bool,
    /// Parity A: a TrenchBroom layer (written back as one), not a group
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub layer: bool,
    /// Parity A: TrenchBroom's "omit from export": what's in it isn't exported or compiled
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub omit_export: bool,
    /// Terrain: this group is a terrain (its grid and textures; `terrain.rs`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terrain: Option<super::terrain::TerrainMeta>,
    /// A surf ramp: the settings its brushes were made from (editor/ramp.rs); editing the ramp
    /// makes them again
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ramp: Option<Box<super::ramp::RampSpec>>,
}

/// What we know about a texture: its size (for fitting and alignment) and where it comes from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Material {
    pub name: String,
    pub width: u32,
    pub height: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wad: Option<String>,
}

/// worldspawn, minus `classname` / `mapversion` (always written) and `wad` (kept as a list).
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct WorldSettings {
    /// WAD paths exactly as the `wad` key lists them (e.g. `\half-life\valve\halflife.wad`).
    pub wads: Vec<String>,
    /// Every other worldspawn key (skyname, message, light, sounds...), in order.
    pub keys: Vec<(String, String)>,
}

impl WorldSettings {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.keys.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
    /// The WAD file names without folders, lower-cased (what the game actually looks for).
    pub fn wad_names(&self) -> Vec<String> {
        self.wads
            .iter()
            .map(|w| w.rsplit(['\\', '/']).next().unwrap_or(w).to_ascii_lowercase())
            .filter(|w| !w.is_empty())
            .collect()
    }
    /// The `wad` key value (paths joined with `;`).
    pub fn wad_key(&self) -> String {
        let mut s = self.wads.join(";");
        if !s.is_empty() {
            s.push(';');
        }
        s
    }
    pub fn set_wad_key(&mut self, value: &str) {
        self.wads = value.split(';').map(str::trim).filter(|s| !s.is_empty()).map(String::from).collect();
    }
}

/// A named set of things to show or hide together (the Outline's visibility sets).
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct VisSet {
    pub name: String,
    #[serde(default)]
    pub brushes: Vec<BrushId>,
    #[serde(default)]
    pub entities: Vec<EntityId>,
}

/// A box to compile on its own (Hammer's cordon), in GoldSrc units.
#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct CordonBox {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// How the cordon is sealed and what it keeps.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct CordonSettings {
    #[serde(default)]
    pub boxes: Vec<CordonBox>,
    /// compile only the boxes
    #[serde(default)]
    pub on: bool,
    /// "sky" (default) or "black"
    #[serde(default)]
    pub seal: String,
    /// lights outside the boxes are compiled too
    #[serde(default)]
    pub keep_lights: bool,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct EditorSettings {
    /// a mapper's own FGD file, read on top of ours
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fgd: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vis_sets: Vec<VisSet>,
    #[serde(default, skip_serializing_if = "CordonSettings::is_empty")]
    pub cordon: CordonSettings,
    /// P5: the project's permanent id (a UUID v4): autosave/recovery, backups and the recent
    /// list follow the project by it when it's renamed or moved
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
    /// Parity A: the name the map compiles to, when it isn't the project's own (Save as
    /// `<name>_edit` for a map that came from Community)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_name: Option<String>,
    /// P5: the community map this project was remixed from (Remix this map), credited when the
    /// remix is published
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remix_of: Option<RemixCredit>,
    /// 2.0 (J.A.C.K.'s background image): a picture behind each flat view (a floor plan, a
    /// screenshot to trace), with its place, size and strength. Changes are undoable.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub backgrounds: Vec<Background>,
    /// 2.0: the pictures those use, by `Picture::key` (kept with the project, so it opens with
    /// them anywhere; pictures no background uses any more are left out when it's saved)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pictures: BTreeMap<String, Picture>,
}

/// 2.0: a picture behind a flat view (Top, Front or Side).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Background {
    /// "top", "front" or "side"
    pub view: String,
    /// the picture (`EditorSettings::pictures`)
    pub picture: String,
    /// map units per picture pixel
    pub scale: f64,
    /// where the picture's middle is, in the view's own across and up coordinates (Top: x y;
    /// Front: x z; Side: y z)
    pub offset: [f64; 2],
    /// 0 (not seen) to 1 (solid)
    pub opacity: f64,
    /// shown or not (it keeps its settings while hidden)
    #[serde(default = "shown")]
    pub visible: bool,
}

fn shown() -> bool {
    true
}

/// 2.0: a picture kept in the project (a PNG or JPEG, at most `MAX_PICTURE_SIDE` pixels a side).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Picture {
    /// the file's name when it was loaded (for people)
    pub name: String,
    /// "image/png" or "image/jpeg"
    pub mime: String,
    pub width: u32,
    pub height: u32,
    /// the file, base64 (shared: a document copied for Live Checks, autosave or a compile only
    /// counts one more user of it, U-074)
    #[serde(with = "shared_text")]
    pub data: std::sync::Arc<str>,
}

/// A picture's data as plain text in the file, shared in memory.
mod shared_text {
    use serde::{Deserialize, Deserializer, Serializer};
    use std::sync::Arc;
    pub fn serialize<S: Serializer>(v: &Arc<str>, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(v)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Arc<str>, D::Error> {
        String::deserialize(d).map(Arc::from)
    }
}

/// 2.0: the biggest a background picture is kept (bigger ones are scaled down).
pub const MAX_PICTURE_SIDE: u32 = 4096;
/// The biggest picture file read (a photo of a floor plan, a screenshot).
pub const MAX_PICTURE_FILE: usize = 32 << 20;

impl Picture {
    /// A picture as the project keeps it, from any picture file: decoded (PNG, JPEG, BMP, TGA,
    /// WebP; the size checked from its header first), scaled down to `MAX_PICTURE_SIDE`, and
    /// written again as a plain PNG (when it has see-through parts) or JPEG. Nothing of the
    /// original file is kept, so what's stored is always a real image of its stated type (a
    /// shared project can't carry a page or a script dressed as a picture).
    pub fn from_bytes(bytes: &[u8], name: &str) -> Result<Picture, String> {
        if bytes.len() > MAX_PICTURE_FILE {
            return Err(crate::i18n::Msg::new("tools.editor.extras.pictureTooBig", "That picture is too big (over 32 MB).").en());
        }
        let not = || crate::i18n::Msg::new("tools.editor.extras.notAPicture", "That isn't a picture this editor can read (PNG, JPEG, BMP, TGA or WebP).").en();
        let img = crate::caps::decode_picture(bytes, None, 16384)
            .or_else(|e| if e.contains("too big") { Err(e) } else { crate::caps::decode_picture(bytes, Some(image::ImageFormat::Tga), 16384) })
            .map_err(|e| if e.contains("too big") { e } else { not() })?;
        let img = if img.width() > MAX_PICTURE_SIDE || img.height() > MAX_PICTURE_SIDE { img.resize(MAX_PICTURE_SIDE, MAX_PICTURE_SIDE, image::imageops::FilterType::Triangle) } else { img };
        let (w, h) = (img.width(), img.height());
        if w == 0 || h == 0 {
            return Err(not());
        }
        let rgba = img.to_rgba8();
        let alpha = rgba.pixels().any(|p| p.0[3] < 255);
        let mut out = std::io::Cursor::new(Vec::new());
        let mime = if alpha {
            rgba.write_to(&mut out, image::ImageFormat::Png).map_err(|e| e.to_string())?;
            "image/png"
        } else {
            let rgb = img.to_rgb8();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90).encode_image(&rgb).map_err(|e| e.to_string())?;
            "image/jpeg"
        };
        let name: String = name.rsplit(['/', '\\']).next().unwrap_or("").chars().filter(|c| !c.is_control()).take(80).collect();
        use base64::Engine;
        Ok(Picture { name, mime: mime.into(), width: w, height: h, data: base64::engine::general_purpose::STANDARD.encode(out.into_inner()).into() })
    }

    /// U-074: a picture read back from a project is kept as it was stored when it's what this
    /// editor writes (so a JPEG isn't decoded and written again, a little blurrier, every time the
    /// project opens): a PNG or JPEG by its type and first bytes, no bigger than
    /// `MAX_PICTURE_FILE`, laid out as a plain picture with nothing else in it (`plain_png`,
    /// `plain_jpeg`: no text or comment parts, nothing after its end), and its header's size
    /// (read without decoding the picture) the stored one, at most `MAX_PICTURE_SIDE` a side.
    /// Anything else goes through `from_bytes` again.
    pub fn verify_stored(&self, bytes: &[u8]) -> bool {
        if bytes.len() > MAX_PICTURE_FILE {
            return false;
        }
        let format = match self.mime.as_str() {
            "image/png" if plain_png(bytes) => image::ImageFormat::Png,
            "image/jpeg" if plain_jpeg(bytes) => image::ImageFormat::Jpeg,
            _ => return false,
        };
        match image::ImageReader::with_format(std::io::Cursor::new(bytes), format).into_dimensions() {
            Ok((w, h)) => w > 0 && h > 0 && w <= MAX_PICTURE_SIDE && h <= MAX_PICTURE_SIDE && (w, h) == (self.width, self.height),
            Err(_) => false,
        }
    }

    /// The picture's bytes when they're what it says: a PNG or a JPEG (by its type and its
    /// first bytes). None for anything else.
    pub fn image_bytes(&self) -> Option<(&'static str, Vec<u8>)> {
        use base64::Engine;
        let b = base64::engine::general_purpose::STANDARD.decode(self.data.as_bytes()).ok()?;
        match self.mime.as_str() {
            "image/png" if b.starts_with(b"\x89PNG\r\n\x1a\n") => Some(("image/png", b)),
            "image/jpeg" if b.starts_with(&[0xFF, 0xD8, 0xFF]) => Some(("image/jpeg", b)),
            _ => None,
        }
    }
}

/// U-074: a PNG made only of the parts a picture needs (header, palette, transparency, color
/// space, pixel data, end), ending right after its end part: no text parts, nothing stuck on.
fn plain_png(b: &[u8]) -> bool {
    const OK: [&[u8; 4]; 9] = [b"IHDR", b"PLTE", b"tRNS", b"gAMA", b"cHRM", b"sRGB", b"pHYs", b"IDAT", b"IEND"];
    if !b.starts_with(b"\x89PNG\r\n\x1a\n") {
        return false;
    }
    let mut at = 8usize;
    let mut first = true;
    while at + 12 <= b.len() {
        let len = u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]) as usize;
        let kind = &b[at + 4..at + 8];
        if !OK.iter().any(|k| &k[..] == kind) || (first && kind != b"IHDR") {
            return false;
        }
        first = false;
        let Some(next) = at.checked_add(12).and_then(|x| x.checked_add(len)) else { return false };
        if next > b.len() {
            return false;
        }
        if kind == b"IEND" {
            return next == b.len();
        }
        at = next;
    }
    false
}

/// U-074: a JPEG made only of the parts a picture needs (a JFIF mark without a thumbnail,
/// quantization and Huffman tables, the frame, restart interval, scans), ending at its end mark:
/// no comments or other application parts, nothing stuck on after it.
fn plain_jpeg(b: &[u8]) -> bool {
    if !b.starts_with(&[0xFF, 0xD8]) {
        return false;
    }
    let n = b.len();
    let mut at = 2usize;
    let mut frame = false;
    loop {
        if at + 4 > n || b[at] != 0xFF {
            return false;
        }
        let m = b[at + 1];
        let len = u16::from_be_bytes([b[at + 2], b[at + 3]]) as usize;
        if len < 2 || at + 2 + len > n {
            return false;
        }
        match m {
            // JFIF, 16 bytes: no thumbnail
            0xE0 if len == 16 && &b[at + 4..at + 9] == b"JFIF\0" => {}
            0xDB | 0xC4 | 0xDD => {}
            0xC0..=0xC2 => frame = true,
            0xDA if frame => {
                // the scan's data: an 0xFF in it is followed by 0 or a restart mark; anything else
                // is the next part (another scan's tables) or the end, which must be the last bytes
                let mut i = at + 2 + len;
                loop {
                    if i + 1 >= n {
                        return false;
                    }
                    if b[i] != 0xFF {
                        i += 1;
                        continue;
                    }
                    match b[i + 1] {
                        0x00 | 0xD0..=0xD7 => i += 2,
                        0xD9 => return i + 2 == n,
                        _ => break,
                    }
                }
                at = i;
                continue;
            }
            _ => return false,
        }
        at += 2 + len;
    }
}

/// A picture key as this editor makes them (16 hex digits); a file's other keys are dropped.
pub fn valid_picture_key(k: &str) -> bool {
    !k.is_empty() && k.len() <= 32 && k.bytes().all(|c| c.is_ascii_hexdigit())
}

/// P5: where a remixed map came from: the community creation's GameBanana page, its name and
/// who made it ("A remix of X by Y").
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct RemixCredit {
    /// "Mod" (a GameBanana mod page)
    pub model: String,
    pub gb: i64,
    /// the original's permanent id (its project uid), "" when it had none
    pub uid: String,
    pub name: String,
    pub author: String,
    /// Parity A: the original's last update when it was remixed (the Community list's `updated`),
    /// so the editor can say when the original changed since; 0 for older remixes
    #[serde(skip_serializing_if = "is_zero")]
    pub updated: u64,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// P5: a new random UUID (version 4), as text.
pub fn new_uid() -> String {
    let mut b: [u8; 16] = rand::random();
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// P5: a UUID v4 in lower case (the only form uids are kept in).
pub fn valid_uid(u: &str) -> bool {
    let b = u.as_bytes();
    u.len() == 36
        && u.char_indices().all(|(i, c)| if [8, 13, 18, 23].contains(&i) { c == '-' } else { c.is_ascii_digit() || ('a'..='f').contains(&c) })
        && b[14] == b'4'
        && matches!(b[19], b'8' | b'9' | b'a' | b'b')
}

/// P5: a fixed uid made from a name (the starter prefabs: the same on every computer).
pub fn stable_uid(seed: &str) -> String {
    let mut a: u64 = 0xcbf2_9ce4_8422_2325;
    let mut c: u64 = 0x8422_2325_cbf2_9ce4;
    for x in seed.bytes() {
        a = (a ^ x as u64).wrapping_mul(0x100_0000_01b3);
        c = (c ^ x as u64).wrapping_mul(0x100_0000_01b3).rotate_left(17);
    }
    let mut b = [0u8; 16];
    b[..8].copy_from_slice(&a.to_be_bytes());
    b[8..].copy_from_slice(&c.to_be_bytes());
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

impl CordonSettings {
    pub fn is_empty(&self) -> bool {
        self == &CordonSettings::default()
    }
}

impl EditorSettings {
    pub fn is_empty(&self) -> bool {
        self == &EditorSettings::default()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapDocument {
    pub version: u32,
    pub world: WorldSettings,
    pub brushes: BTreeMap<BrushId, Brush>,
    pub entities: BTreeMap<EntityId, Entity>,
    #[serde(default)]
    pub groups: BTreeMap<GroupId, Group>,
    /// Known textures by lower-case name. Filled from the WADs by the caller; not saved in .map.
    #[serde(default)]
    pub materials: BTreeMap<String, Material>,
    next_id: u64,
    /// The editor's own settings kept with the project (not in the .map): visibility sets,
    /// cordon boxes, a custom FGD. Not part of undo.
    #[serde(default, skip_serializing_if = "EditorSettings::is_empty")]
    pub editor: EditorSettings,
    /// Bumped on every change, so the view can tell when to redraw. Not saved.
    #[serde(skip)]
    pub revision: u64,
    /// P5 (perf): the brushes and entities changed since the editor last looked (history notes
    /// them as it applies edits), so it needn't compare or copy the whole map after each
    /// command. Not saved, never part of equality.
    #[serde(skip)]
    pub touched: Touched,
}

/// What changed since the last `take_touched` (P5, perf).
#[derive(Clone, Debug, Default)]
pub struct Touched {
    pub brushes: BTreeSet<BrushId>,
    pub entities: BTreeSet<EntityId>,
}

impl PartialEq for Touched {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Default for MapDocument {
    fn default() -> Self {
        MapDocument::new()
    }
}

impl MapDocument {
    /// 2.0: background pictures from a file are decoded and written again (`Picture::from_bytes`):
    /// one that isn't a real picture, or has a key this editor doesn't make, is dropped with the
    /// backgrounds that show it. Run when a project is read.
    pub fn sanitize_pictures(&mut self) {
        // (one background per view at most, and only the pictures they use)
        let mut views: Vec<String> = Vec::new();
        self.editor.backgrounds.retain(|b| {
            let ok = ["top", "front", "side"].contains(&b.view.as_str()) && !views.contains(&b.view);
            if ok {
                views.push(b.view.clone());
            }
            ok
        });
        let old = std::mem::take(&mut self.editor.pictures);
        for (k, p) in old {
            if !valid_picture_key(&k) || !self.editor.backgrounds.iter().any(|b| b.picture == k) || p.data.len() > MAX_PICTURE_FILE / 3 * 4 + 4 {
                continue;
            }
            use base64::Engine;
            let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(p.data.as_bytes()) else { continue };
            // (one this editor wrote is kept as it is; anything else is decoded and written again)
            if p.verify_stored(&bytes) {
                let name: String = p.name.rsplit(['/', '\\']).next().unwrap_or("").chars().filter(|c| !c.is_control()).take(80).collect();
                self.editor.pictures.insert(k, Picture { name, ..p });
            } else if let Ok(clean) = Picture::from_bytes(&bytes, &p.name) {
                self.editor.pictures.insert(k, clean);
            }
        }
        let pics = &self.editor.pictures;
        self.editor.backgrounds.retain(|b| pics.contains_key(&b.picture) && ["top", "front", "side"].contains(&b.view.as_str()) && b.scale.is_finite() && b.scale > 0.0 && b.offset.iter().all(|x| x.is_finite()));
        for b in &mut self.editor.backgrounds {
            b.opacity = if b.opacity.is_finite() { b.opacity.clamp(0.0, 1.0) } else { 0.5 };
            b.scale = b.scale.clamp(0.01, 64.0);
        }
    }

    pub fn new() -> MapDocument {
        MapDocument {
            version: DOC_VERSION,
            world: WorldSettings::default(),
            brushes: BTreeMap::new(),
            entities: BTreeMap::new(),
            groups: BTreeMap::new(),
            materials: BTreeMap::new(),
            next_id: 1,
            editor: EditorSettings::default(),
            revision: 0,
            touched: Touched::default(),
        }
    }

    /// P5 (perf): a brush changed (and the entities it left or joined: their brush lists did too).
    pub fn touch_brush(&mut self, id: BrushId, owners: [Option<EntityId>; 2]) {
        self.touched.brushes.insert(id);
        self.touched.entities.extend(owners.into_iter().flatten());
    }
    pub fn touch_entity(&mut self, id: EntityId) {
        self.touched.entities.insert(id);
    }
    pub fn take_touched(&mut self) -> Touched {
        std::mem::take(&mut self.touched)
    }

    fn take_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    pub fn new_brush_id(&mut self) -> BrushId {
        BrushId(self.take_id())
    }
    pub fn new_entity_id(&mut self) -> EntityId {
        EntityId(self.take_id())
    }
    pub fn new_group_id(&mut self) -> GroupId {
        GroupId(self.take_id())
    }

    /// Add a brush directly (no undo). Editing code should go through `history`.
    pub fn insert_brush(&mut self, b: Brush) -> BrushId {
        let id = self.new_brush_id();
        self.brushes.insert(id, b);
        id
    }
    pub fn insert_entity(&mut self, e: Entity) -> EntityId {
        let id = self.new_entity_id();
        self.entities.insert(id, e);
        id
    }
    pub fn insert_group(&mut self, g: Group) -> GroupId {
        let id = self.new_group_id();
        self.groups.insert(id, g);
        id
    }

    /// Brushes that belong to an entity (None = world brushes), in id order.
    pub fn brushes_of(&self, entity: Option<EntityId>) -> impl Iterator<Item = (BrushId, &Brush)> {
        self.brushes.iter().filter(move |(_, b)| b.entity == entity).map(|(id, b)| (*id, b))
    }

    pub fn material(&self, name: &str) -> Option<&Material> {
        self.materials.get(&name.to_ascii_lowercase())
    }
    pub fn add_material(&mut self, m: Material) {
        self.materials.insert(m.name.to_ascii_lowercase(), m);
    }
    /// Texture size for alignment helpers; 64x64 when unknown (the size of most GoldSrc tiles).
    pub fn texture_size(&self, name: &str) -> (f64, f64) {
        self.material(name).map(|m| (m.width.max(1) as f64, m.height.max(1) as f64)).unwrap_or((64.0, 64.0))
    }

    /// The project as saved: its format `version` and `saved_by` (the app version, which a newer
    /// format's refusal names; docs/notes/Compat.md).
    pub fn to_json(&self) -> String {
        let mut v = serde_json::to_value(self).unwrap_or_default();
        if let Some(o) = v.as_object_mut() {
            o.insert("saved_by".into(), serde_json::Value::String(crate::compat::APP_VERSION.into()));
        }
        // 2.0: only the background pictures a view still uses go into the file (an undone one
        // stays in memory for redo)
        if let Some(p) = v.get_mut("editor").and_then(|e| e.get_mut("pictures")).and_then(|p| p.as_object_mut()) {
            p.retain(|k, _| self.editor.backgrounds.iter().any(|b| &b.picture == k));
            if p.is_empty() {
                if let Some(e) = v.get_mut("editor").and_then(|e| e.as_object_mut()) {
                    e.remove("pictures");
                }
            }
        }
        serde_json::to_string_pretty(&v).unwrap_or_default()
    }

    pub fn from_json(s: &str) -> Result<MapDocument, String> {
        Self::from_json_with(s, true)
    }

    /// 2.0: a project from somewhere else (a community package to remix, projects read only for
    /// their entities): its background pictures aren't even decoded, just left out.
    pub fn from_json_no_pictures(s: &str) -> Result<MapDocument, String> {
        Self::from_json_with(s, false)
    }

    fn from_json_with(s: &str, pictures: bool) -> Result<MapDocument, String> {
        let mut raw: serde_json::Value = serde_json::from_str(s).map_err(|e| crate::i18n::Msg::new("editor.doc.thisProjectFileIsntValid", "This project file isn't valid JSON: {{reason}}").arg("reason", &e).en())?;
        let version = raw.get("version").and_then(|v| v.as_u64()).unwrap_or(0);
        if version == 0 {
            return Err(crate::i18n::Msg::new("editor.doc.thisDoesntLookLikeA", "This doesn't look like a Loner-Strike map project.").en().into());
        }
        if version > DOC_VERSION as u64 {
            return Err(crate::compat::newer("map project", raw.get("saved_by").and_then(|v| v.as_str())));
        }
        // 2.0: the background pictures, before anything is built from them: the backgrounds
        // checked (at most one per view), only the pictures those use kept (none when not wanted),
        // and each one's size checked before it's decoded (`sanitize_pictures` does that)
        if let Some(ed) = raw.get_mut("editor").and_then(|e| e.as_object_mut()) {
            if !pictures {
                ed.remove("pictures");
                ed.remove("backgrounds");
            } else {
                let mut views: Vec<String> = Vec::new();
                let mut used: Vec<String> = Vec::new();
                if let Some(list) = ed.get_mut("backgrounds").and_then(|b| b.as_array_mut()) {
                    list.retain(|b| {
                        let view = b.get("view").and_then(|v| v.as_str()).unwrap_or("");
                        let pic = b.get("picture").and_then(|v| v.as_str()).unwrap_or("");
                        let ok = ["top", "front", "side"].contains(&view) && !views.iter().any(|v| v == view) && valid_picture_key(pic);
                        if ok {
                            views.push(view.to_string());
                            used.push(pic.to_string());
                        }
                        ok
                    });
                }
                if let Some(p) = ed.get_mut("pictures").and_then(|p| p.as_object_mut()) {
                    p.retain(|k, v| used.contains(k) && v.get("data").and_then(|d| d.as_str()).is_some_and(|d| d.len() <= MAX_PICTURE_FILE / 3 * 4 + 4));
                }
            }
        }
        // Older versions would be upgraded here, one step at a time.
        let mut doc: MapDocument =
            serde_json::from_value(raw).map_err(|e| crate::i18n::Msg::new("editor.doc.thisProjectFileIsDamaged", "This project file is damaged: {{reason}}").arg("reason", &e).en())?;
        doc.version = DOC_VERSION;
        // Never hand out an id that's already taken, even if the file was edited by hand.
        let max_id = doc
            .brushes
            .keys()
            .map(|i| i.0)
            .chain(doc.entities.keys().map(|i| i.0))
            .chain(doc.groups.keys().map(|i| i.0))
            .max()
            .unwrap_or(0);
        doc.next_id = doc.next_id.max(max_id + 1);
        doc.sanitize_pictures();
        // 2.0: an invalid solid's corners must match its faces and stay within the limits
        // (else it's read by its planes, as a .map would be)
        for b in doc.brushes.values_mut() {
            if b.shape.as_ref().is_some_and(|s| s.len() != b.faces.len() || super::geom::shape_too_big(s) || s.iter().flatten().any(|p| !p.is_finite())) {
                b.shape = None;
            }
        }
        Ok(doc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_round_trip_and_versions() {
        let mut d = MapDocument::new();
        d.world.set_wad_key("\\half-life\\valve\\halflife.wad; c:/x/cstrike.wad;");
        d.world.keys.push(("skyname".into(), "desert".into()));
        let g = d.insert_group(Group { name: "Stairs".into(), ..Default::default() });
        let mut e = Entity::new("info_player_start");
        e.set("origin", "0 0 36");
        e.group = Some(g);
        d.insert_entity(e);
        let s = d.to_json();
        let back = MapDocument::from_json(&s).unwrap();
        assert_eq!(back, d);
        assert_eq!(back.world.wad_names(), vec!["halflife.wad", "cstrike.wad"]);
        assert_eq!(back.world.wad_key(), "\\half-life\\valve\\halflife.wad;c:/x/cstrike.wad;");
        assert!(MapDocument::from_json("{}").is_err());
        assert!(MapDocument::from_json(&s.replace("\"version\": 1", "\"version\": 99")).unwrap_err().contains("newer"));
        assert!(MapDocument::from_json("not json").is_err());
    }

    #[test]
    fn ids_never_repeat_after_load() {
        let mut d = MapDocument::new();
        d.insert_entity(Entity::new("light"));
        let s = d.to_json().replace("\"next_id\": 2", "\"next_id\": 1");
        let mut back = MapDocument::from_json(&s).unwrap();
        assert_eq!(back.new_entity_id(), EntityId(2));
    }

    #[test]
    fn entity_keys() {
        let mut e = Entity::new("light");
        e.set("origin", "1 2 3");
        e.set("classname", "light_spot");
        assert_eq!(e.keys[0], ("classname".into(), "light_spot".into()));
        assert_eq!(e.origin(), Some(Vec3 { x: 1.0, y: 2.0, z: 3.0 }));
        assert_eq!(e.remove("origin").as_deref(), Some("1 2 3"));
        assert_eq!(e.origin(), None);
    }
}
