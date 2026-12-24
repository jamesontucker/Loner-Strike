//! Share cards: a template and its data drawn as an SVG, then rendered to a PNG with resvg
//! and the bundled fonts (Latin, Cyrillic, Greek), so the same card comes out the same on every
//! computer; letters of other scripts come from the computer's own fonts (text.rs).
//!
//! A card is `{template, size, caption, data, images}` (`CardReq`). The data has already been
//! through the privacy filter (privacy.rs) when it gets here; pictures are PNG or JPEG only,
//! embedded in the SVG (nothing is ever read from disk or the network while rendering).
//!
//! Sizes: `wide` 1200x675 (X, Bluesky, Reddit), `square` 1080x1080 (Instagram, Mastodon),
//! `discord` 1200x600 (reads well in Discord's inline preview), `story` 1080x1920, and `tall`
//! (1080 wide, as tall as the picture it frames: a whole clan website).
//!
//! The templates (`TEMPLATES`) share one look: the app's olive panels, a stencil headline, the
//! clan crest where there is one, and a small Loner-Strike mark in the footer. A few are drawn
//! in their own era style (a forum thread, a news site, an IRC window, a brass plaque, a case
//! file with a stamp, a browser window) inside the same frame.

use super::text::{self, esc, Caps, F};
use resvg::{tiny_skia, usvg};
use base64::Engine;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write as _;

// colors: the app's (styles.css) plus a few accents
const BG0: &str = "#2b3124";
const BG1: &str = "#14170f";
const PANEL: &str = "#353c2f";
const PANEL2: &str = "#475240";
const LINE: &str = "#292c21";
const HI: &str = "#7d866f";
const BONE: &str = "#e9e6d8";
const DIM: &str = "#c9cfc1";
const FAINT: &str = "#9aa38e";
const SIGNAL: &str = "#d9cf8d";
const INK: &str = "#26240f";
const T_COL: &str = "#e9c98e";
const CT_COL: &str = "#b8d0e5";
const RED: &str = "#c2452d";
const GOLD: &str = "#e2b84f";

const MAX_IMAGE: usize = 24 << 20;
const MAX_IMAGES_TOTAL: usize = 40 << 20;
const MAX_TALL: u32 = 4800;

/// Every template: (id, what it's for).
pub const TEMPLATES: &[(&str, &str)] = &[
    ("match", "a match result: score, map, player of the match, your stats"),
    ("highlight", "a play: an ace, a clutch, the best round"),
    ("stats", "your stats"),
    ("season", "a Career season's result"),
    ("promotion", "a Career promotion"),
    ("lan_trophy", "a LAN trophy"),
    ("rivalry", "a rivalry: head to head, a grudge match result"),
    ("hall_of_fame", "a Hall of Fame plaque"),
    ("trophy_cabinet", "the trophy cabinet"),
    ("roster", "a clan's crest and roster"),
    ("clan_site", "the clan website: the whole page (tall) or its header"),
    ("forum", "a forum drama thread"),
    ("news", "news feed headlines"),
    ("verdict", "a cheating accusation's verdict"),
    ("transfer", "poaching and transfer news"),
    ("cup_bracket", "a weekend cup bracket"),
    ("story", "a clan's season story in panels"),
    ("irc", "Locker room / IRC lines"),
    ("looks", "earned looks: the clan jersey, an engraved gun"),
    ("skin", "a Skin Studio skin"),
    ("weapon", "a Weapon Studio weapon"),
    ("creature", "a creature"),
    ("map", "a map"),
    ("drill", "a practice drill"),
    ("squad", "my squad (friends)"),
    ("screenshot", "a picture of a page or panel, framed"),
];

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct CardReq {
    pub template: String,
    pub size: String,
    /// show the player's in-game name (default on)
    pub show_name: Option<bool>,
    pub caption: String,
    pub data: Value,
    /// name -> base64 PNG or JPEG ("main", "crest", "crest_b", ...)
    pub images: BTreeMap<String, String>,
}

pub struct Img {
    mime: &'static str,
    b64: String,
    pub w: u32,
    pub h: u32,
}

/// The pictures, checked: PNG or JPEG, not too big, with their sizes.
pub fn decode_images(imgs: &BTreeMap<String, String>) -> Result<BTreeMap<String, Img>, String> {
    let mut out = BTreeMap::new();
    let mut total = 0;
    for (k, v) in imgs {
        if !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') || k.len() > 32 {
            return Err(crate::i18n::Msg::new("share.card.picturesNameLettersDigits", "A picture's name is letters, digits and _ only.").en().into());
        }
        let v = v.trim();
        let v = v.split_once("base64,").map(|(_, b)| b).unwrap_or(v);
        if v.len() > MAX_IMAGE / 3 * 4 + 4 {
            return Err(crate::i18n::Msg::new("share.card.pictureTooBig", "That picture is too big.").en().into());
        }
        let bytes = base64::engine::general_purpose::STANDARD.decode(v).map_err(|_| crate::i18n::Msg::new("share.card.isntPicture", "That isn't a picture.").en())?;
        total += bytes.len();
        if total > MAX_IMAGES_TOTAL {
            return Err(crate::i18n::Msg::new("share.card.thosePicturesAreToo", "Those pictures are too big together.").en().into());
        }
        let mime = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            "image/png"
        } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
            "image/jpeg"
        } else {
            return Err(crate::i18n::Msg::new("share.card.picturesCardArePng", "Pictures on a card are PNG or JPEG.").en().into());
        };
        let (w, h) = image::ImageReader::new(std::io::Cursor::new(&bytes)).with_guessed_format().ok().and_then(|r| r.into_dimensions().ok()).ok_or_else(|| crate::i18n::Msg::new("caps.thatPictureCouldntBeRead", "That picture couldn't be read.").en())?;
        if w == 0 || h == 0 || w > 16384 || h > 16384 {
            return Err(crate::i18n::Msg::new("share.card.picturesSizeOutRange", "That picture's size is out of range.").en().into());
        }
        out.insert(k.clone(), Img { mime, b64: base64::engine::general_purpose::STANDARD.encode(&bytes), w, h });
    }
    Ok(out)
}

/// The pixel size of a card.
pub fn size_of(size: &str, template: &str, imgs: &BTreeMap<String, Img>) -> (u32, u32) {
    match size {
        "square" => (1080, 1080),
        "discord" => (1200, 600),
        "story" => (1080, 1920),
        "tall" => {
            // the page at 1000 px wide inside the frame, plus the frame
            let page = imgs.get("main").map(|i| (i.h as f32 * 1000.0 / i.w as f32) as u32).unwrap_or(1600);
            (1080, (page + 300).clamp(1080, MAX_TALL))
        }
        "" if template == "story" => (1080, 1920),
        _ => (1200, 675),
    }
}

/// Renders a card (already cleaned) to PNG bytes, with its size.
pub fn render(req: &CardReq) -> Result<(Vec<u8>, u32, u32), String> {
    let imgs = decode_images(&req.images)?;
    let (w, h) = size_of(&req.size, &req.template, &imgs);
    let svg = svg(req, &imgs, w, h)?;
    rasterize(&svg, w, h)
}

/// The SVG for a card.
pub fn svg(req: &CardReq, imgs: &BTreeMap<String, Img>, w: u32, h: u32) -> Result<String, String> {
    if !TEMPLATES.iter().any(|(t, _)| *t == req.template) {
        return Err(crate::i18n::Msg::new("share.card.theresNoCardCalled", "There's no card called \"{{name}}\".").arg("name", req.template.chars().take(40).collect::<String>()).en());
    }
    let empty = Value::Object(Default::default());
    let d = if req.data.is_object() { &req.data } else { &empty };
    // Chinese characters are drawn in the card's language's style (Japanese, Korean, Simplified
    // or Traditional Chinese): the page says its language as data.lang
    let cjk = text::Cjk::pick(d["lang"].as_str().unwrap_or(""), &format!("{} {}", req.caption, d));
    let before = text::prefer_cjk(cjk);
    let out = draw(req, d, imgs, w, h);
    text::prefer_cjk(before);
    Ok(out.replacen("<svg ", &format!(r#"<svg data-ls-cjk="{}" "#, cjk.tag()), 1))
}

fn draw(req: &CardReq, d: &Value, imgs: &BTreeMap<String, Img>, w: u32, h: u32) -> String {
    let mut c = Ctx::new(w as f32, h as f32, d, imgs, &req.caption);
    c.background();
    match req.template.as_str() {
        "match" => t_match(&mut c),
        "highlight" => t_highlight(&mut c),
        "stats" => t_stats(&mut c),
        "season" => t_season(&mut c),
        "promotion" => t_promotion(&mut c),
        "lan_trophy" => t_lan(&mut c),
        "rivalry" => t_rivalry(&mut c),
        "hall_of_fame" => t_hof(&mut c),
        "trophy_cabinet" => t_cabinet(&mut c),
        "roster" => t_roster(&mut c),
        "clan_site" => t_site(&mut c),
        "forum" => t_forum(&mut c),
        "news" => t_news(&mut c),
        "verdict" => t_verdict(&mut c),
        "transfer" => t_transfer(&mut c),
        "cup_bracket" => t_bracket(&mut c),
        "story" => t_story(&mut c),
        "irc" => t_irc(&mut c),
        "looks" => t_looks(&mut c),
        "skin" | "weapon" | "creature" | "map" | "drill" => t_creation(&mut c, &req.template),
        "squad" => t_squad(&mut c),
        _ => t_screenshot(&mut c),
    }
    c.footer();
    c.finish()
}

/// SVG to PNG with the bundled fonts (and the system's for other scripts, text.rs); pictures
/// only from data: links (never files).
pub fn rasterize(svg: &str, w: u32, h: u32) -> Result<(Vec<u8>, u32, u32), String> {
    let cjk = svg.split_once(r#"data-ls-cjk=""#).and_then(|(_, r)| r.split_once('"')).map(|(l, _)| l).map_or_else(|| text::Cjk::pick("", svg), |l| text::Cjk::pick(l, ""));
    let mut opt = usvg::Options { fontdb: text::fontdb(), ..Default::default() };
    opt.font_resolver.select_fallback = text::fallback(cjk);
    opt.font_family = "Barlow Semi Condensed".into();
    opt.image_href_resolver = usvg::ImageHrefResolver {
        resolve_data: Box::new(|mime, data, _| match mime {
            "image/png" => Some(usvg::ImageKind::PNG(data)),
            "image/jpeg" | "image/jpg" => Some(usvg::ImageKind::JPEG(data)),
            _ => None,
        }),
        resolve_string: Box::new(|_, _| None),
    };
    let tree = usvg::Tree::from_str(svg, &opt).map_err(|e| crate::i18n::Msg::new("share.card.cardCouldntDrawn", "The card couldn't be drawn ({{reason}}).").arg("reason", &e).en())?;
    let mut pix = tiny_skia::Pixmap::new(w, h).ok_or_else(|| crate::i18n::Msg::new("share.card.cardsSizeOutRange", "The card's size is out of range.").en())?;
    resvg::render(&tree, tiny_skia::Transform::default(), &mut pix.as_mut());
    let png = pix.encode_png().map_err(|e| crate::i18n::Msg::new("share.card.cardCouldntSavedPicture", "The card couldn't be saved as a picture ({{reason}}).").arg("reason", &e).en())?;
    Ok((png, w, h))
}

// ---- drawing ----------------------------------------------------------------------------------

pub struct Ctx<'a> {
    w: f32,
    h: f32,
    /// one unit: 1 on a 1200-wide card
    u: f32,
    d: &'a Value,
    imgs: &'a BTreeMap<String, Img>,
    caption: &'a str,
    defs: String,
    out: String,
    ids: usize,
}

fn n(v: f32) -> String {
    let r = (v * 10.0).round() / 10.0;
    if r == r.trunc() {
        format!("{}", r as i64)
    } else {
        format!("{r:.1}")
    }
}

/// A #rrggbb color from the data, else `or`.
fn color(v: &Value, or: &str) -> String {
    match v.as_str() {
        Some(s) if s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit()) => s.to_ascii_lowercase(),
        _ => or.to_string(),
    }
}

pub fn s(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(x)) => x.to_string(),
        Some(Value::Bool(b)) => if *b { "yes" } else { "no" }.to_string(),
        _ => String::new(),
    }
}

fn arr<'v>(v: &'v Value, k: &str) -> &'v [Value] {
    v.get(k).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

/// A list of {label, value} (or [label, value]) pairs.
fn pairs(v: &Value, k: &str) -> Vec<(String, String)> {
    arr(v, k)
        .iter()
        .filter_map(|p| match p {
            Value::Array(a) if a.len() >= 2 => Some((plain(&a[0]), plain(&a[1]))),
            Value::Object(_) => Some((s(p, "label"), s(p, "value"))),
            _ => None,
        })
        .filter(|(l, v)| !l.is_empty() || !v.is_empty())
        .collect()
}

fn plain(v: &Value) -> String {
    match v {
        Value::String(s) => s.trim().to_string(),
        Value::Number(x) => x.to_string(),
        _ => String::new(),
    }
}

fn strings(v: &Value, k: &str) -> Vec<String> {
    arr(v, k).iter().map(|x| if x.is_object() { s(x, "name") } else { plain(x) }).filter(|x| !x.is_empty()).collect()
}

fn hash(s: &str) -> u32 {
    s.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619))
}

#[derive(Clone, Copy, PartialEq)]
enum Anchor {
    Start,
    Middle,
    End,
}

impl Anchor {
    fn attr(self) -> &'static str {
        match self {
            Anchor::Start => "start",
            Anchor::Middle => "middle",
            Anchor::End => "end",
        }
    }
}

/// A rectangle.
#[derive(Clone, Copy, Debug)]
struct R {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl R {
    fn new(x: f32, y: f32, w: f32, h: f32) -> R {
        R { x, y, w: w.max(0.0), h: h.max(0.0) }
    }
    fn inset(self, d: f32) -> R {
        R::new(self.x + d, self.y + d, self.w - 2.0 * d, self.h - 2.0 * d)
    }
    fn bottom(self) -> f32 {
        self.y + self.h
    }
    fn right(self) -> f32 {
        self.x + self.w
    }
    fn top(self, h: f32) -> R {
        R::new(self.x, self.y, self.w, h.min(self.h))
    }
    fn below(self, h: f32) -> R {
        let h = h.min(self.h);
        R::new(self.x, self.y + h, self.w, self.h - h)
    }
}

impl<'a> Ctx<'a> {
    fn new(w: f32, h: f32, d: &'a Value, imgs: &'a BTreeMap<String, Img>, caption: &'a str) -> Ctx<'a> {
        let u = w.min(h * 16.0 / 9.0) / 1200.0;
        Ctx { w, h, u, d, imgs, caption, defs: String::new(), out: String::new(), ids: 0 }
    }

    fn id(&mut self, p: &str) -> String {
        self.ids += 1;
        format!("{p}{}", self.ids)
    }

    fn wide(&self) -> bool {
        self.w / self.h > 1.3
    }

    fn finish(self) -> String {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs>{d}</defs>{o}</svg>"#,
            w = n(self.w),
            h = n(self.h),
            d = self.defs,
            o = self.out
        )
    }

    fn raw(&mut self, s: &str) {
        self.out.push_str(s);
    }

    fn rect(&mut self, r: R, fill: &str, extra: &str) {
        let _ = write!(self.out, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{fill}" {extra}/>"#, n(r.x), n(r.y), n(r.w), n(r.h));
    }

    /// A Steam-2003 bevel: raised (light top-left) or sunken.
    fn bevel(&mut self, r: R, fill: &str, sunken: bool) {
        let (a, b) = if sunken { (LINE, HI) } else { (HI, LINE) };
        self.rect(r, fill, "");
        let _ = write!(
            self.out,
            r#"<path d="M{x0} {y1}V{y0}H{x1}" fill="none" stroke="{a}" stroke-width="{sw}"/><path d="M{x1} {y0}V{y1}H{x0}" fill="none" stroke="{b}" stroke-width="{sw}"/>"#,
            x0 = n(r.x + 0.5),
            y0 = n(r.y + 0.5),
            x1 = n(r.right() - 0.5),
            y1 = n(r.bottom() - 0.5),
            sw = n((1.5 * self.u).max(1.0))
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn text(&mut self, x: f32, y: f32, t: &str, f: F, size: f32, fill: &str, a: Anchor, extra: &str) {
        if t.is_empty() {
            return;
        }
        let st;
        let t = if f == F::Stencil {
            st = text::stencil(t);
            st.as_str()
        } else {
            t
        };
        // right-to-left text (Arabic, Hebrew...) as its own right-to-left paragraph, so words and
        // numbers inside it come in its order (the renderer's paragraphs are left to right)
        let rtl;
        let t = if text::rtl(t) {
            rtl = format!("\u{202B}{t}\u{202C}");
            rtl.as_str()
        } else {
            t
        };
        let _ = write!(self.out, r#"<text x="{}" y="{}" {} font-size="{}" fill="{fill}" text-anchor="{}" {extra}>{}</text>"#, n(x), n(y), f.attrs(), n(size), a.attr(), esc(t));
    }

    /// One line fitted to `max_w` (shrinking from `max` to `min`); returns the size used.
    #[allow(clippy::too_many_arguments)]
    fn fit(&mut self, x: f32, y: f32, t: &str, f: F, max: f32, min: f32, max_w: f32, fill: &str, a: Anchor, extra: &str) -> f32 {
        let t = if f == F::Stencil { text::stencil(t) } else { t.to_string() };
        let (t, size) = text::fit(&t, f, max, min, max_w);
        self.text(x, y, &t, f, size, fill, a, extra);
        size
    }

    /// Wrapped lines from `y` (the first baseline); returns the height used.
    #[allow(clippy::too_many_arguments)]
    fn para(&mut self, x: f32, y: f32, t: &str, f: F, size: f32, max_w: f32, max_lines: usize, fill: &str, a: Anchor) -> f32 {
        let lines = text::wrap(t, f, size, max_w, max_lines);
        for (i, l) in lines.iter().enumerate() {
            self.text(x, y + i as f32 * size * 1.22, l, f, size, fill, a, "");
        }
        lines.len() as f32 * size * 1.22
    }

    /// Text fitted (wrapping) into a box: biggest size from max down; returns the height used.
    #[allow(clippy::too_many_arguments)]
    fn para_fit(&mut self, r: R, t: &str, f: F, max: f32, min: f32, max_lines: usize, fill: &str, a: Anchor) -> f32 {
        let (lines, size) = text::fit_wrapped(t, f, max, min, r.w, r.h, max_lines, 1.22);
        let x = match a {
            Anchor::Start => r.x,
            Anchor::Middle => r.x + r.w / 2.0,
            Anchor::End => r.right(),
        };
        for (i, l) in lines.iter().enumerate() {
            self.text(x, r.y + size * 0.95 + i as f32 * size * 1.22, l, f, size, fill, a, "");
        }
        lines.len() as f32 * size * 1.22
    }

    /// A picture in `r`: `slice` fills it (cropping), else it fits inside; `align` as in SVG.
    fn image(&mut self, key: &str, r: R, slice: bool, align: &str) -> bool {
        let Some(img) = self.imgs.get(key) else { return false };
        let clip = self.id("ic");
        let _ = write!(self.defs, r#"<clipPath id="{clip}"><rect x="{}" y="{}" width="{}" height="{}"/></clipPath>"#, n(r.x), n(r.y), n(r.w), n(r.h));
        let _ = write!(
            self.out,
            r#"<image x="{}" y="{}" width="{}" height="{}" preserveAspectRatio="{align} {}" clip-path="url(#{clip})" xlink:href="data:{};base64,{}"/>"#,
            n(r.x),
            n(r.y),
            n(r.w),
            n(r.h),
            if slice { "slice" } else { "meet" },
            img.mime,
            img.b64
        );
        true
    }

    /// The picture in a bevelled box, or an empty placeholder with `none` in it.
    fn picture(&mut self, key: &str, r: R, slice: bool, none: &str) {
        self.bevel(r, BG1, true);
        let inner = r.inset(3.0 * self.u);
        if !self.image(key, inner, slice, "xMidYMid") {
            let u = self.u;
            self.raw(&format!(
                r#"<path d="M{} {}l{} {}M{} {}l{} {}" stroke="{PANEL2}" stroke-width="{}"/>"#,
                n(inner.x),
                n(inner.y),
                n(inner.w),
                n(inner.h),
                n(inner.right()),
                n(inner.y),
                n(-inner.w),
                n(inner.h),
                n(2.0 * u)
            ));
            self.fit(inner.x + inner.w / 2.0, inner.y + inner.h / 2.0 + 10.0 * u, none, F::Semi, 28.0 * u, 14.0 * u, inner.w - 20.0 * u, FAINT, Anchor::Middle, "");
        }
    }

    /// The olive background with fine diagonal lines and a soft light from the top.
    fn background(&mut self) {
        let (g, l, p) = (self.id("bg"), self.id("lt"), self.id("pt"));
        let u = self.u;
        let _ = write!(
            self.defs,
            r##"<linearGradient id="{g}" x1="0" y1="0" x2="0.35" y2="1"><stop offset="0" stop-color="{BG0}"/><stop offset="1" stop-color="{BG1}"/></linearGradient><radialGradient id="{l}" cx="0.3" cy="0" r="0.9"><stop offset="0" stop-color="#f3e7a8" stop-opacity="0.13"/><stop offset="1" stop-color="#f3e7a8" stop-opacity="0"/></radialGradient><pattern id="{p}" width="{pw}" height="{pw}" patternUnits="userSpaceOnUse" patternTransform="rotate(35)"><rect width="{lw}" height="{pw}" fill="#000" fill-opacity="0.16"/></pattern>"##,
            pw = n(9.0 * u),
            lw = n(2.0 * u)
        );
        let all = R::new(0.0, 0.0, self.w, self.h);
        self.rect(all, &format!("url(#{g})"), "");
        self.rect(all, &format!("url(#{p})"), "");
        self.rect(all, &format!("url(#{l})"), "");
        // the outer bevel, two pixels
        let b = 4.0 * u;
        self.raw(&format!(
            r#"<rect x="{h}" y="{h}" width="{w}" height="{hh}" fill="none" stroke="{HI}" stroke-opacity="0.6" stroke-width="{b}"/>"#,
            h = n(b / 2.0),
            w = n(self.w - b),
            hh = n(self.h - b),
            b = n(b)
        ));
    }

    fn footer_h(&self) -> f32 {
        62.0 * self.u
    }

    /// The footer: the caption on the left, the Loner-Strike mark on the right.
    fn footer(&mut self) {
        let u = self.u;
        let fh = self.footer_h();
        let y = self.h - fh;
        self.rect(R::new(0.0, y, self.w, fh), "#0e100b", r#"fill-opacity="0.82""#);
        self.rect(R::new(0.0, y, self.w, 2.0 * u), SIGNAL, r#"fill-opacity="0.55""#);
        let pad = 40.0 * u;
        // the mark: the sad-loner tile, then the name
        let lh = 40.0 * u;
        let name_w = text::width("LONER-STRIKE", F::Stencil, 25.0 * u);
        let mx = self.w - pad - name_w;
        self.logo(mx - lh - 12.0 * u, y + (fh - lh) / 2.0 + 1.0 * u, lh);
        self.text(mx, y + fh / 2.0 + 9.0 * u, "LONER-STRIKE", F::Stencil, 25.0 * u, SIGNAL, Anchor::Start, r#"letter-spacing="0.5""#);
        let cap = self.caption.replace('\n', " ");
        let max_w = mx - lh - pad - 40.0 * u;
        let cap = cap.trim();
        if !cap.is_empty() {
            self.fit(pad, y + fh / 2.0 + 9.0 * u, cap, F::Semi, 26.0 * u, 17.0 * u, max_w, BONE, Anchor::Start, "");
        }
    }

    fn logo(&mut self, x: f32, y: f32, size: f32) {
        let _ = write!(self.out, r#"<svg x="{}" y="{}" width="{}" height="{}" viewBox="0 0 512 512">{}</svg>"#, n(x), n(y), n(size), n(size), logo_inner());
    }

    /// The content area: inside the margins, above the footer.
    fn area(&self) -> R {
        let pad = 44.0 * self.u;
        R::new(pad, pad * 0.85, self.w - 2.0 * pad, self.h - self.footer_h() - pad * 1.45)
    }

    /// Kicker (a small mustard tab), title (stencil), subtitle. Returns the height used.
    fn header(&mut self, r: R, kicker: &str, title: &str, sub: &str, title_max: f32) -> f32 {
        let u = self.u;
        let mut y = r.y;
        if !kicker.is_empty() {
            let k = kicker.caps();
            let ks = 20.0 * u;
            let kt = text::ellipsize(&k, F::Bold, ks, r.w - 22.0 * u - 1.5 * k.chars().count() as f32);
            let kw = (text::width(&kt, F::Bold, ks) + 1.5 * kt.chars().count() as f32).min(r.w) + 22.0 * u;
            self.rect(R::new(r.x, y, kw, 32.0 * u), SIGNAL, "");
            self.text(r.x + 11.0 * u, y + 23.0 * u, &kt, F::Bold, ks, INK, Anchor::Start, r#"letter-spacing="1.5""#);
            y += 32.0 * u + 12.0 * u;
        }
        if !title.is_empty() {
            let size = self.fit(r.x, y + title_max * 0.82, title, F::Stencil, title_max, title_max * 0.45, r.w, BONE, Anchor::Start, "");
            y += size * 1.02 + 6.0 * u;
        }
        if !sub.is_empty() {
            let h = self.para(r.x, y + 26.0 * u, sub, F::Semi, 29.0 * u, r.w, 2, DIM, Anchor::Start);
            y += h + 6.0 * u;
        }
        y - r.y + 10.0 * u
    }

    /// A clan crest: the picture `key` if the page sent one, else a shield in the clan's colors
    /// with its tag.
    fn crest(&mut self, key: &str, cx: f32, cy: f32, size: f32, clan: &Value) {
        let r = R::new(cx - size / 2.0, cy - size / 2.0, size, size);
        if self.image(key, r, false, "xMidYMid") {
            return;
        }
        let cols: Vec<&Value> = clan.get("colors").and_then(Value::as_array).map(|a| a.iter().collect()).unwrap_or_default();
        let name = s(clan, "name");
        let pal = [("#7c2a2a", "#541d1d", "#e9e6d8"), ("#24395c", "#4b93b8", "#e9e6d8"), ("#2f6b4f", "#22513b", "#e9e6d8"), ("#1d1f19", "#333828", "#8fae4f"), ("#6b4a86", "#4d3463", "#d9cf8d"), ("#e0912e", "#b5701f", "#1d1f19")];
        let p = pal[(hash(&name) as usize) % pal.len()];
        let c1 = color(cols.first().copied().unwrap_or(&Value::Null), p.0);
        let c2 = color(cols.get(1).copied().unwrap_or(&Value::Null), p.1);
        let c3 = color(cols.get(2).copied().unwrap_or(&Value::Null), p.2);
        let mut tag = s(clan, "tag");
        if tag.is_empty() {
            tag = name.split_whitespace().filter_map(|w| w.chars().next()).take(3).collect::<String>().caps();
        }
        let clip = self.id("cc");
        let sh = "M50 4 91 16v37c0 23-17 35-41 44C26 88 9 76 9 53V16Z";
        let _ = write!(self.defs, r#"<clipPath id="{clip}"><path d="{sh}"/></clipPath>"#);
        let k = size / 100.0;
        let _ = write!(
            self.out,
            r##"<g transform="translate({} {}) scale({})"><path d="{sh}" fill="#0e100b" transform="translate(2.5 3)" fill-opacity="0.6"/><path d="{sh}" fill="{c1}"/><g clip-path="url(#{clip})"><path d="M0 36h100v28H0z" fill="{c2}"/></g><path d="{sh}" fill="none" stroke="{c3}" stroke-width="3.5"/></g>"##,
            n(r.x),
            n(r.y),
            k
        );
        let (t, ts) = text::fit(&tag, F::Stencil, 34.0 * k, 12.0 * k, 64.0 * k);
        self.text(cx, r.y + 58.0 * k + ts * 0.36, &t, F::Stencil, ts, &c3, Anchor::Middle, "");
    }

    /// The clan named in the data's `clan` (object or name).
    fn clan(&self, k: &str) -> Value {
        match self.d.get(k) {
            Some(v @ Value::Object(_)) => v.clone(),
            Some(Value::String(name)) => serde_json::json!({ "name": name }),
            _ => serde_json::json!({}),
        }
    }

    fn has(&self, key: &str) -> bool {
        self.imgs.contains_key(key)
    }
}

/// The app's logo, ids made unique to the card.
fn logo_inner() -> &'static str {
    static L: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    L.get_or_init(|| {
        let src = include_str!("../../../ui/public/logo.svg");
        let start = src.find('>').map(|i| i + 1).unwrap_or(0);
        let end = src.rfind("</svg>").unwrap_or(src.len());
        src[start..end].replace("id=\"", "id=\"lslogo-").replace("url(#", "url(#lslogo-")
    })
}

// ---- blocks: the parts most templates are made of ---------------------------------------------

enum Block {
    /// two sides and their scores; winner 1 or 2 (0 a draw)
    Score { a: String, sa: String, b: String, sb: String, win: i64 },
    /// label / value tiles
    Tiles(Vec<(String, String)>),
    /// a heading and rows (left, right, highlighted)
    Rows { head: String, rows: Vec<(String, String, bool)> },
    Quote { text: String, by: String },
    Bullets(Vec<String>),
    /// one big value with a label under it
    Big { value: String, label: String, col: &'static str },
    /// two clans facing each other
    Versus { a: Value, b: Value, mid: String, sub: String },
    /// from one clan to another (a transfer)
    Move { from: Value, to: Value, label: String },
    /// people as cards with an initial: (name, note, highlighted)
    People { head: String, list: Vec<(String, String, bool)> },
    Bracket { rounds: Vec<Vec<[String; 4]>>, champion: String },
    Panels(Vec<(String, String, String)>),
    Shelf(Vec<(String, String, String)>),
    /// a step up: from one division to the next
    Steps { from: String, to: String },
    Text(String),
}

impl Block {
    fn pref(&self, w: f32, u: f32) -> f32 {
        match self {
            Block::Score { .. } => 150.0 * u,
            Block::Tiles(t) => {
                let cols = tile_cols(t.len(), w, u);
                let rows = t.len().div_ceil(cols.max(1));
                rows as f32 * 104.0 * u + (rows.saturating_sub(1)) as f32 * 12.0 * u
            }
            Block::Rows { rows, .. } => 40.0 * u + rows.len().min(8) as f32 * 42.0 * u,
            Block::Quote { text, .. } => text::wrap(text, F::Semi, 30.0 * u, w - 60.0 * u, 4).len() as f32 * 37.0 * u + 52.0 * u,
            Block::Bullets(b) => b.len().min(6) as f32 * 40.0 * u,
            Block::Big { .. } => 150.0 * u,
            Block::Versus { .. } => 250.0 * u,
            Block::Move { .. } => 200.0 * u,
            Block::People { list, head } => {
                let cols = ((w / (250.0 * u)).floor() as usize).clamp(1, 4);
                (list.len().min(12).div_ceil(cols)) as f32 * 74.0 * u + if head.is_empty() { 0.0 } else { 40.0 * u }
            }
            Block::Bracket { rounds, .. } => (rounds.first().map(|r| r.len()).unwrap_or(1).max(1) as f32 * 92.0 * u).max(200.0 * u),
            Block::Panels(p) => {
                let cols = if w > 900.0 * u { 3 } else { 2 };
                p.len().min(6).div_ceil(cols) as f32 * 250.0 * u
            }
            Block::Shelf(t) => t.len().min(12).div_ceil(if w > 900.0 * u { 6 } else { 4 }) as f32 * 220.0 * u,
            Block::Steps { .. } => 230.0 * u,
            Block::Text(t) => text::wrap(t, F::Body, 28.0 * u, w, 5).len() as f32 * 35.0 * u,
        }
    }

    /// Blocks that may grow to fill space.
    fn grows(&self) -> bool {
        !matches!(self, Block::Text(_) | Block::Quote { .. } | Block::Big { .. } | Block::Rows { .. } | Block::Bullets(_))
    }
}

fn tile_cols(count: usize, w: f32, u: f32) -> usize {
    let fit = ((w + 12.0 * u) / (180.0 * u)).floor().max(1.0) as usize;
    if count <= fit {
        count.max(1)
    } else {
        // even rows: 6 in 4 columns looks worse than 3 and 3
        let rows = count.div_ceil(fit);
        count.div_ceil(rows)
    }
}

/// Lays blocks out top to bottom in `r`, shrinking them to fit or spacing them out.
fn stack(c: &mut Ctx, r: R, blocks: &[Block]) {
    if blocks.is_empty() {
        return;
    }
    let u = c.u;
    let gap = 22.0 * u;
    let prefs: Vec<f32> = blocks.iter().map(|b| b.pref(r.w, u)).collect();
    let total: f32 = prefs.iter().sum();
    let avail = r.h - gap * (blocks.len() - 1) as f32;
    let k = if total > avail { avail / total } else { 1.0 };
    let mut hs: Vec<f32> = prefs.iter().map(|p| p * k).collect();
    // room left: blocks that grow take it (up to half again), the rest is space between
    let mut spare = avail - hs.iter().sum::<f32>();
    let growers: f32 = blocks.iter().zip(&hs).filter(|(b, _)| b.grows()).map(|(_, h)| *h).sum();
    if spare > 0.0 && growers > 0.0 {
        // (a card of only growing blocks fills its space; others grow up to double)
        let cap = if blocks.iter().all(Block::grows) { 4.0 } else { 1.0 };
        let g = (spare / growers).min(cap);
        for (b, h) in blocks.iter().zip(hs.iter_mut()) {
            if b.grows() {
                spare -= *h * g;
                *h *= 1.0 + g;
            }
        }
    }
    let extra_gap = if blocks.len() > 1 { (spare / (blocks.len() - 1) as f32).clamp(0.0, 40.0 * u) } else { 0.0 };
    // what's still left goes above and below, a little more below (it reads as centered)
    let left = (spare - extra_gap * (blocks.len() - 1) as f32).max(0.0);
    let mut y = r.y + left * 0.4;
    for (b, h) in blocks.iter().zip(hs) {
        draw_block(c, b, R::new(r.x, y, r.w, h));
        y += h + gap + extra_gap;
    }
}

fn draw_block(c: &mut Ctx, b: &Block, r: R) {
    let u = c.u;
    let sc = (r.h / b.pref(r.w, u)).clamp(0.45, 1.5);
    match b {
        Block::Score { a, sa, b, sb, win } => {
            let mid = r.x + r.w / 2.0;
            let big = 118.0 * u * sc.min(1.2);
            let ac = if *win == 1 { GOLD } else { BONE };
            let bc = if *win == 2 { GOLD } else { BONE };
            c.bevel(r, "#1b1f15", true);
            let base = r.y + r.h / 2.0 + big * 0.36;
            c.text(mid, base, ":", F::Head, big * 0.8, FAINT, Anchor::Middle, "");
            c.text(mid - 30.0 * u, base, sa, F::Head, big, ac, Anchor::End, "");
            c.text(mid + 30.0 * u, base, sb, F::Head, big, bc, Anchor::Start, "");
            let sw_a = text::width(sa, F::Head, big);
            let sw_b = text::width(sb, F::Head, big);
            let side_w = (r.w / 2.0 - 30.0 * u - sw_a.max(sw_b) - 40.0 * u).max(60.0 * u);
            let ny = r.y + r.h / 2.0 + 12.0 * u;
            c.fit(mid - 30.0 * u - sw_a - 28.0 * u, ny, a, F::Stencil, 40.0 * u * sc.min(1.2), 18.0 * u, side_w, if *win == 1 { GOLD } else { CT_COL }, Anchor::End, "");
            c.fit(mid + 30.0 * u + sw_b + 28.0 * u, ny, b, F::Stencil, 40.0 * u * sc.min(1.2), 18.0 * u, side_w, if *win == 2 { GOLD } else { T_COL }, Anchor::Start, "");
            let tag = match win {
                1 => Some((r.x + 20.0 * u, Anchor::Start)),
                2 => Some((r.right() - 20.0 * u, Anchor::End)),
                _ => None,
            };
            if let Some((x, a)) = tag {
                c.text(x, r.y + 30.0 * u, "WINNER", F::Bold, 18.0 * u, GOLD, a, r#"letter-spacing="2""#);
            }
        }
        Block::Tiles(t) => {
            let cols = tile_cols(t.len(), r.w, u);
            let rows = t.len().div_ceil(cols.max(1)).max(1);
            let g = 12.0 * u;
            let tw = (r.w - g * (cols - 1) as f32) / cols as f32;
            let th = ((r.h - g * (rows - 1) as f32) / rows as f32).min(170.0 * u);
            for (i, (l, v)) in t.iter().enumerate() {
                let (row, col) = (i / cols, i % cols);
                let tr = R::new(r.x + col as f32 * (tw + g), r.y + row as f32 * (th + g), tw, th);
                c.bevel(tr, PANEL, false);
                let vs = (th * 0.5).min(64.0 * u);
                c.fit(tr.x + tw / 2.0, tr.y + th * 0.56, v, F::Head, vs, vs * 0.4, tw - 18.0 * u, BONE, Anchor::Middle, "");
                c.fit(tr.x + tw / 2.0, tr.y + th * 0.84, &l.caps(), F::Bold, (th * 0.17).min(21.0 * u), 11.0 * u, tw - 14.0 * u, SIGNAL, Anchor::Middle, r#"letter-spacing="1""#);
            }
        }
        Block::Rows { head, rows } => {
            let mut y = r.y;
            if !head.is_empty() {
                c.text(r.x, y + 26.0 * u * sc.min(1.0), &head.caps(), F::Bold, 22.0 * u * sc.min(1.0), SIGNAL, Anchor::Start, r#"letter-spacing="1.5""#);
                y += 40.0 * u * sc.min(1.0);
            }
            let rh = (42.0 * u * sc).min(56.0 * u);
            for (i, (l, rt, hi)) in rows.iter().enumerate() {
                if y + rh > r.bottom() + 1.0 {
                    break;
                }
                let rr = R::new(r.x, y, r.w, rh - 4.0 * u);
                c.rect(rr, if *hi { PANEL2 } else if i % 2 == 0 { PANEL } else { "#30362a" }, "");
                if *hi {
                    c.rect(R::new(r.x, y, 5.0 * u, rh - 4.0 * u), GOLD, "");
                }
                let ts = (rh * 0.5).min(26.0 * u);
                let rw = text::width(rt, F::Head, ts).min(r.w * 0.45);
                c.fit(r.x + 16.0 * u, y + rh * 0.62, l, F::Semi, ts, ts * 0.6, r.w - rw - 48.0 * u, if *hi { BONE } else { DIM }, Anchor::Start, "");
                c.fit(r.right() - 16.0 * u, y + rh * 0.62, rt, F::Head, ts, ts * 0.6, r.w * 0.45, if *hi { GOLD } else { BONE }, Anchor::End, "");
                y += rh;
            }
        }
        Block::Quote { text: t, by } => {
            c.rect(R::new(r.x, r.y, 6.0 * u, r.h), SIGNAL, "");
            c.text(r.x + 22.0 * u, r.y + 62.0 * u * sc.min(1.0), "\u{201C}", F::Head, 80.0 * u * sc.min(1.0), SIGNAL, Anchor::Start, r#"fill-opacity="0.5""#);
            let body = R::new(r.x + 60.0 * u, r.y + 4.0 * u, r.w - 60.0 * u, r.h - 44.0 * u);
            c.para_fit(body, t, F::Semi, 32.0 * u, 16.0 * u, 4, BONE, Anchor::Start);
            if !by.is_empty() {
                c.fit(r.x + 60.0 * u, r.bottom() - 8.0 * u, &format!("— {by}"), F::Bold, 22.0 * u, 13.0 * u, r.w - 60.0 * u, SIGNAL, Anchor::Start, "");
            }
        }
        Block::Bullets(list) => {
            let lh = (r.h / list.len().min(6).max(1) as f32).min(56.0 * u);
            for (i, l) in list.iter().take(6).enumerate() {
                let y = r.y + i as f32 * lh;
                c.raw(&format!(r#"<path d="M{} {}l{} {}l{} {}z" fill="{GOLD}"/>"#, n(r.x), n(y + lh * 0.3), n(lh * 0.32), n(lh * 0.2), n(-lh * 0.32), n(lh * 0.2)));
                c.fit(r.x + lh * 0.55, y + lh * 0.66, l, F::Semi, (lh * 0.62).min(30.0 * u), 14.0 * u, r.w - lh * 0.6, BONE, Anchor::Start, "");
            }
        }
        Block::Big { value, label, col } => {
            let vs = (r.h * 0.66).min(150.0 * u);
            c.fit(r.x, r.y + vs * 0.86, value, F::Stencil, vs, vs * 0.35, r.w, col, Anchor::Start, "");
            c.fit(r.x, r.bottom() - 6.0 * u, &label.caps(), F::Bold, (r.h * 0.16).min(26.0 * u), 12.0 * u, r.w, SIGNAL, Anchor::Start, r#"letter-spacing="2""#);
        }
        Block::Versus { a, b, mid, sub } => {
            let cs = (r.h * 0.62).min(r.w * 0.26);
            let cy = r.y + cs / 2.0 + 6.0 * u;
            let ax = r.x + r.w * 0.2;
            let bx = r.right() - r.w * 0.2;
            c.crest("crest", ax, cy, cs, a);
            c.crest("crest_b", bx, cy, cs, b);
            let ny = cy + cs / 2.0 + 40.0 * u * sc.min(1.0);
            let nw = r.w * 0.38;
            c.fit(ax, ny, &s(a, "name"), F::Stencil, 38.0 * u, 16.0 * u, nw, CT_COL, Anchor::Middle, "");
            c.fit(bx, ny, &s(b, "name"), F::Stencil, 38.0 * u, 16.0 * u, nw, T_COL, Anchor::Middle, "");
            let mx = r.x + r.w / 2.0;
            c.fit(mx, cy + 20.0 * u, mid, F::Head, 92.0 * u * sc.min(1.2), 30.0 * u, r.w * 0.24, BONE, Anchor::Middle, "");
            if !sub.is_empty() {
                c.fit(mx, cy + 62.0 * u, &sub.caps(), F::Bold, 22.0 * u, 12.0 * u, r.w * 0.26, SIGNAL, Anchor::Middle, r#"letter-spacing="2""#);
            }
        }
        Block::Move { from, to, label } => {
            let cs = (r.h * 0.62).min(r.w * 0.22);
            let cy = r.y + cs / 2.0 + 4.0 * u;
            let ax = r.x + r.w * 0.17;
            let bx = r.right() - r.w * 0.17;
            c.crest("crest", ax, cy, cs, from);
            c.crest("crest_b", bx, cy, cs, to);
            let ny = cy + cs / 2.0 + 34.0 * u;
            c.fit(ax, ny, &s(from, "name"), F::Semi, 28.0 * u, 14.0 * u, r.w * 0.32, DIM, Anchor::Middle, "");
            c.fit(bx, ny, &s(to, "name"), F::Bold, 28.0 * u, 14.0 * u, r.w * 0.32, BONE, Anchor::Middle, "");
            // the arrow
            let (x0, x1) = (ax + cs * 0.7, bx - cs * 0.7);
            let ah = 22.0 * u;
            c.raw(&format!(
                r#"<path d="M{x0} {y}H{xm}" stroke="{GOLD}" stroke-width="{sw}" stroke-dasharray="{da} {db}"/><path d="M{xm} {y0}L{x1} {y}L{xm} {y1}z" fill="{GOLD}"/>"#,
                x0 = n(x0),
                xm = n(x1 - ah),
                x1 = n(x1),
                y = n(cy),
                y0 = n(cy - ah * 0.8),
                y1 = n(cy + ah * 0.8),
                sw = n(8.0 * u),
                da = n(18.0 * u),
                db = n(10.0 * u)
            ));
            if !label.is_empty() {
                c.fit((x0 + x1) / 2.0, cy - 26.0 * u, &label.caps(), F::Bold, 24.0 * u, 12.0 * u, x1 - x0, SIGNAL, Anchor::Middle, r#"letter-spacing="2""#);
            }
        }
        Block::People { head, list } => {
            let mut y = r.y;
            if !head.is_empty() {
                c.text(r.x, y + 26.0 * u, &head.caps(), F::Bold, 22.0 * u, SIGNAL, Anchor::Start, r#"letter-spacing="1.5""#);
                y += 40.0 * u;
            }
            let cols = ((r.w / (250.0 * u)).floor() as usize).clamp(1, 4).min(list.len().max(1));
            let rows = list.len().min(12).div_ceil(cols).max(1);
            let g = 10.0 * u;
            let cw = (r.w - g * (cols - 1) as f32) / cols as f32;
            let ch = ((r.bottom() - y - g * (rows - 1) as f32) / rows as f32).min(if list.len() <= 6 { 150.0 } else { 110.0 } * u);
            for (i, (name, note, hi)) in list.iter().take(12).enumerate() {
                let (row, col) = (i / cols, i % cols);
                let pr = R::new(r.x + col as f32 * (cw + g), y + row as f32 * (ch + g), cw, ch);
                c.bevel(pr, if *hi { PANEL2 } else { PANEL }, false);
                let rad = ch * 0.32;
                let hues = ["#7c2a2a", "#24395c", "#2f6b4f", "#6b4a86", "#b5701f", "#4b93b8", "#8f3020", "#22513b"];
                let hue = hues[(hash(name) as usize) % hues.len()];
                c.raw(&format!(r#"<circle cx="{}" cy="{}" r="{}" fill="{hue}" stroke="{}" stroke-width="{}"/>"#, n(pr.x + 14.0 * u + rad), n(pr.y + ch / 2.0), n(rad), if *hi { GOLD } else { LINE }, n(2.0 * u)));
                let ini: String = name.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().collect::<String>().caps()).unwrap_or_else(|| "?".into());
                c.text(pr.x + 14.0 * u + rad, pr.y + ch / 2.0 + rad * 0.36, &ini, F::Head, rad, BONE, Anchor::Middle, "");
                let tx = pr.x + 26.0 * u + rad * 2.0;
                let tw = pr.right() - tx - 10.0 * u;
                if note.is_empty() {
                    c.fit(tx, pr.y + ch * 0.6, name, F::Head, (ch * 0.32).min(40.0 * u), 12.0 * u, tw, BONE, Anchor::Start, "");
                } else {
                    c.fit(tx, pr.y + ch * 0.48, name, F::Head, (ch * 0.3).min(38.0 * u), 12.0 * u, tw, BONE, Anchor::Start, "");
                    c.fit(tx, pr.y + ch * 0.78, note, F::Semi, (ch * 0.21).min(27.0 * u), 11.0 * u, tw, if *hi { GOLD } else { DIM }, Anchor::Start, "");
                }
            }
        }
        Block::Bracket { rounds, champion } => draw_bracket(c, r, rounds, champion),
        Block::Panels(p) => {
            let cols = if r.h > r.w * 1.1 { if p.len() <= 3 { 1 } else { 2 } } else if r.w > 900.0 * u { 3 } else { 2 };
            let cols = cols.min(p.len().max(1));
            let rows = p.len().min(6).div_ceil(cols).max(1);
            let g = 14.0 * u;
            let pw = (r.w - g * (cols - 1) as f32) / cols as f32;
            let ph = (r.h - g * (rows - 1) as f32) / rows as f32;
            for (i, (title, body, stat)) in p.iter().take(6).enumerate() {
                let (row, col) = (i / cols, i % cols);
                let pr = R::new(r.x + col as f32 * (pw + g), r.y + row as f32 * (ph + g), pw, ph);
                c.bevel(pr, PANEL, false);
                let inner = pr.inset(16.0 * u);
                c.rect(R::new(pr.x, pr.y, pr.w, 6.0 * u), if i % 2 == 0 { GOLD } else { RED }, "");
                c.text(inner.x, inner.y + 30.0 * u, &format!("{:02}", i + 1), F::Head, 30.0 * u, FAINT, Anchor::Start, "");
                c.fit(inner.x + 48.0 * u, inner.y + 30.0 * u, &title.caps(), F::Stencil, 30.0 * u, 14.0 * u, inner.w - 48.0 * u, BONE, Anchor::Start, "");
                let stat_h = if stat.is_empty() { 0.0 } else { (inner.h * 0.3).min(96.0 * u) };
                let body_r = R::new(inner.x, inner.y + 52.0 * u, inner.w, inner.h - 56.0 * u - stat_h);
                c.para_fit(body_r, body, F::Body, (inner.h * 0.085).clamp(26.0 * u, 38.0 * u), 13.0 * u, 8, DIM, Anchor::Start);
                if !stat.is_empty() {
                    c.fit(inner.x, inner.bottom() - 6.0 * u, stat, F::Head, stat_h * 0.8, 14.0 * u, inner.w, GOLD, Anchor::Start, "");
                }
            }
        }
        Block::Shelf(t) => draw_shelf(c, r, t),
        Block::Steps { from, to } => {
            let sw = r.w * 0.36;
            let low = R::new(r.x, r.y + r.h * 0.42, sw, r.h * 0.58);
            let high = R::new(r.right() - sw, r.y + r.h * 0.08, sw, r.h * 0.92);
            c.bevel(low, PANEL, false);
            c.bevel(high, PANEL2, false);
            c.rect(R::new(high.x, high.y, high.w, 6.0 * u), GOLD, "");
            c.fit(low.x + sw / 2.0, low.y + low.h * 0.5 + 12.0 * u, &from.caps(), F::Stencil, 38.0 * u, 14.0 * u, sw - 24.0 * u, DIM, Anchor::Middle, "");
            c.fit(high.x + sw / 2.0, high.y + high.h * 0.5 + 16.0 * u, &to.caps(), F::Stencil, 48.0 * u, 16.0 * u, sw - 24.0 * u, GOLD, Anchor::Middle, "");
            // the arrow up, between the steps
            let (mx, gw) = (r.x + r.w / 2.0, r.w - 2.0 * sw);
            let (top, bot) = (r.y + r.h * 0.12, r.bottom() - r.h * 0.18);
            let hw = (gw * 0.36).min(70.0 * u);
            let head = hw * 1.1;
            c.raw(&format!(
                r#"<path d="M{x0} {top}L{x1} {hy}H{x2}V{bot}H{x3}V{hy}H{x4}Z" fill="{GOLD}"/>"#,
                x0 = n(mx),
                top = n(top),
                x1 = n(mx + hw),
                hy = n(top + head),
                x2 = n(mx + hw * 0.42),
                bot = n(bot),
                x3 = n(mx - hw * 0.42),
                x4 = n(mx - hw)
            ));
            c.fit(mx, r.bottom() - 6.0 * u, "PROMOTED", F::Bold, 24.0 * u, 11.0 * u, gw - 8.0 * u, SIGNAL, Anchor::Middle, r#"letter-spacing="2""#);
        }
        Block::Text(t) => {
            c.para_fit(r, t, F::Body, 28.0 * u, 14.0 * u, 5, DIM, Anchor::Start);
        }
    }
}

fn draw_bracket(c: &mut Ctx, r: R, rounds: &[Vec<[String; 4]>], champion: &str) {
    let u = c.u;
    let nr = rounds.len().max(1);
    let champ_w = if champion.is_empty() { 0.0 } else { r.w * 0.22 };
    let g = 26.0 * u;
    let cw = (r.w - champ_w - g * nr as f32) / nr as f32;
    let mut centers: Vec<Vec<f32>> = Vec::new();
    for (ri, round) in rounds.iter().enumerate() {
        let m = round.len().max(1);
        let slot = r.h / m as f32;
        let bh = (slot * 0.78).min(84.0 * u);
        let x = r.x + ri as f32 * (cw + g);
        let mut cs = Vec::new();
        for (mi, [a, b, sa, sb]) in round.iter().enumerate() {
            let cy = r.y + slot * (mi as f32 + 0.5);
            cs.push(cy);
            let br = R::new(x, cy - bh / 2.0, cw, bh);
            c.bevel(br, PANEL, false);
            let win_a = sa.parse::<i64>().ok() > sb.parse::<i64>().ok();
            let win_b = sb.parse::<i64>().ok() > sa.parse::<i64>().ok();
            let ts = (bh * 0.3).min(24.0 * u);
            for (k, (name, score, won)) in [(a, sa, win_a), (b, sb, win_b)].into_iter().enumerate() {
                let ly = br.y + bh * (0.36 + 0.42 * k as f32);
                if won {
                    c.rect(R::new(br.x, br.y + bh * 0.5 * k as f32 + 2.0 * u, 5.0 * u, bh * 0.5 - 4.0 * u), GOLD, "");
                }
                let sw = text::width(score, F::Head, ts) + 10.0 * u;
                c.fit(br.x + 14.0 * u, ly, name, if won { F::Bold } else { F::Body }, ts, 10.0 * u, cw - sw - 28.0 * u, if won { BONE } else { DIM }, Anchor::Start, "");
                c.text(br.right() - 12.0 * u, ly, score, F::Head, ts, if won { GOLD } else { FAINT }, Anchor::End, "");
            }
            c.rect(R::new(br.x + 8.0 * u, br.y + bh / 2.0, cw - 16.0 * u, 1.0 * u), LINE, "");
        }
        // lines to the next round
        if let Some(prev) = centers.last() {
            let px = x - g;
            for (i, cy) in cs.iter().enumerate() {
                for p in prev.iter().skip(i * 2).take(2) {
                    c.raw(&format!(r#"<path d="M{} {}H{}V{}H{}" fill="none" stroke="{HI}" stroke-width="{}"/>"#, n(px), n(*p), n(px + g / 2.0), n(*cy), n(x), n(2.0 * u)));
                }
            }
        }
        centers.push(cs);
    }
    if !champion.is_empty() {
        let x = r.right() - champ_w;
        let cy = r.y + r.h / 2.0;
        trophy(c, x + champ_w / 2.0, cy - 20.0 * u, (r.h * 0.42).min(champ_w * 0.8), "cup");
        c.text(x + champ_w / 2.0, cy + r.h * 0.22, "CHAMPIONS", F::Bold, 20.0 * u, SIGNAL, Anchor::Middle, r#"letter-spacing="2""#);
        c.fit(x + champ_w / 2.0, cy + r.h * 0.22 + 38.0 * u, champion, F::Stencil, 36.0 * u, 14.0 * u, champ_w, GOLD, Anchor::Middle, "");
        if let Some(last) = centers.last().and_then(|l| l.first()) {
            let lx = r.x + (nr - 1) as f32 * (cw + g) + cw;
            c.raw(&format!(r#"<path d="M{} {}H{}" stroke="{GOLD}" stroke-width="{}"/>"#, n(lx), n(*last), n(x + 6.0 * u), n(3.0 * u)));
        }
    }
}

/// A trophy drawn at (cx, cy), about `size` tall: "cup", "medal", "plaque" or "star".
fn trophy(c: &mut Ctx, cx: f32, cy: f32, size: f32, kind: &str) {
    let g = c.id("tg");
    let _ = write!(c.defs, r##"<linearGradient id="{g}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fff1b0"/><stop offset="0.45" stop-color="{GOLD}"/><stop offset="1" stop-color="#8a6417"/></linearGradient>"##);
    let k = size / 100.0;
    let body = match kind {
        "medal" => format!(r##"<path d="M30 0h14l10 34H40zM70 0H56L46 34h14z" fill="#7c2a2a"/><path d="M38 0h6l10 34h-6zM62 0h-6L46 34h6z" fill="#24395c"/><circle cx="50" cy="66" r="30" fill="url(#{g})" stroke="#5c4310" stroke-width="2.5"/><path d="M50 48l5.3 11 12 1.7-8.7 8.4 2 12L50 75.4 39.4 81l2-12-8.7-8.4 12-1.7z" fill="#5c4310" fill-opacity="0.75"/>"##),
        "plaque" => format!(r##"<path d="M16 8h68v76H16z" fill="#4a2f1a" stroke="#2a1a0e" stroke-width="2"/><path d="M26 18h48v40H26z" fill="url(#{g})"/><path d="M32 66h36v8H32z" fill="url(#{g})"/><path d="M34 30h32M34 38h32M38 46h24" stroke="#5c4310" stroke-width="3"/>"##),
        "star" => format!(r##"<path d="M50 4l13.5 28 30.5 4.4-22 21.4 5.2 30.4L50 74 22.8 88.2 28 57.8 6 36.4l30.5-4.4z" fill="url(#{g})" stroke="#5c4310" stroke-width="2.5"/>"##),
        _ => format!(r##"<path d="M24 6h52v30c0 18-11 30-26 30S24 54 24 36z" fill="url(#{g})" stroke="#5c4310" stroke-width="2"/><path d="M24 14H10c0 18 8 26 16 27M76 14h14c0 18-8 26-16 27" fill="none" stroke="url(#{g})" stroke-width="6"/><path d="M44 64h12v14H44z" fill="url(#{g})"/><path d="M30 78h40v8H30zM24 86h52v10H24z" fill="url(#{g})" stroke="#5c4310" stroke-width="1.5"/><path d="M34 14c0 16 3 26 10 32" fill="none" stroke="#fff6cc" stroke-width="3" stroke-opacity="0.7"/>"##),
    };
    let _ = write!(c.out, r#"<g transform="translate({} {}) scale({})">{body}</g>"#, n(cx - size / 2.0), n(cy - size / 2.0), k);
}

fn draw_shelf(c: &mut Ctx, r: R, items: &[(String, String, String)]) {
    let u = c.u;
    let cols = if r.w > 900.0 * u { 6 } else { 4 }.min(items.len().max(1));
    let rows = items.len().min(12).div_ceil(cols).max(1);
    let rh = r.h / rows as f32;
    let cw = r.w / cols as f32;
    let wood = c.id("wd");
    let _ = write!(c.defs, r##"<linearGradient id="{wood}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#6b4526"/><stop offset="1" stop-color="#3a2414"/></linearGradient>"##);
    c.bevel(r, "#1a1410", true);
    for row in 0..rows {
        let sy = r.y + (row + 1) as f32 * rh - 18.0 * u;
        c.rect(R::new(r.x + 6.0 * u, sy, r.w - 12.0 * u, 14.0 * u), &format!("url(#{wood})"), "");
    }
    for (i, (name, year, kind)) in items.iter().take(12).enumerate() {
        let (row, col) = (i / cols, i % cols);
        let cx = r.x + cw * (col as f32 + 0.5);
        let shelf = r.y + (row + 1) as f32 * rh - 18.0 * u;
        let ts = (rh * 0.55).min(cw * 0.7);
        trophy(c, cx, shelf - rh * 0.2 - ts * 0.5, ts, kind);
        c.fit(cx, shelf - rh * 0.1 + 2.0 * u, name, F::Bold, (rh * 0.085).min(20.0 * u), 10.0 * u, cw - 12.0 * u, BONE, Anchor::Middle, "");
        c.fit(cx, shelf - 4.0 * u, year, F::Semi, (rh * 0.07).min(17.0 * u), 9.0 * u, cw - 12.0 * u, SIGNAL, Anchor::Middle, "");
    }
}

// ---- layouts ----------------------------------------------------------------------------------

/// What sits beside (wide) or above (square, story) the blocks.
enum Aside {
    None,
    /// a picture (or a placeholder saying `none`); `slice` crops to fill
    Picture { key: &'static str, slice: bool, none: String },
    Crest(Value),
    Trophy(&'static str),
}

/// The standard card: header, an aside, blocks.
/// A fixed word on a card in the app's language. The page sends its words as data.labels (each
/// card's English word -> the page's, with {{placeholders}} kept), in any script (text.rs draws
/// Latin, Cyrillic and Greek with the bundled fonts, the rest with the system's). Without labels
/// (an agent, an older page): the English.
fn lab(d: &Value, en: &str) -> String {
    d["labels"][en].as_str().map(str::trim).filter(|t| !t.is_empty() && t.chars().count() <= 80).map(str::to_string).unwrap_or_else(|| en.to_string())
}

/// lab with one {{name}} filled in
fn lab1(d: &Value, en: &str, name: &str, value: &str) -> String {
    lab(d, en).replace(&format!("{{{{{name}}}}}"), value)
}

fn classic(c: &mut Ctx, kicker: &str, title: &str, sub: &str, aside: Aside, blocks: Vec<Block>) {
    let a = c.area();
    let u = c.u;
    let has_aside = !matches!(aside, Aside::None);
    if c.wide() && has_aside {
        let frac = match aside {
            Aside::Picture { .. } => 0.44,
            _ => 0.3,
        };
        let aw = a.w * frac;
        let main = R::new(a.x, a.y, a.w - aw - 36.0 * u, a.h);
        let side = R::new(a.right() - aw, a.y, aw, a.h);
        draw_aside(c, &aside, side);
        let hh = c.header(main, kicker, title, sub, 76.0 * u);
        stack(c, main.below(hh + 8.0 * u), &blocks);
    } else {
        let hh = c.header(a, kicker, title, sub, if c.wide() { 80.0 * u } else { 92.0 * u });
        let rest = a.below(hh + 8.0 * u);
        if has_aside {
            let tall = c.h / c.w > 1.4;
            let ah = match aside {
                Aside::Picture { .. } => rest.h * if tall { 0.46 } else if blocks.is_empty() { 1.0 } else { 0.5 },
                _ => rest.h * if tall { 0.3 } else { 0.34 },
            };
            draw_aside(c, &aside, rest.top(ah));
            stack(c, rest.below(ah + 26.0 * u), &blocks);
        } else {
            stack(c, rest, &blocks);
        }
    }
}

fn draw_aside(c: &mut Ctx, aside: &Aside, r: R) {
    match aside {
        Aside::None => {}
        Aside::Picture { key, slice, none } => c.picture(key, r, *slice, none),
        Aside::Crest(clan) => {
            let size = r.w.min(r.h) * 0.92;
            c.crest("crest", r.x + r.w / 2.0, r.y + r.h / 2.0, size, clan);
        }
        Aside::Trophy(kind) => {
            let size = r.w.min(r.h) * 0.9;
            let (gl, cx, cy) = (c.id("gl"), r.x + r.w / 2.0, r.y + r.h / 2.0);
            let _ = write!(c.defs, r##"<radialGradient id="{gl}"><stop offset="0" stop-color="{GOLD}" stop-opacity="0.35"/><stop offset="1" stop-color="{GOLD}" stop-opacity="0"/></radialGradient>"##);
            c.raw(&format!(r#"<circle cx="{}" cy="{}" r="{}" fill="url(#{gl})"/>"#, n(cx), n(cy), n(size * 0.62)));
            trophy(c, cx, cy, size * 0.8, kind);
        }
    }
}

fn you_tiles(you: &Value, d: &Value) -> Vec<(String, String)> {
    let mut t = Vec::new();
    for (k, label) in [("kills", "Kills"), ("deaths", "Deaths"), ("assists", "Assists"), ("kd", "K/D"), ("hs_pct", "Headshots"), ("adr", "ADR"), ("mvps", "MVPs"), ("rating", "Rating")] {
        let v = s(you, k);
        if !v.is_empty() {
            t.push((lab(d, label), if k == "hs_pct" && !v.ends_with('%') { format!("{v}%") } else { v }));
        }
    }
    t.extend(pairs(you, "extra"));
    t
}

// ---- templates --------------------------------------------------------------------------------

fn t_match(c: &mut Ctx) {
    let d = c.d;
    let teams = arr(d, "teams");
    let team = |i: usize| teams.get(i).cloned().unwrap_or(Value::Null);
    let (a, b) = (team(0), team(1));
    let win = d.get("winner").and_then(Value::as_i64).unwrap_or(0);
    let map = s(d, "map");
    let mode = s(d, "mode");
    let date = s(d, "date");
    let mut blocks = vec![Block::Score { a: or(&s(&a, "name"), &lab(d, "Team 1")), sa: or(&s(&a, "score"), "0"), b: or(&s(&b, "name"), &lab(d, "Team 2")), sb: or(&s(&b, "score"), "0"), win }];
    if let Some(mvp) = d.get("mvp").filter(|m| !s(m, "name").is_empty()) {
        blocks.push(Block::Rows { head: lab(d, "Player of the match"), rows: vec![(s(mvp, "name"), s(mvp, "line"), true)] });
    }
    let you = d.get("you").map(|y| you_tiles(y, d)).unwrap_or_default();
    if !you.is_empty() {
        blocks.push(Block::Tiles(you));
    } else if blocks.len() == 1 {
        let ps: Vec<(String, String, bool)> = [&a, &b].iter().flat_map(|t| strings(t, "players").into_iter().take(5).map(|p| (p, s(t, "name"), false))).collect();
        if !ps.is_empty() {
            blocks.push(Block::People { head: lab(d, "On the server"), list: ps.into_iter().map(|(p, t, h)| (p, t, h)).collect() });
        }
    }
    let sub = [mode, date].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("  ·  ");
    classic(c, &or(&s(d, "kicker"), &lab(d, "Match result")), &or(&map, &lab(d, "Match")), &sub, Aside::None, blocks);
}

fn or(s: &str, d: &str) -> String {
    if s.trim().is_empty() {
        d.to_string()
    } else {
        s.to_string()
    }
}

fn t_highlight(c: &mut Ctx) {
    let d = c.d;
    let kind = s(d, "kind");
    let label = match kind.as_str() {
        "ace" => lab(d, "ACE"),
        "clutch" => lab(d, "CLUTCH"),
        "best_round" => lab(d, "BEST ROUND"),
        "multikill" => lab(d, "MULTI-KILL"),
        _ => String::new(),
    };
    let title = or(&s(d, "title"), &if label.is_empty() { lab(d, "Highlight") } else { label.clone() });
    let sub = [s(d, "map"), s(d, "round"), s(d, "detail")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("  ·  ");
    let mut blocks = Vec::new();
    let big = s(d, "big");
    if !big.is_empty() {
        blocks.push(Block::Big { value: big, label: s(d, "big_label"), col: GOLD });
    }
    let t = pairs(d, "stats");
    if !t.is_empty() {
        blocks.push(Block::Tiles(t));
    }
    let kills = strings(d, "kills");
    if !kills.is_empty() {
        blocks.push(Block::Bullets(kills));
    }
    let aside = if c.has("main") { Aside::Picture { key: "main", slice: true, none: String::new() } } else { Aside::Trophy("star") };
    classic(c, &or(&s(d, "kicker"), &lab(d, "Highlight")), &title, &sub, aside, blocks);
}

fn t_stats(c: &mut Ctx) {
    let d = c.d;
    let mut t = d.get("you").map(|y| you_tiles(y, d)).unwrap_or_default();
    t.extend(pairs(d, "stats"));
    let rows: Vec<(String, String, bool)> = arr(d, "rows").iter().map(|r| (s(r, "label"), s(r, "value"), r.get("hi").and_then(Value::as_bool).unwrap_or(false))).collect();
    let mut blocks = vec![Block::Tiles(t)];
    if !rows.is_empty() {
        blocks.push(Block::Rows { head: s(d, "rows_title"), rows });
    }
    classic(c, &or(&s(d, "kicker"), &lab(d, "My stats")), &or(&s(d, "title"), &lab(d, "Stats")), &s(d, "sub"), Aside::None, blocks);
}

fn t_season(c: &mut Ctx) {
    let d = c.d;
    let clan = c.clan("clan");
    let mut blocks = vec![Block::Big { value: or(&s(d, "place"), "-"), label: [s(d, "division"), s(d, "record")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("  ·  "), col: GOLD }];
    let t = pairs(d, "stats");
    if !t.is_empty() {
        blocks.push(Block::Tiles(t));
    }
    let hl = strings(d, "highlights");
    if !hl.is_empty() {
        blocks.push(Block::Bullets(hl));
    }
    classic(c, &or(&s(d, "kicker"), &lab1(d, "{{season}} final", "season", &or(&s(d, "season"), &lab(d, "Season")))), &or(&s(&clan, "name"), &lab(d, "Season")), &s(d, "sub"), Aside::Crest(clan), blocks);
}

fn t_promotion(c: &mut Ctx) {
    let d = c.d;
    let clan = c.clan("clan");
    let mut blocks = vec![Block::Steps { from: or(&s(d, "from"), &lab(d, "Division 2")), to: or(&s(d, "to"), &lab(d, "Division 1")) }];
    let note = s(d, "note");
    if !note.is_empty() {
        blocks.push(Block::Text(note));
    }
    classic(c, &or(&s(d, "kicker"), &lab(d, "Promotion")), &or(&s(&clan, "name"), &lab(d, "Promoted")), &s(d, "sub"), Aside::Crest(clan), blocks);
}

fn t_lan(c: &mut Ctx) {
    let d = c.d;
    let clan = c.clan("clan");
    let mut blocks = vec![Block::Big { value: or(&s(d, "place"), "1st"), label: [s(d, "event_place"), s(d, "prize")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("  ·  "), col: GOLD }];
    let roster = strings(d, "roster");
    if !roster.is_empty() {
        blocks.push(Block::People { head: or(&s(&clan, "name"), &lab(d, "Roster")), list: roster.into_iter().map(|p| (p, String::new(), false)).collect() });
    }
    classic(c, &or(&s(d, "kicker"), &lab(d, "LAN trophy")), &or(&s(d, "event"), &lab(d, "LAN")), &s(d, "sub"), Aside::Trophy("cup"), blocks);
}

fn t_rivalry(c: &mut Ctx) {
    let d = c.d;
    let (a, b) = (c.clan("clan"), c.clan("rival"));
    let mut blocks = vec![Block::Versus { a, b, mid: or(&s(d, "head_to_head"), &lab(d, "VS")), sub: or(&s(d, "label"), &lab(d, "Head to head")) }];
    if let Some(r) = d.get("result").filter(|r| r.is_object()) {
        let (sa, sb) = (s(r, "score_a"), s(r, "score_b"));
        let win = match (sa.parse::<i64>(), sb.parse::<i64>()) {
            (Ok(x), Ok(y)) if x > y => 1,
            (Ok(x), Ok(y)) if y > x => 2,
            _ => 0,
        };
        let names = (s(&c.clan("clan"), "tag"), s(&c.clan("rival"), "tag"));
        blocks.push(Block::Score { a: or(&names.0, &s(&c.clan("clan"), "name")), sa, b: or(&names.1, &s(&c.clan("rival"), "name")), sb, win });
    }
    let t = pairs(d, "stats");
    if !t.is_empty() {
        blocks.push(Block::Tiles(t));
    }
    let title = or(&s(d, "title"), &lab(d, "Grudge match"));
    let sub = [s(d, "map"), s(d, "sub")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("  ·  ");
    classic(c, &or(&s(d, "kicker"), &lab(d, "Rivalry")), &title, &sub, Aside::None, blocks);
}

fn t_hof(c: &mut Ctx) {
    let d = c.d;
    let u = c.u;
    let a = c.area();
    // dark wood, a brass plate, engraved lines
    let (wood, brass) = (c.id("wd"), c.id("br"));
    let _ = write!(
        c.defs,
        r##"<linearGradient id="{wood}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#5a3a20"/><stop offset="0.5" stop-color="#3d2614"/><stop offset="1" stop-color="#24160b"/></linearGradient><linearGradient id="{brass}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#f6e3a1"/><stop offset="0.35" stop-color="#d4ad55"/><stop offset="0.7" stop-color="#b48a32"/><stop offset="1" stop-color="#7d5d1d"/></linearGradient>"##
    );
    let pw = a.w.min(a.h * 1.6);
    let pr = R::new(a.x + (a.w - pw) / 2.0, a.y, pw, a.h);
    c.raw(&format!(r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="url(#{wood})" stroke="#1a0f06" stroke-width="{}"/>"##, n(pr.x), n(pr.y), n(pr.w), n(pr.h), n(18.0 * u), n(4.0 * u)));
    let plate = pr.inset(pr.w.min(pr.h) * 0.07);
    c.raw(&format!(r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="url(#{brass})" stroke="#5c4310" stroke-width="{}"/>"##, n(plate.x), n(plate.y), n(plate.w), n(plate.h), n(8.0 * u), n(3.0 * u)));
    for (x, y) in [(plate.x + 18.0 * u, plate.y + 18.0 * u), (plate.right() - 18.0 * u, plate.y + 18.0 * u), (plate.x + 18.0 * u, plate.bottom() - 18.0 * u), (plate.right() - 18.0 * u, plate.bottom() - 18.0 * u)] {
        c.raw(&format!(r##"<circle cx="{}" cy="{}" r="{}" fill="#8a6a2a" stroke="#4a3510" stroke-width="{}"/>"##, n(x), n(y), n(7.0 * u), n(1.5 * u)));
    }
    let ink = "#3b2a0c";
    let cx = plate.x + plate.w / 2.0;
    let inner = plate.inset(46.0 * u);
    let mut y = inner.y + 30.0 * u;
    c.text(cx, y, &lab(d, "HALL OF FAME"), F::Bold, 26.0 * u, ink, Anchor::Middle, r#"letter-spacing="6""#);
    y += 16.0 * u;
    c.rect(R::new(cx - inner.w * 0.3, y, inner.w * 0.6, 2.0 * u), ink, r#"fill-opacity="0.6""#);
    y += 18.0 * u;
    let big = (inner.h * 0.24).min(110.0 * u);
    let ts = c.fit(cx, y + big * 0.88, &or(&s(d, "name"), &lab(d, "Legend")), F::Stencil, big, 30.0 * u, inner.w, ink, Anchor::Middle, "");
    y += ts + 16.0 * u;
    let years = s(d, "years");
    if !years.is_empty() {
        c.fit(cx, y + 14.0 * u, &years, F::Head, 36.0 * u, 14.0 * u, inner.w, ink, Anchor::Middle, "");
        y += 54.0 * u;
    }
    let ach = strings(d, "achievements");
    let room = inner.bottom() - y - if s(d, "quote").is_empty() { 0.0 } else { 70.0 * u };
    let lh = (room / ach.len().max(1) as f32).min(50.0 * u);
    for (i, line) in ach.iter().enumerate() {
        if lh < 16.0 * u {
            break;
        }
        let ly = y + lh * (i as f32 + 0.75);
        let size = c.fit(cx, ly, line, F::Semi, (lh * 0.72).min(34.0 * u), 12.0 * u, inner.w - 80.0 * u, ink, Anchor::Middle, "");
        let half = text::width(&text::ellipsize(line, F::Semi, size, inner.w - 80.0 * u), F::Semi, size) / 2.0;
        for side in [-1.0f32, 1.0] {
            star(c, cx + side * (half + 22.0 * u), ly - size * 0.33, size * 0.36, ink);
        }
    }
    let q = s(d, "quote");
    if !q.is_empty() {
        let qr = R::new(inner.x, inner.bottom() - 62.0 * u, inner.w, 62.0 * u);
        c.para_fit(qr, &format!("\u{201C}{q}\u{201D}"), F::Body, 24.0 * u, 12.0 * u, 2, ink, Anchor::Middle);
    }
}

/// A five-point star around (cx, cy).
fn star(c: &mut Ctx, cx: f32, cy: f32, r: f32, fill: &str) {
    let mut d = String::new();
    for i in 0..10 {
        let a = std::f32::consts::PI * (i as f32 / 5.0) - std::f32::consts::FRAC_PI_2;
        let rr = if i % 2 == 0 { r } else { r * 0.45 };
        let _ = write!(d, "{}{} {}", if i == 0 { "M" } else { "L" }, n(cx + rr * a.cos()), n(cy + rr * a.sin()));
    }
    c.raw(&format!(r#"<path d="{d}Z" fill="{fill}"/>"#));
}

fn t_cabinet(c: &mut Ctx) {
    let d = c.d;
    let clan = c.clan("clan");
    let items: Vec<(String, String, String)> = arr(d, "trophies").iter().map(|t| (s(t, "name"), s(t, "year"), or(&s(t, "kind"), "cup"))).collect();
    let n_t = items.len();
    let mut blocks = vec![Block::Shelf(items)];
    let t = pairs(d, "stats");
    if !t.is_empty() {
        blocks.push(Block::Tiles(t));
    }
    let sub = or(&s(d, "sub"), &format!("{n_t} trophies"));
    classic(c, &or(&s(d, "kicker"), &lab(d, "Trophy cabinet")), &or(&s(&clan, "name"), &lab(d, "Trophy cabinet")), &sub, Aside::None, blocks);
}

fn t_roster(c: &mut Ctx) {
    let d = c.d;
    let clan = c.clan("clan");
    let list: Vec<(String, String, bool)> = arr(d, "players").iter().map(|p| if p.is_object() { (s(p, "name"), s(p, "role"), p.get("you").and_then(Value::as_bool).unwrap_or(false)) } else { (plain(p), String::new(), false) }).filter(|p| !p.0.is_empty()).collect();
    let motto = s(d, "motto");
    let mut blocks = vec![Block::People { head: "Roster".into(), list }];
    if !motto.is_empty() {
        blocks.push(Block::Quote { text: motto, by: String::new() });
    }
    let tag = s(&clan, "tag");
    let sub = [if tag.is_empty() { String::new() } else { format!("[{tag}]") }, s(d, "sub")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("  ·  ");
    classic(c, &or(&s(d, "kicker"), &lab(d, "Clan")), &or(&s(&clan, "name"), &lab(d, "Clan")), &sub, Aside::Crest(clan), blocks);
}

/// A late-90s browser window around a picture of a page.
fn browser(c: &mut Ctx, r: R, url: &str, key: &str, align: &str) {
    let u = c.u;
    let d = c.d;
    let bar = 54.0 * u;
    c.bevel(r, "#c0c0c0", false);
    c.rect(R::new(r.x + 4.0 * u, r.y + 4.0 * u, r.w - 8.0 * u, 26.0 * u), "#000080", "");
    c.text(r.x + 14.0 * u, r.y + 23.0 * u, &text::ellipsize(&format!("{url} - Web Browser"), F::Bold, 18.0 * u, r.w - 120.0 * u), F::Bold, 18.0 * u, "#ffffff", Anchor::Start, "");
    for i in 0..3 {
        let bx = r.right() - 30.0 * u - i as f32 * 24.0 * u;
        c.bevel(R::new(bx, r.y + 8.0 * u, 20.0 * u, 18.0 * u), "#c0c0c0", false);
    }
    let ub = R::new(r.x + 70.0 * u, r.y + 34.0 * u, r.w - 84.0 * u, 24.0 * u);
    c.text(r.x + 12.0 * u, r.y + 52.0 * u, &lab(d, "Address"), F::Semi, 17.0 * u, "#000000", Anchor::Start, "");
    c.bevel(ub, "#ffffff", true);
    c.text(ub.x + 8.0 * u, ub.y + 18.0 * u, &text::ellipsize(&format!("http://{}", url.trim_start_matches("http://")), F::Body, 17.0 * u, ub.w - 16.0 * u), F::Body, 17.0 * u, "#000000", Anchor::Start, "");
    let page = R::new(r.x + 6.0 * u, r.y + bar + 8.0 * u, r.w - 12.0 * u, r.h - bar - 14.0 * u);
    c.rect(page, "#ffffff", "");
    if !c.image(key, page, true, align) {
        c.fit(page.x + page.w / 2.0, page.y + page.h / 2.0, &lab(d, "No picture of the page"), F::Semi, 28.0 * u, 14.0 * u, page.w, "#808080", Anchor::Middle, "");
    }
}

fn t_site(c: &mut Ctx) {
    let d = c.d;
    let u = c.u;
    let a = c.area();
    let url = or(&s(d, "url"), "www.clan-site.net");
    let clan = c.clan("clan");
    let header = s(d, "mode") == "header";
    let title = or(&s(d, "title"), &s(&clan, "name"));
    let tall = c.h / c.w > 1.25;
    let hh = if tall || !header { c.header(a, &or(&s(d, "kicker"), &lab(d, "Our clan site")), &title, "", 64.0 * u) } else { 0.0 };
    let r = a.below(hh);
    if header && !tall {
        // the top of the page, big, with the crest over its corner
        browser(c, r, &url, "main", "xMidYMin");
        let cs = 120.0 * u;
        if !s(&clan, "name").is_empty() || c.has("crest") {
            c.crest("crest", r.right() - cs * 0.62, r.bottom() - cs * 0.62, cs, &clan);
        }
    } else {
        browser(c, r, &url, "main", "xMidYMin");
    }
}

fn t_forum(c: &mut Ctx) {
    let d = c.d;
    let u = c.u;
    let a = c.area();
    let board = or(&s(d, "board"), &lab(d, "General Discussion"));
    let site = or(&s(d, "site"), "forums");
    // the classic bulletin-board look: navy title bars, grey-blue rows, red hot-topic flame
    let win = a;
    c.rect(win, "#e5e5e5", r##"stroke="#2a3f63" stroke-width="3""##);
    let th = 40.0 * u;
    c.rect(R::new(win.x, win.y, win.w, th), "#2a3f63", "");
    c.text(win.x + 14.0 * u, win.y + 27.0 * u, &text::ellipsize(&format!("{site} » {board}"), F::Bold, 20.0 * u, win.w - 160.0 * u), F::Bold, 20.0 * u, "#ffffff", Anchor::Start, "");
    c.text(win.right() - 14.0 * u, win.y + 27.0 * u, &lab(d, "HOT TOPIC"), F::Bold, 18.0 * u, "#ffb347", Anchor::End, r#"letter-spacing="1""#);
    let mut y = win.y + th + 14.0 * u;
    let title = or(&s(d, "thread_title"), &lab(d, "Thread"));
    let ts = c.fit(win.x + 18.0 * u, y + 40.0 * u, &title, F::Bold, 46.0 * u, 20.0 * u, win.w - 36.0 * u, "#b31b1b", Anchor::Start, "");
    y += ts + 14.0 * u;
    let meta = [s(d, "replies").and_then_nonempty(|r| format!("{r} replies")), s(d, "views").and_then_nonempty(|v| format!("{v} views"))].into_iter().flatten().collect::<Vec<_>>().join("  ·  ");
    if !meta.is_empty() {
        c.text(win.x + 18.0 * u, y + 14.0 * u, &meta, F::Semi, 19.0 * u, "#555555", Anchor::Start, "");
        y += 26.0 * u;
    }
    let posts = arr(d, "posts");
    let avail = win.bottom() - y - 10.0 * u;
    let count = posts.len().clamp(1, 4);
    let ph = avail / count as f32;
    let lw = (win.w * 0.2).min(220.0 * u);
    for (i, p) in posts.iter().take(count).enumerate() {
        let pr = R::new(win.x + 10.0 * u, y + i as f32 * ph, win.w - 20.0 * u, ph - 8.0 * u);
        c.rect(pr, if i % 2 == 0 { "#d4dbe8" } else { "#c7d0e0" }, r##"stroke="#8a9bbd" stroke-width="1""##);
        c.rect(R::new(pr.x, pr.y, lw, pr.h), "#bcc7dc", "");
        let author = or(&s(p, "author"), "anon");
        c.fit(pr.x + 12.0 * u, pr.y + 30.0 * u, &author, F::Bold, 24.0 * u, 12.0 * u, lw - 20.0 * u, "#1d3a8a", Anchor::Start, "");
        let rank = s(p, "rank");
        if !rank.is_empty() {
            c.fit(pr.x + 12.0 * u, pr.y + 54.0 * u, &rank, F::Semi, 18.0 * u, 10.0 * u, lw - 20.0 * u, "#444444", Anchor::Start, "");
        }
        let time = s(p, "time");
        let bx = pr.x + lw + 14.0 * u;
        let bw = pr.right() - bx - 12.0 * u;
        if !time.is_empty() {
            c.fit(bx, pr.y + 24.0 * u, &format!("Posted: {time}"), F::Body, 17.0 * u, 10.0 * u, bw, "#555555", Anchor::Start, "");
            c.rect(R::new(bx, pr.y + 32.0 * u, bw, 1.0 * u), "#8a9bbd", "");
        }
        let body = R::new(bx, pr.y + if time.is_empty() { 10.0 } else { 40.0 } * u, bw, pr.h - if time.is_empty() { 16.0 } else { 46.0 } * u);
        c.para_fit(body, &s(p, "text"), F::Semi, (body.h * 0.3).clamp(27.0 * u, 40.0 * u), 12.0 * u, 7, "#111111", Anchor::Start);
    }
}

trait NonEmpty {
    fn and_then_nonempty(self, f: impl FnOnce(&str) -> String) -> Option<String>;
}
impl NonEmpty for String {
    fn and_then_nonempty(self, f: impl FnOnce(&str) -> String) -> Option<String> {
        if self.is_empty() {
            None
        } else {
            Some(f(&self))
        }
    }
}

fn t_news(c: &mut Ctx) {
    let d = c.d;
    let u = c.u;
    let a = c.area();
    let site = or(&s(d, "site"), "fragwire.net");
    c.rect(a, "#f4f1e6", r##"stroke="#111" stroke-width="2""##);
    // the masthead
    let mh = 92.0 * u;
    c.rect(R::new(a.x, a.y, a.w, mh), "#141414", "");
    c.rect(R::new(a.x, a.y + mh, a.w, 6.0 * u), "#d6261c", "");
    let (name, dot) = site.split_once('.').map(|(a, b)| (a.to_string(), format!(".{b}"))).unwrap_or((site.clone(), String::new()));
    let ms = c.fit(a.x + 22.0 * u, a.y + 64.0 * u, &name.caps(), F::Stencil, 60.0 * u, 24.0 * u, a.w * 0.6, "#ffffff", Anchor::Start, r#"letter-spacing="1""#);
    let nw = text::width(&name.caps(), F::Stencil, ms) + 1.0 * u * name.len() as f32;
    c.text(a.x + 24.0 * u + nw, a.y + 64.0 * u, &dot, F::Stencil, ms * 0.6, "#d6261c", Anchor::Start, "");
    c.text(a.right() - 22.0 * u, a.y + 38.0 * u, &or(&s(d, "tagline"), "the scene, first"), F::Semi, 19.0 * u, "#bbbbbb", Anchor::End, "");
    c.text(a.right() - 22.0 * u, a.y + 66.0 * u, &s(d, "date"), F::Bold, 19.0 * u, "#ffffff", Anchor::End, "");
    let mut y = a.y + mh + 26.0 * u;
    let inner_x = a.x + 26.0 * u;
    let iw = a.w - 52.0 * u;
    let lead = s(d, "lead");
    let heads = arr(d, "headlines");
    if !lead.is_empty() {
        c.rect(R::new(inner_x, y, 120.0 * u, 26.0 * u), "#d6261c", "");
        c.text(inner_x + 60.0 * u, y + 19.0 * u, "BREAKING", F::Bold, 18.0 * u, "#ffffff", Anchor::Middle, r#"letter-spacing="2""#);
        y += 36.0 * u;
        let room = (a.bottom() - y) * if heads.is_empty() { 0.9 } else { 0.42 };
        let hr = R::new(inner_x, y, iw, room);
        let h = c.para_fit(hr, &lead, F::Stencil, 64.0 * u, 26.0 * u, 3, "#111111", Anchor::Start);
        y += h + 14.0 * u;
        let sub = s(d, "lead_sub");
        if !sub.is_empty() {
            y += c.para(inner_x, y + 20.0 * u, &sub, F::Body, 24.0 * u, iw, 2, "#333333", Anchor::Start) + 10.0 * u;
        }
        c.rect(R::new(inner_x, y, iw, 2.0 * u), "#111111", "");
        y += 16.0 * u;
    }
    let left = a.bottom() - y - 12.0 * u;
    let count = heads.len().clamp(1, 6);
    let lh = (left / count as f32).min(70.0 * u);
    for (i, hd) in heads.iter().take(count).enumerate() {
        let hy = y + i as f32 * lh;
        let tag = s(hd, "tag");
        let time = s(hd, "time");
        let mut x = inner_x;
        if !time.is_empty() {
            c.text(x, hy + lh * 0.6, &time, F::Head, (lh * 0.34).min(22.0 * u), "#888888", Anchor::Start, "");
            x += 76.0 * u;
        }
        if !tag.is_empty() {
            let ts = (lh * 0.28).min(17.0 * u);
            let tw = text::width(&tag.caps(), F::Bold, ts) + 14.0 * u;
            c.rect(R::new(x, hy + lh * 0.6 - ts * 1.05, tw, ts * 1.45), "#141414", "");
            c.text(x + 7.0 * u, hy + lh * 0.6 - ts * 0.05, &tag.caps(), F::Bold, ts, "#ffffff", Anchor::Start, "");
            x += tw + 12.0 * u;
        }
        c.fit(x, hy + lh * 0.62, &s(hd, "title"), F::Bold, (lh * 0.46).min(30.0 * u), 12.0 * u, inner_x + iw - x, "#111111", Anchor::Start, "");
        if i + 1 < count {
            c.rect(R::new(inner_x, hy + lh - 1.0 * u, iw, 1.0 * u), "#cccccc", "");
        }
    }
}

fn t_verdict(c: &mut Ctx) {
    let d = c.d;
    let u = c.u;
    let a = c.area();
    // a case file on paper, with the verdict stamped across it
    c.raw(&format!(r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#efe6cf" stroke="#8a7a55" stroke-width="{}" transform="rotate(-0.6 {} {})"/>"##, n(a.x), n(a.y), n(a.w), n(a.h), n(2.0 * u), n(a.x + a.w / 2.0), n(a.y + a.h / 2.0)));
    let ink = "#2b2416";
    let x = a.x + 34.0 * u;
    let w = a.w - 68.0 * u;
    let mut y = a.y + 46.0 * u;
    c.text(x, y, &or(&s(d, "board"), &lab(d, "LEAGUE ADMIN DESK")), F::Bold, 22.0 * u, ink, Anchor::Start, r#"letter-spacing="3""#);
    c.text(a.right() - 34.0 * u, y, &s(d, "case"), F::Head, 22.0 * u, ink, Anchor::End, "");
    y += 14.0 * u;
    c.rect(R::new(x, y, w, 2.0 * u), ink, "");
    y += 22.0 * u;
    let accused = or(&s(d, "accused"), &lab(d, "Player"));
    y += c.fit(x, y + 56.0 * u, &lab1(d, "Re: {{name}}", "name", &accused), F::Stencil, 64.0 * u, 26.0 * u, w, ink, Anchor::Start, "") + 10.0 * u;
    for (label, key) in [("Accused by", "accuser"), ("Charge", "charge"), ("Evidence", "evidence")] {
        let label = lab(d, label);
        let v = s(d, key);
        if v.is_empty() {
            continue;
        }
        c.text(x, y + 24.0 * u, &label.caps(), F::Bold, 18.0 * u, "#6b5d3a", Anchor::Start, r#"letter-spacing="1.5""#);
        let h = c.para(x + 150.0 * u, y + 24.0 * u, &v, F::Semi, 25.0 * u, w - 150.0 * u, 2, ink, Anchor::Start);
        y += h.max(30.0 * u) + 10.0 * u;
    }
    let note = s(d, "note");
    if !note.is_empty() {
        let nr = R::new(x, y + 6.0 * u, w * 0.62, a.bottom() - y - 30.0 * u);
        c.para_fit(nr, &note, F::Body, 25.0 * u, 12.0 * u, 5, ink, Anchor::Start);
    }
    // the stamp
    let verdict = s(d, "verdict");
    let (words, col) = match verdict.to_ascii_lowercase().as_str() {
        "cleared" | "" => (lab(d, "CLEARED BY ADMINS"), "#2f7d3a"),
        "banned" => (lab(d, "BANNED"), "#b3201a"),
        "guilty" => (lab(d, "GUILTY"), "#b3201a"),
        "pending" | "notproven" | "not_proven" => (if verdict.eq_ignore_ascii_case("pending") { lab(d, "UNDER REVIEW") } else { lab(d, "NOT PROVEN") }, "#9a6b12"),
        _ => (verdict.caps(), "#b3201a"),
    };
    let sw = (a.w * 0.5).min(560.0 * u);
    let (cx, cy) = (a.right() - sw / 2.0 - 30.0 * u, a.bottom() - a.h * 0.28);
    let (t, ts) = text::fit(&words, F::Stencil, 58.0 * u, 20.0 * u, sw - 40.0 * u);
    let sh = ts * 1.6;
    c.raw(&format!(
        r#"<g transform="rotate(-11 {cx} {cy})" opacity="0.88"><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="none" stroke="{col}" stroke-width="{s1}"/><rect x="{x2}" y="{y2}" width="{w2}" height="{h2}" rx="{rx}" fill="none" stroke="{col}" stroke-width="{s2}"/><text x="{cx}" y="{ty}" {f} font-size="{fs}" fill="{col}" text-anchor="middle">{txt}</text></g>"#,
        cx = n(cx),
        cy = n(cy),
        x = n(cx - sw / 2.0),
        y = n(cy - sh / 2.0),
        w = n(sw),
        h = n(sh),
        x2 = n(cx - sw / 2.0 + 8.0 * u),
        y2 = n(cy - sh / 2.0 + 8.0 * u),
        w2 = n(sw - 16.0 * u),
        h2 = n(sh - 16.0 * u),
        rx = n(8.0 * u),
        s1 = n(6.0 * u),
        s2 = n(2.0 * u),
        ty = n(cy + ts * 0.36),
        f = F::Stencil.attrs(),
        fs = n(ts),
        txt = esc(&t)
    ));
}

fn t_transfer(c: &mut Ctx) {
    let d = c.d;
    let kind = s(d, "kind");
    let label = match kind.as_str() {
        "poached" => lab(d, "Poached"),
        "left" => lab(d, "Left the clan"),
        "signed" | "" => lab(d, "Signed"),
        other => other.to_string(),
    };
    let mut blocks = vec![Block::Move { from: c.clan("from"), to: c.clan("to"), label: label.clone() }];
    let fee = s(d, "fee");
    let mut t = Vec::new();
    if !fee.is_empty() {
        t.push((lab(d, "Fee"), fee));
    }
    t.extend(pairs(d, "stats"));
    if !t.is_empty() {
        blocks.push(Block::Tiles(t));
    }
    let q = s(d, "quote");
    if !q.is_empty() {
        blocks.push(Block::Quote { text: q, by: s(d, "player") });
    }
    let kicker = or(&s(d, "kicker"), &if kind == "poached" { lab(d, "Transfer shock") } else { lab(d, "Transfer news") });
    classic(c, &kicker, &or(&s(d, "player"), &lab(d, "Transfer")), &s(d, "sub"), Aside::None, blocks);
}

fn t_bracket(c: &mut Ctx) {
    let d = c.d;
    let rounds: Vec<Vec<[String; 4]>> = arr(d, "rounds")
        .iter()
        .map(|r| r.as_array().map(Vec::as_slice).unwrap_or(&[]).iter().map(|m| [s(m, "a"), s(m, "b"), s(m, "sa"), s(m, "sb")]).collect::<Vec<_>>())
        .filter(|r: &Vec<[String; 4]>| !r.is_empty())
        .take(4)
        .collect();
    let champion = s(d, "champion");
    classic(c, &or(&s(d, "kicker"), &lab(d, "Weekend cup")), &or(&s(d, "cup"), &lab(d, "Cup")), &s(d, "sub"), Aside::None, vec![Block::Bracket { rounds, champion }]);
}

fn t_story(c: &mut Ctx) {
    let d = c.d;
    let clan = c.clan("clan");
    let panels: Vec<(String, String, String)> = arr(d, "panels").iter().map(|p| (s(p, "title"), s(p, "text"), s(p, "stat"))).collect();
    let u = c.u;
    let a = c.area();
    // crest beside the title, then the panels
    let cs = 120.0 * u;
    c.crest("crest", a.right() - cs / 2.0, a.y + cs / 2.0, cs, &clan);
    let hh = c.header(R::new(a.x, a.y, a.w - cs - 20.0 * u, a.h), &or(&s(d, "kicker"), &lab1(d, "{{season}} story", "season", &or(&s(d, "season"), &lab(d, "Season")))), &or(&s(&clan, "name"), &lab(d, "Our season")), &s(d, "sub"), 80.0 * u);
    let r = a.below(hh.max(cs) + 14.0 * u);
    stack(c, r, &[Block::Panels(panels)]);
}

fn t_irc(c: &mut Ctx) {
    let d = c.d;
    let u = c.u;
    let a = c.area();
    let chan = or(&s(d, "channel"), "#clan");
    let net = or(&s(d, "network"), &lab(d, "QuakeNet"));
    // an mIRC-style window: grey chrome, white text area, nick colors
    c.bevel(a, "#c0c0c0", false);
    c.rect(R::new(a.x + 4.0 * u, a.y + 4.0 * u, a.w - 8.0 * u, 28.0 * u), "#000080", "");
    c.text(a.x + 14.0 * u, a.y + 25.0 * u, &text::ellipsize(&format!("{chan} [{net}] - IRC"), F::Bold, 19.0 * u, a.w - 120.0 * u), F::Bold, 19.0 * u, "#ffffff", Anchor::Start, "");
    let topic = s(d, "topic");
    let mut top = a.y + 38.0 * u;
    if !topic.is_empty() {
        c.rect(R::new(a.x + 6.0 * u, top, a.w - 12.0 * u, 28.0 * u), "#ffffff", r##"stroke="#808080" stroke-width="1""##);
        c.text(a.x + 14.0 * u, top + 20.0 * u, &text::ellipsize(&topic, F::Body, 18.0 * u, a.w - 30.0 * u), F::Body, 18.0 * u, "#000000", Anchor::Start, "");
        top += 34.0 * u;
    }
    let users = strings(d, "users");
    let uw = if users.is_empty() || a.w < 700.0 * u { 0.0 } else { 170.0 * u };
    let body = R::new(a.x + 6.0 * u, top, a.w - 12.0 * u - uw - if uw > 0.0 { 6.0 * u } else { 0.0 }, a.bottom() - top - 6.0 * u);
    c.bevel(body, "#ffffff", true);
    if uw > 0.0 {
        let ul = R::new(body.right() + 6.0 * u, top, uw, body.h);
        c.bevel(ul, "#ffffff", true);
        for (i, nm) in users.iter().take(20).enumerate() {
            let yy = ul.y + 26.0 * u + i as f32 * 26.0 * u;
            if yy > ul.bottom() - 6.0 * u {
                break;
            }
            c.fit(ul.x + 10.0 * u, yy, nm, F::Semi, 19.0 * u, 10.0 * u, uw - 16.0 * u, "#000000", Anchor::Start, "");
        }
    }
    let lines = arr(d, "lines");
    let nick_cols = ["#00007f", "#009300", "#ff0000", "#7f0000", "#9c009c", "#fc7f00", "#00938f", "#0000fc"];
    let inner = body.inset(12.0 * u);
    let count = lines.len().clamp(1, 14);
    let lh = (inner.h / (count as f32 + 0.5)).min(66.0 * u).max(18.0 * u);
    let fs = (lh * 0.56).min(36.0 * u);
    let mut y = inner.y + lh * 0.8;
    for l in lines.iter().take(count) {
        if y > inner.bottom() + 2.0 * u {
            break;
        }
        let kind = s(l, "kind");
        let nick = s(l, "nick");
        let time = s(l, "time");
        let mut x = inner.x;
        if !time.is_empty() {
            let t = format!("[{time}]");
            c.text(x, y, &t, F::Body, fs, "#7f7f7f", Anchor::Start, "");
            x += text::width(&t, F::Body, fs) + 8.0 * u;
        }
        let msg = s(l, "text");
        match kind.as_str() {
            "action" => {
                c.fit(x, y, &format!("* {nick} {msg}"), F::Semi, fs, fs * 0.6, inner.right() - x, "#9c009c", Anchor::Start, "");
            }
            "join" | "part" | "kick" | "quit" | "mode" | "topic" => {
                let col = if kind == "kick" { "#fc0000" } else { "#009300" };
                c.fit(x, y, &format!("*** {msg}"), F::Semi, fs, fs * 0.6, inner.right() - x, col, Anchor::Start, "");
            }
            _ => {
                let col = nick_cols[(hash(&nick) as usize) % nick_cols.len()];
                let tag = format!("<{nick}>");
                let tw = text::width(&tag, F::Bold, fs).min(inner.w * 0.35);
                c.fit(x, y, &tag, F::Bold, fs, fs * 0.6, inner.w * 0.35, col, Anchor::Start, "");
                let mx = x + tw + 8.0 * u;
                let lines_w = inner.right() - mx;
                let wrapped = text::wrap(&msg, F::Body, fs, lines_w, 3);
                for (i, wl) in wrapped.iter().enumerate() {
                    if i > 0 {
                        y += lh * 0.85;
                    }
                    c.text(mx, y, wl, F::Body, fs, "#000000", Anchor::Start, "");
                }
            }
        }
        y += lh;
    }
}

fn t_looks(c: &mut Ctx) {
    let d = c.d;
    let clan = c.clan("clan");
    let items = strings(d, "items");
    let mut blocks = Vec::new();
    if !items.is_empty() {
        blocks.push(Block::Bullets(items));
    }
    let t = pairs(d, "facts");
    if !t.is_empty() {
        blocks.push(Block::Tiles(t));
    }
    let sub = [s(&clan, "name"), s(d, "sub")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("  ·  ");
    classic(c, &or(&s(d, "kicker"), &lab(d, "Earned")), &or(&s(d, "title"), &lab(d, "New look")), &sub, Aside::Picture { key: "main", slice: false, none: lab(d, "No picture yet") }, blocks);
}

fn t_creation(c: &mut Ctx, kind: &str) {
    let d = c.d;
    let kicker = lab(
        d,
        match kind {
            "skin" => "Skin Studio",
            "weapon" => "Weapon Studio",
            "creature" => "Creature Studio",
            "drill" => "Practice drill",
            _ => "Map",
        },
    );
    let by = s(d, "author");
    let sub = [s(d, "kind"), if by.is_empty() { String::new() } else { lab1(d, "by {{name}}", "name", &by) }].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("  ·  ");
    let mut blocks = Vec::new();
    let t = pairs(d, "facts");
    if !t.is_empty() {
        blocks.push(Block::Tiles(t));
    }
    let about = s(d, "about");
    if !about.is_empty() {
        blocks.push(Block::Text(about));
    }
    let slice = kind == "map";
    classic(c, &or(&s(d, "kicker"), &kicker), &or(&s(d, "name"), &lab(d, "Untitled")), &sub, Aside::Picture { key: "main", slice, none: lab(d, "No picture") }, blocks);
}

fn t_squad(c: &mut Ctx) {
    let d = c.d;
    let list: Vec<(String, String, bool)> = arr(d, "members").iter().map(|m| if m.is_object() { (s(m, "name"), s(m, "status"), m.get("you").and_then(Value::as_bool).unwrap_or(false)) } else { (plain(m), String::new(), false) }).filter(|p| !p.0.is_empty()).collect();
    let mut blocks = vec![Block::People { head: String::new(), list }];
    let t = pairs(d, "stats");
    if !t.is_empty() {
        blocks.push(Block::Tiles(t));
    }
    classic(c, &or(&s(d, "kicker"), &lab(d, "Friends")), &or(&s(d, "title"), &lab(d, "My squad")), &s(d, "sub"), Aside::None, blocks);
}

fn t_screenshot(c: &mut Ctx) {
    let d = c.d;
    let u = c.u;
    let a = c.area();
    let title = s(d, "title");
    let hh = if title.is_empty() && s(d, "kicker").is_empty() { 0.0 } else { c.header(a, &s(d, "kicker"), &title, "", 56.0 * u) };
    let r = a.below(hh);
    c.picture("main", r, false, "No picture");
}

#[cfg(test)]
pub(crate) fn sample_svg_for_test(req: &CardReq) -> String {
    let imgs = decode_images(&req.images).unwrap();
    let (w, h) = size_of(&req.size, &req.template, &imgs);
    svg(req, &imgs, w, h).unwrap()
}
