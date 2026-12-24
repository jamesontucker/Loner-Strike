//! The share cards' fonts (bundled, so a card looks the same on every computer and never
//! reads the system's fonts) and the text measuring the layouts need: SVG has no wrapping,
//! so lines are fitted and wrapped here with the same fonts the renderer draws with.
//!
//! The fonts are the app's own (app/ui/public/fonts): Counter-Strike for titles, Play for
//! numbers, Barlow Semi Condensed for text, Big Shoulders Stencil for letters the
//! Counter-Strike font doesn't have. Barlow and Big Shoulders are TTF copies of the app's
//! WOFF2 files (the renderer doesn't read WOFF2); the OFL texts are beside them.

use std::sync::{Arc, OnceLock};

const CS: &[u8] = include_bytes!("fonts/counter-strike.ttf");
const PLAY: &[u8] = include_bytes!("fonts/play-bold.ttf");
const B400: &[u8] = include_bytes!("fonts/barlow-400-latin.ttf");
const B400X: &[u8] = include_bytes!("fonts/barlow-400-latin-ext.ttf");
const B600: &[u8] = include_bytes!("fonts/barlow-600-latin.ttf");
const B600X: &[u8] = include_bytes!("fonts/barlow-600-latin-ext.ttf");
const B700: &[u8] = include_bytes!("fonts/barlow-700-latin.ttf");
const B700X: &[u8] = include_bytes!("fonts/barlow-700-latin-ext.ttf");
const BIG: &[u8] = include_bytes!("fonts/bigshoulders-latin.ttf");
const BIGX: &[u8] = include_bytes!("fonts/bigshoulders-latin-ext.ttf");

/// The faces a card uses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum F {
    /// Counter-Strike (titles)
    Stencil,
    /// Play Bold (numbers, names)
    Head,
    /// Barlow Semi Condensed 400 / 600 / 700
    Body,
    Semi,
    Bold,
}

impl F {
    /// The SVG attributes that pick this face.
    pub fn attrs(self) -> &'static str {
        match self {
            F::Stencil => r#"font-family="Counter-Strike, 'Big Shoulders Stencil Display', 'Barlow Semi Condensed'" font-weight="400""#,
            F::Head => r#"font-family="Play, 'Barlow Semi Condensed'" font-weight="700""#,
            F::Body => r#"font-family="'Barlow Semi Condensed'" font-weight="400""#,
            F::Semi => r#"font-family="'Barlow Semi Condensed'" font-weight="600""#,
            F::Bold => r#"font-family="'Barlow Semi Condensed'" font-weight="700""#,
        }
    }

    /// The fonts measured for this face, in the order the renderer falls back through them.
    fn chain(self) -> &'static [&'static [u8]] {
        match self {
            F::Stencil => &[CS, BIG, BIGX, B700, B700X],
            F::Head => &[PLAY, B700, B700X],
            F::Body => &[B400, B400X],
            F::Semi => &[B600, B600X],
            F::Bold => &[B700, B700X],
        }
    }
}

/// The font database the renderer gets: only the bundled fonts.
pub fn fontdb() -> Arc<resvg::usvg::fontdb::Database> {
    static DB: OnceLock<Arc<resvg::usvg::fontdb::Database>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = resvg::usvg::fontdb::Database::new();
        for f in [CS, PLAY, B400, B400X, B600, B600X, B700, B700X, BIG, BIGX] {
            db.load_font_data(f.to_vec());
        }
        db.set_sans_serif_family("Barlow Semi Condensed");
        db.set_serif_family("Barlow Semi Condensed");
        db.set_monospace_family("Barlow Semi Condensed");
        Arc::new(db)
    })
    .clone()
}

struct Faces(Vec<ttf_parser::Face<'static>>);

fn faces(f: F) -> &'static Faces {
    static ALL: OnceLock<Vec<Faces>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        [F::Stencil, F::Head, F::Body, F::Semi, F::Bold].iter().map(|f| Faces(f.chain().iter().filter_map(|d| ttf_parser::Face::parse(d, 0).ok()).collect())).collect()
    });
    &all[match f {
        F::Stencil => 0,
        F::Head => 1,
        F::Body => 2,
        F::Semi => 3,
        F::Bold => 4,
    }]
}

/// Whether the cards' text fonts (Barlow: Latin letters only, no Cyrillic, Greek, Chinese,
/// Japanese, Korean, Arabic, Hebrew, Thai...) have every letter of `t`, so a translated word can
/// go on a card (card.rs lab) without boxes for the letters
pub fn drawable(t: &str) -> bool {
    let f = faces(F::Body);
    t.chars().all(|ch| ch.is_whitespace() || f.0.iter().any(|face| face.glyph_index(ch).is_some()))
}

/// How wide `text` is at `size` px.
pub fn width(text: &str, f: F, size: f32) -> f32 {
    let fs = faces(f);
    let mut w = 0.0;
    for c in text.chars() {
        let hit = fs.0.iter().find_map(|face| face.glyph_index(c).map(|g| (face, g)));
        w += match hit {
            Some((face, g)) => face.glyph_hor_advance(g).unwrap_or(0) as f32 / face.units_per_em() as f32,
            // a letter none of the fonts have: about an average letter
            None if c.is_whitespace() => 0.25,
            None => 0.55,
        };
    }
    w * size
}

/// `text` cut to fit `max_w` at `size`, with "…" if it was cut.
pub fn ellipsize(text: &str, f: F, size: f32, max_w: f32) -> String {
    if width(text, f, size) <= max_w {
        return text.to_string();
    }
    // (the Counter-Strike font has no "…": a fallback letter would change the whole line's font)
    let dots = if f == F::Stencil { "..." } else { "…" };
    let mut out: String = String::new();
    for c in text.chars() {
        let next = format!("{out}{c}{dots}");
        if width(&next, f, size) > max_w {
            break;
        }
        out.push(c);
    }
    format!("{}{dots}", out.trim_end())
}

/// The biggest size from `max` down to `min` at which `text` fits `max_w` on one line, and the
/// text (cut with "…" if even `min` is too big).
pub fn fit(text: &str, f: F, max: f32, min: f32, max_w: f32) -> (String, f32) {
    let w = width(text, f, max);
    if w <= max_w || w <= 0.0 {
        return (text.to_string(), max);
    }
    let size = (max * max_w / w * 0.985).max(min);
    (ellipsize(text, f, size, max_w), size)
}

/// `text` in lines of at most `max_w`, at most `max_lines` (the last cut with "…").
pub fn wrap(text: &str, f: F, size: f32, max_w: f32, max_lines: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split_whitespace() {
            let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if width(&candidate, f, size) <= max_w || line.is_empty() {
                line = candidate;
            } else {
                lines.push(std::mem::take(&mut line));
                line = word.to_string();
            }
        }
        lines.push(line);
    }
    while lines.len() > 1 && lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        if let Some(last) = lines.last_mut() {
            *last = ellipsize(&format!("{last}{}", if f == F::Stencil { "..." } else { "…" }), f, size, max_w);
        }
    }
    lines.iter().map(|l| ellipsize(l, f, size, max_w)).collect()
}

/// The biggest size (max down to min) at which `text` wraps into `max_lines` lines in `max_w`
/// and `max_h`, with its lines.
pub fn fit_wrapped(text: &str, f: F, max: f32, min: f32, max_w: f32, max_h: f32, max_lines: usize, leading: f32) -> (Vec<String>, f32) {
    let mut size = max;
    loop {
        let lines = wrap(text, f, size, max_w, usize::MAX);
        let fits = lines.len() <= max_lines && lines.len() as f32 * size * leading <= max_h + 0.5;
        if fits || size <= min {
            let n = max_lines.min(((max_h / (size * leading)).floor() as usize).max(1));
            return (wrap(text, f, size, max_w, n), size);
        }
        size = (size * 0.92).max(min);
    }
}

/// Text for the Counter-Strike font: its "-" is the soldier from the game's logo, which belongs
/// in the Loner-Strike mark only; elsewhere a dash ("16–9", not a soldier between the scores).
pub fn stencil(t: &str) -> String {
    if t == "LONER-STRIKE" {
        t.to_string()
    } else {
        t.replace('-', "–")
    }
}

/// Text for XML.
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            c if c.is_control() => {}
            c => o.push(c),
        }
    }
    o
}
