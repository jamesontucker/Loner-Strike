//! Stickers on a model (Skin Studio 2.0): a picture placed on the model's surface in 3D and
//! baked into the textures under it.
//!
//! A sticker is a box projector: centred on a point of the surface, facing along its normal,
//! `width` × `height` model units, as deep as half its longer side. Every triangle of the model
//! (in the pose the preview shows: sequence 0, frame 0) that faces the sticker and reaches into
//! the box is filled in its texture: each texel inside the triangle (in the texture's own UV
//! space) is a point in 3D, and that point's place in the box picks the sticker's pixel. So a
//! sticker that crosses a UV seam lands on both islands where the surface really is, on as many
//! textures as it covers, and the triangles' back faces and far sides are left alone. A texel or
//! two of padding round what was painted (only into texels no triangle uses) keeps the game's
//! texture filtering from showing a seam line.
//!
//! The stickers make an overlay per texture (straight alpha, the layers composed in order); the
//! saved texture is the painted one with the overlay laid over it, then the 8-bit quantizer
//! (texquant.rs). Masked textures keep their see-through pixels.

use super::mdl;
use image::RgbaImage;

/// A triangle of the posed model in a texture.
#[derive(Debug, Clone, Copy)]
pub struct Tri {
    pub tex: usize,
    /// positions (model space, posed)
    pub p: [[f32; 3]; 3],
    /// texel coordinates (GoldSrc s, t)
    pub uv: [[f32; 2]; 3],
    /// the face's normal (outward: corners are counter-clockwise seen from the front)
    pub n: [f32; 3],
}

/// At most this many triangles are used (a crafted model can't stall the bake).
pub const MAX_TRIS: usize = 200_000;
/// Texel visits allowed per bake: texture area × this, at most `MAX_VISITS` in all.
const VISITS_X: u64 = 16;
const MAX_VISITS: u64 = 8 << 20;
/// A sticker's picture is at most this many pixels a side.
pub const MAX_IMAGE: u32 = 1024;

pub fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norm(a: [f32; 3]) -> Option<[f32; 3]> {
    let l = dot(a, a).sqrt();
    (l > 1e-8 && l.is_finite()).then(|| a.map(|x| x / l))
}

/// The model's triangles in sequence 0 frame 0 (the preview's pose), for the body number's
/// choice of each body part.
pub fn mesh_tris(m: &mdl::Model, body: u32) -> Vec<Tri> {
    let pose = m.pose(0, 0).unwrap_or_else(|_| m.rest());
    let mats = mdl::bone_matrices(&m.bones, &pose);
    let ident: mdl::Mat = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
    let choice = m.body_choice(body);
    let mut out = Vec::new();
    for (pi, part) in m.bodyparts.iter().enumerate() {
        let Some(sm) = part.models.get(choice.get(pi).copied().unwrap_or(0)) else { continue };
        let posed: Vec<[f32; 3]> = sm
            .verts
            .iter()
            .enumerate()
            .map(|(i, v)| mdl::transform(mats.get(sm.vert_bone.get(i).copied().unwrap_or(0) as usize).unwrap_or(&ident), *v))
            .collect();
        for mesh in &sm.meshes {
            let Some(tex) = m.texture_for(0, mesh.skin_ref) else { continue };
            for t in &mesh.tris {
                if out.len() >= MAX_TRIS {
                    return out;
                }
                let (Some(a), Some(b), Some(c)) = (posed.get(t[0].vert as usize), posed.get(t[1].vert as usize), posed.get(t[2].vert as usize)) else { continue };
                let Some(n) = norm(cross(sub(*b, *a), sub(*c, *a))) else { continue };
                out.push(Tri { tex, p: [*a, *b, *c], uv: t.map(|c| [c.s as f32, c.t as f32]), n });
            }
        }
    }
    out
}

/// Where a ray first meets the model's outside (faces turned towards the ray): (distance,
/// point, the face's normal).
pub fn raycast(tris: &[Tri], from: [f32; 3], dir: [f32; 3]) -> Option<(f32, [f32; 3], [f32; 3])> {
    let dir = norm(dir)?;
    let mut best: Option<(f32, [f32; 3], [f32; 3])> = None;
    for t in tris {
        if dot(t.n, dir) >= 0.0 {
            continue;
        }
        // Möller–Trumbore
        let e1 = sub(t.p[1], t.p[0]);
        let e2 = sub(t.p[2], t.p[0]);
        let h = cross(dir, e2);
        let a = dot(e1, h);
        if a.abs() < 1e-9 {
            continue;
        }
        let f = 1.0 / a;
        let s = sub(from, t.p[0]);
        let u = f * dot(s, h);
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let q = cross(s, e1);
        let v = f * dot(dir, q);
        if v < 0.0 || u + v > 1.0 {
            continue;
        }
        let d = f * dot(e2, q);
        if d > 1e-4 && best.is_none_or(|b| d < b.0) {
            best = Some((d, [from[0] + dir[0] * d, from[1] + dir[1] * d, from[2] + dir[2] * d], t.n));
        }
    }
    best
}

/// A sticker's place on the model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub point: [f32; 3],
    /// out of the surface
    pub normal: [f32; 3],
    /// degrees, turning the picture about the normal (counter-clockwise seen from outside)
    pub angle: f32,
    /// model units
    pub width: f32,
    pub height: f32,
    /// flipped left to right
    pub mirror: bool,
    /// 0..1
    pub opacity: f32,
}

/// The projector's axes: right, up (the picture's), forward (= the normal, out of the surface).
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub o: [f32; 3],
    pub r: [f32; 3],
    pub u: [f32; 3],
    pub f: [f32; 3],
    pub w: f32,
    pub h: f32,
    pub depth: f32,
}

/// The projector for a place: "up" is the model's up (+z) laid flat on the surface (+x when the
/// surface faces straight up or down), then turned by the angle.
pub fn frame(p: &Place) -> Option<Frame> {
    let f = norm(p.normal)?;
    if !(p.width > 0.0 && p.height > 0.0 && p.width.is_finite() && p.height.is_finite()) || p.point.iter().any(|x| !x.is_finite()) {
        return None;
    }
    let world_up = if f[2].abs() > 0.95 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] };
    let u0 = norm(sub(world_up, f.map(|x| x * dot(world_up, f))))?;
    let r0 = cross(u0, f);
    let (s, c) = p.angle.to_radians().sin_cos();
    let r = [r0[0] * c + u0[0] * s, r0[1] * c + u0[1] * s, r0[2] * c + u0[2] * s];
    let u = [u0[0] * c - r0[0] * s, u0[1] * c - r0[1] * s, u0[2] * c - r0[2] * s];
    Some(Frame { o: p.point, r, u, f, w: p.width, h: p.height, depth: p.width.max(p.height) * 0.5 })
}

impl Frame {
    /// A point's place in the picture: (0..1 left to right, 0..1 top to bottom, distance along
    /// the normal).
    pub fn project(&self, q: [f32; 3]) -> [f32; 3] {
        let d = sub(q, self.o);
        [dot(d, self.r) / self.w + 0.5, 0.5 - dot(d, self.u) / self.h, dot(d, self.f)]
    }
    /// The picture's corners on the model (for the preview's outline): top left, top right,
    /// bottom right, bottom left.
    pub fn corners(&self) -> [[f32; 3]; 4] {
        let at = |a: f32, b: f32| std::array::from_fn(|i| self.o[i] + self.r[i] * a * self.w + self.u[i] * b * self.h);
        [at(-0.5, 0.5), at(0.5, 0.5), at(0.5, -0.5), at(-0.5, -0.5)]
    }
}

/// A sticker's picture, premultiplied, with smaller copies (each half the last) so a big picture
/// shrunk onto a few texels doesn't shimmer.
pub struct Picture {
    /// premultiplied 8-bit RGBA per level (a 1024² picture with its levels is under 6 MB)
    levels: Vec<(u32, u32, Vec<[u8; 4]>)>,
}

impl Picture {
    pub fn new(img: &RgbaImage) -> Picture {
        let (w, h) = (img.width().max(1), img.height().max(1));
        let base: Vec<[u8; 4]> = img
            .pixels()
            .map(|p| {
                let a = p.0[3] as u32;
                [((p.0[0] as u32 * a + 127) / 255) as u8, ((p.0[1] as u32 * a + 127) / 255) as u8, ((p.0[2] as u32 * a + 127) / 255) as u8, p.0[3]]
            })
            .collect();
        let mut levels = vec![(w, h, base)];
        while levels.len() < 12 {
            let (pw, ph, prev) = levels.last().unwrap();
            if *pw <= 1 && *ph <= 1 {
                break;
            }
            let (nw, nh) = ((pw / 2).max(1), (ph / 2).max(1));
            let mut next = vec![[0u8; 4]; (nw * nh) as usize];
            for y in 0..nh {
                for x in 0..nw {
                    let mut acc = [0u32; 4];
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let (sx, sy) = ((x * 2 + dx).min(pw - 1), (y * 2 + dy).min(ph - 1));
                        let s = prev[(sy * pw + sx) as usize];
                        (0..4).for_each(|c| acc[c] += s[c] as u32);
                    }
                    next[(y * nw + x) as usize] = acc.map(|v| ((v + 2) / 4) as u8);
                }
            }
            levels.push((nw, nh, next));
        }
        Picture { levels }
    }
    pub fn size(&self) -> (u32, u32) {
        (self.levels[0].0, self.levels[0].1)
    }
    /// Bilinear at (a, b) in 0..1, from the level for `shrink` picture pixels per texel;
    /// clear outside.
    pub fn sample(&self, a: f32, b: f32, shrink: f32) -> [f32; 4] {
        if !(0.0..=1.0).contains(&a) || !(0.0..=1.0).contains(&b) {
            return [0.0; 4];
        }
        let lv = if shrink > 1.0 { (shrink.log2().floor() as usize).min(self.levels.len() - 1) } else { 0 };
        let (w, h, px) = &self.levels[lv];
        let (fx, fy) = (a * *w as f32 - 0.5, b * *h as f32 - 0.5);
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - x0, fy - y0);
        let at = |x: f32, y: f32| px[((y.clamp(0.0, *h as f32 - 1.0)) as u32 * w + (x.clamp(0.0, *w as f32 - 1.0)) as u32) as usize].map(|v| v as f32 / 255.0);
        let (p00, p10, p01, p11) = (at(x0, y0), at(x0 + 1.0, y0), at(x0, y0 + 1.0), at(x0 + 1.0, y0 + 1.0));
        std::array::from_fn(|c| (p00[c] * (1.0 - tx) + p10[c] * tx) * (1.0 - ty) + (p01[c] * (1.0 - tx) + p11[c] * tx) * ty)
    }
}

/// A layer: a picture and where it goes.
pub struct Layer<'a> {
    pub picture: &'a Picture,
    pub place: Place,
}

/// One texture's overlay: premultiplied RGBA per texel, and which texels it touched.
#[derive(Clone)]
pub struct Overlay {
    pub width: u32,
    pub height: u32,
    pub px: Vec<[f32; 4]>,
    /// x0, y0, x1, y1 (exclusive) of what was painted
    pub bbox: Option<(u32, u32, u32, u32)>,
}

impl Overlay {
    fn new(w: u32, h: u32) -> Overlay {
        Overlay { width: w, height: h, px: vec![[0.0; 4]; (w * h) as usize], bbox: None }
    }
    fn grow(&mut self, x: u32, y: u32) {
        self.bbox = Some(match self.bbox {
            None => (x, y, x + 1, y + 1),
            Some((a, b, c, d)) => (a.min(x), b.min(y), c.max(x + 1), d.max(y + 1)),
        });
    }
    /// Straight-alpha RGBA bytes of the whole texture.
    pub fn rgba(&self) -> RgbaImage {
        let mut out = RgbaImage::new(self.width, self.height);
        for (i, p) in self.px.iter().enumerate() {
            let a = p[3].clamp(0.0, 1.0);
            let c = |v: f32| if a > 1e-6 { ((v / a).clamp(0.0, 1.0) * 255.0).round() as u8 } else { 0 };
            out.put_pixel(i as u32 % self.width, i as u32 / self.width, image::Rgba([c(p[0]), c(p[1]), c(p[2]), (a * 255.0).round() as u8]));
        }
        out
    }
}

/// Fills `f(x, y, barycentric)` for each texel centre inside a triangle in texel space (a
/// hair of slack so shared edges leave no gaps). Returns texels visited.
fn raster(uv: &[[f32; 2]; 3], w: u32, h: u32, budget: &mut u64, mut f: impl FnMut(u32, u32, [f32; 3])) {
    let [a, b, c] = *uv;
    let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
    if area.abs() < 1e-6 {
        return;
    }
    let lo_x = a[0].min(b[0]).min(c[0]).floor().max(0.0) as u32;
    let lo_y = a[1].min(b[1]).min(c[1]).floor().max(0.0) as u32;
    let hi_x = (a[0].max(b[0]).max(c[0]).ceil().max(0.0) as u32).min(w);
    let hi_y = (a[1].max(b[1]).max(c[1]).ceil().max(0.0) as u32).min(h);
    if hi_x <= lo_x || hi_y <= lo_y {
        return;
    }
    let visits = (hi_x - lo_x) as u64 * (hi_y - lo_y) as u64;
    if visits > *budget {
        *budget = 0;
        return;
    }
    *budget -= visits;
    let eps = -1e-4;
    for y in lo_y..hi_y {
        for x in lo_x..hi_x {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let w0 = ((b[0] - px) * (c[1] - py) - (c[0] - px) * (b[1] - py)) / area;
            let w1 = ((c[0] - px) * (a[1] - py) - (a[0] - px) * (c[1] - py)) / area;
            let w2 = 1.0 - w0 - w1;
            if w0 >= eps && w1 >= eps && w2 >= eps {
                f(x, y, [w0, w1, w2]);
            }
        }
    }
}

/// The faces a sticker paints: those turned towards it at least this much (cosine).
const FACING: f32 = 0.2;
/// Texels of all the textures one bake may paint (each painted texture takes its overlay and one
/// working copy, 32 bytes a texel: 4M texels is 128 MB at most). Stock models use well under 2M.
pub const MAX_OVERLAY_TEXELS: u64 = 4 << 20;

/// The overlays of `layers` on a model's textures (`sizes`: each texture's width and height),
/// None where nothing landed. Refused when the textures they land on are bigger in all than
/// `MAX_OVERLAY_TEXELS` (a crafted model can't make a bake take gigabytes).
pub fn overlays(tris: &[Tri], sizes: &[(u32, u32)], layers: &[Layer]) -> Result<Vec<Option<Overlay>>, String> {
    let mut out: Vec<Option<Overlay>> = vec![None; sizes.len()];
    // one working copy per texture, shared by the layers (cleared over what each painted)
    let mut mine: Vec<Option<Overlay>> = vec![None; sizes.len()];
    let mut taken: u64 = 0;
    let area: u64 = sizes.iter().map(|(w, h)| *w as u64 * *h as u64).sum();
    let mut budget = (area * VISITS_X).min(MAX_VISITS);
    for layer in layers {
        let Some(fr) = frame(&layer.place) else { continue };
        let opacity = layer.place.opacity.clamp(0.0, 1.0);
        if opacity <= 0.0 {
            continue;
        }
        let (pw, ph) = layer.picture.size();
        // this layer alone first (a texel two triangles share takes the stronger), then laid on
        for t in tris {
            let Some(&(w, h)) = sizes.get(t.tex) else { continue };
            if dot(t.n, fr.f) < FACING {
                continue;
            }
            let q = t.p.map(|p| fr.project(p));
            // wholly to one side of the box: skipped
            let out_of = |k: usize, lo: f32, hi: f32| q.iter().all(|v| v[k] < lo) || q.iter().all(|v| v[k] > hi);
            if out_of(0, 0.0, 1.0) || out_of(1, 0.0, 1.0) || out_of(2, -fr.depth, fr.depth) {
                continue;
            }
            // picture pixels per texel over this triangle
            let px_area = ((q[1][0] - q[0][0]) * pw as f32 * (q[2][1] - q[0][1]) * ph as f32 - (q[2][0] - q[0][0]) * pw as f32 * (q[1][1] - q[0][1]) * ph as f32).abs();
            let uv_area = ((t.uv[1][0] - t.uv[0][0]) * (t.uv[2][1] - t.uv[0][1]) - (t.uv[2][0] - t.uv[0][0]) * (t.uv[1][1] - t.uv[0][1])).abs();
            if uv_area < 1e-6 {
                continue;
            }
            let shrink = (px_area / uv_area).sqrt();
            if mine[t.tex].is_none() {
                taken += w as u64 * h as u64;
                if taken > MAX_OVERLAY_TEXELS {
                    return Err(crate::i18n::Msg::new("tools.skins.stickersLandMoreTexture", "The stickers land on more texture than Skin Studio bakes at once (this model's textures are unusually big).").en().into());
                }
                mine[t.tex] = Some(Overlay::new(w, h));
                out[t.tex] = Some(Overlay::new(w, h));
            }
            let Some(ov) = mine[t.tex].as_mut() else { continue };
            raster(&t.uv, w, h, &mut budget, |x, y, bc| {
                let at = |k: usize| q[0][k] * bc[0] + q[1][k] * bc[1] + q[2][k] * bc[2];
                let (mut a, b, d) = (at(0), at(1), at(2));
                if d.abs() > fr.depth {
                    return;
                }
                if layer.place.mirror {
                    a = 1.0 - a;
                }
                let s = layer.picture.sample(a, b, shrink).map(|v| v * opacity);
                if s[3] <= 0.0 {
                    return;
                }
                let i = (y * w + x) as usize;
                if s[3] > ov.px[i][3] {
                    ov.px[i] = s;
                    ov.grow(x, y);
                }
            });
        }
        for (k, m) in mine.iter_mut().enumerate() {
            let Some(m) = m else { continue };
            let Some((x0, y0, x1, y1)) = m.bbox.take() else { continue };
            let Some(o) = out[k].as_mut() else { continue };
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = (y * m.width + x) as usize;
                    let s = std::mem::replace(&mut m.px[i], [0.0; 4]);
                    if s[3] <= 0.0 {
                        continue;
                    }
                    let d = o.px[i];
                    o.px[i] = std::array::from_fn(|c| s[c] + d[c] * (1.0 - s[3]));
                    o.grow(x, y);
                }
            }
        }
    }
    drop(mine);
    // (textures a triangle reached but nothing painted)
    for o in out.iter_mut() {
        if o.as_ref().is_some_and(|o| o.bbox.is_none()) {
            *o = None;
        }
    }
    // padding into the unused texels round what was painted (texture filtering reads them)
    for (k, o) in out.iter_mut().enumerate() {
        let Some(o) = o else { continue };
        let used = coverage(tris, k, o.width, o.height);
        for _ in 0..2 {
            let Some((x0, y0, x1, y1)) = o.bbox else { break };
            let (w, h) = (o.width as i64, o.height as i64);
            let mut add = Vec::new();
            for y in (y0 as i64 - 1).max(0)..(y1 as i64 + 1).min(h) {
                for x in (x0 as i64 - 1).max(0)..(x1 as i64 + 1).min(w) {
                    let i = (y * w + x) as usize;
                    if used[i] || o.px[i][3] > 0.0 {
                        continue;
                    }
                    let mut acc = [0.0f32; 4];
                    let mut n = 0.0;
                    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                        let (nx, ny) = (x + dx, y + dy);
                        if nx < 0 || ny < 0 || nx >= w || ny >= h {
                            continue;
                        }
                        let p = o.px[(ny * w + nx) as usize];
                        if p[3] > 0.0 {
                            (0..4).for_each(|c| acc[c] += p[c]);
                            n += 1.0;
                        }
                    }
                    if n > 0.0 {
                        add.push((x as u32, y as u32, acc.map(|v| v / n)));
                    }
                }
            }
            if add.is_empty() {
                break;
            }
            for (x, y, p) in add {
                o.px[(y * o.width + x) as usize] = p;
                o.grow(x, y);
            }
        }
    }
    Ok(out)
}

/// Which texels of texture `tex` some triangle uses.
fn coverage(tris: &[Tri], tex: usize, w: u32, h: u32) -> Vec<bool> {
    let mut used = vec![false; (w * h) as usize];
    let mut budget = (w as u64 * h as u64 * VISITS_X).min(MAX_VISITS);
    for t in tris.iter().filter(|t| t.tex == tex) {
        raster(&t.uv, w, h, &mut budget, |x, y, _| used[(y * w + x) as usize] = true);
    }
    used
}

/// The overlay laid over a texture's picture (same size). Masked textures keep their
/// see-through pixels see-through.
pub fn bake(base: &mut RgbaImage, o: &Overlay, masked: bool) {
    if base.width() != o.width || base.height() != o.height {
        return;
    }
    for (i, p) in base.pixels_mut().enumerate() {
        let s = o.px[i];
        if s[3] <= 0.0 || (masked && p.0[3] < 128) {
            continue;
        }
        let ba = p.0[3] as f32 / 255.0;
        let out_a = s[3] + ba * (1.0 - s[3]);
        for c in 0..3 {
            let v = s[c] + (p.0[c] as f32 / 255.0) * ba * (1.0 - s[3]);
            p.0[c] = if out_a > 1e-6 { ((v / out_a).clamp(0.0, 1.0) * 255.0).round() as u8 } else { 0 };
        }
        if !masked {
            p.0[3] = (out_a * 255.0).round() as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat square in the plane x = 0 facing +x, mapped onto a 64×64 texture: its left half
    /// on the texture's left half, its right half on the right half (two islands, a seam down
    /// the middle).
    fn wall() -> Vec<Tri> {
        let q = |y0: f32, y1: f32, s0: f32, s1: f32| {
            // corners: (y, z) → (s, t); z up = t down
            let p = |y: f32, z: f32| [0.0, y, z];
            let a = (p(y0, 16.0), [s0, 0.0]);
            let b = (p(y1, 16.0), [s1, 0.0]);
            let c = (p(y1, -16.0), [s1, 64.0]);
            let d = (p(y0, -16.0), [s0, 64.0]);
            let tri = |x: ([f32; 3], [f32; 2]), y: ([f32; 3], [f32; 2]), z: ([f32; 3], [f32; 2])| {
                let n = norm(cross(sub(y.0, x.0), sub(z.0, x.0))).unwrap();
                Tri { tex: 0, p: [x.0, y.0, z.0], uv: [x.1, y.1, z.1], n }
            };
            // facing +x: counter-clockwise seen from +x (where +y is to the right)
            vec![tri(a, d, c), tri(a, c, b)]
        };
        // seen from +x, -y is on the left: the left half is y -16..0, the right half y 0..16
        let mut v = q(-16.0, 0.0, 0.0, 32.0);
        v.extend(q(0.0, 16.0, 32.0, 64.0));
        v
    }

    fn solid(w: u32, h: u32, c: [u8; 4]) -> RgbaImage {
        RgbaImage::from_pixel(w, h, image::Rgba(c))
    }

    #[test]
    fn faces_point_out() {
        for t in wall() {
            assert!(t.n[0] > 0.99, "{:?}", t.n);
        }
    }

    #[test]
    fn frame_axes_are_orthonormal_and_turn() {
        let p = Place { point: [0.0; 3], normal: [1.0, 0.0, 0.0], angle: 0.0, width: 8.0, height: 4.0, mirror: false, opacity: 1.0 };
        let f = frame(&p).unwrap();
        assert!((dot(f.u, [0.0, 0.0, 1.0]) - 1.0).abs() < 1e-5, "up is the model's up");
        assert!(dot(f.r, f.u).abs() < 1e-5 && dot(f.r, f.f).abs() < 1e-5);
        // seen from +x, right is +y
        assert!((f.r[1] - 1.0).abs() < 1e-5, "{:?}", f.r);
        let f90 = frame(&Place { angle: 90.0, ..p }).unwrap();
        // turned a quarter counter-clockwise: right points up
        assert!((f90.r[2] - 1.0).abs() < 1e-5, "{:?}", f90.r);
        // straight up: falls back to +x for up
        let top = frame(&Place { normal: [0.0, 0.0, 1.0], ..p }).unwrap();
        assert!((top.u[0] - 1.0).abs() < 1e-5);
        assert!(frame(&Place { width: 0.0, ..p }).is_none());
        assert!(frame(&Place { normal: [0.0; 3], ..p }).is_none());
    }

    #[test]
    fn projection_maps_the_box() {
        let p = Place { point: [0.0, 0.0, 0.0], normal: [1.0, 0.0, 0.0], angle: 0.0, width: 8.0, height: 4.0, mirror: false, opacity: 1.0 };
        let f = frame(&p).unwrap();
        let c = f.project([0.0, 0.0, 0.0]);
        assert!((c[0] - 0.5).abs() < 1e-6 && (c[1] - 0.5).abs() < 1e-6);
        // top left corner (seen from +x: -y is left, +z up)
        let tl = f.project([0.0, -4.0, 2.0]);
        assert!(tl[0].abs() < 1e-6 && tl[1].abs() < 1e-6, "{tl:?}");
        assert!((f.project([3.0, 0.0, 0.0])[2] - 3.0).abs() < 1e-6);
        let k = f.corners();
        assert!((f.project(k[2])[0] - 1.0).abs() < 1e-5 && (f.project(k[2])[1] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn raycast_hits_the_front() {
        let tris = wall();
        let (d, p, n) = raycast(&tris, [10.0, 4.0, 3.0], [-1.0, 0.0, 0.0]).unwrap();
        assert!((d - 10.0).abs() < 1e-4 && p[0].abs() < 1e-4 && n[0] > 0.99);
        assert!(raycast(&tris, [10.0, 40.0, 3.0], [-1.0, 0.0, 0.0]).is_none());
        // from behind: the wall's back isn't its outside
        assert!(raycast(&tris, [-10.0, 4.0, 3.0], [1.0, 0.0, 0.0]).is_none());
    }

    /// A red sticker across the seam lands on both islands where the wall is, nowhere else.
    #[test]
    fn sticker_crosses_the_seam() {
        let tris = wall();
        let pic = Picture::new(&solid(16, 16, [255, 0, 0, 255]));
        let place = Place { point: [0.0, 0.0, 0.0], normal: [1.0, 0.0, 0.0], angle: 0.0, width: 8.0, height: 8.0, mirror: false, opacity: 1.0 };
        let ov = overlays(&tris, &[(64, 64)], &[Layer { picture: &pic, place }]).unwrap();
        let o = ov[0].as_ref().unwrap();
        let a = |x: u32, y: u32| o.px[(y * 64 + x) as usize][3];
        // 8 units wide on a 32-unit, 64-texel wall: 16 texels, centred on the seam (s = 32)
        assert!(a(31, 32) > 0.99 && a(32, 32) > 0.99, "both sides of the seam");
        assert!(a(25, 32) > 0.99 && a(38, 32) > 0.99);
        assert!(a(20, 32) == 0.0 && a(44, 32) == 0.0, "outside the sticker");
        assert!(a(32, 20) == 0.0 && a(32, 44) == 0.0);
        let (x0, y0, x1, y1) = o.bbox.unwrap();
        assert!(x0 >= 23 && x1 <= 41 && y0 >= 23 && y1 <= 41, "{:?}", o.bbox);
    }

    #[test]
    fn faces_turned_away_are_left_alone() {
        let tris = wall();
        let pic = Picture::new(&solid(4, 4, [0, 255, 0, 255]));
        let place = Place { point: [0.0, 0.0, 0.0], normal: [-1.0, 0.0, 0.0], angle: 0.0, width: 8.0, height: 8.0, mirror: false, opacity: 1.0 };
        assert!(overlays(&tris, &[(64, 64)], &[Layer { picture: &pic, place }]).unwrap()[0].is_none());
        // and a sticker held too far off the surface doesn't reach it
        let far = Place { point: [10.0, 0.0, 0.0], normal: [1.0, 0.0, 0.0], ..place };
        assert!(overlays(&tris, &[(64, 64)], &[Layer { picture: &pic, place: far }]).unwrap()[0].is_none());
    }

    /// Left/right, up/down and the mirror come out the right way round.
    #[test]
    fn orientation_and_mirror() {
        let tris = wall();
        // left half red, right half blue
        let mut img = solid(16, 16, [0, 0, 255, 255]);
        for y in 0..16 {
            for x in 0..8 {
                img.put_pixel(x, y, image::Rgba([255, 0, 0, 255]));
            }
        }
        let pic = Picture::new(&img);
        let place = Place { point: [0.0, 0.0, 0.0], normal: [1.0, 0.0, 0.0], angle: 0.0, width: 16.0, height: 16.0, mirror: false, opacity: 1.0 };
        let ov = overlays(&tris, &[(64, 64)], &[Layer { picture: &pic, place }]).unwrap();
        let o = ov[0].as_ref().unwrap().rgba();
        // the wall's left (seen from the front) is the texture's left
        assert_eq!(o.get_pixel(20, 32).0, [255, 0, 0, 255]);
        assert_eq!(o.get_pixel(44, 32).0, [0, 0, 255, 255]);
        let ov = overlays(&tris, &[(64, 64)], &[Layer { picture: &pic, place: Place { mirror: true, ..place } }]).unwrap();
        let o = ov[0].as_ref().unwrap().rgba();
        assert_eq!(o.get_pixel(20, 32).0, [0, 0, 255, 255]);
        // turned upside down: left and right swap too
        let ov = overlays(&tris, &[(64, 64)], &[Layer { picture: &pic, place: Place { angle: 180.0, ..place } }]).unwrap();
        assert_eq!(ov[0].as_ref().unwrap().rgba().get_pixel(20, 32).0, [0, 0, 255, 255]);
    }

    #[test]
    fn layers_stack_in_order_with_opacity() {
        let tris = wall();
        let red = Picture::new(&solid(4, 4, [255, 0, 0, 255]));
        let white = Picture::new(&solid(4, 4, [255, 255, 255, 255]));
        let place = Place { point: [0.0, -8.0, 0.0], normal: [1.0, 0.0, 0.0], angle: 0.0, width: 8.0, height: 8.0, mirror: false, opacity: 1.0 };
        let ov = overlays(&tris, &[(64, 64)], &[Layer { picture: &red, place }, Layer { picture: &white, place: Place { opacity: 0.5, ..place } }]).unwrap();
        let o = ov[0].as_ref().unwrap();
        let mut base = solid(64, 64, [0, 0, 0, 255]);
        bake(&mut base, o, false);
        // half white over red
        assert_eq!(base.get_pixel(16, 32).0, [255, 128, 128, 255]);
        // untouched elsewhere
        assert_eq!(base.get_pixel(60, 5).0, [0, 0, 0, 255]);
    }

    #[test]
    fn masked_textures_keep_their_holes() {
        let tris = wall();
        let pic = Picture::new(&solid(4, 4, [255, 255, 0, 255]));
        let place = Place { point: [0.0, -8.0, 0.0], normal: [1.0, 0.0, 0.0], angle: 0.0, width: 8.0, height: 8.0, mirror: false, opacity: 1.0 };
        let o = overlays(&tris, &[(64, 64)], &[Layer { picture: &pic, place }]).unwrap().remove(0).unwrap();
        let mut base = solid(64, 64, [10, 10, 10, 255]);
        base.put_pixel(16, 30, image::Rgba([0, 0, 0, 0]));
        bake(&mut base, &o, true);
        assert_eq!(base.get_pixel(16, 30).0[3], 0);
        assert_eq!(base.get_pixel(16, 33).0, [255, 255, 0, 255]);
    }

    /// Texels no triangle uses get a little of the sticker round its edge (no seam line).
    #[test]
    fn padding_only_into_unused_texels() {
        // the wall's left half only, on the left 32 texels; the right half of the texture unused
        let tris: Vec<Tri> = wall().into_iter().filter(|t| t.uv.iter().all(|u| u[0] <= 32.0)).collect();
        let pic = Picture::new(&solid(4, 4, [255, 0, 0, 255]));
        let place = Place { point: [0.0, 0.0, 0.0], normal: [1.0, 0.0, 0.0], angle: 0.0, width: 8.0, height: 8.0, mirror: false, opacity: 1.0 };
        let o = overlays(&tris, &[(64, 64)], &[Layer { picture: &pic, place }]).unwrap().remove(0).unwrap();
        let a = |x: u32, y: u32| o.px[(y * 64 + x) as usize][3];
        assert!(a(31, 32) > 0.99);
        assert!(a(32, 32) > 0.99 && a(33, 32) > 0.99, "padded two texels into the unused side");
        assert_eq!(a(34, 32), 0.0);
    }

    #[test]
    fn a_big_picture_is_shrunk_smoothly() {
        // a 256-pixel checkerboard of 1-pixel squares on 16 texels: grey, not noise
        let mut img = RgbaImage::new(256, 256);
        for (x, y, p) in img.enumerate_pixels_mut() {
            *p = if (x + y) % 2 == 0 { image::Rgba([255, 255, 255, 255]) } else { image::Rgba([0, 0, 0, 255]) };
        }
        let pic = Picture::new(&img);
        let place = Place { point: [0.0, 0.0, 0.0], normal: [1.0, 0.0, 0.0], angle: 0.0, width: 8.0, height: 8.0, mirror: false, opacity: 1.0 };
        let o = overlays(&wall(), &[(64, 64)], &[Layer { picture: &pic, place }]).unwrap().remove(0).unwrap().rgba();
        for x in 26..38 {
            let v = o.get_pixel(x, 32).0[0] as i32;
            assert!((v - 128).abs() < 20, "texel {x} is {v}");
        }
    }

    #[test]
    fn hostile_sizes_stay_bounded() {
        // a triangle covering a huge texture many times over: the budget stops it
        let p = |y: f32, z: f32| [0.0, y, z];
        let big = Tri { tex: 0, p: [p(1000.0, 1000.0), p(-1000.0, -1000.0), p(-1000.0, 1000.0)], uv: [[0.0, 0.0], [2048.0, 2048.0], [0.0, 2048.0]], n: [1.0, 0.0, 0.0] };
        let tris = vec![big; 64];
        let pic = Picture::new(&solid(4, 4, [255, 0, 0, 255]));
        let place = Place { point: [0.0, 0.0, 0.0], normal: [1.0, 0.0, 0.0], angle: 0.0, width: 4000.0, height: 4000.0, mirror: false, opacity: 1.0 };
        let t = std::time::Instant::now();
        let _ = overlays(&tris, &[(2048, 2048)], &[Layer { picture: &pic, place }]);
        assert!(t.elapsed().as_secs() < 20);
    }

    /// Many stickers over many big textures: refused before it takes the memory, quickly; and a
    /// big bake inside the limit keeps one working copy per texture, not one per sticker.
    #[test]
    fn many_layers_on_big_textures_stay_bounded() {
        let p = |y: f32, z: f32| [0.0, y, z];
        let tri = |tex: usize| Tri { tex, p: [p(-50.0, 50.0), p(-50.0, -50.0), p(50.0, -50.0)], uv: [[0.0, 0.0], [0.0, 2048.0], [2048.0, 2048.0]], n: [1.0, 0.0, 0.0] };
        let tris: Vec<Tri> = (0..64).map(tri).collect();
        let sizes = vec![(2048u32, 2048u32); 64];
        let pic = Picture::new(&solid(64, 64, [255, 0, 0, 255]));
        let place = Place { point: [0.0, -20.0, -20.0], normal: [1.0, 0.0, 0.0], angle: 0.0, width: 10.0, height: 10.0, mirror: false, opacity: 1.0 };
        let layers: Vec<Layer> = (0..16).map(|i| Layer { picture: &pic, place: Place { angle: i as f32 * 20.0, ..place } }).collect();
        let t = std::time::Instant::now();
        assert!(overlays(&tris, &sizes, &layers).is_err(), "64 textures of 2048² are over the limit");
        assert!(t.elapsed().as_secs() < 5, "refused quickly ({:?})", t.elapsed());
        // one 2048² texture (4M texels, the limit): 16 stickers bake
        let t = std::time::Instant::now();
        let ov = overlays(&tris[..1], &sizes[..1], &layers).unwrap();
        assert!(ov[0].is_some());
        assert!(t.elapsed().as_secs() < 30, "{:?}", t.elapsed());
        // a picture's levels are 8-bit: a 1024² picture is a few MB
        let big = Picture::new(&solid(1024, 1024, [1, 2, 3, 255]));
        let bytes: usize = big.levels.iter().map(|l| l.2.len() * 4).sum();
        assert!(bytes < 6 << 20, "{bytes}");
    }
}
