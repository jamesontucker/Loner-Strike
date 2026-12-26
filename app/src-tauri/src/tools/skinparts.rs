//! Skin Studio's parts (2.0): a model's textures split into the parts of the thing they cover,
//! named in plain words (the grip, the barrel, the slide, the stock), so one part can be
//! recolored on its own.
//!
//! Where a part's name comes from, the model's own data first:
//! - A texture whose name says what it is (Counter-Strike's view models have barrel.bmp,
//!   DE_slide1.bmp, buttstock.bmp, glock_mag.bmp...) is that part, all of it.
//! - A texture that covers the whole gun (an atlas: the in-hand and on-the-ground models,
//!   Condition Zero's view models) is split by where each texel sits on the gun in 3D: every
//!   texel a triangle draws is followed to its point on the model, and the point is placed by
//!   the gun's own shape. The gun's length is its edges' main direction (a slide, a barrel and a
//!   body all run along the bore), the muzzle is the thinner end, down is where the long
//!   things hang (grip, magazine); along its length the gun's profile gives the body's height,
//!   the runs that hang below it (the rearmost is the grip, the next the magazine; a bullpup
//!   has them the other way round), what stands above it (sights, or a scope when it's long),
//!   the thin front (the barrel) and what's left (stock behind the grip, handguard in front of
//!   the magazine, the body). Pistols: slide over the frame, grip below it; knives: blade and
//!   handle; grenades: top and body.
//! - Player models: the hit boxes (head, chest, stomach, arms, legs), by the bone each
//!   triangle's corners are on.
//!
//! The labels are per texel (0 = no part), the same numbers in every texture of the model, so a
//! part may span textures. A recolor (`recolor`) changes only that part's texels and keeps each
//! texel's own shading and detail: Tint (the color's hue and saturation, the texel's lightness),
//! Hue (turned round the color wheel) or Color (the color itself, the texture's detail kept as
//! lighter and darker than the part's average). paint.ts does the same in the page.

use super::weaponskins as ws;
use crate::goldsrc::mdl;
use serde_json::{json, Value};

/// What kind of thing a model is, for naming its parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// rifles, SMGs, shotguns, machine guns: the grip behind the magazine
    Rifle,
    /// a rifle with a scope (what stands up from it is the scope)
    Sniper,
    /// the magazine behind the grip (AUG, FAMAS, P90)
    Bullpup,
    Pistol,
    Knife,
    Grenade,
    Bomb,
    Shield,
    Player,
    Hands,
    /// a model we don't know: named like a gun
    Other,
}

/// The shape of a stock weapon (or Weapon Studio base) by its id.
pub fn shape_of(id: &str) -> Shape {
    match id {
        "famas" | "aug" | "p90" => Shape::Bullpup,
        "deagle" | "usp" | "glock18" | "glock18lowres" | "p228" | "fiveseven" | "elite" => Shape::Pistol,
        "knife" | "knife_r" => Shape::Knife,
        "hegrenade" | "flashbang" | "smokegrenade" => Shape::Grenade,
        "c4" | "backpack" | "bomb" => Shape::Bomb,
        "shield" | "shield_r" => Shape::Shield,
        "hands" => Shape::Hands,
        "awp" | "scout" | "g3sg1" | "sg550" | "sg552" => Shape::Sniper,
        "ak47" | "m4a1" | "galil" | "mp5" | "mp5navy" | "ump45" | "mac10" | "tmp" | "m249" | "m3" | "xm1014" => Shape::Rifle,
        _ if id.starts_with("player:") => Shape::Player,
        _ => Shape::Other,
    }
}

/// The shape for a model of a Skin Studio target (`weapon`: ak47, custom:<name>, player:<name>,
/// hands); without one, from the model's path (models/v_ak47.mdl, models/player/...).
pub fn shape_for(g: Option<&crate::game::Game>, rel: &str, weapon: Option<&str>) -> Shape {
    let rel = rel.replace('\\', "/").to_ascii_lowercase();
    if rel.starts_with("models/player/") {
        return Shape::Player;
    }
    if let Some(w) = weapon.filter(|w| !w.is_empty()) {
        if let Some(name) = w.strip_prefix("custom:") {
            // a Weapon Studio weapon: its base's shape
            if let Some(g) = g {
                if let Ok(Some(text)) = super::weapons::read_text(&g.dir.join(super::weapons::FILE_REL)) {
                    if let Some(x) = super::weapons::parse(&text).into_iter().find(|x| x.name == name) {
                        return shape_of(super::weapons::pick_base(&x).0.name);
                    }
                }
            }
        } else {
            let s = shape_of(w);
            if s != Shape::Other {
                return s;
            }
        }
    }
    let stem = rel.rsplit('/').next().unwrap_or("").trim_end_matches(".mdl");
    shape_of(stem.strip_prefix("v_").or_else(|| stem.strip_prefix("p_")).or_else(|| stem.strip_prefix("w_")).unwrap_or(stem))
}

/// Every part name there is, in the order the page lists them: (id, plain name).
pub const NAMES: &[(&str, &str)] = &[
    ("barrel", "Barrel"),
    ("silencer", "Silencer"),
    ("slide", "Slide"),
    ("sights", "Sights"),
    ("scope", "Scope"),
    ("scope-mounts", "Scope mounts"),
    ("scope-knobs", "Scope knobs"),
    ("rail", "Rail"),
    ("top-cover", "Top cover"),
    ("upper", "Upper receiver"),
    ("lower", "Lower receiver"),
    ("body", "Body"),
    ("frame", "Frame"),
    ("ejection-port", "Ejection port"),
    ("bolt", "Bolt"),
    ("hammer", "Hammer"),
    ("trigger", "Trigger"),
    ("handguard", "Handguard"),
    ("wood", "Wood"),
    ("grip", "Grip"),
    ("handle", "Handle"),
    ("magazine", "Magazine"),
    ("ammo-box", "Ammo box"),
    ("rounds", "Rounds"),
    ("bipod", "Bipod"),
    ("stock", "Stock"),
    ("blade", "Blade"),
    ("top", "Top and pin"),
    ("spoon", "Spoon"),
    ("case", "Case"),
    ("timer", "Timer"),
    ("keypad", "Keypad"),
    ("wires", "Wires"),
    ("shield", "Shield"),
    ("head", "Head"),
    ("chest", "Chest"),
    ("stomach", "Stomach"),
    ("arms", "Arms"),
    ("legs", "Legs"),
    ("gloves", "Gloves"),
    ("hands", "Hands"),
    ("fingers", "Fingers"),
    ("skin", "Bare skin"),
    ("sleeves", "Sleeves"),
    ("other", "Other parts"),
];

pub fn name_of(id: &str) -> &'static str {
    NAMES.iter().find(|(k, _)| *k == id).map(|(_, n)| *n).unwrap_or("Other parts")
}

/// The part a texture is all of, by its name (barrel.bmp, DE_slide1.bmp, glock_mag.bmp,
/// view_glove.bmp), when the name says one; atlases (ak47_skin.BMP, galil.bmp, fs1.bmp) don't.
pub fn named_part(texture: &str, shape: Shape) -> Option<&'static str> {
    let lower = texture.to_ascii_lowercase();
    let stem = lower.strip_suffix(".bmp").unwrap_or(&lower);
    let words: Vec<&str> = stem.split(|c: char| !c.is_ascii_alphabetic()).filter(|w| !w.is_empty()).collect();
    let has = |list: &[&str]| words.iter().any(|w| list.contains(w));
    // the hands (in every view model)
    if ws::is_hand_texture(texture) || shape == Shape::Hands {
        return Some(if has(&["glove", "gloves"]) {
            "gloves"
        } else if has(&["finger", "fingers"]) {
            "fingers"
        } else if has(&["sleeve", "sleeves"]) {
            "sleeves"
        } else if words == ["view", "skin"] || has(&["wrist", "viewskin"]) {
            "skin"
        } else {
            "hands"
        });
    }
    if shape == Shape::Player {
        return None;
    }
    let pick = [
        (&["silencer", "supress", "suppress", "suppressor", "silencor"][..], "silencer"),
        (&["barrel", "canon"], "barrel"),
        (&["slide"], "slide"),
    ];
    for (w, id) in pick {
        if has(w) {
            return Some(id);
        }
    }
    if has(&["scope", "acog"]) {
        return Some(if has(&["clamps", "clamp", "hold", "mount", "mounts", "rings"]) {
            "scope-mounts"
        } else if has(&["knob", "knobs"]) {
            "scope-knobs"
        } else {
            "scope"
        });
    }
    let pick = [
        (&["sight", "sights", "rearsight", "frontsight", "reticle"][..], "sights"),
        (&["rail"], "rail"),
        (&["upper", "upperrec", "upperbody"], "upper"),
        (&["lower", "lowerrec", "lowerbody"], "lower"),
        (&["magazine", "mag", "clip"], "magazine"),
        (&["ammobox"], "ammo-box"),
        (&["bullet", "bullets", "shell", "shells"], "rounds"),
        (&["buttstock", "stock", "crosse"], "stock"),
        (&["forearm", "handguard", "foregrip", "forend"], "handguard"),
        (&["wood"], "wood"),
        (&["ejector", "ejection"], "ejection-port"),
        (&["cover"], "top-cover"),
        (&["trigger"], "trigger"),
        (&["hammer"], "hammer"),
        (&["bolt"], "bolt"),
        (&["bipod"], "bipod"),
        (&["grip"], "grip"),
        (&["spoon"], "spoon"),
        (&["timer"], "timer"),
        (&["buttons", "keypad"], "keypad"),
        (&["wires"], "wires"),
        (&["shield"], "shield"),
    ];
    for (w, id) in pick {
        if has(w) {
            return Some(id);
        }
    }
    if has(&["handle"]) {
        // (a pistol's handle is its grip; a rifle's may be its carry or charging handle)
        return Some(if shape == Shape::Pistol { "grip" } else { "handle" });
    }
    if has(&["cbase"]) || (shape == Shape::Bomb && has(&["base"])) {
        return Some("case");
    }
    if has(&["receiver", "body", "base"]) {
        return Some(if shape == Shape::Pistol { "frame" } else { "body" });
    }
    if shape == Shape::Grenade && has(&["top"]) {
        return Some("top");
    }
    None
}

/// A model's parts: their ids (NAMES), the textures each is on, and per texture a label per
/// texel (0: none, k: parts[k - 1]).
#[derive(Debug, Clone)]
pub struct PartMap {
    pub parts: Vec<(&'static str, Vec<usize>)>,
    pub labels: Vec<Vec<u8>>,
}

impl PartMap {
    /// The label of a part by its id or its name ("grip", "Grip", "upper receiver").
    pub fn find(&self, part: &str) -> Option<u8> {
        let p = part.trim().to_ascii_lowercase();
        self.parts.iter().position(|(id, _)| *id == p || name_of(id).eq_ignore_ascii_case(&p)).map(|i| i as u8 + 1)
    }

    /// For the page and agents: [{id, name, textures}].
    pub fn json(&self) -> Value {
        Value::Array(self.parts.iter().map(|(id, t)| json!({"id": id, "name": name_of(id), "textures": t})).collect())
    }
}

/// Texel visits allowed per texture when following triangles (× its size), like weaponskins.rs
/// `islands`: a crafted model with huge triangles can't stall the page.
const FILL_BUDGET_X: u64 = 8;
const FILL_BUDGET_MAX: u64 = 16 << 20;
const MAX_TRIS: usize = 200_000;
/// Bins along the gun for its profile.
const NB: usize = 32;

/// A triangle of the model as it stands: its texture, texel corners and points.
struct Tri {
    tex: usize,
    st: [(i32, i32); 3],
    p: [[f32; 3]; 3],
    bones: [usize; 3],
}

fn triangles(m: &mdl::Model) -> Vec<Tri> {
    let mats = mdl::bone_matrices(&m.bones, &m.rest());
    let mut out = Vec::new();
    for bp in &m.bodyparts {
        for sm in &bp.models {
            for mesh in &sm.meshes {
                let Some(ti) = m.texture_for(0, mesh.skin_ref) else { continue };
                for t in &mesh.tris {
                    if out.len() >= MAX_TRIS {
                        return out;
                    }
                    let bone = |c: &mdl::Corner| sm.vert_bone.get(c.vert as usize).copied().unwrap_or(0) as usize;
                    let at = |c: &mdl::Corner| {
                        let v = sm.verts.get(c.vert as usize).copied().unwrap_or([0.0; 3]);
                        mats.get(bone(c)).map(|mt| mdl::transform(mt, v)).unwrap_or(v)
                    };
                    out.push(Tri { tex: ti, st: t.map(|c| (c.s as i32, c.t as i32)), p: [at(&t[0]), at(&t[1]), at(&t[2])], bones: [bone(&t[0]), bone(&t[1]), bone(&t[2])] });
                }
            }
        }
    }
    out
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt();
    if l > 1e-9 { [a[0] / l, a[1] / l, a[2] / l] } else { [1.0, 0.0, 0.0] }
}
fn area(p: &[[f32; 3]; 3]) -> f32 {
    let c = cross(sub(p[1], p[0]), sub(p[2], p[0]));
    0.5 * dot(c, c).sqrt() + 1e-6
}
fn mat_vec(m: &[[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
}
/// The main direction of a symmetric 3×3 matrix (power iteration), `not` taken out each step.
fn main_axis(m: &[[f32; 3]; 3], start: [f32; 3], not: Option<[f32; 3]>) -> [f32; 3] {
    let strip = |v: [f32; 3]| match not {
        Some(n) => {
            let d = dot(v, n);
            [v[0] - n[0] * d, v[1] - n[1] * d, v[2] - n[2] * d]
        }
        None => v,
    };
    let mut v = unit(strip(start));
    for _ in 0..64 {
        let w = strip(mat_vec(m, v));
        if dot(w, w) < 1e-18 {
            break;
        }
        v = unit(w);
    }
    v
}
fn pct(v: &[f32], q: f32) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    s[((s.len() as f32 * q) as usize).min(s.len() - 1)]
}

/// The gun in its own frame: along it (0 at the back, 1 at the muzzle), up and to the side, in
/// gun lengths; and its profile along it.
struct Frame {
    shape: Shape,
    c: [f32; 3],
    l: [f32; 3],
    u: [f32; 3],
    lo: f32,
    n: f32,
    flip_l: bool,
    flip_u: bool,
    /// the body's height (gun lengths), its top line, where the barrel starts
    b: f32,
    r: f32,
    barrel_u: f32,
    /// the runs that hang below the body: (from, to) along the gun, back to front
    runs: Vec<(f32, f32)>,
    scope: bool,
    front_top: f32,
    front_bot: f32,
}

impl Frame {
    fn new(tris: &[&Tri], shape: Shape) -> Option<Frame> {
        if tris.is_empty() {
            return None;
        }
        // the middle, and the mass's main axis (a start for the edges')
        let (mut c, mut wsum) = ([0.0f32; 3], 0.0f32);
        for t in tris {
            let a = area(&t.p);
            for k in 0..3 {
                c[k] += (t.p[0][k] + t.p[1][k] + t.p[2][k]) / 3.0 * a;
            }
            wsum += a;
        }
        c = c.map(|x| x / wsum);
        let mut cov = [[0.0f32; 3]; 3];
        let mut edges = [[0.0f32; 3]; 3];
        for t in tris {
            let a = area(&t.p);
            let m = sub([(t.p[0][0] + t.p[1][0] + t.p[2][0]) / 3.0, (t.p[0][1] + t.p[1][1] + t.p[2][1]) / 3.0, (t.p[0][2] + t.p[1][2] + t.p[2][2]) / 3.0], c);
            for (i, row) in cov.iter_mut().enumerate() {
                for (j, x) in row.iter_mut().enumerate() {
                    *x += m[i] * m[j] * a / wsum;
                }
            }
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let d = sub(t.p[b], t.p[a]);
                let len = dot(d, d).sqrt();
                if len < 1e-6 {
                    continue;
                }
                for (i, row) in edges.iter_mut().enumerate() {
                    for (j, x) in row.iter_mut().enumerate() {
                        *x += d[i] * d[j] / len;
                    }
                }
            }
        }
        let mass = main_axis(&cov, [1.0, 0.31, 0.17], None);
        // (a gun's slide, barrel and body run along its bore: its edges' direction)
        let l = main_axis(&edges, mass, None);
        let u = main_axis(&cov, cross(l, [0.29, 0.53, 0.79]), Some(l));
        let s = cross(l, u);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for t in tris {
            for p in t.p {
                let d = dot(sub(p, c), l);
                lo = lo.min(d);
                hi = hi.max(d);
            }
        }
        let n = (hi - lo).max(1e-3);
        // samples over every triangle: (along, up, side)
        let mut sm: Vec<[f32; 3]> = Vec::with_capacity(tris.len() * 45);
        const K: usize = 8;
        for t in tris {
            for i in 0..=K {
                for j in 0..=K - i {
                    let (a, b) = (i as f32 / K as f32, j as f32 / K as f32);
                    let cc = 1.0 - a - b;
                    let p: [f32; 3] = std::array::from_fn(|k| a * t.p[0][k] + b * t.p[1][k] + cc * t.p[2][k]);
                    let d = sub(p, c);
                    sm.push([(dot(d, l) - lo) / n, dot(d, u) / n, dot(d, s) / n]);
                }
            }
        }
        // the muzzle is the thinner end (a knife: its blade is the flatter end)
        let ends = |sel: &dyn Fn(f32) -> bool, height: bool| {
            let (mut h0, mut h1, mut w0, mut w1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
            for x in sm.iter().filter(|x| sel(x[0])) {
                h0 = h0.min(x[1]);
                h1 = h1.max(x[1]);
                w0 = w0.min(x[2]);
                w1 = w1.max(x[2]);
            }
            if h0 > h1 { 0.0 } else if height { (h1 - h0) + (w1 - w0) } else { w1 - w0 }
        };
        let flip_l = if shape == Shape::Knife { ends(&|x| x > 0.7, false) > ends(&|x| x < 0.3, false) } else { ends(&|x| x > 0.9, true) > ends(&|x| x < 0.1, true) };
        if flip_l {
            for x in sm.iter_mut() {
                *x = [1.0 - x[0], x[1], -x[2]];
            }
        }
        // down is where the long things hang (the grip, the magazine)
        let mean = sm.iter().map(|x| x[1]).sum::<f32>() / sm.len() as f32;
        let skew: f32 = sm.iter().map(|x| (x[1] - mean).powi(3)).sum();
        let flip_u = skew > 0.0;
        if flip_u {
            for x in sm.iter_mut() {
                *x = [x[0], -x[1], -x[2]];
            }
        }
        // the profile
        let (mut top, mut bot) = ([f32::MIN; NB], [f32::MAX; NB]);
        for x in &sm {
            let b = ((x[0] * NB as f32) as isize).clamp(0, NB as isize - 1) as usize;
            top[b] = top[b].max(x[1]);
            bot[b] = bot[b].min(x[1]);
        }
        for b in 0..NB {
            if top[b] == f32::MIN {
                (top[b], bot[b]) = if b > 0 { (top[b - 1], bot[b - 1]) } else { (0.0, 0.0) };
            }
        }
        let e: Vec<f32> = (0..NB).map(|b| top[b] - bot[b]).collect();
        let bin = |f: f32| (f * NB as f32) as usize;
        let body = pct(&e[bin(0.1)..bin(0.75)], 0.3).max(0.02);
        let r = pct(&top[bin(0.2)..bin(0.8)], 0.3);
        // the barrel: the thin front (a front sight or a muzzle at the very tip allowed)
        let mut b = NB - 1;
        let mut skip = 2;
        while b > NB / 2 {
            if e[b] < 0.6 * body {
                b -= 1;
            } else if skip > 0 && b >= NB - 3 {
                skip -= 1;
                b -= 1;
            } else {
                break;
            }
        }
        let barrel_u = if b < NB - 3 { (b + 1) as f32 / NB as f32 } else { 1.0 };
        // what hangs below the body, in runs along the gun (a run with a dip in its middle is two:
        // the grip and the magazine with the trigger guard between)
        let depth: Vec<f32> = (0..NB).map(|b| r - bot[b]).collect();
        let mut runs: Vec<(usize, usize)> = Vec::new();
        for b in 0..NB {
            if depth[b] > 1.6 * body && b as f32 / NB as f32 >= 0.12 {
                match runs.last_mut() {
                    Some(last) if b - last.1 <= 1 => last.1 = b,
                    _ => runs.push((b, b)),
                }
            }
        }
        let mut split = Vec::new();
        for (r0, r1) in runs {
            let mut cut = None;
            if r1 - r0 >= 4 {
                for b in r0 + 1..r1 {
                    let left = depth[r0..b].iter().cloned().fold(f32::MIN, f32::max);
                    let right = depth[b + 1..=r1].iter().cloned().fold(f32::MIN, f32::max);
                    if depth[b] < left.min(right) * 0.8 && cut.is_none_or(|k: usize| depth[b] < depth[k]) {
                        cut = Some(b);
                    }
                }
            }
            match cut {
                Some(k) => split.extend([(r0, k - 1), (k + 1, r1)]),
                None => split.push((r0, r1)),
            }
        }
        let runs: Vec<(f32, f32)> = split.into_iter().filter(|(a, b)| b > a || shape == Shape::Pistol).map(|(a, b)| (a as f32 / NB as f32, (b + 1) as f32 / NB as f32)).collect();
        let scope = (0..NB).filter(|&b| top[b] > r + 0.5 * body).count() as f32 / NB as f32 > 0.2;
        let front_top = pct(&top[bin(0.6)..bin(0.95)], 0.5);
        let front_bot = pct(&bot[bin(0.6)..bin(0.95)], 0.5);
        Some(Frame { shape, c, l, u, lo, n, flip_l, flip_u, b: body, r, barrel_u, runs, scope, front_top, front_bot })
    }

    /// A point of the model: along the gun and up.
    fn at(&self, p: [f32; 3]) -> (f32, f32) {
        let d = sub(p, self.c);
        let along = (dot(d, self.l) - self.lo) / self.n;
        let up = dot(d, self.u) / self.n;
        (if self.flip_l { 1.0 - along } else { along }, if self.flip_u { -up } else { up })
    }

    /// The part a point of the model is on.
    fn part(&self, p: [f32; 3]) -> &'static str {
        let (u, h) = self.at(p);
        let (r, b) = (self.r, self.b);
        match self.shape {
            Shape::Knife => return if u > 0.45 { "blade" } else { "handle" },
            Shape::Grenade => return if u > 0.78 { "top" } else { "body" },
            Shape::Bomb => return "case",
            Shape::Shield => return "shield",
            Shape::Pistol => {
                if h > self.front_top - 0.55 * (self.front_top - self.front_bot) {
                    return "slide";
                }
                let grip_end = self.runs.first().map(|r| r.1).unwrap_or(0.45);
                return if h < self.front_bot - 0.01 && u < grip_end + 0.03 { "grip" } else { "frame" };
            }
            _ => {}
        }
        let bull = self.shape == Shape::Bullpup;
        let runs = &self.runs;
        let grip = if bull && runs.len() > 1 { runs.get(1) } else { runs.first() };
        let mag = if runs.len() > 1 { if bull { runs.first() } else { runs.get(1) } } else { None };
        if h < r - 1.2 * b {
            if let Some(g) = grip {
                let d = |x: &(f32, f32)| if x.0 <= u && u <= x.1 { 0.0 } else { (u - x.0).abs().min((u - x.1).abs()) };
                let (near, is_grip) = match mag {
                    Some(m) if d(m) < d(g) => (m, false),
                    _ => (g, true),
                };
                if d(near) < 0.12 {
                    return if is_grip { "grip" } else { "magazine" };
                }
            }
        }
        if h > r + 0.5 * b {
            // (a long one on a gun that has a scope; a rifle's carry handle or rear sight is sights)
            return if self.scope && matches!(self.shape, Shape::Sniper | Shape::Bullpup | Shape::Other) { "scope" } else { "sights" };
        }
        if u >= self.barrel_u {
            return "barrel";
        }
        let back = if bull { mag } else { grip };
        if back.is_some_and(|x| u < x.0 - 0.02) {
            return "stock";
        }
        let front = mag.or(grip).map(|x| x.1).unwrap_or(0.5).max(grip.map(|x| x.1).unwrap_or(0.0));
        if u > front + 0.03 {
            return "handguard";
        }
        "body"
    }
}

/// A player model's hit group of a bone: its own hit box's, else its parent's (fingers: the
/// arm's), else none (0).
fn hit_groups(m: &mdl::Model) -> Vec<i32> {
    let mut g = vec![0; m.bones.len()];
    for (i, b) in m.bones.iter().enumerate() {
        g[i] = match m.hitboxes.iter().find(|(bone, _)| *bone == i) {
            Some((_, grp)) => *grp,
            None if b.parent >= 0 => g.get(b.parent as usize).copied().unwrap_or(0),
            None => 0,
        };
    }
    g
}

fn group_part(g: i32) -> &'static str {
    match g {
        1 => "head",
        2 => "chest",
        3 => "stomach",
        4 | 5 => "arms",
        6 | 7 => "legs",
        _ => "body",
    }
}

/// Visits the texels a triangle draws (texel centers inside it, and its corners), with the
/// triangle's own weights there (for its point on the model).
fn each_texel(w: i32, h: i32, st: &[(i32, i32); 3], budget: &mut u64, mut put: impl FnMut(usize, [f32; 3])) {
    let (xs, ys) = (st.map(|c| c.0), st.map(|c| c.1));
    let (x0, x1) = (*xs.iter().min().unwrap(), *xs.iter().max().unwrap());
    let (y0, y1) = (*ys.iter().min().unwrap(), *ys.iter().max().unwrap());
    let at = |x: i32, y: i32| (y.rem_euclid(h) * w + x.rem_euclid(w)) as usize;
    let (a, b, c) = (st[0], st[1], st[2]);
    let den = ((b.1 - c.1) * (a.0 - c.0) + (c.0 - b.0) * (a.1 - c.1)) as f32;
    let area = (x1 - x0 + 1) as u64 * (y1 - y0 + 1) as u64;
    if den.abs() > 1e-6 && area <= *budget {
        *budget -= area;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let l1 = ((b.1 - c.1) as f32 * (px - c.0 as f32) + (c.0 - b.0) as f32 * (py - c.1 as f32)) / den;
                let l2 = ((c.1 - a.1) as f32 * (px - c.0 as f32) + (a.0 - c.0) as f32 * (py - c.1 as f32)) / den;
                let l3 = 1.0 - l1 - l2;
                if l1 >= -1e-4 && l2 >= -1e-4 && l3 >= -1e-4 {
                    put(at(x, y), [l1, l2, l3]);
                }
            }
        }
    }
    let third = 1.0 / 3.0;
    for (k, p) in st.iter().enumerate() {
        let mut wts = [0.1; 3];
        wts[k] = 0.8;
        put(at(p.0, p.1), if den.abs() > 1e-6 { wts } else { [third; 3] });
    }
}

/// The parts of a model (see the module notes).
pub fn part_map(m: &mdl::Model, shape: Shape) -> PartMap {
    let tris = triangles(m);
    let named: Vec<Option<&'static str>> = m.textures.iter().map(|t| named_part(&t.name, shape)).collect();
    // (the hands skin: only the hand textures are its)
    let skip = |ti: usize| shape == Shape::Hands && !ws::is_hand_texture(&m.textures[ti].name);
    // the gun's frame from all of it but the hands
    let gun: Vec<&Tri> = tris.iter().filter(|t| !ws::is_hand_texture(&m.textures[t.tex].name)).collect();
    let frame = match shape {
        Shape::Player | Shape::Hands => None,
        _ => Frame::new(&gun, shape),
    };
    let groups = if shape == Shape::Player { hit_groups(m) } else { Vec::new() };
    let mut ids: Vec<&'static str> = Vec::new();
    let mut id_of = |p: &'static str| -> u8 {
        match ids.iter().position(|x| *x == p) {
            Some(i) => i as u8 + 1,
            None => {
                ids.push(p);
                ids.len() as u8
            }
        }
    };
    let mut labels: Vec<Vec<u8>> = m.textures.iter().map(|t| vec![0u8; (t.width * t.height) as usize]).collect();
    for (ti, t) in m.textures.iter().enumerate() {
        if skip(ti) {
            continue;
        }
        if let Some(p) = named[ti] {
            // the whole texture: what no triangle draws too (the game's filtering reads past edges)
            if tris.iter().any(|x| x.tex == ti) {
                let k = id_of(p);
                labels[ti].iter_mut().for_each(|l| *l = k);
            }
            continue;
        }
        let (w, h) = (t.width as i32, t.height as i32);
        let mut budget = (FILL_BUDGET_X * t.width as u64 * t.height as u64).min(FILL_BUDGET_MAX);
        let lab = &mut labels[ti];
        for x in tris.iter().filter(|x| x.tex == ti) {
            let whole: Option<&'static str> = match (&frame, shape) {
                (_, Shape::Player) => {
                    // the bone most of its corners are on
                    let g = x.bones.map(|b| groups.get(b).copied().unwrap_or(0));
                    Some(group_part(if g[1] == g[2] { g[1] } else { g[0] }))
                }
                (None, _) => Some("other"),
                _ => None,
            };
            let mut put = |i: usize, wts: [f32; 3]| {
                let p = match whole {
                    Some(p) => p,
                    None => {
                        let pt: [f32; 3] = std::array::from_fn(|k| wts[0] * x.p[0][k] + wts[1] * x.p[1][k] + wts[2] * x.p[2][k]);
                        frame.as_ref().map(|f| f.part(pt)).unwrap_or("other")
                    }
                };
                lab[i] = id_of(p);
            };
            each_texel(w, h, &x.st, &mut budget, &mut put);
        }
        // two texels of padding into what nothing draws (filtering reads them at the edges)
        for _ in 0..2 {
            let prev = lab.clone();
            for y in 0..h {
                for xx in 0..w {
                    let i = (y * w + xx) as usize;
                    if prev[i] != 0 {
                        continue;
                    }
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (nx, ny) = (xx + dx, y + dy);
                        if nx >= 0 && ny >= 0 && nx < w && ny < h && prev[(ny * w + nx) as usize] != 0 {
                            lab[i] = prev[(ny * w + nx) as usize];
                            break;
                        }
                    }
                }
            }
        }
    }
    // in the page's order, numbered again
    let mut order: Vec<usize> = (0..ids.len()).collect();
    order.sort_by_key(|&i| NAMES.iter().position(|(k, _)| *k == ids[i]).unwrap_or(usize::MAX));
    let mut renum = vec![0u8; ids.len() + 1];
    for (new, &old) in order.iter().enumerate() {
        renum[old + 1] = new as u8 + 1;
    }
    for lab in labels.iter_mut() {
        lab.iter_mut().for_each(|l| *l = renum[*l as usize]);
    }
    let parts = order
        .iter()
        .enumerate()
        .map(|(new, &old)| (ids[old], labels.iter().enumerate().filter(|(_, l)| l.contains(&(new as u8 + 1))).map(|(i, _)| i).collect()))
        .collect();
    PartMap { parts, labels }
}

// ---- the recolor ------------------------------------------------------------------------------

pub fn rgb_hsl(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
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

pub fn hsl_rgb(h: f32, s: f32, l: f32) -> [u8; 3] {
    let h = (h.rem_euclid(360.0)) / 360.0;
    let l = l.clamp(0.0, 1.0);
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

pub fn hex(c: &str) -> Option<[u8; 3]> {
    let c = c.trim().strip_prefix('#').unwrap_or(c.trim());
    if c.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(c, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    /// the color's hue and saturation, each texel's own lightness
    Tint,
    /// turned round the color wheel (`hue` degrees): colored areas change, gray stays gray
    Hue,
    /// the color itself, each texel as much lighter or darker than the part's average as before
    Color,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recolor {
    pub mode: Mode,
    pub color: [u8; 3],
    pub hue: f32,
    /// 0..1: how much of the change
    pub amount: f32,
}

impl Recolor {
    /// From an agent's or the page's words: mode tint|hue|color, color "#rrggbb", hue degrees,
    /// amount 0..100 (100 when left out).
    pub fn from_json(v: &Value) -> Result<Recolor, String> {
        let mode = match v["mode"].as_str().unwrap_or("tint") {
            "tint" => Mode::Tint,
            "hue" => Mode::Hue,
            "color" => Mode::Color,
            _ => return Err(crate::i18n::Msg::new("tools.skinParts.recolorModeTintHue", "The recolor mode is tint, hue or color.").en().into()),
        };
        let color = match v["color"].as_str() {
            Some(c) => hex(c).ok_or_else(|| crate::i18n::Msg::new("tools.skinParts.isntColorRrggbb", "That isn't a color (#rrggbb).").en())?,
            None if mode == Mode::Hue => [255, 0, 0],
            None => return Err(crate::i18n::Msg::new("tools.skinParts.sayColorRrggbb", "Say the color (#rrggbb).").en().into()),
        };
        let hue = v["hue"].as_f64().unwrap_or(0.0);
        if !(-360.0..=360.0).contains(&hue) {
            return Err(crate::i18n::Msg::new("tools.skinParts.hueTurnDegrees", "The hue turn is -360 to 360 degrees.").en().into());
        }
        if mode == Mode::Hue && hue == 0.0 {
            return Err(crate::i18n::Msg::new("tools.skinParts.sayHowFarTurn", "Say how far to turn the hue (-180 to 180 degrees).").en().into());
        }
        let amount = v["amount"].as_f64().unwrap_or(100.0);
        if !(0.0..=100.0).contains(&amount) {
            return Err(crate::i18n::Msg::new("tools.skinParts.amount", "The amount is 0 to 100.").en().into());
        }
        Ok(Recolor { mode, color, hue: hue as f32, amount: amount as f32 / 100.0 })
    }
}

/// How much of a part's light and dark (around its average `mean`, from `lo` to `hi`) a Color
/// recolor keeps around the color's lightness `to`: all of it when it fits, else squeezed to
/// fit, never under half (paint.ts `contrast`).
pub fn contrast(mean: f32, lo: f32, hi: f32, to: f32) -> f32 {
    let mut k: f32 = 1.0;
    if mean - lo > 1e-4 {
        k = k.min(to / (mean - lo));
    }
    if hi - mean > 1e-4 {
        k = k.min((1.0 - to) / (hi - mean));
    }
    k.max(0.5)
}

/// Recolors one part's texels of an RGBA texture (see-through texels stay as they are).
pub fn recolor(rgba: &mut [u8], labels: &[u8], part: u8, r: &Recolor) -> usize {
    let n = rgba.len() / 4;
    let list: Vec<usize> = (0..n).filter(|&i| labels.get(i) == Some(&part) && rgba[i * 4 + 3] != 0).collect();
    // (Color: the part's average lightness, so its detail stays as lighter and darker than that;
    // squeezed, down to half, when the color is too dark or light for all of it to fit)
    let (mut sum, mut count, mut lmin, mut lmax) = (0.0f32, 0usize, 1.0f32, 0.0f32);
    if r.mode == Mode::Color {
        for &i in &list {
            let l = rgb_hsl(rgba[i * 4] as f32, rgba[i * 4 + 1] as f32, rgba[i * 4 + 2] as f32).2;
            sum += l;
            count += 1;
            lmin = lmin.min(l);
            lmax = lmax.max(l);
        }
    }
    let mean = if count > 0 { sum / count as f32 } else { 0.5 };
    let (ch, cs, cl) = rgb_hsl(r.color[0] as f32, r.color[1] as f32, r.color[2] as f32);
    let squeeze = contrast(mean, lmin, lmax, cl);
    let mut changed = 0;
    for &i in &list {
        let px = [rgba[i * 4], rgba[i * 4 + 1], rgba[i * 4 + 2]];
        let to = match r.mode {
            Mode::Tint => colorize(px, r.color),
            Mode::Hue => {
                let (h, s, l) = rgb_hsl(px[0] as f32, px[1] as f32, px[2] as f32);
                hsl_rgb(h + r.hue, s, l)
            }
            Mode::Color => {
                let (_, _, l) = rgb_hsl(px[0] as f32, px[1] as f32, px[2] as f32);
                hsl_rgb(ch, cs, cl + (l - mean) * squeeze)
            }
        };
        for k in 0..3 {
            rgba[i * 4 + k] = (px[k] as f32 + (to[k] as f32 - px[k] as f32) * r.amount).round().clamp(0.0, 255.0) as u8;
        }
        changed += 1;
    }
    changed
}

/// Recolors a part of a weapon's (or player model's) models and saves it as a skin: a new one
/// (`name`), or the saved skin `id`, where the part goes over what that skin already did.
/// `slot`: one model (v, p, w, m), else every model of the target that has the part.
pub fn recolor_part(g: &crate::game::Game, req: &Value) -> Result<Value, String> {
    let part = req["part"].as_str().map(str::trim).filter(|p| !p.is_empty()).ok_or_else(|| crate::i18n::Msg::new("tools.skinParts.sayWhichPartId", "Say which part (its id or name: grip, barrel, slide...).").en())?;
    let how = Recolor::from_json(req)?;
    let slot = req["slot"].as_str().filter(|s| !s.is_empty());
    // the skin to change, or a new one
    let mut skin = match req["id"].as_str().filter(|s| !s.is_empty()) {
        Some(id) => {
            let mut s = ws::read_skin(&ws::skin_path(g, id)?)?;
            s["id"] = json!(id);
            if let Some(w) = req["weapon"].as_str().filter(|w| !w.is_empty() && *w != s["weapon"].as_str().unwrap_or("")) {
                return Err(crate::i18n::Msg::new("tools.skinParts.skinNot", "That skin is for {{skin}}, not {{weapon}}.").arg("skin", ws::target_label(s["weapon"].as_str().unwrap_or(""))).arg("weapon", ws::target_label(w)).en());
            }
            if let Some(n) = req["name"].as_str().filter(|n| !n.trim().is_empty()) {
                s["name"] = json!(n.trim());
            }
            s
        }
        None => {
            let weapon = req["weapon"].as_str().filter(|w| !w.is_empty()).ok_or_else(|| crate::i18n::Msg::new("tools.skinParts.sayWeaponAkDeagle", "Say the weapon (ak47, deagle, player:gign, hands...) or the skin's id.").en())?;
            ws::target_of(weapon).ok_or_else(|| crate::i18n::Msg::new("tools.skinParts.isntSomethingSkinStudio", "That isn't something Skin Studio can skin.").en())?;
            let name = req["name"].as_str().map(str::trim).filter(|n| !n.is_empty()).ok_or_else(|| crate::i18n::Msg::new("tools.skinParts.nameNewSkin", "Name the new skin.").en())?;
            json!({"name": name, "weapon": weapon, "dither": true, "models": []})
        }
    };
    let weapon = skin["weapon"].as_str().unwrap_or("").to_string();
    let models = ws::target_models(g, &weapon).ok_or_else(|| crate::i18n::Msg::new("tools.skinParts.isntYourGame", "That isn't in your game.").en())?;
    let mut changed = Vec::new();
    let mut seen_parts: Vec<&'static str> = Vec::new();
    for (sl, rel, exists) in models {
        if !exists || slot.is_some_and(|s| s != sl) {
            continue;
        }
        let Some(base) = ws::base_file(g, &rel, false) else { continue };
        let Ok(l) = ws::load(&base) else { continue };
        let map = part_map(&l.model, shape_for(Some(g), &rel, Some(&weapon)));
        for (id, _) in &map.parts {
            if !seen_parts.contains(id) {
                seen_parts.push(id);
            }
        }
        let Some(label) = map.find(part) else { continue };
        let pi = label as usize - 1;
        // this model's entry in the skin
        let list = skin["models"].as_array_mut().ok_or_else(|| crate::i18n::Msg::new("tools.skinParts.skinDamaged", "That skin is damaged.").en())?;
        let mi = match list.iter().position(|m| m["path"].as_str().is_some_and(|p| p.eq_ignore_ascii_case(&rel))) {
            Some(i) => i,
            None => {
                list.push(json!({"slot": sl, "path": rel, "textures": [], "layers": []}));
                list.len() - 1
            }
        };
        let mut n = 0;
        for &ti in &map.parts[pi].1 {
            let t = &l.model.textures[ti];
            let texs = list[mi]["textures"].as_array_mut().ok_or_else(|| crate::i18n::Msg::new("tools.skinParts.skinDamaged", "That skin is damaged.").en())?;
            let had = texs.iter().position(|x| x["index"].as_u64() == Some(ti as u64));
            // over what the skin already did to it, else the game's own
            let mut rgba = match had.and_then(|i| texs[i]["png"].as_str()) {
                Some(png) => ws::decode_png(png, t.width, t.height)?.into_raw(),
                None => mdl::texture_rgba(t).pixels,
            };
            if recolor(&mut rgba, &map.labels[ti], label, &how) == 0 {
                continue;
            }
            let entry = json!({"index": ti, "name": t.name, "width": t.width, "height": t.height, "masked": t.flags & mdl::TEX_MASKED != 0, "png": ws::data_png(t.width, t.height, &rgba)?});
            match had {
                Some(i) => texs[i] = entry,
                None => texs.push(entry),
            }
            n += 1;
        }
        if n > 0 {
            changed.push(json!({"slot": sl, "path": rel, "textures": n}));
        }
    }
    if changed.is_empty() {
        let have: Vec<&str> = seen_parts.iter().map(|p| name_of(p)).collect();
        return Err(if have.is_empty() { "That has no model in your game to recolor.".into() } else { format!("No model of it has that part. Its parts: {}.", have.join(", ")) });
    }
    // (a model with nothing in it stays out)
    if let Some(list) = skin["models"].as_array_mut() {
        list.retain(|m| m["textures"].as_array().is_some_and(|t| !t.is_empty()) || m["layers"].as_array().is_some_and(|l| !l.is_empty()));
    }
    let r = ws::save(g, skin)?;
    Ok(json!({"ok": true, "id": r["id"], "reapplied": r["reapplied"], "changed": changed}))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A model made of boxes on one bone: (texture index, min, max); each box's six faces drawn
    /// in its own cell of its texture (cells 8 texels wide, in a row).
    fn boxes_model(textures: &[(&str, u32, u32)], boxes: &[(usize, [f32; 3], [f32; 3])], hitboxes: &[(i32, i32)], bones: &[(&str, i32, [f32; 3])]) -> mdl::Model {
        mdl::Model::parse(boxes_bytes(textures, boxes, hitboxes, bones)).expect("the test model")
    }
    fn boxes_bytes(textures: &[(&str, u32, u32)], boxes: &[(usize, [f32; 3], [f32; 3])], hitboxes: &[(i32, i32)], bones: &[(&str, i32, [f32; 3])]) -> Vec<u8> {
        let mut b = vec![0u8; 244];
        b[0..4].copy_from_slice(b"IDST");
        b[4..8].copy_from_slice(&10i32.to_le_bytes());
        let put = |b: &mut Vec<u8>, at: usize, v: i32| b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        let bone_at = b.len();
        let bones: Vec<(&str, i32, [f32; 3])> = if bones.is_empty() { vec![("root", -1, [0.0; 3])] } else { bones.to_vec() };
        for (name, parent, pos) in &bones {
            let mut rec = vec![0u8; 112];
            rec[..name.len()].copy_from_slice(name.as_bytes());
            rec[32..36].copy_from_slice(&parent.to_le_bytes());
            for k in 0..3 {
                rec[64 + k * 4..68 + k * 4].copy_from_slice(&pos[k].to_le_bytes());
                rec[88 + k * 4..92 + k * 4].copy_from_slice(&1.0f32.to_le_bytes());
            }
            b.extend(rec);
        }
        put(&mut b, 140, bones.len() as i32);
        put(&mut b, 144, bone_at as i32);
        if !hitboxes.is_empty() {
            let at = b.len();
            for (bone, group) in hitboxes {
                let mut rec = vec![0u8; 32];
                rec[0..4].copy_from_slice(&bone.to_le_bytes());
                rec[4..8].copy_from_slice(&group.to_le_bytes());
                b.extend(rec);
            }
            put(&mut b, 156, hitboxes.len() as i32);
            put(&mut b, 160, at as i32);
        }
        let tex_at = b.len();
        let mut data = tex_at + textures.len() * 80;
        for (name, w, h) in textures {
            let mut t = vec![0u8; 80];
            t[..name.len()].copy_from_slice(name.as_bytes());
            t[68..72].copy_from_slice(&(*w as i32).to_le_bytes());
            t[72..76].copy_from_slice(&(*h as i32).to_le_bytes());
            t[76..80].copy_from_slice(&(data as i32).to_le_bytes());
            data += (w * h) as usize + 768;
            b.extend(t);
        }
        for (_, w, h) in textures {
            b.extend((0..w * h).map(|i| (i % 200) as u8 + 20));
            b.extend((0..768u32).map(|i| (i / 3) as u8));
        }
        put(&mut b, 180, textures.len() as i32);
        put(&mut b, 184, tex_at as i32);
        let skin = b.len();
        for i in 0..textures.len() {
            b.extend((i as u16).to_le_bytes());
        }
        put(&mut b, 192, textures.len() as i32);
        put(&mut b, 196, 1);
        put(&mut b, 200, skin as i32);
        // vertices: 8 corners a box, each on the box's bone (its index in `bones`, else 0)
        let verts_at = b.len();
        for (_, lo, hi) in boxes {
            for k in 0..8 {
                let v = [if k & 1 == 0 { lo[0] } else { hi[0] }, if k & 2 == 0 { lo[1] } else { hi[1] }, if k & 4 == 0 { lo[2] } else { hi[2] }];
                for c in v {
                    b.extend(c.to_le_bytes());
                }
            }
        }
        let vbone_at = b.len();
        for (i, _) in boxes.iter().enumerate() {
            let bone = if bones.len() > 1 { (i % bones.len()) as u8 } else { 0 };
            b.extend([bone; 8]);
        }
        let norm_at = b.len();
        b.extend([0u8; 12]);
        let nbone_at = b.len();
        b.extend([0u8; 4]);
        // one mesh per texture; each face two triangles (strips of 3), in the box's cell
        let faces: [[usize; 4]; 6] = [[0, 1, 3, 2], [4, 5, 7, 6], [0, 1, 5, 4], [2, 3, 7, 6], [0, 2, 6, 4], [1, 3, 7, 5]];
        let mut meshes = Vec::new();
        for ti in 0..textures.len() {
            let at = b.len();
            let mut count = 0;
            for (bi, (bt, _, _)) in boxes.iter().enumerate() {
                if *bt != ti {
                    continue;
                }
                let (cx, cy) = (((bi * 8) % textures[ti].1 as usize) as i16, (((bi * 8) / textures[ti].1 as usize) * 8 % textures[ti].2 as usize) as i16);
                for (fi, f) in faces.iter().enumerate() {
                    // (each face a 1-texel row of its cell's 8×8: s across, t down by face)
                    let corners = [(f[0], 0i16, 0i16), (f[1], 7, 0), (f[2], 7, 1), (f[3], 0, 1)];
                    for tri in [[0, 1, 2], [0, 2, 3]] {
                        b.extend(3i16.to_le_bytes());
                        for k in tri {
                            let (v, s, t) = corners[k];
                            b.extend(((bi * 8 + v) as u16).to_le_bytes());
                            b.extend(0u16.to_le_bytes());
                            b.extend((cx + s).to_le_bytes());
                            b.extend((cy + t + fi as i16).to_le_bytes());
                        }
                        count += 1;
                    }
                }
            }
            b.extend(0i16.to_le_bytes());
            meshes.push((ti, at, count));
        }
        let mesh_at = b.len();
        for (ti, at, count) in &meshes {
            let mut m = vec![0u8; 20];
            m[0..4].copy_from_slice(&(*count as i32).to_le_bytes());
            m[4..8].copy_from_slice(&(*at as i32).to_le_bytes());
            m[8..12].copy_from_slice(&(*ti as i32).to_le_bytes());
            b.extend(m);
        }
        let model_at = b.len();
        let mut md = vec![0u8; 112];
        md[0..4].copy_from_slice(b"body");
        let mi = |md: &mut Vec<u8>, at: usize, v: usize| md[at..at + 4].copy_from_slice(&(v as i32).to_le_bytes());
        mi(&mut md, 72, meshes.len());
        mi(&mut md, 76, mesh_at);
        mi(&mut md, 80, boxes.len() * 8);
        mi(&mut md, 84, vbone_at);
        mi(&mut md, 88, verts_at);
        mi(&mut md, 92, 1);
        mi(&mut md, 96, nbone_at);
        mi(&mut md, 100, norm_at);
        b.extend(md);
        let part_at = b.len();
        let mut p = vec![0u8; 76];
        p[0..4].copy_from_slice(b"main");
        p[64..68].copy_from_slice(&1i32.to_le_bytes());
        p[68..72].copy_from_slice(&1i32.to_le_bytes());
        p[72..76].copy_from_slice(&(model_at as i32).to_le_bytes());
        b.extend(p);
        put(&mut b, 204, 1);
        put(&mut b, 208, part_at as i32);
        let len = b.len() as i32;
        put(&mut b, 72, len);
        b
    }

    /// An AK-like rifle (x along the gun, muzzle at +x, z up), one atlas texture, a box per part.
    fn rifle(tex: &str) -> (mdl::Model, Vec<&'static str>) {
        let (b, parts) = rifle_bytes(tex);
        (mdl::Model::parse(b).expect("the rifle"), parts)
    }
    fn rifle_bytes(tex: &str) -> (Vec<u8>, Vec<&'static str>) {
        let parts = vec!["stock", "body", "grip", "magazine", "handguard", "barrel", "sights"];
        let boxes = vec![
            (0, [0.0, -1.0, -1.5], [9.0, 1.0, 0.5]),      // stock
            (0, [9.0, -1.2, -1.5], [20.0, 1.2, 1.0]),     // body
            (0, [11.0, -0.8, -7.0], [13.0, 0.8, -1.5]),   // grip
            (0, [15.5, -0.8, -8.0], [18.5, 0.8, -1.5]),   // magazine
            (0, [20.0, -0.9, -1.0], [27.0, 0.9, 0.6]),    // handguard
            (0, [27.0, -0.25, -0.25], [36.0, 0.25, 0.25]), // barrel
            (0, [21.0, -0.2, 1.0], [22.0, 0.2, 2.6]),     // a rear sight standing up
        ];
        (boxes_bytes(&[(tex, 64, 64)], &boxes, &[], &[]), parts)
    }

    /// The part label each box's cell got: the middle texel of its bottom face (`top`: its top).
    fn cell_part(map: &PartMap, ti: usize, w: u32, bi: usize) -> &'static str {
        cell_face(map, ti, w, bi, 0)
    }
    fn cell_face(map: &PartMap, ti: usize, w: u32, bi: usize, face: usize) -> &'static str {
        let (cx, cy) = ((bi * 8) % w as usize, (bi * 8) / w as usize * 8 + face);
        let l = map.labels[ti][(cy * w as usize) + cx + 3];
        if l == 0 { "" } else { map.parts[l as usize - 1].0 }
    }

    #[test]
    fn an_atlas_rifle_is_split_by_its_shape() {
        let (m, want) = rifle("ak47_skin.BMP");
        let map = part_map(&m, Shape::Rifle);
        // (the sight's top face: what stands up from the gun)
        let read = |map: &PartMap| -> Vec<&'static str> { (0..want.len()).map(|i| cell_face(map, 0, 64, i, if i == 6 { 1 } else { 0 })).collect() };
        assert_eq!(read(&map), want);
        // turned round (muzzle at -x) and upside down, the same parts
        let (m2, _) = rifle("x.bmp");
        let mut flipped = m2.clone();
        for bp in flipped.bodyparts.iter_mut() {
            for sm in bp.models.iter_mut() {
                for v in sm.verts.iter_mut() {
                    *v = [-v[0], v[1], -v[2]];
                }
            }
        }
        let map2 = part_map(&flipped, Shape::Rifle);
        assert_eq!(read(&map2), want);
        // plain names, in the page's order, each on its texture
        assert_eq!(map.json()[0]["name"], "Barrel");
        assert!(map.parts.iter().all(|(_, t)| t == &vec![0]));
        assert_eq!(map.find("Grip"), map.find("grip"));
        assert!(map.find("slide").is_none());
    }

    #[test]
    fn named_textures_are_their_parts() {
        let shapes = [
            ("barrel.bmp", Shape::Rifle, Some("barrel")),
            ("DE_slide2_eagle.bmp", Shape::Pistol, Some("slide")),
            ("DE_handle.bmp", Shape::Pistol, Some("grip")),
            ("handle.bmp", Shape::Rifle, Some("handle")),
            ("buttstock.bmp", Shape::Rifle, Some("stock")),
            ("glock_mag.bmp", Shape::Pistol, Some("magazine")),
            ("glock_base.bmp", Shape::Pistol, Some("frame")),
            ("lower_body.bmp", Shape::Rifle, Some("lower")),
            ("scope_clamps.bmp", Shape::Rifle, Some("scope-mounts")),
            ("magazine_transp.bmp", Shape::Rifle, Some("magazine")),
            ("SUPRESS.bmp", Shape::Rifle, Some("silencer")),
            ("crosse.bmp", Shape::Rifle, Some("stock")),
            ("mp5clip.bmp", Shape::Rifle, Some("magazine")),
            ("m4a1body.bmp", Shape::Rifle, Some("body")),
            ("c4timer.bmp", Shape::Bomb, Some("timer")),
            ("c4base.bmp", Shape::Bomb, Some("case")),
            ("he_spoon.bmp", Shape::Grenade, Some("spoon")),
            ("he_top.bmp", Shape::Grenade, Some("top")),
            ("view_glove.bmp", Shape::Rifle, Some("gloves")),
            ("view_skin.BMP", Shape::Rifle, Some("skin")),
            ("view_finger.bmp", Shape::Rifle, Some("fingers")),
            ("ak47_skin.BMP", Shape::Rifle, None),
            ("knifeskin.bmp", Shape::Knife, None),
            ("fs1.bmp", Shape::Pistol, None),
            ("sigbody1.bmp", Shape::Rifle, None),
            ("top.bmp", Shape::Rifle, None),
        ];
        for (n, s, want) in shapes {
            assert_eq!(named_part(n, s), want, "{n}");
        }
        // a view model with named textures and hands: each texture whole, the same part merged
        let boxes = vec![(0, [0.0, -1.0, -1.0], [10.0, 1.0, 1.0]), (1, [10.0, -0.3, -0.3], [20.0, 0.3, 0.3]), (2, [12.0, -0.3, -0.3], [19.0, 0.3, 0.3]), (3, [-3.0, 2.0, -2.0], [0.0, 4.0, 0.0])];
        let m = boxes_model(&[("receiver.bmp", 32, 32), ("barrel.bmp", 32, 32), ("barrel2.bmp", 32, 32), ("view_glove.bmp", 32, 32)], &boxes, &[], &[]);
        let map = part_map(&m, Shape::Rifle);
        let ids: Vec<&str> = map.parts.iter().map(|p| p.0).collect();
        assert_eq!(ids, ["barrel", "body", "gloves"]);
        assert_eq!(map.parts[0].1, vec![1, 2]);
        assert!(map.labels[1].iter().all(|l| *l == 1) && map.labels[3].iter().all(|l| *l == 3));
    }

    #[test]
    fn a_player_model_is_split_by_its_hit_boxes() {
        // bones: pelvis (stomach), spine (chest), head, an arm with a hand that has no hit box
        let bones = [("pelvis", -1, [0.0, 0.0, 0.0]), ("spine", 0, [0.0, 0.0, 10.0]), ("head", 1, [0.0, 0.0, 10.0]), ("arm", 1, [0.0, 5.0, 5.0]), ("hand", 3, [0.0, 5.0, 0.0])];
        let boxes: Vec<(usize, [f32; 3], [f32; 3])> = (0..5).map(|i| (0usize, [-1.0, -1.0, -1.0], [1.0 + i as f32 * 0.1, 1.0, 1.0])).collect();
        let m = boxes_model(&[("GIGN_DMBASE2.bmp", 64, 64)], &boxes, &[(0, 3), (1, 2), (2, 1), (3, 4)], &bones);
        let map = part_map(&m, Shape::Player);
        let got: Vec<&str> = (0..5).map(|i| cell_part(&map, 0, 64, i)).collect();
        assert_eq!(got, ["stomach", "chest", "head", "arms", "arms"]);
    }

    #[test]
    fn the_recolor_keeps_detail_and_changes_only_the_part() {
        // two texels of the part (dark and light gray), one of another part, one see-through
        let mut px = vec![60, 60, 60, 255, 180, 180, 180, 255, 100, 100, 100, 255, 50, 50, 50, 0];
        let labels = [1u8, 1, 2, 1];
        let before = px.clone();
        let red = Recolor { mode: Mode::Tint, color: [200, 30, 30], hue: 0.0, amount: 1.0 };
        assert_eq!(recolor(&mut px, &labels, 1, &red), 2);
        assert!(px[0] > px[2] && px[4] > px[6], "red");
        assert!(px[4] as i32 - px[0] as i32 > 60, "the lighter texel stays lighter");
        assert_eq!(px[8..16], before[8..16], "the other part and the see-through texel");
        // Color: the color itself on average (black stays detailed: lighter and darker than it)
        let mut px2 = before.clone();
        let black = Recolor { mode: Mode::Color, color: [20, 20, 20], hue: 0.0, amount: 1.0 };
        recolor(&mut px2, &labels, 1, &black);
        let (l0, l1) = (rgb_hsl(px2[0] as f32, px2[1] as f32, px2[2] as f32).2, rgb_hsl(px2[4] as f32, px2[5] as f32, px2[6] as f32).2);
        assert!(l1 - l0 > 0.15, "the detail stays: {l0} {l1}");
        assert!((l0 + l1) / 2.0 < 0.15 && px2[0] < 40, "dark on average");
        assert_eq!(contrast(0.5, 0.3, 0.7, 0.5), 1.0);
        assert_eq!(contrast(0.5, 0.2, 0.8, 0.05), 0.5);
        // Hue: colored texels turn round, gray stays gray
        let mut px3 = vec![200, 40, 40, 255, 128, 128, 128, 255];
        let turn = Recolor { mode: Mode::Hue, color: [0, 0, 0], hue: 120.0, amount: 1.0 };
        recolor(&mut px3, &[1, 1], 1, &turn);
        assert!(px3[1] > px3[0] && px3[1] > px3[2], "red turned green");
        assert_eq!(px3[4..7], [128, 128, 128]);
        // half the amount: half way
        let mut px4 = vec![100, 100, 100, 255];
        recolor(&mut px4, &[1], 1, &Recolor { mode: Mode::Color, color: [255, 0, 0], hue: 0.0, amount: 0.5 });
        assert!(px4[0] > 100 && px4[0] < 255 && px4[1] < 100);
    }

    #[test]
    fn recolor_requests_are_checked() {
        assert_eq!(Recolor::from_json(&json!({"color": "#ff0000"})).unwrap().mode, Mode::Tint);
        assert_eq!(Recolor::from_json(&json!({"mode": "color", "color": "#00ff00", "amount": 50})).unwrap().amount, 0.5);
        assert!(Recolor::from_json(&json!({"mode": "paint", "color": "#ff0000"})).is_err());
        assert!(Recolor::from_json(&json!({"mode": "tint"})).is_err());
        assert!(Recolor::from_json(&json!({"mode": "tint", "color": "red"})).is_err());
        assert!(Recolor::from_json(&json!({"mode": "hue"})).is_err());
        assert!(Recolor::from_json(&json!({"mode": "hue", "hue": 90})).is_ok());
        assert!(Recolor::from_json(&json!({"color": "#ff0000", "amount": 150})).is_err());
    }

    #[test]
    fn shapes_by_weapon_and_path() {
        assert_eq!(shape_for(None, "models/v_ak47.mdl", None), Shape::Rifle);
        assert_eq!(shape_for(None, "models/p_awp.mdl", Some("awp")), Shape::Sniper);
        assert_eq!(shape_for(None, "models/p_aug.mdl", None), Shape::Bullpup);
        assert_eq!(shape_for(None, "models/w_deagle.mdl", Some("deagle")), Shape::Pistol);
        assert_eq!(shape_for(None, "models/player/gign/gign.mdl", Some("player:gign")), Shape::Player);
        assert_eq!(shape_for(None, "models/v_ak47.mdl", Some("hands")), Shape::Hands);
        assert_eq!(shape_for(None, "models/v_hegrenade.mdl", None), Shape::Grenade);
        assert_eq!(shape_for(None, "models/custom/thing.mdl", None), Shape::Other);
    }

    #[test]
    fn hostile_models_dont_stall() {
        // huge triangles over a big texture: within the budget, every texel still gets a part
        let boxes = vec![(0, [0.0, -1.0, -1.0], [30.0, 1.0, 1.0]), (0, [5.0, -1.0, -9.0], [8.0, 1.0, -1.0])];
        let m = boxes_model(&[("atlas.bmp", 1024, 1024)], &boxes, &[], &[]);
        let t = std::time::Instant::now();
        let map = part_map(&m, Shape::Other);
        assert!(t.elapsed().as_secs() < 5);
        assert!(!map.parts.is_empty());
        // no triangles: no parts
        let empty = boxes_model(&[("atlas.bmp", 16, 16)], &[], &[], &[]);
        assert!(part_map(&empty, Shape::Rifle).parts.is_empty());
    }

    #[test]
    fn recolor_part_saves_a_skin_with_only_that_part_changed() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "skinparts-").unwrap();
        let (hl, app) = (root.join("hl"), root.join("app"));
        std::fs::create_dir_all(hl.join("cstrike/models")).unwrap();
        // the AK-47's first-person and in-hands models: the rifle above (one atlas texture)
        for slot in ["v", "p"] {
            std::fs::write(hl.join(format!("cstrike/models/{slot}_ak47.mdl")), rifle_bytes("ak47_skin.BMP").0).unwrap();
        }
        let g = crate::game::Game::with_app_dir(&hl, "cstrike", &app);
        let (m, _) = rifle("ak47_skin.BMP");
        let map = part_map(&m, Shape::Rifle);
        let grip = map.find("grip").unwrap();
        let orig = mdl::texture_rgba(&m.textures[0]).pixels;
        // a new skin: the grip in gold on both models
        let r = recolor_part(&g, &json!({"weapon": "ak47", "name": "Gold grip", "part": "Grip", "color": "#d4af37"})).unwrap();
        let id = r["id"].as_str().unwrap().to_string();
        assert_eq!(r["changed"].as_array().unwrap().len(), 2, "{r}");
        let skin = ws::read_skin(&ws::skin_path(&g, &id).unwrap()).unwrap();
        assert_eq!(skin["name"], "Gold grip");
        assert_eq!(skin["models"].as_array().unwrap().len(), 2);
        let png = skin["models"][0]["textures"][0]["png"].as_str().unwrap();
        let got = ws::decode_png(png, 64, 64).unwrap().into_raw();
        let (mut grip_changed, mut other_changed) = (0, 0);
        for (i, l) in map.labels[0].iter().enumerate() {
            let diff = got[i * 4..i * 4 + 3] != orig[i * 4..i * 4 + 3];
            if *l == grip && diff {
                grip_changed += 1;
            } else if *l != grip && diff {
                other_changed += 1;
            }
        }
        assert!(grip_changed > 20, "the grip's texels: {grip_changed}");
        assert_eq!(other_changed, 0, "nothing but the grip");
        // the same skin, the barrel too, only on the first-person model (over what it already did)
        let r2 = recolor_part(&g, &json!({"id": id, "part": "barrel", "mode": "color", "color": "#101010", "slot": "v"})).unwrap();
        assert_eq!(r2["id"], json!(id));
        assert_eq!(r2["changed"].as_array().unwrap().len(), 1);
        let skin2 = ws::read_skin(&ws::skin_path(&g, &id).unwrap()).unwrap();
        let got2 = ws::decode_png(skin2["models"][0]["textures"][0]["png"].as_str().unwrap(), 64, 64).unwrap().into_raw();
        let barrel = map.find("barrel").unwrap();
        for (i, l) in map.labels[0].iter().enumerate() {
            if *l == grip {
                assert_eq!(got2[i * 4..i * 4 + 4], got[i * 4..i * 4 + 4], "the grip stays gold");
            }
        }
        assert!(map.labels[0].iter().enumerate().any(|(i, l)| *l == barrel && got2[i * 4] < 60), "the barrel is dark");
        // what it can't do says why, and lists the parts there are
        let e = recolor_part(&g, &json!({"weapon": "ak47", "name": "x", "part": "slide", "color": "#ffffff"})).unwrap_err();
        assert!(e.contains("Grip") && e.contains("Barrel"), "{e}");
        assert!(recolor_part(&g, &json!({"weapon": "ak47", "part": "grip", "color": "#ffffff"})).is_err(), "a new skin needs a name");
        assert!(recolor_part(&g, &json!({"weapon": "nope", "name": "x", "part": "grip", "color": "#ffffff"})).is_err());
        assert!(recolor_part(&g, &json!({"id": id, "weapon": "deagle", "part": "grip", "color": "#ffffff"})).is_err(), "another weapon's skin");
        // an earned look (Career's MVP gold trim) recolored stays earned, here and saved from the page
        let earned = json!({"source": "career", "unlock": "mvp_test", "label": "Season MVP: AK-47", "career": "c1"});
        let mut e = skin2.clone();
        e["id"] = json!(id);
        e["earned"] = earned.clone();
        ws::save(&g, e).unwrap();
        recolor_part(&g, &json!({"id": id, "part": "stock", "color": "#ff5fb8"})).unwrap();
        assert_eq!(ws::read_skin(&ws::skin_path(&g, &id).unwrap()).unwrap()["earned"]["unlock"], "mvp_test");
        let mut page = ws::read_skin(&ws::skin_path(&g, &id).unwrap()).unwrap();
        page["id"] = json!(id);
        page.as_object_mut().unwrap().remove("earned");
        ws::save(&g, page).unwrap();
        assert_eq!(ws::read_skin(&ws::skin_path(&g, &id).unwrap()).unwrap()["earned"]["label"], "Season MVP: AK-47");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// With a copy of the game (LS_TEST_GAME = the folder with cstrike, and czero when it's
    /// there): every stock weapon's models get parts, prints them (LS_PARTS_SHOW=1: per model).
    #[test]
    #[ignore]
    fn real_models_get_parts() {
        let Ok(root) = std::env::var("LS_TEST_GAME") else { return };
        let show = std::env::var("LS_PARTS_SHOW").is_ok();
        for game in ["cstrike", "czero"] {
            let dir = std::path::Path::new(&root).join(game).join("models");
            if !dir.is_dir() {
                continue;
            }
            for (w, _) in ws::stock() {
                for s in ["v", "p", "w"] {
                    let p = dir.join(format!("{s}_{w}.mdl"));
                    let Ok(l) = ws::load(&p) else { continue };
                    let t = std::time::Instant::now();
                    let map = part_map(&l.model, shape_of(w));
                    let ms = t.elapsed().as_millis();
                    assert!(!map.parts.is_empty(), "{game} {s}_{w}");
                    assert!(ms < 3000, "{game} {s}_{w}: {ms} ms");
                    if show {
                        eprintln!("{game} {s}_{w} ({ms} ms): {}", map.parts.iter().map(|p| name_of(p.0)).collect::<Vec<_>>().join(", "));
                    }
                }
            }
        }
    }
}
