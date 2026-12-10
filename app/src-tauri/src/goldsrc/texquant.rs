//! A picture made into a model texture: 8-bit, one 256-colour palette (Weapon skins).
//!
//! Median cut (wadwrite::quantise) picks the palette from the picture's own colours, then each
//! pixel takes the nearest entry, optionally with Floyd-Steinberg dithering (smoother gradients
//! in photos and soft shading). A picture of 256 colours or fewer comes back exactly.
//!
//! Masked textures (flag 64, "{" names in a WAD) draw palette index 255 see-through. Their
//! rules are kept: see-through pixels (alpha under 128) become index 255, entry 255 is the
//! key blue (0, 0, 255), and no solid pixel ever uses it. Other textures have no see-through:
//! a clear part is drawn over black, as the game would show it.

use super::wadwrite::{nearest_index, quantise, KEY_BLUE};
use image::RgbaImage;
use std::collections::HashMap;

/// A texture's pixels: palette indices row by row, and 768 bytes of palette.
#[derive(Debug, Clone, PartialEq)]
pub struct Indexed {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub palette: Vec<u8>,
}

impl Indexed {
    /// As RGBA (masked: index 255 see-through), for previews and PNGs.
    pub fn rgba(&self, masked: bool) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.pixels.len() * 4);
        for &i in &self.pixels {
            if masked && i == 255 {
                out.extend([0, 0, 255, 0]);
            } else {
                let c = i as usize * 3;
                out.extend([self.palette[c], self.palette[c + 1], self.palette[c + 2], 255]);
            }
        }
        out
    }

    /// How many palette entries the pixels use.
    pub fn colours_used(&self) -> usize {
        let mut seen = [false; 256];
        self.pixels.iter().for_each(|&i| seen[i as usize] = true);
        seen.iter().filter(|s| **s).count()
    }
}

/// Makes `img` (already the texture's size) an 8-bit texture.
pub fn quantize(img: &RgbaImage, masked: bool, dither: bool) -> Indexed {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let clear = |p: &image::Rgba<u8>| masked && p.0[3] < 128;
    // what each pixel should look like: solid ones over black (no see-through outside masked textures)
    let want: Vec<[u8; 3]> = img
        .pixels()
        .map(|p| {
            if masked {
                [p.0[0], p.0[1], p.0[2]]
            } else {
                let a = p.0[3] as u32;
                std::array::from_fn(|c| ((p.0[c] as u32 * a + 127) / 255) as u8)
            }
        })
        .collect();
    let mut counts: HashMap<[u8; 3], u32> = HashMap::new();
    for (p, c) in img.pixels().zip(&want) {
        if !clear(p) {
            *counts.entry(*c).or_default() += 1;
        }
    }
    let solid_slots = if masked { 255 } else { 256 };
    let mut palette = quantise(&counts.into_iter().collect::<Vec<_>>(), solid_slots);
    if palette.is_empty() {
        palette.push([0, 0, 0]);
    }
    let used = palette.len();
    let mut cache: HashMap<[u8; 3], u8> = HashMap::new();
    let mut nearest = |c: [u8; 3]| -> u8 { *cache.entry(c).or_insert_with(|| nearest_index(&palette[..used], c)) };
    let mut pixels = vec![255u8; w * h];
    let mut err = vec![[0i32; 3]; if dither { w * h } else { 0 }];
    for y in 0..h {
        for x in 0..w {
            let at = y * w + x;
            if clear(img.get_pixel(x as u32, y as u32)) {
                continue; // index 255: see-through
            }
            let mut c = want[at];
            if dither {
                for k in 0..3 {
                    c[k] = (c[k] as i32 + err[at][k] / 16).clamp(0, 255) as u8;
                }
            }
            let i = nearest(c);
            pixels[at] = i;
            if dither {
                let got = palette[i as usize];
                let e: [i32; 3] = std::array::from_fn(|k| c[k] as i32 - got[k] as i32);
                for (dx, dy, f) in [(1isize, 0usize, 7), (-1, 1, 3), (0, 1, 5), (1, 1, 1)] {
                    let nx = x as isize + dx;
                    if nx < 0 || nx as usize >= w || y + dy >= h {
                        continue;
                    }
                    let n = (y + dy) * w + nx as usize;
                    // (error isn't carried into see-through pixels' neighbours from them, only into solid ones)
                    for k in 0..3 {
                        err[n][k] += e[k] * f;
                    }
                }
            }
        }
    }
    let mut pal = vec![0u8; 768];
    for (i, c) in palette.iter().take(256).enumerate() {
        pal[i * 3..i * 3 + 3].copy_from_slice(c);
    }
    if masked {
        pal[765..768].copy_from_slice(&KEY_BLUE);
    }
    Indexed { width: w as u32, height: h as u32, pixels, palette: pal }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn img(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> RgbaImage {
        RgbaImage::from_fn(w, h, |x, y| image::Rgba(f(x, y)))
    }

    #[test]
    fn few_colours_come_back_exactly() {
        let src = img(16, 16, |x, y| [(x * 16) as u8, (y * 16) as u8, 200, 255]);
        let q = quantize(&src, false, false);
        assert_eq!(q.pixels.len(), 256);
        assert_eq!(q.palette.len(), 768);
        assert_eq!(q.rgba(false), src.as_raw().clone());
        // and dithering a picture the palette already has exactly changes nothing
        assert_eq!(quantize(&src, false, true), q);
    }

    #[test]
    fn many_colours_fit_256_and_stay_close() {
        // a smooth gradient of 4096 colours
        let src = img(64, 64, |x, y| [(x * 4) as u8, (y * 4) as u8, ((x + y) * 2) as u8, 255]);
        for dither in [false, true] {
            let q = quantize(&src, false, dither);
            assert!(q.colours_used() <= 256);
            let out = q.rgba(false);
            let err: u64 = out.iter().zip(src.as_raw()).map(|(a, b)| (*a as i64 - *b as i64).unsigned_abs()).sum();
            let mean = err as f64 / (64.0 * 64.0 * 4.0);
            assert!(mean < 6.0, "dither {dither}: mean error {mean}");
        }
    }

    #[test]
    fn dithering_keeps_the_average_colour() {
        // a three-colour picture stays three colours; a gradient keeps its average brightness
        let src = img(32, 32, |x, _| if x == 0 { [0, 0, 0, 255] } else if x == 1 { [255, 255, 255, 255] } else { [100, 100, 100, 255] });
        let grad = img(256, 8, |x, _| [x as u8, x as u8, x as u8, 255]);
        let avg = |v: &[u8]| v.chunks(4).map(|p| p[0] as f64).sum::<f64>() / (v.len() / 4) as f64;
        let q = quantize(&grad, false, true);
        assert!((avg(&q.rgba(false)) - avg(grad.as_raw())).abs() < 1.0);
        assert_eq!(quantize(&src, false, true).colours_used(), 3);
    }

    #[test]
    fn masked_rules() {
        // left half see-through, right half solid; one solid pixel is pure key blue
        let src = img(8, 8, |x, y| if x < 4 { [255, 0, 0, 0] } else if (x, y) == (7, 7) { [0, 0, 255, 255] } else { [255, 105, 180, 255] });
        let q = quantize(&src, true, true);
        assert_eq!(&q.palette[765..768], &[0, 0, 255]);
        for y in 0..8 {
            for x in 0..8 {
                let i = q.pixels[y * 8 + x];
                if x < 4 {
                    assert_eq!(i, 255, "see-through at {x},{y}");
                } else {
                    assert_ne!(i, 255, "solid at {x},{y} must not be the see-through entry");
                }
            }
        }
        // the solid blue is still blue, in another entry
        let i = q.pixels[63] as usize;
        assert_eq!(&q.palette[i * 3..i * 3 + 3], &[0, 0, 255]);
        // 300 solid colours in a masked texture: at most 255 entries for them
        let many = img(20, 15, |x, y| [(x * 12) as u8, (y * 17) as u8, ((x * y) % 256) as u8, 255]);
        let q = quantize(&many, true, false);
        assert!(q.pixels.iter().all(|&i| i != 255));
    }

    #[test]
    fn unmasked_has_no_see_through() {
        let src = img(4, 4, |x, _| if x < 2 { [255, 255, 255, 0] } else { [255, 255, 255, 255] });
        let q = quantize(&src, false, false);
        let out = q.rgba(false);
        // clear parts are drawn over black, every pixel opaque
        assert_eq!(&out[0..4], &[0, 0, 0, 255]);
        assert_eq!(&out[8..12], &[255, 255, 255, 255]);
    }
}
