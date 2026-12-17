//! Terrain: rolling ground built from plain GoldSrc brushes, the way Nem's Terrain Generator
//! does it, but kept editable in the map.
//!
//! A terrain is a height grid of `cols` x `rows` square cells. Each cell is two triangular
//! prisms (a sloped triangle on top, three upright sides, a flat bottom), split along
//! alternating diagonals. A prism with a triangle on top is always a valid convex brush, and
//! neighbors read their corner heights from the same grid points, so the ground never cracks
//! and no face is ever bent.
//!
//! What it is in the document:
//! - a `Group` with `terrain: Some(TerrainMeta)` (grid size, cell size, textures by slope); one
//!   click picks it, it moves and deletes as one, and it goes to a .map as a TrenchBroom
//!   `func_group` with an `_ls_terrain` key (only in exports: compiles never see groups);
//! - its brushes, each tagged with its cell (`Brush::terrain`), world brushes or (with `detail`)
//!   one `func_detail` plus a world floor under it (`tri == SEAL`) so the map stays sealed.
//!
//! The grid's place and heights are read back from the brushes themselves (`read`), so a moved
//! terrain is still a terrain, an import of our own .map is one again, and undo/redo need
//! nothing beyond the brushes and the group.

use super::doc::{Brush, BrushId, Entity, EntityId, Face, Group, GroupId, MapDocument, TexAlign};
use super::geom::brush_vertices;
use super::history::Tx;
use super::math::{v3, Plane, Vec3};
use super::texture::world_aligned;
use crate::i18n::Msg;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// The thinnest a prism may get (from its flat bottom to its lowest top corner).
pub const MIN_THICKNESS: f64 = 8.0;
/// Players and bots can't walk up a floor whose normal's z is under this (about 45.6°).
pub const WALK_NZ: f64 = 0.7;
/// The world floor under a detail terrain.
pub const SEAL_THICKNESS: f64 = 16.0;
/// `TerrainPart::tri` of that floor.
pub const SEAL: u8 = 2;
/// The engine's world reaches +-4096.
pub const WORLD: f64 = 4096.0;
/// SDHLT's brush limit (MAX_MAP_BRUSHES).
pub const MAX_BRUSHES: usize = 32768;
/// Cell sizes allowed (whole units).
pub const MIN_CELL: f64 = 16.0;
pub const MAX_CELL: f64 = 1024.0;
/// Most cells on a side.
pub const MAX_SIDE: usize = 256;
/// Faces steeper than this (normal z under 0.5, 60°) take their texture from the side when
/// "cliffs" is on.
const CLIFF_NZ: f64 = 0.5;
/// Raise/Lower: units per dab at full strength, at the middle of the brush.
pub const RAISE_STEP: f64 = 8.0;
/// Noise: the most it moves a point at full strength.
pub const NOISE_AMPLITUDE: f64 = 48.0;

/// Which piece of which terrain a brush is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TerrainPart {
    pub col: u16,
    pub row: u16,
    /// 0 or 1: the cell's two triangles; `SEAL`: the world floor under a detail terrain
    pub tri: u8,
    /// its top was painted by hand: slope painting leaves it alone
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub painted: bool,
}

/// One slope band: faces up to `up_to` degrees steep get `texture`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SlopeRule {
    pub texture: String,
    pub up_to: f64,
}

/// The terrain's settings, kept on its group.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TerrainMeta {
    pub cell: f64,
    pub cols: u16,
    pub rows: u16,
    /// func_detail (with a world floor under it): faster VIS, but hills don't hide what's
    /// behind them from the engine's visibility
    #[serde(default)]
    pub detail: bool,
    /// textures by steepness, flattest first; the last one covers everything steeper
    pub rules: Vec<SlopeRule>,
    /// the sides, the edges and the floor under it
    pub side: String,
    /// textures follow the slope while sculpting (hand-painted faces stay)
    #[serde(default = "yes")]
    pub auto_paint: bool,
    /// steep faces map their texture from the side (less stretched, seams where the slope turns)
    #[serde(default)]
    pub cliffs: bool,
    /// texture scale on every face
    #[serde(default = "one")]
    pub scale: f64,
}

fn yes() -> bool {
    true
}
fn one() -> f64 {
    1.0
}

/// The textures a new terrain starts with: natural grass, then dirt where it's walkable but
/// steep, then rock where it's too steep to walk. All from Counter-Strike's own stock WADs, which
/// every CS and CZ player has (Condition Zero reads cstrike's): de_aztec.wad's grass and dirt and
/// de_airstrip.wad's rock (the "-0" ones tile at random in the game, so big slopes don't repeat).
/// Picked by eye over halflife.wad's and cstrike.wad's own: those have no natural grey rock (OUT_RK3
/// is red canyon rock) and their grass reads as lawn (CSTRIKE_FT3GRAS) or mud.
pub fn default_rules() -> Vec<SlopeRule> {
    vec![
        SlopeRule { texture: "AzGrass".into(), up_to: 25.0 },
        SlopeRule { texture: "-0AzDirt".into(), up_to: walk_limit_deg() },
        SlopeRule { texture: "-0ikrocka".into(), up_to: 90.0 },
    ]
}
pub const DEFAULT_SIDE: &str = "-0ikrocka";

/// The stock WAD each default texture comes from: a terrain that uses one gets its WAD in the
/// map's list (the editor shows it and the compiler finds it).
pub const DEFAULT_WADS: &[(&str, &str)] = &[("AzGrass", "de_aztec.wad"), ("-0AzDirt", "de_aztec.wad"), ("-0ikrocka", "de_airstrip.wad")];

/// Adds the stock WADs the terrain's textures need to the map's list (in `tx`, the same undo step).
pub fn add_wads(tx: &mut Tx, meta: &TerrainMeta) {
    let have = tx.doc().world.wad_names();
    let mut need: Vec<&str> = Vec::new();
    for t in meta.rules.iter().map(|r| r.texture.as_str()).chain(std::iter::once(meta.side.as_str())) {
        if let Some((_, w)) = DEFAULT_WADS.iter().find(|(x, _)| x.eq_ignore_ascii_case(t)) {
            if !have.iter().any(|h| h == w) && !need.contains(w) {
                need.push(w);
            }
        }
    }
    if !need.is_empty() {
        let mut world = tx.doc().world.clone();
        world.wads.extend(need.iter().map(|w| w.to_string()));
        tx.set_world(world);
    }
}

/// The steepest walkable slope in degrees (acos 0.7).
pub fn walk_limit_deg() -> f64 {
    (WALK_NZ.acos().to_degrees() * 10.0).floor() / 10.0
}

/// A terrain as read from the map: its grid, where it is and every piece.
#[derive(Clone, Debug, PartialEq)]
pub struct Terrain {
    pub group: GroupId,
    pub name: String,
    pub meta: TerrainMeta,
    /// the grid's south-west corner (x, y)
    pub origin: (f64, f64),
    /// the prisms' flat bottom
    pub bottom: f64,
    /// (cols+1) x (rows+1) corner heights, row by row from the south (index r*(cols+1)+c)
    pub heights: Vec<f64>,
    /// a brush per triangle (index (r*cols+c)*2+tri); None: a hole
    pub tris: Vec<Option<BrushId>>,
    /// each triangle's top texture as it is now
    pub top: Vec<Option<String>>,
    /// triangles painted by hand
    pub painted: Vec<bool>,
    pub seal: Option<BrushId>,
    /// the func_detail that owns the prisms (detail terrains)
    pub entity: Option<EntityId>,
    /// tagged brushes that don't fit the grid any more (moved, turned or reshaped on their own):
    /// left as they are, their cells count as holes
    pub changed: Vec<BrushId>,
    /// pieces whose corners disagree with their neighbors' (a vertex edit): put back in line
    /// with the grid by the next terrain edit
    pub out_of_step: Vec<usize>,
}

fn err(m: Msg) -> String {
    m.en()
}

impl TerrainMeta {
    pub fn vcols(&self) -> usize {
        self.cols as usize + 1
    }
    pub fn tri_count(&self) -> usize {
        self.cols as usize * self.rows as usize * 2
    }
    /// The texture for a face this steep (degrees).
    pub fn rule_texture(&self, deg: f64) -> &str {
        self.rules.iter().find(|r| deg <= r.up_to + 1e-9).or(self.rules.last()).map(|r| r.texture.as_str()).unwrap_or(DEFAULT_SIDE)
    }
    pub fn check(&self) -> Result<(), String> {
        if !(MIN_CELL..=MAX_CELL).contains(&self.cell) || self.cell.fract() != 0.0 {
            return Err(Msg::new("editor.terrain.cellSize", "The cell size is a whole number from 16 to 1024 units.").en());
        }
        if self.cols == 0 || self.rows == 0 || self.cols as usize > MAX_SIDE || self.rows as usize > MAX_SIDE {
            return Err(Msg::new("editor.terrain.gridSize", "A terrain is 1 to 256 cells on each side.").en());
        }
        if self.rules.is_empty() || self.rules.len() > 8 {
            return Err(Msg::new("editor.terrain.rulesCount", "Give the slope painting 1 to 8 textures.").en());
        }
        for r in &self.rules {
            texture_ok(&r.texture)?;
            if !(0.0..=90.0).contains(&r.up_to) {
                return Err(Msg::new("editor.terrain.ruleAngle", "Slope angles are from 0 to 90 degrees.").en());
            }
        }
        texture_ok(&self.side)?;
        if !(0.05..=16.0).contains(&self.scale) {
            return Err(Msg::new("editor.terrain.scale", "The texture scale is from 0.05 to 16.").en());
        }
        Ok(())
    }
}

/// A texture name a .map and a WAD can hold.
pub fn texture_ok(t: &str) -> Result<(), String> {
    if t.is_empty() || t.len() > 15 || t.chars().any(|c| c.is_whitespace() || matches!(c, '"' | '(' | ')' | '[' | ']' | ';' | ',' | ':' | '=' | '|')) {
        return Err(Msg::new("editor.terrain.badTexture", "\"{{texture}}\" isn't a texture name a map can use.").arg("texture", t).en());
    }
    Ok(())
}

// ---- the grid's shape ------------------------------------------------------------------

/// The three grid corners (c, r) of triangle `tri` of cell (c, r), counter-clockwise seen from
/// above. Cells split along alternating diagonals (a checkerboard), so ridges don't all lean
/// one way.
pub fn tri_corners(c: usize, r: usize, tri: u8) -> [(usize, usize); 3] {
    let (a, b, cc, d) = ((c, r), (c + 1, r), (c + 1, r + 1), (c, r + 1));
    if (c + r) % 2 == 0 {
        if tri == 0 {
            [a, b, cc]
        } else {
            [a, cc, d]
        }
    } else if tri == 0 {
        [a, b, d]
    } else {
        [b, cc, d]
    }
}

pub fn tri_index(cols: usize, c: usize, r: usize, tri: u8) -> usize {
    (r * cols + c) * 2 + tri as usize
}

/// A triangle's upward unit normal from its three top corners (counter-clockwise from above).
pub fn tri_normal(p: [Vec3; 3]) -> Vec3 {
    (p[1] - p[0]).cross(p[2] - p[0]).normalized()
}

/// Degrees from flat.
pub fn slope_deg(n: Vec3) -> f64 {
    n.z.clamp(-1.0, 1.0).acos().to_degrees()
}

impl Terrain {
    pub fn cols(&self) -> usize {
        self.meta.cols as usize
    }
    pub fn rows(&self) -> usize {
        self.meta.rows as usize
    }
    pub fn vcols(&self) -> usize {
        self.meta.vcols()
    }
    pub fn vrows(&self) -> usize {
        self.meta.rows as usize + 1
    }
    pub fn vidx(&self, c: usize, r: usize) -> usize {
        r * self.vcols() + c
    }
    pub fn size(&self) -> (f64, f64) {
        (self.meta.cols as f64 * self.meta.cell, self.meta.rows as f64 * self.meta.cell)
    }
    /// Where grid corner (c, r) is, at height `h`.
    pub fn corner(&self, c: usize, r: usize, h: f64) -> Vec3 {
        v3(self.origin.0 + c as f64 * self.meta.cell, self.origin.1 + r as f64 * self.meta.cell, h)
    }
    pub fn tri_points(&self, heights: &[f64], c: usize, r: usize, tri: u8) -> [Vec3; 3] {
        tri_corners(c, r, tri).map(|(x, y)| self.corner(x, y, heights[self.vidx(x, y)]))
    }
    /// (c, r, tri) of triangle index `i`.
    pub fn tri_at(&self, i: usize) -> (usize, usize, u8) {
        let cell = i / 2;
        (cell % self.cols(), cell / self.cols(), (i % 2) as u8)
    }
    /// The ground height under (x, y) as the triangles have it (None off the grid).
    pub fn height_at(&self, heights: &[f64], x: f64, y: f64) -> Option<f64> {
        let (w, h) = self.size();
        let (fx, fy) = ((x - self.origin.0) / self.meta.cell, (y - self.origin.1) / self.meta.cell);
        if !(0.0..=w / self.meta.cell).contains(&fx) || !(0.0..=h / self.meta.cell).contains(&fy) {
            return None;
        }
        let c = (fx.floor() as usize).min(self.cols() - 1);
        let r = (fy.floor() as usize).min(self.rows() - 1);
        let p = Vec3 { x, y, z: 0.0 };
        for tri in [0u8, 1] {
            let t = self.tri_points(heights, c, r, tri);
            if in_tri_xy(p, t) {
                let n = (t[1] - t[0]).cross(t[2] - t[0]);
                if n.z.abs() < 1e-12 {
                    return Some(t[0].z);
                }
                return Some(t[0].z - (n.x * (x - t[0].x) + n.y * (y - t[0].y)) / n.z);
            }
        }
        Some(heights[self.vidx(c, r)])
    }

    /// The top texture triangle `i` gets with heights `h`.
    pub fn texture_for(&self, h: &[f64], i: usize) -> String {
        let (c, r, tri) = self.tri_at(i);
        if self.painted[i] || !self.meta.auto_paint {
            if let Some(t) = &self.top[i] {
                return t.clone();
            }
        }
        let n = tri_normal(self.tri_points(h, c, r, tri));
        self.meta.rule_texture(slope_deg(n)).to_string()
    }

    /// The brush for triangle `i` with heights `h` and top texture `top`.
    pub fn prism(&self, h: &[f64], i: usize, top: &str) -> Brush {
        let (c, r, tri) = self.tri_at(i);
        let t = self.tri_points(h, c, r, tri);
        let b = t.map(|p| v3(p.x, p.y, self.bottom));
        let m = &self.meta;
        let n = tri_normal(t);
        let top_align = if m.cliffs && n.z < CLIFF_NZ {
            let side = if n.x.abs() >= n.y.abs() { v3(n.x.signum(), 0.0, 0.0) } else { v3(0.0, n.y.signum(), 0.0) };
            scaled(world_aligned(side), m.scale)
        } else {
            scaled(world_aligned(Vec3::Z), m.scale)
        };
        let mut faces = vec![
            // .map points run clockwise seen from outside
            Face { points: [t[0], t[2], t[1]], texture: top.to_string(), align: top_align },
            Face { points: [b[0], b[1], b[2]], texture: "NULL".into(), align: scaled(world_aligned(-Vec3::Z), m.scale) },
        ];
        for k in 0..3 {
            let (i0, i1) = (k, (k + 1) % 3);
            let d = t[i1] - t[i0];
            let out = v3(d.y, -d.x, 0.0).normalized();
            faces.push(Face { points: [b[i0], t[i0], b[i1]], texture: m.side.clone(), align: scaled(world_aligned(out), m.scale) });
        }
        Brush { faces, entity: self.entity, group: Some(self.group), terrain: Some(TerrainPart { col: c as u16, row: r as u16, tri, painted: self.painted[i] }), shape: None }
    }

    /// The world floor under a detail terrain.
    pub fn seal_brush(&self) -> Brush {
        let (w, h) = self.size();
        let min = v3(self.origin.0, self.origin.1, self.bottom - SEAL_THICKNESS);
        let max = v3(self.origin.0 + w, self.origin.1 + h, self.bottom);
        let mut b = super::ops::make_box(min, max, &self.meta.side);
        for f in &mut b.faces {
            f.align = scaled(f.align.clone(), self.meta.scale);
        }
        b.group = Some(self.group);
        b.terrain = Some(TerrainPart { col: 0, row: 0, tri: SEAL, painted: false });
        b
    }

    /// Triangles too steep to walk on with heights `h` (indices, present ones only).
    pub fn steep(&self, h: &[f64]) -> Vec<usize> {
        (0..self.tris.len())
            .filter(|i| self.tris[*i].is_some())
            .filter(|i| {
                let (c, r, tri) = self.tri_at(*i);
                tri_normal(self.tri_points(h, c, r, tri)).z < WALK_NZ
            })
            .collect()
    }
}

fn scaled(mut a: TexAlign, s: f64) -> TexAlign {
    a.scale_u = s;
    a.scale_v = s;
    a
}

fn in_tri_xy(p: Vec3, t: [Vec3; 3]) -> bool {
    let s = |a: Vec3, b: Vec3| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
    let (d0, d1, d2) = (s(t[0], t[1]), s(t[1], t[2]), s(t[2], t[0]));
    d0 >= -1e-9 && d1 >= -1e-9 && d2 >= -1e-9
}

// ---- reading a terrain back from the map --------------------------------------------------

/// Every terrain in the document (groups with terrain settings that still have pieces).
pub fn list(doc: &MapDocument) -> Vec<GroupId> {
    let have: std::collections::HashSet<GroupId> = doc.brushes.values().filter(|b| b.terrain.is_some_and(|t| t.tri < SEAL)).filter_map(|b| b.group).collect();
    doc.groups.iter().filter(|(id, g)| g.terrain.is_some() && have.contains(id)).map(|(id, _)| *id).collect()
}

/// The terrain a brush belongs to.
pub fn of_brush(doc: &MapDocument, b: BrushId) -> Option<GroupId> {
    let br = doc.brushes.get(&b)?;
    br.terrain?;
    let g = br.group?;
    doc.groups.get(&g)?.terrain.as_ref()?;
    Some(g)
}

fn key(x: f64) -> i64 {
    (x * 1000.0).round() as i64
}

/// A prism's 3 bottom and 3 top corners, when it is one (six corners, three of them on one
/// flat bottom with the other three straight above them).
fn prism_corners(b: &Brush) -> Option<([Vec3; 3], [Vec3; 3])> {
    if b.faces.len() != 5 {
        return None;
    }
    let vs = brush_vertices(b);
    if vs.len() != 6 {
        return None;
    }
    let zmin = vs.iter().map(|v| v.z).fold(f64::INFINITY, f64::min);
    let bottom: Vec<Vec3> = vs.iter().copied().filter(|v| (v.z - zmin).abs() < 1e-3).collect();
    if bottom.len() != 3 {
        return None;
    }
    let mut top = Vec::new();
    for p in &bottom {
        let above: Vec<Vec3> = vs.iter().copied().filter(|v| (v.x - p.x).abs() < 1e-3 && (v.y - p.y).abs() < 1e-3 && v.z > zmin + 1e-3).collect();
        if above.len() != 1 {
            return None;
        }
        top.push(above[0]);
    }
    Some(([bottom[0], bottom[1], bottom[2]], [top[0], top[1], top[2]]))
}

/// The top face's texture (the face whose normal points most up).
fn top_texture(b: &Brush) -> Option<String> {
    b.faces.iter().filter_map(|f| f.plane().map(|p| (p.normal.z, &f.texture))).max_by(|a, c| a.0.total_cmp(&c.0)).map(|(_, t)| t.clone())
}

/// Reads terrain `g` back from its brushes. Err when `g` isn't a terrain or has no pieces left.
pub fn read(doc: &MapDocument, g: GroupId) -> Result<Terrain, String> {
    let group = doc.groups.get(&g).ok_or_else(|| err(Msg::new("editor.terrain.gone", "That terrain isn't in the map any more.")))?;
    let meta = group.terrain.clone().ok_or_else(|| err(Msg::new("editor.terrain.notTerrain", "That group isn't a terrain.")))?;
    meta.check()?;
    let (cols, rows) = (meta.cols as usize, meta.rows as usize);
    let cell = meta.cell;
    struct Piece {
        id: BrushId,
        part: TerrainPart,
        bottom: [Vec3; 3],
        top: [Vec3; 3],
    }
    let mut pieces = Vec::new();
    let mut changed = Vec::new();
    let mut seal = None;
    let mut entity = None;
    for (id, b) in doc.brushes.iter().filter(|(_, b)| b.group == Some(g)) {
        let Some(part) = b.terrain else { continue };
        if part.tri == SEAL {
            seal = Some(*id);
            continue;
        }
        if part.col as usize >= cols || part.row as usize >= rows || part.tri > 1 {
            changed.push(*id);
            continue;
        }
        match prism_corners(b) {
            Some((bottom, top)) => {
                if entity.is_none() {
                    entity = b.entity;
                }
                pieces.push(Piece { id: *id, part, bottom, top })
            }
            None => changed.push(*id),
        }
    }
    // the grid's corner and bottom: what most pieces say (one piece moved on its own is the odd one)
    let mut votes: HashMap<(i64, i64, i64), usize> = HashMap::new();
    let cand = |p: &Piece| {
        let minx = p.bottom.iter().map(|v| v.x).fold(f64::INFINITY, f64::min);
        let miny = p.bottom.iter().map(|v| v.y).fold(f64::INFINITY, f64::min);
        (key(minx - p.part.col as f64 * cell), key(miny - p.part.row as f64 * cell), key(p.bottom[0].z))
    };
    for p in &pieces {
        *votes.entry(cand(p)).or_default() += 1;
    }
    let Some((&best, _)) = votes.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))) else {
        return Err(err(Msg::new("editor.terrain.noPieces", "That terrain has no pieces left.")));
    };
    let origin = (best.0 as f64 / 1000.0, best.1 as f64 / 1000.0);
    let bottom = best.2 as f64 / 1000.0;
    let vcols = cols + 1;
    let n_v = vcols * (rows + 1);
    let mut hv: Vec<HashMap<i64, (f64, usize)>> = vec![HashMap::new(); n_v];
    let mut tris: Vec<Option<BrushId>> = vec![None; cols * rows * 2];
    let mut top: Vec<Option<String>> = vec![None; cols * rows * 2];
    let mut painted = vec![false; cols * rows * 2];
    let mut corners_of: Vec<(usize, [(usize, f64); 3])> = Vec::new();
    for p in &pieces {
        if cand(p) != best {
            changed.push(p.id);
            continue;
        }
        let (c, r) = (p.part.col as usize, p.part.row as usize);
        let want = tri_corners(c, r, p.part.tri);
        let mut cs = [(0usize, 0.0f64); 3];
        let mut ok = true;
        for (k, (x, y)) in want.iter().enumerate() {
            let (wx, wy) = (origin.0 + *x as f64 * cell, origin.1 + *y as f64 * cell);
            match p.top.iter().find(|v| (v.x - wx).abs() < 1e-3 && (v.y - wy).abs() < 1e-3) {
                Some(v) if v.z >= bottom + 0.5 => cs[k] = (y * vcols + x, v.z),
                _ => ok = false,
            }
        }
        let i = tri_index(cols, c, r, p.part.tri);
        if !ok || tris[i].is_some() {
            changed.push(p.id);
            continue;
        }
        tris[i] = Some(p.id);
        top[i] = top_texture(&doc.brushes[&p.id]);
        painted[i] = p.part.painted;
        for (v, z) in cs {
            let e = hv[v].entry(key(z)).or_insert((z, 0));
            e.1 += 1;
        }
        corners_of.push((i, cs));
    }
    if tris.iter().all(Option::is_none) {
        return Err(err(Msg::new("editor.terrain.noPieces", "That terrain has no pieces left.")));
    }
    // each corner: the height most of its pieces agree on
    let mut heights = vec![f64::NAN; n_v];
    for (v, m) in hv.iter().enumerate() {
        if let Some((_, (z, _))) = m.iter().max_by(|a, b| a.1 .1.cmp(&b.1 .1).then(b.0.cmp(a.0))) {
            heights[v] = *z;
        }
    }
    let out_of_step: Vec<usize> = corners_of.iter().filter(|(_, cs)| cs.iter().any(|(v, z)| key(*z) != key(heights[*v]))).map(|(i, _)| *i).collect();
    fill_unknown(&mut heights, vcols, rows + 1, bottom + 64.0);
    changed.sort();
    Ok(Terrain { group: g, name: group.name.clone(), meta, origin, bottom, heights, tris, top, painted, seal, entity, changed, out_of_step })
}

/// Corners no piece touches (all round them are holes) take their neighbors' average.
fn fill_unknown(h: &mut [f64], w: usize, rows: usize, fallback: f64) {
    if h.iter().all(|x| x.is_nan()) {
        h.iter_mut().for_each(|x| *x = fallback);
        return;
    }
    for _ in 0..(w + rows) {
        let mut any = false;
        let snap = h.to_vec();
        for r in 0..rows {
            for c in 0..w {
                let i = r * w + c;
                if !snap[i].is_nan() {
                    continue;
                }
                let mut s = 0.0;
                let mut n = 0;
                for (dc, dr) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                    let (x, y) = (c as i64 + dc, r as i64 + dr);
                    if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < rows && !snap[y as usize * w + x as usize].is_nan() {
                        s += snap[y as usize * w + x as usize];
                        n += 1;
                    }
                }
                if n > 0 {
                    h[i] = (s / n as f64).round();
                    any = true;
                }
            }
        }
        if !any {
            break;
        }
    }
    h.iter_mut().filter(|x| x.is_nan()).for_each(|x| *x = fallback);
}

// ---- making and changing a terrain --------------------------------------------------------

/// A new terrain.
#[derive(Clone, Debug, Deserialize)]
pub struct CreateSpec {
    /// the area's corners (x, y); the far one is rounded to whole cells
    pub min: [f64; 2],
    pub max: [f64; 2],
    pub cell: f64,
    /// the ground's height to start with
    pub height: f64,
    /// how far below the lowest ground the flat bottom is (sculpting can't go deeper)
    #[serde(default = "default_depth")]
    pub depth: f64,
    #[serde(default = "yes")]
    pub detail: bool,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub rules: Option<Vec<SlopeRule>>,
    #[serde(default)]
    pub side: Option<String>,
    /// start from these corner heights ((cols+1) x (rows+1), rows from the south)
    #[serde(skip)]
    pub heights: Option<Vec<f64>>,
}

pub fn default_depth() -> f64 {
    128.0
}

/// The grid a create spec makes: (origin, cols, rows).
pub fn grid_of(spec: &CreateSpec) -> Result<((f64, f64), usize, usize), String> {
    let cell = spec.cell;
    if !(MIN_CELL..=MAX_CELL).contains(&cell) || cell.fract() != 0.0 {
        return Err(Msg::new("editor.terrain.cellSize", "The cell size is a whole number from 16 to 1024 units.").en());
    }
    let (x0, x1) = (spec.min[0].min(spec.max[0]), spec.min[0].max(spec.max[0]));
    let (y0, y1) = (spec.min[1].min(spec.max[1]), spec.min[1].max(spec.max[1]));
    if ![x0, x1, y0, y1, spec.height, spec.depth].iter().all(|v| v.is_finite()) {
        return Err(Msg::new("editor.terrain.notNumbers", "The terrain's numbers aren't all numbers.").en());
    }
    let cols = ((x1 - x0) / cell).round().max(1.0) as usize;
    let rows = ((y1 - y0) / cell).round().max(1.0) as usize;
    if cols > MAX_SIDE || rows > MAX_SIDE {
        return Err(Msg::new("editor.terrain.gridSize", "A terrain is 1 to 256 cells on each side.").en());
    }
    let origin = (x0.round(), y0.round());
    let (w, h) = (cols as f64 * cell, rows as f64 * cell);
    if origin.0 < -WORLD || origin.1 < -WORLD || origin.0 + w > WORLD || origin.1 + h > WORLD {
        return Err(Msg::new("editor.terrain.outsideWorld", "That area reaches past the edge of the world (4096 units from the middle).").en());
    }
    Ok((origin, cols, rows))
}

/// Makes a terrain (in `tx`, one undo step with whatever else it holds). Returns its group.
pub fn create(tx: &mut Tx, spec: &CreateSpec) -> Result<GroupId, String> {
    let (origin, cols, rows) = grid_of(spec)?;
    let height = spec.height.round();
    if !(spec.depth >= MIN_THICKNESS && spec.depth <= 4096.0) {
        return Err(Msg::new("editor.terrain.depth", "The depth under the ground is 8 to 4096 units.").en());
    }
    let n_tris = cols * rows * 2;
    if tx.doc().brushes.len() + n_tris + 1 > MAX_BRUSHES {
        return Err(Msg::new("editor.terrain.tooManyBrushes", "That terrain would need {{count}} brushes, more than the compiler takes with the rest of the map (32,768). Use a bigger cell size or a smaller area.").arg("count", n_tris).en());
    }
    let meta = TerrainMeta {
        cell: spec.cell,
        cols: cols as u16,
        rows: rows as u16,
        detail: spec.detail,
        rules: spec.rules.clone().unwrap_or_else(default_rules),
        side: spec.side.clone().unwrap_or_else(|| DEFAULT_SIDE.into()),
        auto_paint: true,
        cliffs: false,
        scale: 1.0,
    };
    meta.check()?;
    let heights = match &spec.heights {
        Some(h) if h.len() == (cols + 1) * (rows + 1) => h.iter().map(|z| z.round()).collect::<Vec<_>>(),
        Some(_) => return Err(Msg::new("editor.terrain.heightsCount", "The heights don't fit the grid.").en()),
        None => vec![height; (cols + 1) * (rows + 1)],
    };
    let low = heights.iter().copied().fold(f64::INFINITY, f64::min);
    let bottom = (low - spec.depth).round();
    if bottom - SEAL_THICKNESS < -WORLD || heights.iter().any(|h| *h > WORLD) {
        return Err(Msg::new("editor.terrain.outsideWorld", "That area reaches past the edge of the world (4096 units from the middle).").en());
    }
    let name = spec.name.as_deref().map(str::trim).filter(|n| !n.is_empty()).unwrap_or("Terrain").chars().take(64).collect::<String>();
    add_wads(tx, &meta);
    let g = tx.add_group(Group { name: name.clone(), terrain: Some(meta.clone()), ..Default::default() });
    let entity = if meta.detail { Some(tx.add_entity(detail_entity(g))) } else { None };
    let t = Terrain {
        group: g,
        name,
        meta,
        origin,
        bottom,
        heights: heights.clone(),
        tris: vec![None; n_tris],
        top: vec![None; n_tris],
        painted: vec![false; n_tris],
        seal: None,
        entity,
        changed: vec![],
        out_of_step: vec![],
    };
    if t.meta.detail {
        tx.add_brush(t.seal_brush());
    }
    for i in 0..n_tris {
        let tex = t.texture_for(&heights, i);
        tx.add_brush(t.prism(&heights, i, &tex));
    }
    Ok(g)
}

/// The func_detail a detail terrain's prisms belong to. `zhlt_chopdown 1` lets them cut away the
/// faces of the world floor they cover (SDHLT otherwise keeps world faces under detail).
pub fn detail_entity(g: GroupId) -> Entity {
    let mut e = Entity::new("func_detail");
    e.set("zhlt_detaillevel", "1");
    e.set("zhlt_chopdown", "1");
    e.group = Some(g);
    e
}

/// What a terrain edit did.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct EditReport {
    /// pieces rebuilt
    pub pieces: usize,
    /// corners held at the bottom limit or the world's edge
    pub clamped: usize,
    /// triangles too steep to walk after it
    pub steep: usize,
    /// pieces other tools had changed, left alone (their cells act as holes)
    pub changed: usize,
    /// pieces put back in line with the grid
    pub healed: usize,
}

/// Writes the pieces whose shape or texture differ with heights `h` (rounded to whole units),
/// plus any out of step. `force`: rebuild every piece (settings changed).
pub fn write(tx: &mut Tx, t: &Terrain, h: &[f64], force: bool) -> EditReport {
    write_pieces(tx, t, h, force, None)
}

/// A step of a sculpt stroke: `write` against the terrain as the stroke started, also looking at
/// every piece the stroke has reached so far. An earlier step of the same drag may have written
/// a piece whose corners have since rounded back to their start heights (Smooth and Walkable
/// move corners up and back down); compared with the start alone it looks untouched, and the
/// map would keep that earlier step's shape (S-018).
pub fn write_stroke(tx: &mut Tx, st: &StrokeState) -> EditReport {
    write_pieces(tx, &st.start, &st.work, false, Some(&st.reach))
}

fn write_pieces(tx: &mut Tx, t: &Terrain, h: &[f64], force: bool, reach: Option<&[f64]>) -> EditReport {
    let h: Vec<f64> = h.iter().map(|z| z.round()).collect();
    let mut rep = EditReport { changed: t.changed.len(), ..Default::default() };
    let heal: std::collections::HashSet<usize> = t.out_of_step.iter().copied().collect();
    for (i, id) in t.tris.iter().enumerate() {
        let Some(id) = id else { continue };
        let (c, r, tri) = t.tri_at(i);
        let corners = tri_corners(c, r, tri);
        let moved = corners.iter().any(|(x, y)| {
            let v = t.vidx(*x, *y);
            h[v] != t.heights[v]
        });
        // (pieces the stroke reached: written in an earlier step, maybe; the brush check below
        // keeps the ones the document already has right out of the count)
        let reached = reach.is_some_and(|w| corners.iter().any(|(x, y)| w[t.vidx(*x, *y)] > 0.0));
        let tex = t.texture_for(&h, i);
        let retex = t.top[i].as_deref() != Some(tex.as_str());
        if force || moved || reached || retex || heal.contains(&i) {
            let nb = t.prism(&h, i, &tex);
            if tx.doc().brushes.get(id) != Some(&nb) {
                tx.set_brush(*id, nb);
                rep.pieces += 1;
                rep.healed += heal.contains(&i) as usize;
            }
        }
    }
    rep.steep = t.steep(&h).len();
    rep
}

fn clamp_heights(t: &Terrain, h: &mut [f64]) -> usize {
    let lo = t.bottom + MIN_THICKNESS;
    let mut n = 0;
    for z in h.iter_mut() {
        let c = z.clamp(lo, WORLD);
        if c != *z {
            n += 1;
            *z = c;
        }
    }
    n
}

// ---- sculpting ----------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tool {
    Raise,
    Lower,
    /// to `height` (or the ground under the first dab)
    Flatten,
    Smooth,
    /// bumps and roughness (the same every time for the same `seed`)
    Noise,
    /// eases slopes too steep to walk until players and bots can walk them
    Walkable,
}

/// A brush stroke: the brush's middle at each dab, in map units.
#[derive(Clone, Debug, Deserialize)]
pub struct Stroke {
    pub tool: Tool,
    #[serde(default)]
    pub dabs: Vec<[f64; 2]>,
    pub radius: f64,
    /// 0..1
    #[serde(default = "half")]
    pub strength: f64,
    /// 0 (hard edge) .. 1 (soft all the way from the middle)
    #[serde(default = "half")]
    pub falloff: f64,
    /// Flatten's height
    #[serde(default)]
    pub height: Option<f64>,
    #[serde(default)]
    pub seed: u64,
    /// the whole terrain at full weight instead of dabs
    #[serde(default)]
    pub whole: bool,
}

fn half() -> f64 {
    0.5
}

impl Stroke {
    pub fn check(&self) -> Result<(), String> {
        if !(self.radius.is_finite() && (1.0..=8192.0).contains(&self.radius)) {
            return Err(Msg::new("editor.terrain.radius", "The brush radius is 1 to 8192 units.").en());
        }
        if !(self.strength.is_finite() && (0.0..=1.0).contains(&self.strength)) || !(self.falloff.is_finite() && (0.0..=1.0).contains(&self.falloff)) {
            return Err(Msg::new("editor.terrain.strength", "Strength and falloff are from 0 to 1.").en());
        }
        if self.dabs.len() > 20_000 || self.dabs.iter().any(|d| !d[0].is_finite() || !d[1].is_finite()) {
            return Err(Msg::new("editor.terrain.dabs", "The stroke's points aren't usable.").en());
        }
        if self.height.is_some_and(|h| !h.is_finite()) {
            return Err(Msg::new("editor.terrain.notNumbers", "The terrain's numbers aren't all numbers.").en());
        }
        Ok(())
    }
}

/// How much a dab moves a point `d` from its middle: 1 inside the hard core, easing to 0 at the
/// edge (smoothstep), times nothing outside.
pub fn falloff_weight(d: f64, radius: f64, falloff: f64) -> f64 {
    if !(d < radius) {
        return 0.0;
    }
    let t = d / radius;
    let inner = 1.0 - falloff.clamp(0.0, 1.0);
    if t <= inner {
        return 1.0;
    }
    let s = (t - inner) / (1.0 - inner).max(1e-9);
    1.0 - s * s * (3.0 - 2.0 * s)
}

/// A stroke under way: the heights as they were when it started and as it has them now (not
/// rounded, so many small dabs add up), and how strongly each corner has been touched.
#[derive(Clone, Debug)]
pub struct StrokeState {
    pub start: Terrain,
    pub work: Vec<f64>,
    /// the strongest weight any dab gave each corner (flatten and noise go by it)
    pub reach: Vec<f64>,
    pub target: Option<f64>,
    pub dabs: usize,
}

impl StrokeState {
    pub fn new(t: Terrain) -> StrokeState {
        let n = t.heights.len();
        StrokeState { work: t.heights.clone(), reach: vec![0.0; n], start: t, target: None, dabs: 0 }
    }

    /// Applies more dabs of `s` (all of it for a stroke sent at once).
    pub fn apply(&mut self, s: &Stroke) {
        let t = &self.start;
        let (vc, vr) = (t.vcols(), t.vrows());
        let cell = t.meta.cell;
        if s.tool == Tool::Flatten && self.target.is_none() {
            self.target = s.height.or_else(|| s.dabs.first().and_then(|d| t.height_at(&self.work, d[0], d[1])));
        }
        let whole_dab: Vec<Option<[f64; 2]>> = if s.whole { vec![None] } else { s.dabs.iter().map(|d| Some(*d)).collect() };
        for dab in whole_dab {
            self.dabs += 1;
            // the corners in reach and their weights
            let mut touched: Vec<(usize, f64)> = Vec::new();
            match dab {
                None => (0..vc * vr).for_each(|i| touched.push((i, 1.0))),
                Some([x, y]) => {
                    let c0 = (((x - s.radius - t.origin.0) / cell).floor().max(0.0)) as usize;
                    let r0 = (((y - s.radius - t.origin.1) / cell).floor().max(0.0)) as usize;
                    let c1 = ((((x + s.radius - t.origin.0) / cell).ceil()).max(0.0) as usize).min(vc - 1);
                    let r1 = ((((y + s.radius - t.origin.1) / cell).ceil()).max(0.0) as usize).min(vr - 1);
                    for r in r0..=r1.min(vr - 1) {
                        for c in c0..=c1 {
                            let p = t.corner(c, r, 0.0);
                            let w = falloff_weight(((p.x - x).powi(2) + (p.y - y).powi(2)).sqrt(), s.radius, s.falloff);
                            if w > 0.0 {
                                touched.push((r * vc + c, w));
                            }
                        }
                    }
                }
            }
            for (i, w) in &touched {
                self.reach[*i] = self.reach[*i].max(*w);
            }
            match s.tool {
                Tool::Raise | Tool::Lower => {
                    let sign = if s.tool == Tool::Raise { 1.0 } else { -1.0 };
                    for (i, w) in &touched {
                        self.work[*i] += sign * w * s.strength * RAISE_STEP;
                    }
                }
                Tool::Smooth => {
                    let snap = self.work.clone();
                    for (i, w) in &touched {
                        let (c, r) = ((*i % vc) as i64, (*i / vc) as i64);
                        let mut sum = 0.0;
                        let mut n = 0.0;
                        for dr in -1..=1i64 {
                            for dc in -1..=1i64 {
                                let (x, y) = (c + dc, r + dr);
                                if x >= 0 && y >= 0 && (x as usize) < vc && (y as usize) < vr {
                                    let k = if dc == 0 && dr == 0 { 2.0 } else { 1.0 };
                                    sum += snap[y as usize * vc + x as usize] * k;
                                    n += k;
                                }
                            }
                        }
                        self.work[*i] += (sum / n - snap[*i]) * w * s.strength;
                    }
                }
                Tool::Flatten | Tool::Noise | Tool::Walkable => {}
            }
        }
        match s.tool {
            Tool::Flatten => {
                if let Some(target) = self.target {
                    for i in 0..self.work.len() {
                        let a = self.reach[i] * s.strength;
                        self.work[i] = self.start.heights[i] + (target - self.start.heights[i]) * a;
                    }
                }
            }
            Tool::Noise => {
                let amp = NOISE_AMPLITUDE * s.strength;
                // bumps about two brush widths across, plus a little roughness per corner
                let period = (s.radius / cell / 2.0).max(2.0);
                for i in 0..self.work.len() {
                    if self.reach[i] > 0.0 {
                        let (c, r) = ((i % vc) as f64, (i / vc) as f64);
                        let n = 0.75 * value_noise(s.seed, c / period, r / period) + 0.25 * hash01(s.seed ^ 0x5bd1_e995, c as i64, r as i64) * 2.0 - 0.25;
                        self.work[i] = self.start.heights[i] + amp * self.reach[i] * n;
                    }
                }
            }
            Tool::Walkable => walkable(&self.start, &mut self.work, &self.reach, s.strength),
            _ => {}
        }
        clamp_heights(&self.start, &mut self.work);
    }
}

/// Eases slopes too steep to walk where `reach` > 0: corners of each steep triangle move toward
/// the triangle's middle height, a little at a time, until none is left or nothing more helps.
fn walkable(t: &Terrain, h: &mut [f64], reach: &[f64], strength: f64) {
    let rate = 0.15 + 0.35 * strength.clamp(0.0, 1.0);
    // a margin so rounding to whole units afterwards doesn't tip a face back over
    let limit = WALK_NZ + 0.01;
    for _ in 0..400 {
        let mut moved = false;
        let mut delta = vec![0.0; h.len()];
        let mut count = vec![0u32; h.len()];
        for i in 0..t.tris.len() {
            let (c, r, tri) = t.tri_at(i);
            let p = t.tri_points(h, c, r, tri);
            if tri_normal(p).z >= limit {
                continue;
            }
            let corners = tri_corners(c, r, tri);
            if corners.iter().all(|(x, y)| reach[t.vidx(*x, *y)] <= 0.0) {
                continue;
            }
            let mid = (p[0].z + p[1].z + p[2].z) / 3.0;
            for (k, (x, y)) in corners.iter().enumerate() {
                let v = t.vidx(*x, *y);
                delta[v] += (mid - p[k].z) * rate * reach[v];
                count[v] += 1;
            }
        }
        for v in 0..h.len() {
            if count[v] > 0 {
                let d = delta[v] / count[v] as f64;
                if d.abs() > 1e-6 {
                    h[v] += d;
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
}

fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// 0..1, the same for the same seed and lattice point.
fn hash01(seed: u64, x: i64, y: i64) -> f64 {
    let h = splitmix(seed ^ splitmix((x as u64).wrapping_mul(0x632b_e59b_d9b4_e019) ^ (y as u64).wrapping_mul(0x8cb9_2ba7_2f3d_8dd7)));
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// Smooth value noise, -1..1.
pub fn value_noise(seed: u64, x: f64, y: f64) -> f64 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let s = |t: f64| t * t * (3.0 - 2.0 * t);
    let (sx, sy) = (s(fx), s(fy));
    let g = |dx: i64, dy: i64| hash01(seed, x0 as i64 + dx, y0 as i64 + dy) * 2.0 - 1.0;
    let a = g(0, 0) + (g(1, 0) - g(0, 0)) * sx;
    let b = g(0, 1) + (g(1, 1) - g(0, 1)) * sx;
    a + (b - a) * sy
}

// ---- painting -----------------------------------------------------------------------------

/// Hand painting with a brush: the triangles whose middle is within `radius` of a dab get
/// `texture` (and stay so through slope painting), or with `erase` go back to the slope's.
pub fn paint(tx: &mut Tx, t: &Terrain, dabs: &[[f64; 2]], radius: f64, texture: Option<&str>) -> Result<EditReport, String> {
    if let Some(tex) = texture {
        texture_ok(tex)?;
    }
    if !(radius.is_finite() && (1.0..=8192.0).contains(&radius)) {
        return Err(Msg::new("editor.terrain.radius", "The brush radius is 1 to 8192 units.").en());
    }
    let mut t2 = t.clone();
    for i in 0..t.tris.len() {
        if t.tris[i].is_none() {
            continue;
        }
        let (c, r, tri) = t.tri_at(i);
        let p = t.tri_points(&t.heights, c, r, tri);
        let mid = (p[0] + p[1] + p[2]) / 3.0;
        if dabs.iter().any(|d| ((mid.x - d[0]).powi(2) + (mid.y - d[1]).powi(2)).sqrt() <= radius) {
            match texture {
                Some(tex) => {
                    t2.painted[i] = true;
                    t2.top[i] = Some(tex.to_string());
                }
                None => {
                    t2.painted[i] = false;
                    t2.top[i] = None;
                }
            }
        }
    }
    let h = t.heights.clone();
    let mut rep = EditReport { changed: t.changed.len(), ..Default::default() };
    for i in 0..t.tris.len() {
        let Some(id) = t.tris[i] else { continue };
        if t2.painted[i] == t.painted[i] && t2.top[i] == t.top[i] && !t.out_of_step.contains(&i) {
            continue;
        }
        let tex = if t2.painted[i] {
            t2.top[i].clone().unwrap_or_default()
        } else {
            let (c, r, tri) = t.tri_at(i);
            t.meta.rule_texture(slope_deg(tri_normal(t.tri_points(&h, c, r, tri)))).to_string()
        };
        let nb = t2.prism(&h, i, &tex);
        if tx.doc().brushes.get(&id) != Some(&nb) {
            tx.set_brush(id, nb);
            rep.pieces += 1;
        }
    }
    rep.steep = t.steep(&h).len();
    Ok(rep)
}

/// Paint every face by its slope with `meta`'s rules (hand-painted faces too when `repaint_all`).
pub fn paint_by_slope(tx: &mut Tx, t: &Terrain, meta: TerrainMeta, repaint_all: bool) -> Result<EditReport, String> {
    meta.check()?;
    let mut t2 = t.clone();
    t2.meta = TerrainMeta { auto_paint: true, ..meta.clone() };
    if repaint_all {
        t2.painted.iter_mut().for_each(|p| *p = false);
    }
    add_wads(tx, &meta);
    set_meta(tx, t.group, meta)?;
    Ok(write(tx, &t2, &t.heights, true))
}

fn set_meta(tx: &mut Tx, g: GroupId, meta: TerrainMeta) -> Result<(), String> {
    let mut grp = tx.doc().groups.get(&g).cloned().ok_or_else(|| err(Msg::new("editor.terrain.gone", "That terrain isn't in the map any more.")))?;
    grp.terrain = Some(meta);
    tx.set_group(g, grp);
    Ok(())
}

// ---- settings: textures, detail, bottom, cell size and area -------------------------------

/// Changes to a terrain's settings; what's left out stays.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Settings {
    pub name: Option<String>,
    pub detail: Option<bool>,
    pub side: Option<String>,
    pub rules: Option<Vec<SlopeRule>>,
    pub auto_paint: Option<bool>,
    pub cliffs: Option<bool>,
    pub scale: Option<f64>,
    /// the flat bottom's height
    pub bottom: Option<f64>,
    /// a new cell size (the ground is sampled again onto the new grid)
    pub cell: Option<f64>,
    /// a new area [x0, y0, x1, y1] (rounded to whole cells; new ground takes the nearest edge's height)
    pub area: Option<[f64; 4]>,
    /// put back the pieces that were deleted (fill the holes)
    #[serde(default)]
    pub refill: bool,
}

/// Applies `s` to terrain `t`: rebuilds every piece (and the grid when the cell size or area
/// changes). One undo step with the rest of `tx`.
pub fn apply_settings(tx: &mut Tx, t: &Terrain, s: &Settings) -> Result<(EditReport, Option<String>), String> {
    let mut meta = t.meta.clone();
    if let Some(v) = &s.side {
        meta.side = v.clone();
    }
    if let Some(v) = &s.rules {
        meta.rules = v.clone();
    }
    if let Some(v) = s.auto_paint {
        meta.auto_paint = v;
    }
    if let Some(v) = s.cliffs {
        meta.cliffs = v;
    }
    if let Some(v) = s.scale {
        meta.scale = v;
    }
    if let Some(v) = s.detail {
        meta.detail = v;
    }
    let cell = s.cell.unwrap_or(meta.cell);
    let (w, h) = t.size();
    let area = s.area.unwrap_or([t.origin.0, t.origin.1, t.origin.0 + w, t.origin.1 + h]);
    let spec = CreateSpec { min: [area[0], area[1]], max: [area[2], area[3]], cell, height: 0.0, depth: default_depth(), detail: meta.detail, name: None, rules: None, side: None, heights: None };
    let (origin, cols, rows) = grid_of(&spec)?;
    meta.cell = cell;
    meta.cols = cols as u16;
    meta.rows = rows as u16;
    meta.check()?;
    let regrid = origin != t.origin || cols != t.cols() || rows != t.rows() || cell != t.meta.cell;
    let mut note = None;
    let bottom = match s.bottom {
        Some(b) if b.is_finite() => b.round(),
        Some(_) => return Err(Msg::new("editor.terrain.notNumbers", "The terrain's numbers aren't all numbers.").en()),
        None => t.bottom,
    };
    if bottom - SEAL_THICKNESS < -WORLD {
        return Err(Msg::new("editor.terrain.outsideWorld", "That area reaches past the edge of the world (4096 units from the middle).").en());
    }
    let n_tris = cols * rows * 2;
    let others = tx.doc().brushes.len() - t.tris.iter().flatten().count() - t.seal.is_some() as usize;
    if others + n_tris + 1 > MAX_BRUSHES {
        return Err(Msg::new("editor.terrain.tooManyBrushes", "That terrain would need {{count}} brushes, more than the compiler takes with the rest of the map (32,768). Use a bigger cell size or a smaller area.").arg("count", n_tris).en());
    }
    // the new grid
    let mut nt = Terrain {
        group: t.group,
        name: s.name.as_deref().map(str::trim).filter(|n| !n.is_empty()).map(|n| n.chars().take(64).collect()).unwrap_or_else(|| t.name.clone()),
        meta: meta.clone(),
        origin,
        bottom,
        heights: vec![0.0; (cols + 1) * (rows + 1)],
        tris: vec![None; n_tris],
        top: vec![None; n_tris],
        painted: vec![false; n_tris],
        seal: None,
        entity: t.entity,
        changed: t.changed.clone(),
        out_of_step: vec![],
    };
    for r in 0..=rows {
        for c in 0..=cols {
            let p = nt.corner(c, r, 0.0);
            nt.heights[r * (cols + 1) + c] = if regrid { sample_clamped(t, p.x, p.y).round() } else { t.heights[r * (cols + 1) + c] };
        }
    }
    let low = nt.heights.iter().copied().fold(f64::INFINITY, f64::min);
    if low < bottom + MIN_THICKNESS {
        if s.bottom.is_some() {
            return Err(Msg::new("editor.terrain.bottomTooHigh", "The bottom has to stay at least 8 units under the lowest ground ({{height}}).").arg("height", low).en());
        }
        nt.bottom = (low - MIN_THICKNESS).round();
    }
    // which new triangles have pieces: the old piece under each one's middle (holes stay holes)
    let mut old_of = vec![None; n_tris];
    for i in 0..n_tris {
        let (c, r, tri) = nt.tri_at(i);
        let p = nt.tri_points(&nt.heights, c, r, tri);
        let mid = (p[0] + p[1] + p[2]) / 3.0;
        old_of[i] = if regrid { old_tri_at(t, mid.x, mid.y) } else { Some(i) };
        match old_of[i] {
            Some(o) => {
                nt.painted[i] = t.painted[o];
                nt.top[i] = t.top[o].clone();
            }
            None => nt.painted[i] = false,
        }
    }
    add_wads(tx, &meta);
    let rename = nt.name != t.name;
    let mut grp = tx.doc().groups.get(&t.group).cloned().ok_or_else(|| err(Msg::new("editor.terrain.gone", "That terrain isn't in the map any more.")))?;
    grp.terrain = Some(meta.clone());
    if rename {
        grp.name = nt.name.clone();
    }
    tx.set_group(t.group, grp);
    // detail on or off: the func_detail and the world floor come and go with it
    if meta.detail && nt.entity.is_none() {
        nt.entity = Some(tx.add_entity(detail_entity(t.group)));
    } else if !meta.detail {
        if let Some(e) = nt.entity.take() {
            tx.remove_entity(e);
        }
    }
    // the old pieces go; each new one takes an old one's id where it can (fewer changes to send)
    // (with the same grid each piece keeps its own id and a filled hole is a new brush)
    let mut spare: Vec<BrushId> = if regrid { t.tris.iter().flatten().copied().collect() } else { Vec::new() };
    spare.reverse();
    let mut rep = EditReport { changed: t.changed.len(), ..Default::default() };
    let mut placed = 0usize;
    let mut skipped_new = 0usize;
    for i in 0..n_tris {
        let present = match old_of[i] {
            Some(o) => t.tris[o].is_some() || (s.refill && !regrid),
            None => s.refill || (regrid && !inside_old(t, &nt, i)),
        };
        if !present {
            skipped_new += 1;
            continue;
        }
        let tex = nt.texture_for(&nt.heights, i);
        let nb = nt.prism(&nt.heights, i, &tex);
        let id = match (!regrid).then(|| t.tris[i]).flatten() {
            Some(id) => id,
            None => match spare.pop() {
                Some(id) => id,
                None => tx.add_brush(nb.clone()),
            },
        };
        nt.tris[i] = Some(id);
        if tx.doc().brushes.get(&id) != Some(&nb) {
            tx.set_brush(id, nb);
            rep.pieces += 1;
        }
        placed += 1;
    }
    let _ = skipped_new;
    // ids left over: the old grid had more pieces
    let keep: std::collections::HashSet<BrushId> = nt.tris.iter().flatten().copied().collect();
    for id in t.tris.iter().flatten() {
        if !keep.contains(id) {
            tx.remove_brush(*id);
        }
    }
    match (meta.detail, t.seal) {
        (true, Some(id)) => {
            let sb = nt.seal_brush();
            if tx.doc().brushes.get(&id) != Some(&sb) {
                tx.set_brush(id, sb);
            }
        }
        (true, None) => {
            tx.add_brush(nt.seal_brush());
        }
        (false, Some(id)) => {
            tx.remove_brush(id);
        }
        (false, None) => {}
    }
    if placed == 0 {
        return Err(err(Msg::new("editor.terrain.noPieces", "That terrain has no pieces left.")));
    }
    if nt.bottom != bottom {
        note = Some(Msg::new("editor.terrain.bottomMoved", "The bottom moved down to {{height}} to stay under the ground.").arg("height", nt.bottom).en());
    }
    rep.steep = nt.steep(&nt.heights).len();
    Ok((rep, note))
}

/// Is triangle `i` of the new grid over ground the old grid covered?
fn inside_old(old: &Terrain, nt: &Terrain, i: usize) -> bool {
    let (c, r, tri) = nt.tri_at(i);
    let p = nt.tri_points(&nt.heights, c, r, tri);
    let mid = (p[0] + p[1] + p[2]) / 3.0;
    let (w, h) = old.size();
    mid.x > old.origin.0 && mid.x < old.origin.0 + w && mid.y > old.origin.1 && mid.y < old.origin.1 + h
}

/// The old triangle under (x, y), when it has a piece.
fn old_tri_at(t: &Terrain, x: f64, y: f64) -> Option<usize> {
    let (fx, fy) = ((x - t.origin.0) / t.meta.cell, (y - t.origin.1) / t.meta.cell);
    if fx < 0.0 || fy < 0.0 || fx >= t.cols() as f64 || fy >= t.rows() as f64 {
        return None;
    }
    let (c, r) = (fx.floor() as usize, fy.floor() as usize);
    for tri in [0u8, 1] {
        let pts = t.tri_points(&t.heights, c, r, tri);
        if in_tri_xy(v3(x, y, 0.0), pts) {
            let i = tri_index(t.cols(), c, r, tri);
            return t.tris[i].map(|_| i);
        }
    }
    None
}

/// The ground height at (x, y), the nearest edge's beyond the grid.
fn sample_clamped(t: &Terrain, x: f64, y: f64) -> f64 {
    let (w, h) = t.size();
    let cx = x.clamp(t.origin.0, t.origin.0 + w);
    let cy = y.clamp(t.origin.1, t.origin.1 + h);
    t.height_at(&t.heights, cx, cy).unwrap_or(t.bottom + MIN_THICKNESS)
}

// ---- heightmaps ---------------------------------------------------------------------------

/// A grayscale picture as heights 0..1 (row 0 at the top), from PNG bytes (8 or 16 bits).
pub fn decode_heightmap(png: &[u8]) -> Result<(usize, usize, Vec<f64>), String> {
    if png.len() > 64 << 20 {
        return Err(Msg::new("editor.terrain.imageTooBig", "That picture is too big (64 MB at most).").en());
    }
    let img = image::load_from_memory_with_format(png, image::ImageFormat::Png).map_err(|e| Msg::new("editor.terrain.notPng", "That isn't a PNG picture the editor can read ({{reason}}).").arg("reason", &e).en())?;
    let (w, h) = (img.width() as usize, img.height() as usize);
    if w < 2 || h < 2 || w > 8192 || h > 8192 {
        return Err(Msg::new("editor.terrain.imageSize", "A heightmap is 2 to 8192 pixels on each side.").en());
    }
    let g = img.to_luma16();
    Ok((w, h, g.pixels().map(|p| p.0[0] as f64 / 65535.0).collect()))
}

/// The picture's value at (u, v) in 0..1 (u east, v north), smoothly between pixels.
fn sample_image(w: usize, h: usize, px: &[f64], u: f64, v: f64) -> f64 {
    let x = u.clamp(0.0, 1.0) * (w - 1) as f64;
    let y = (1.0 - v.clamp(0.0, 1.0)) * (h - 1) as f64;
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (x - x0 as f64, y - y0 as f64);
    let at = |a: usize, b: usize| px[b * w + a];
    let top = at(x0, y0) + (at(x1, y0) - at(x0, y0)) * fx;
    let bot = at(x0, y1) + (at(x1, y1) - at(x0, y1)) * fx;
    top + (bot - top) * fy
}

/// Corner heights for a `cols` x `rows` grid from a picture: black is `low`, white is `high`;
/// the picture covers the whole grid, its top edge to the north.
pub fn heights_from_image(w: usize, h: usize, px: &[f64], cols: usize, rows: usize, low: f64, high: f64) -> Vec<f64> {
    let mut out = Vec::with_capacity((cols + 1) * (rows + 1));
    for r in 0..=rows {
        for c in 0..=cols {
            let v = sample_image(w, h, px, c as f64 / cols as f64, r as f64 / rows as f64);
            out.push((low + (high - low) * v).round());
        }
    }
    out
}

/// Puts a heightmap onto terrain `t` (its grid stays; the bottom moves down when it must).
pub fn import_heights(tx: &mut Tx, t: &Terrain, w: usize, h: usize, px: &[f64], low: f64, high: f64) -> Result<(EditReport, Option<String>), String> {
    if !(low.is_finite() && high.is_finite()) || low > high || low < -WORLD || high > WORLD {
        return Err(Msg::new("editor.terrain.heightRange", "The lowest and highest heights are numbers inside the world (-4096 to 4096), lowest first.").en());
    }
    let heights = heights_from_image(w, h, px, t.cols(), t.rows(), low, high);
    let mut t2 = t.clone();
    let mut note = None;
    let lowest = heights.iter().copied().fold(f64::INFINITY, f64::min);
    if lowest < t.bottom + MIN_THICKNESS {
        t2.bottom = (lowest - MIN_THICKNESS).round();
        if t2.bottom - SEAL_THICKNESS < -WORLD {
            return Err(Msg::new("editor.terrain.outsideWorld", "That area reaches past the edge of the world (4096 units from the middle).").en());
        }
        note = Some(Msg::new("editor.terrain.bottomMoved", "The bottom moved down to {{height}} to stay under the ground.").arg("height", t2.bottom).en());
        if let Some(id) = t.seal {
            tx.set_brush(id, t2.seal_brush());
        }
    }
    let force = t2.bottom != t.bottom;
    Ok((write(tx, &t2, &heights, force), note))
}

// ---- .map: the terrain's settings on its func_group ---------------------------------------

/// The `_ls_terrain` value: `v1|cell=64|cols=16|rows=16|ox=-512|oy=-512|bottom=-128|detail=1|auto=1|cliffs=0|scale=1|side=OUT_RK3|rules=OUT_GRND1@25,OUT_DIRT1@45.5,OUT_RK3@90`
/// (no quotes, so any .map reader keeps it).
pub fn meta_to_key(t: &Terrain) -> String {
    let m = &t.meta;
    let rules: Vec<String> = m.rules.iter().map(|r| format!("{}@{}", r.texture, super::mapfile::fmt_num(r.up_to))).collect();
    format!(
        "v1|cell={}|cols={}|rows={}|ox={}|oy={}|bottom={}|detail={}|auto={}|cliffs={}|scale={}|side={}|rules={}",
        super::mapfile::fmt_num(m.cell),
        m.cols,
        m.rows,
        super::mapfile::fmt_num(t.origin.0),
        super::mapfile::fmt_num(t.origin.1),
        super::mapfile::fmt_num(t.bottom),
        m.detail as u8,
        m.auto_paint as u8,
        m.cliffs as u8,
        super::mapfile::fmt_num(m.scale),
        m.side,
        rules.join(",")
    )
}

/// Reads an `_ls_terrain` value: the settings and where the grid was (origin, bottom).
pub fn meta_from_key(s: &str) -> Option<(TerrainMeta, (f64, f64), f64)> {
    let mut parts = s.split('|');
    if parts.next()? != "v1" {
        return None;
    }
    let kv: BTreeMap<&str, &str> = parts.filter_map(|p| p.split_once('=')).collect();
    let num = |k: &str| kv.get(k).and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite());
    let rules: Vec<SlopeRule> = kv
        .get("rules")?
        .split(',')
        .filter_map(|r| r.rsplit_once('@'))
        .filter_map(|(t, a)| Some(SlopeRule { texture: t.to_string(), up_to: a.parse().ok()? }))
        .collect();
    let meta = TerrainMeta {
        cell: num("cell")?,
        cols: num("cols")? as u16,
        rows: num("rows")? as u16,
        detail: num("detail")? != 0.0,
        rules,
        side: kv.get("side")?.to_string(),
        auto_paint: num("auto").unwrap_or(1.0) != 0.0,
        cliffs: num("cliffs").unwrap_or(0.0) != 0.0,
        scale: num("scale").unwrap_or(1.0),
    };
    meta.check().ok()?;
    Some((meta, (num("ox")?, num("oy")?), num("bottom")?))
}

/// After reading a .map: tags the pieces of each terrain group (`_ls_terrain` read into the
/// group by `mapfile`) by where they are on the grid, so it's a terrain again. Pieces that don't
/// fit stay plain brushes in the group.
pub fn adopt(doc: &mut MapDocument, g: GroupId, origin: (f64, f64), bottom: f64) {
    let Some(meta) = doc.groups.get(&g).and_then(|x| x.terrain.clone()) else { return };
    let (cols, rows, cell) = (meta.cols as usize, meta.rows as usize, meta.cell);
    let ids: Vec<BrushId> = doc.brushes.iter().filter(|(_, b)| b.group == Some(g)).map(|(id, _)| *id).collect();
    // hand-painted: faces whose texture isn't what their slope would give
    for id in ids {
        let b = &doc.brushes[&id];
        if b.terrain.is_some() {
            continue;
        }
        let tag = match prism_corners(b) {
            Some((bot, top)) if (bot[0].z - bottom).abs() < 1e-3 => {
                let minx = bot.iter().map(|v| v.x).fold(f64::INFINITY, f64::min);
                let miny = bot.iter().map(|v| v.y).fold(f64::INFINITY, f64::min);
                let (fc, fr) = ((minx - origin.0) / cell, (miny - origin.1) / cell);
                let (c, r) = (fc.round(), fr.round());
                if (fc - c).abs() > 1e-3 || (fr - r).abs() > 1e-3 || c < 0.0 || r < 0.0 || c as usize >= cols || r as usize >= rows {
                    None
                } else {
                    let (c, r) = (c as usize, r as usize);
                    let has = |x: usize, y: usize| bot.iter().any(|v| (v.x - (origin.0 + x as f64 * cell)).abs() < 1e-3 && (v.y - (origin.1 + y as f64 * cell)).abs() < 1e-3);
                    [0u8, 1].into_iter().find(|tri| tri_corners(c, r, *tri).iter().all(|(x, y)| has(*x, *y))).map(|tri| {
                        let n = tri_normal({
                            let mut p = top;
                            // counter-clockwise from above
                            if (p[1] - p[0]).cross(p[2] - p[0]).z < 0.0 {
                                p.swap(1, 2);
                            }
                            p
                        });
                        let painted = meta.auto_paint && top_texture(b).is_some_and(|t| !t.eq_ignore_ascii_case(meta.rule_texture(slope_deg(n))));
                        TerrainPart { col: c as u16, row: r as u16, tri, painted }
                    })
                }
            }
            None => {
                // the world floor under a detail terrain: a box right under the grid
                let bb = super::geom::brush_bounds(b);
                let (w, h) = (cols as f64 * cell, rows as f64 * cell);
                let floor = (bb.max.z - bottom).abs() < 1e-3 && (bb.min.x - origin.0).abs() < 1e-3 && (bb.min.y - origin.1).abs() < 1e-3 && (bb.max.x - origin.0 - w).abs() < 1e-3 && (bb.max.y - origin.1 - h).abs() < 1e-3 && b.faces.len() == 6;
                floor.then_some(TerrainPart { col: 0, row: 0, tri: SEAL, painted: false })
            }
            _ => None,
        };
        if let Some(tag) = tag {
            doc.brushes.get_mut(&id).unwrap().terrain = Some(tag);
        }
    }
}

// ---- what a terrain costs the compiler ----------------------------------------------------

/// A terrain's shape in numbers, for the budget.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Shape {
    pub pieces: usize,
    /// top triangles on a plane no other top triangle has (each costs planes and clipnodes)
    pub planes: usize,
    pub sloped: usize,
    pub steep: usize,
    pub holes: usize,
    pub edge_sides: usize,
    /// edges between two pieces whose tops don't lie on one plane (each crease is collision
    /// detail), and how sharp they are in all (degrees summed)
    pub creases: usize,
    pub crease_deg: f64,
}

pub fn shape(t: &Terrain) -> Shape {
    let mut planes = std::collections::HashSet::new();
    let mut s = Shape::default();
    for i in 0..t.tris.len() {
        let (c, r, tri) = t.tri_at(i);
        if t.tris[i].is_none() {
            s.holes += 1;
            continue;
        }
        s.pieces += 1;
        let p = t.tri_points(&t.heights, c, r, tri);
        let n = tri_normal(p);
        if n.z < 0.99999 {
            s.sloped += 1;
        }
        if n.z < WALK_NZ {
            s.steep += 1;
        }
        let pl = Plane::from_point_normal(p[0], n);
        planes.insert((key(pl.normal.x * 10.0), key(pl.normal.y * 10.0), key(pl.normal.z * 10.0), key(pl.dist / 10.0)));
        // a side with no neighbor across it shows (the terrain's edge or a hole)
        for k in 0..3 {
            let a = tri_corners(c, r, tri)[k];
            let b = tri_corners(c, r, tri)[(k + 1) % 3];
            if !has_neighbor(t, c, r, tri, a, b) {
                s.edge_sides += 1;
            }
        }
    }
    s.planes = planes.len();
    // creases: every edge two present pieces share, where their tops bend
    let mut by_edge: HashMap<((usize, usize), (usize, usize)), Vec3> = HashMap::new();
    for i in 0..t.tris.len() {
        if t.tris[i].is_none() {
            continue;
        }
        let (c, r, tri) = t.tri_at(i);
        let n = tri_normal(t.tri_points(&t.heights, c, r, tri));
        let cs = tri_corners(c, r, tri);
        for k in 0..3 {
            let (a, b) = (cs[k], cs[(k + 1) % 3]);
            let e = if a < b { (a, b) } else { (b, a) };
            if let Some(m) = by_edge.remove(&e) {
                let d = m.dot(n).clamp(-1.0, 1.0);
                if d < 0.99999 {
                    s.creases += 1;
                    s.crease_deg += d.acos().to_degrees();
                }
            } else {
                by_edge.insert(e, n);
            }
        }
    }
    s
}

fn has_neighbor(t: &Terrain, c: usize, r: usize, tri: u8, a: (usize, usize), b: (usize, usize)) -> bool {
    // the other triangle of the cell, or a triangle of the next cell sharing the edge a-b
    let cands = [(c as i64, r as i64), (c as i64 - 1, r as i64), (c as i64 + 1, r as i64), (c as i64, r as i64 - 1), (c as i64, r as i64 + 1)];
    for (cc, rr) in cands {
        if cc < 0 || rr < 0 || cc as usize >= t.cols() || rr as usize >= t.rows() {
            continue;
        }
        for k in [0u8, 1] {
            if (cc as usize, rr as usize, k) == (c, r, tri) {
                continue;
            }
            let cs = tri_corners(cc as usize, rr as usize, k);
            if cs.contains(&a) && cs.contains(&b) && t.tris[tri_index(t.cols(), cc as usize, rr as usize, k)].is_some() {
                return true;
            }
        }
    }
    false
}

// ---- Checks ----------------------------------------------------------------------------

/// The Checks panel's terrain findings: faces too steep to walk (bots and players slide off
/// them), and pieces other tools moved or reshaped on their own.
pub fn checks(doc: &MapDocument) -> Vec<super::checks::Issue> {
    use super::checks::{issue, Level};
    let mut out = Vec::new();
    for g in list(doc) {
        let Ok(t) = read(doc, g) else { continue };
        let steep = t.steep(&t.heights);
        if let Some(&first) = steep.first() {
            let (c, r, tri) = t.tri_at(first);
            let p = t.tri_points(&t.heights, c, r, tri);
            let mid = (p[0] + p[1] + p[2]) / 3.0;
            out.push(super::checks::Issue {
                brush: t.tris[first].map(|b| b.0),
                at: Some([mid.x, mid.y, mid.z]),
                hint: Some(Msg::new("editor.terrain.steepHint", "Pick the terrain and use the Terrain tool's Walkable brush where paths should go, or Make it all walkable.").en()),
                ..issue(
                    Level::Info,
                    "terrain-steep",
                    Msg::plural("editor.terrain.steepFinding", "Terrain \"{{name}}\": {{count}} face is too steep to walk (over {{deg}}°). Players slide off it and bots can't use it.", "Terrain \"{{name}}\": {{count}} faces are too steep to walk (over {{deg}}°). Players slide off them and bots can't use them.")
                        .count(steep.len())
                        .arg("name", &t.name)
                        .arg("deg", walk_limit_deg())
                        .en(),
                )
            });
        }
        if let Some(first) = t.changed.first() {
            out.push(super::checks::Issue {
                brush: Some(first.0),
                hint: Some(Msg::new("editor.terrain.changedHint", "Undo the change, or delete the piece and use Fill holes in the terrain's settings.").en()),
                ..issue(
                    Level::Info,
                    "terrain-changed",
                    Msg::plural("editor.terrain.changedFinding", "Terrain \"{{name}}\": {{count}} piece was moved or reshaped on its own, so sculpting leaves it alone and its cell is a hole.", "Terrain \"{{name}}\": {{count}} pieces were moved or reshaped on their own, so sculpting leaves them alone and their cells are holes.")
                        .count(t.changed.len())
                        .arg("name", &t.name)
                        .en(),
                )
            });
        }
    }
    out
}

#[cfg(test)]
mod tests;
