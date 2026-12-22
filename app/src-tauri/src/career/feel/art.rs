//! The pictures of a Career night's game feel, all made locally:
//! - before the night, sprites in the game folder (`sprites/lonerstrike/career/`): the clan logo
//!   for the trophy moment (parallel upright, additive on black, 256 px), and at a LAN the event
//!   and sponsor banners and the logo the bots spray (oriented, for walls);
//! - after the night, the scrapbook card: the final scoreboard in the game's TAB look, drawn from
//!   the real result (on the person's own F5 screenshot when they took one), and those
//!   screenshots as PNGs in the career folder.
//!
//! Text is drawn with the share cards' bundled fonts (share/card.rs `rasterize`), so it comes out
//! the same on every computer. Names (event, sponsors) are invented ones from the career.

use super::super::save::{Career, Line, Night, Outcome};
use crate::goldsrc::spr::TexFormat;
use crate::goldsrc::sprwrite::{self, Fit, Options};
use crate::share::text::esc;
use image::RgbaImage;
use std::path::{Path, PathBuf};

/// The sprites' folder in the game, and the prefixes of the files the app makes there (nothing
/// else in it is touched)
pub const DIR: &str = "sprites/lonerstrike/career";
pub const PREFIXES: &[&str] = &["logo_", "banner_", "spray_"];

/// A night's short name for its files: the same match id gives the same name
pub fn short(match_id: &str) -> String {
    let mut h: u32 = 2166136261;
    for b in match_id.bytes() {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    format!("{h:08x}")
}

fn spr(img: &RgbaImage, w: u32, h: u32, orientation: i32, format: TexFormat, fit: Fit) -> Result<Vec<u8>, String> {
    sprwrite::make(std::slice::from_ref(img), &Options { width: w, height: h, orientation, format, fit, key: None, tint: [0, 0, 255] }).map(|m| m.bytes)
}

/// The crest on black, for an additive sprite (black disappears in the game)
fn on_black(img: &RgbaImage) -> RgbaImage {
    let mut out = RgbaImage::from_pixel(img.width(), img.height(), image::Rgba([0, 0, 0, 255]));
    image::imageops::overlay(&mut out, img, 0, 0);
    out
}

/// A banner's picture: the name big on a colored strip (an invented event or sponsor)
fn banner_png(text: &str, sub: &str, colors: (&str, &str)) -> Result<RgbaImage, String> {
    let (w, h) = (512u32, 128u32);
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect width="{w}" height="{h}" fill="{bg}"/><rect x="6" y="6" width="{iw}" height="{ih}" fill="none" stroke="{fg}" stroke-width="4"/><text x="{cx}" y="{ty}" text-anchor="middle" font-family="Play, 'Barlow Semi Condensed'" font-weight="700" font-size="{fs}" fill="{fg}">{t}</text><text x="{cx}" y="112" text-anchor="middle" font-family="'Barlow Semi Condensed'" font-weight="600" font-size="20" fill="{fg}" opacity="0.85">{s}</text></svg>"##,
        bg = colors.0,
        fg = colors.1,
        iw = w - 12,
        ih = h - 12,
        cx = w / 2,
        ty = if sub.is_empty() { 80 } else { 72 },
        fs = if text.chars().count() > 18 { 36 } else { 50 },
        t = esc(text),
        s = esc(sub)
    );
    let (png, _, _) = crate::share::card::rasterize(&svg, w, h)?;
    image::load_from_memory(&png).map(|i| i.to_rgba8()).map_err(|e| e.to_string())
}

/// What a night's sprites are: (key in career_feel.ini, path in the game folder)
#[derive(Debug, Default, PartialEq)]
pub struct Sprites {
    pub logo: Option<String>,
    pub banners: Vec<String>,
    pub spray: Option<String>,
}

/// Makes tonight's sprites in the game folder `dir` from the clan's crest (`crest`: the PNG the
/// Clan tab made). `lan`: the event's and sponsors' banners and the spray too. Nothing is made
/// for a part that can't be (no crest yet: no logo; the night goes on without it).
pub fn make_sprites(dir: &Path, match_id: &str, crest: Option<&Path>, lan: Option<(&str, &[String])>) -> Sprites {
    let out = dir.join(DIR);
    let mut s = Sprites::default();
    // (the folder is Loner-Strike's: in the install record, so a full removal takes it)
    crate::setup::record::note_owned(dir, DIR);
    if std::fs::create_dir_all(&out).is_err() {
        return s;
    }
    let n = short(match_id);
    let write = |name: &str, bytes: Vec<u8>| -> Option<String> { crate::sys::write_atomic(&out.join(name), &bytes).ok().map(|_| format!("{DIR}/{name}")) };
    let crest = crest.and_then(|p| crate::caps::read_file(p, "crest", 8 << 20).ok()).and_then(|b| image::load_from_memory(&b).ok()).map(|i| i.to_rgba8());
    if let Some(c) = &crest {
        // the trophy's logo: faces the screen, black drops out (additive), 256 at most
        s.logo = spr(&on_black(c), 256, 256, 0, TexFormat::Additive, Fit::Contain).ok().and_then(|b| write(&format!("logo_{n}.spr"), b));
    }
    if let Some((event, sponsors)) = lan {
        let mut list: Vec<(String, String, (&str, &str))> = vec![(event.to_string(), "SEASON FINALS".to_string(), ("#14213d", "#fca311"))];
        let palette = [("#e9e6d8", "#2b3124"), ("#c2452d", "#f4f1e4"), ("#26240f", "#d9cf8d")];
        for (i, sp) in sponsors.iter().take(3).enumerate() {
            list.push((sp.to_uppercase(), "OFFICIAL SPONSOR".to_string(), palette[i % palette.len()]));
        }
        for (i, (t, sub, col)) in list.iter().enumerate() {
            if let Ok(img) = banner_png(t, sub, *col) {
                if let Some(p) = spr(&img, 256, 64, 3, TexFormat::Normal, Fit::Stretch).ok().and_then(|b| write(&format!("banner_{n}_{i}.spr"), b)) {
                    s.banners.push(p);
                }
            }
        }
        if let Some(c) = &crest {
            // the bots' spray: on the wall (oriented), the crest's clear parts see-through
            s.spray = spr(c, 128, 128, 3, TexFormat::AlphaTest, Fit::Contain).ok().and_then(|b| write(&format!("spray_{n}.spr"), b));
        }
    }
    s
}

/// The app's sprites in the game folder (all nights: they are made again for the next one)
pub fn remove_sprites(dir: &Path) -> usize {
    let out = dir.join(DIR);
    let mut n = 0;
    for e in std::fs::read_dir(&out).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.ends_with(".spr") && PREFIXES.iter().any(|p| name.starts_with(p)) && std::fs::remove_file(e.path()).is_ok() {
            n += 1;
        }
    }
    n
}

// ---- the scrapbook ------------------------------------------------------------------------------

/// The scrapbook's folder in the career folder
pub fn scrapbook_dir(career_dir: &Path) -> PathBuf {
    career_dir.join("scrapbook")
}

/// A file name the scrapbook serves: letters, digits, `_`, `-` and one `.png`
pub fn scrap_name_ok(name: &str) -> bool {
    name.len() <= 80 && name.ends_with(".png") && name[..name.len() - 4].chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') && name.len() > 4
}

/// The person's F5 screenshots of the night: `<map>NNNN.bmp` in the game folder, changed in
/// the night's window (`from`..`to`, seconds), converted to PNGs into `out` as
/// `<night>_shot<k>.png`. Returns the PNG names. The .bmp files stay where the game put them.
pub fn take_screenshots(game_dir: &Path, map: &str, from: u64, to: u64, out: &Path, night: &str) -> Vec<String> {
    let mut found: Vec<(u64, PathBuf)> = Vec::new();
    let lower = map.to_ascii_lowercase();
    for e in std::fs::read_dir(game_dir).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().to_ascii_lowercase();
        let Some(rest) = name.strip_prefix(&lower).and_then(|r| r.strip_suffix(".bmp")) else { continue };
        if rest.len() != 4 || !rest.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let Ok(t) = e.metadata().and_then(|m| m.modified()) else { continue };
        let secs = t.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        if secs >= from && secs <= to {
            found.push((secs, e.path()));
        }
    }
    found.sort();
    let _ = std::fs::create_dir_all(out);
    let mut names = Vec::new();
    for (k, (_, p)) in found.iter().take(8).enumerate() {
        let Ok(bytes) = crate::caps::read_file(p, "screenshot", 32 << 20) else { continue };
        let Ok(img) = image::load_from_memory_with_format(&bytes, image::ImageFormat::Bmp) else { continue };
        let name = format!("{}_shot{}.png", safe(night), k + 1);
        if img.save_with_format(out.join(&name), image::ImageFormat::Png).is_ok() {
            names.push(name);
        }
    }
    names
}

fn safe(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect()
}

/// Your clan's side in the last round (the TAB board lists teams by side)
fn last_side(o: &Outcome) -> &'static str {
    match o.log.last().map(|r| (r.w, r.side.as_str())) {
        Some((0, "T")) | Some((1, "CT")) => "T",
        _ => "CT",
    }
}

/// A ping that looks like 2004 (seeded by the name: the same card every time)
fn ping(name: &str) -> u32 {
    let h = name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    18 + h % 52
}

/// The scrapbook card: the final TAB scoreboard (title, both teams by side with score and
/// deaths, latency), 800x600, over `background` (an F5 screenshot) or the game's dark board
pub fn scoreboard_svg(title: &str, o: &Outcome, you: &str, background: Option<&[u8]>) -> String {
    scoreboard_svg_with(title, o, you, background, false)
}

/// The same, and on a co-op night with believable pings off, "BOT" in the latency column for bots
/// (stand-ins included), as the game's own scoreboard showed it
pub fn scoreboard_svg_with(title: &str, o: &Outcome, you: &str, background: Option<&[u8]>, bot_tag: bool) -> String {
    let (w, h) = (800, 600);
    let ours = last_side(o);
    let (ct, t) = if ours == "CT" { ((&o.teams[0], o.score[0]), (&o.teams[1], o.score[1])) } else { ((&o.teams[1], o.score[1]), (&o.teams[0], o.score[0])) };
    let mut s = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"##);
    match background {
        Some(png) => {
            use base64::Engine;
            s.push_str(&format!(r##"<image x="0" y="0" width="{w}" height="{h}" preserveAspectRatio="xMidYMid slice" href="data:image/png;base64,{}"/>"##, base64::engine::general_purpose::STANDARD.encode(png)));
        }
        None => s.push_str(&format!(r##"<defs><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#5d6b78"/><stop offset="0.45" stop-color="#8a7a55"/><stop offset="1" stop-color="#4a3e28"/></linearGradient></defs><rect width="{w}" height="{h}" fill="url(#g)"/>"##)),
    }
    let rows = (ct.0.len() + t.0.len()) as i32;
    let bh = 120 + rows * 19 + 40;
    s.push_str(&format!(r##"<rect x="50" y="60" width="700" height="{bh}" fill="#000" fill-opacity="0.62"/>"##));
    let font = r#"font-family="'Barlow Semi Condensed'" font-weight="600""#;
    let txt = |x: i32, y: i32, size: i32, fill: &str, anchor: &str, t: &str| format!(r##"<text x="{x}" y="{y}" font-size="{size}" fill="{fill}" text-anchor="{anchor}" {font}>{}</text>"##, esc(t));
    s.push_str(&txt(66, 88, 17, "#ffb000", "start", title));
    s.push_str(&txt(560, 112, 12, "#ffb000", "end", "Score"));
    s.push_str(&txt(640, 112, 12, "#ffb000", "end", "Deaths"));
    s.push_str(&txt(730, 112, 12, "#ffb000", "end", "Latency"));
    let mut y = 132;
    for (label, (lines, score), col) in [("Counter-Terrorists", ct, "#9fc5ef"), ("Terrorists", t, "#ff5a4a")] {
        s.push_str(&txt(66, y, 14, col, "start", &format!("{label} - {} players", lines.len())));
        s.push_str(&txt(560, y, 14, col, "end", &score.to_string()));
        s.push_str(&format!(r##"<rect x="62" y="{}" width="676" height="1" fill="{col}" fill-opacity="0.7"/>"##, y + 6));
        y += 26;
        let mut sorted: Vec<&Line> = lines.iter().collect();
        sorted.sort_by(|a, b| b.k.cmp(&a.k).then(a.d.cmp(&b.d)));
        for l in sorted {
            let me = l.id == "you" || (!you.is_empty() && l.name == you);
            if me {
                s.push_str(&format!(r##"<rect x="62" y="{}" width="676" height="18" fill="#fff" fill-opacity="0.12"/>"##, y - 14));
            }
            s.push_str(&txt(66, y, 13, col, "start", &l.name));
            s.push_str(&txt(560, y, 13, col, "end", &l.k.to_string()));
            s.push_str(&txt(640, y, 13, col, "end", &l.d.to_string()));
            s.push_str(&txt(730, y, 13, col, "end", &if bot_tag && l.bot != 0 { "BOT".to_string() } else { ping(&l.name).to_string() }));
            y += 19;
        }
        y += 12;
    }
    s.push_str(&txt(66, y + 4, 12, "#ffb000", "start", "Spectators: HLTV"));
    s.push_str("</svg>");
    s
}

/// The scrapbook card as a PNG into the career's scrapbook (`<night uid>.png`: unique across
/// seasons, calendar.rs); its name
pub fn write_scrapbook(career_dir: &Path, c: &Career, n: &Night, o: &Outcome, title: &str, background: Option<&Path>) -> Result<String, String> {
    let bg = background.and_then(|p| std::fs::read(p).ok());
    let o = super::tagged(c, n, o);
    // (co-op: the game showed "BOT" for bots unless believable pings were on)
    let bot_tag = n.how == "coop" && !super::super::coop::get(c).pings;
    let svg = scoreboard_svg_with(title, &o, "", bg.as_deref(), bot_tag);
    let (png, _, _) = crate::share::card::rasterize(&svg, 800, 600)?;
    let dir = scrapbook_dir(career_dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let name = format!("{}.png", safe(&super::super::calendar::uid(c, n)));
    crate::sys::write_atomic(&dir.join(&name), &png).map_err(|e| e.to_string())?;
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprites_are_made_and_removed() {
        let d = std::env::temp_dir().join(format!("ls-feel-art-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        // a crest: a red square on clear
        let mut img = RgbaImage::new(64, 64);
        for (x, y, p) in img.enumerate_pixels_mut() {
            if (16..48).contains(&x) && (16..48).contains(&y) {
                *p = image::Rgba([200, 30, 30, 255]);
            }
        }
        let crest = d.join("crest.png");
        img.save(&crest).unwrap();
        let s = make_sprites(&d, "c1_w1_1", Some(&crest), Some(("Cyber Arena Finals", &["Pixel Corner LAN Cafe".to_string()])));
        let logo = s.logo.clone().expect("logo");
        assert!(logo.starts_with("sprites/lonerstrike/career/logo_") && d.join(&logo).is_file());
        assert_eq!(s.banners.len(), 2);
        assert!(s.spray.is_some());
        // the logo reads back as a parallel-upright additive sprite
        let bytes = std::fs::read(d.join(&logo)).unwrap();
        assert_eq!(&bytes[..4], b"IDSP");
        // somebody else's file in the folder stays
        std::fs::write(d.join(DIR).join("mine.spr"), b"x").unwrap();
        assert_eq!(remove_sprites(&d), 4);
        assert!(d.join(DIR).join("mine.spr").is_file());
        // no crest: no logo, no spray
        let s = make_sprites(&d, "c1_w1_2", None, None);
        assert_eq!(s, Sprites::default());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn scrapbook_card_and_screenshots() {
        let d = std::env::temp_dir().join(format!("ls-feel-scrap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let o = Outcome {
            score: [16, 14],
            teams: [vec![Line { name: "[bH]Sable".into(), id: "nap".into(), k: 27, d: 15, ..Default::default() }], vec![Line { name: "NS^toxic".into(), k: 21, d: 21, ..Default::default() }]],
            ..Default::default()
        };
        let svg = scoreboard_svg("Lonernet Open :: Week 6 :: bH vs NS", &o, "", None);
        assert!(svg.contains("[bH]Sable") && svg.contains("Counter-Terrorists - 1 players") && svg.contains("Spectators: HLTV"));
        let (png, w, _) = crate::share::card::rasterize(&svg, 800, 600).unwrap();
        assert_eq!(w, 800);
        assert!(png.len() > 1000);
        // an F5 shot from tonight is taken, an old one and another map's aren't
        let shot = RgbaImage::from_pixel(32, 24, image::Rgba([10, 20, 30, 255]));
        shot.save_with_format(d.join("de_dust20003.bmp"), image::ImageFormat::Bmp).unwrap();
        shot.save_with_format(d.join("de_nuke0001.bmp"), image::ImageFormat::Bmp).unwrap();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let names = take_screenshots(&d, "de_dust2", now - 60, now + 60, &d.join("out"), "w6");
        assert_eq!(names, vec!["w6_shot1.png".to_string()]);
        assert!(take_screenshots(&d, "de_dust2", now + 100, now + 200, &d.join("out2"), "w6").is_empty());
        assert!(scrap_name_ok("w6_shot1.png") && !scrap_name_ok("../x.png") && !scrap_name_ok("a.bmp"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
