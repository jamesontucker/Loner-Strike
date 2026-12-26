//! The share cards' fonts and the text measuring the layouts need: SVG has no wrapping, so
//! lines are fitted and wrapped here with the same fonts the renderer draws with.
//!
//! The fonts are the app's own (app/ui/public/fonts): Counter-Strike for titles, Play for
//! numbers, Barlow Semi Condensed for text, Big Shoulders Stencil for letters the
//! Counter-Strike font doesn't have. Barlow and Big Shoulders are TTF copies of the app's
//! WOFF2 files (the renderer doesn't read WOFF2); the OFL texts are beside them. Cyrillic and
//! Greek come from a bundled Noto Sans SemiCondensed (Latin, Cyrillic and Greek only, 400/600/700,
//! about 110 KB each). Letters none of those have (Chinese, Japanese, Korean, Thai, Arabic,
//! Hebrew, Georgian, Armenian, Devanagari...) come from the computer's own fonts for the
//! script (`System`): a short list per system (Segoe UI, Yu Gothic, Malgun Gothic, Microsoft
//! YaHei/JhengHei, Leelawadee UI...; Hiragino, Apple SD Gothic Neo, PingFang/Heiti, Thonburi,
//! Geeza Pro...; Noto CJK, DejaVu... on Linux), read only when a card has such letters.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use resvg::usvg::fontdb::{Database, ID};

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
const N400: &[u8] = include_bytes!("fonts/noto-sans-semicondensed-400.ttf");
const N600: &[u8] = include_bytes!("fonts/noto-sans-semicondensed-600.ttf");
const N700: &[u8] = include_bytes!("fonts/noto-sans-semicondensed-700.ttf");
/// The family the Noto files are named (renamed so a system Noto Sans is never confused with it).
const NOTO: &str = "LS Noto Sans SemiCondensed";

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

    /// The fonts measured for this face, in the order the renderer falls back through them
    /// (then the system's fonts, `System`).
    fn chain(self) -> &'static [&'static [u8]] {
        match self {
            F::Stencil => &[CS, BIG, BIGX, B700, B700X, N700],
            F::Head => &[PLAY, B700, B700X, N700],
            F::Body => &[B400, B400X, N400],
            F::Semi => &[B600, B600X, N600],
            F::Bold => &[B700, B700X, N700],
        }
    }

    /// How heavy the face looks (the weight a fallback font is picked by).
    fn weight(self) -> u16 {
        match self {
            F::Body => 400,
            F::Semi => 600,
            _ => 700,
        }
    }
}

/// The bundled fonts (Noto last, so the fallback for anything else is unchanged).
fn bundled() -> &'static Database {
    static DB: OnceLock<Database> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = Database::new();
        for f in [CS, PLAY, B400, B400X, B600, B600X, B700, B700X, BIG, BIGX, N400, N600, N700] {
            db.load_font_data(f.to_vec());
        }
        db.set_sans_serif_family("Barlow Semi Condensed");
        db.set_serif_family("Barlow Semi Condensed");
        db.set_monospace_family("Barlow Semi Condensed");
        db
    })
}

/// The font database the renderer gets: the bundled fonts, plus the system fonts read so far
/// (`fallback` reads more when a letter needs them).
pub fn fontdb() -> Arc<Database> {
    sys().lock().unwrap_or_else(|e| e.into_inner()).db.clone()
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

/// Whether the bundled fonts of `f` (with Noto: Latin, Cyrillic, Greek) have every letter of `t`.
pub fn bundled_has(t: &str, f: F) -> bool {
    let fs = faces(f);
    t.chars().all(|ch| ch.is_whitespace() || fs.0.iter().any(|face| face.glyph_index(ch).is_some()))
}

/// Whether Barlow (the cards' text font: Latin) has `c`. Such letters fall back exactly as they
/// always did; the rest go to Noto, then to the system's fonts.
fn barlow_has(c: char) -> bool {
    static B: OnceLock<Vec<ttf_parser::Face<'static>>> = OnceLock::new();
    B.get_or_init(|| [B400, B400X, B600, B600X, B700, B700X].iter().filter_map(|d| ttf_parser::Face::parse(d, 0).ok()).collect()).iter().any(|f| f.glyph_index(c).is_some())
}

// ---- the system's fonts -----------------------------------------------------------------------

/// Which of the system's fonts a letter needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Script {
    Ja,
    Ko,
    Sc,
    Tc,
    Thai,
    Arabic,
    Hebrew,
    Georgian,
    Armenian,
    Devanagari,
    Other,
}

/// Which Chinese-character fonts a card prefers (Japanese, Korean, Simplified or Traditional
/// Chinese draw the same characters differently): from the card's language, else its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cjk {
    Ja,
    Ko,
    Sc,
    Tc,
}

impl Cjk {
    /// From an app language ("ja", "zh-TW"...); None for the others.
    pub fn of_lang(lang: &str) -> Option<Cjk> {
        let l = lang.to_ascii_lowercase();
        if l.starts_with("ja") {
            Some(Cjk::Ja)
        } else if l.starts_with("ko") {
            Some(Cjk::Ko)
        } else if l == "zh-tw" || l == "zh-hk" || l == "zh-mo" || l.starts_with("zh-hant") {
            Some(Cjk::Tc)
        } else if l.starts_with("zh") {
            Some(Cjk::Sc)
        } else {
            None
        }
    }

    /// From the language if it says, else from the letters (kana: Japanese, Hangul: Korean,
    /// else Simplified Chinese).
    pub fn pick(lang: &str, text: &str) -> Cjk {
        Cjk::of_lang(lang).unwrap_or_else(|| {
            if text.chars().any(|c| matches!(c as u32, 0x3040..=0x30FF | 0x31F0..=0x31FF)) {
                Cjk::Ja
            } else if text.chars().any(|c| matches!(c as u32, 0x1100..=0x11FF | 0x3130..=0x318F | 0xAC00..=0xD7AF)) {
                Cjk::Ko
            } else {
                Cjk::Sc
            }
        })
    }

    pub fn tag(self) -> &'static str {
        match self {
            Cjk::Ja => "ja",
            Cjk::Ko => "ko",
            Cjk::Sc => "zh-CN",
            Cjk::Tc => "zh-TW",
        }
    }

    fn scripts(self) -> [Script; 4] {
        match self {
            Cjk::Ja => [Script::Ja, Script::Sc, Script::Tc, Script::Ko],
            Cjk::Ko => [Script::Ko, Script::Sc, Script::Tc, Script::Ja],
            Cjk::Sc => [Script::Sc, Script::Tc, Script::Ja, Script::Ko],
            Cjk::Tc => [Script::Tc, Script::Sc, Script::Ja, Script::Ko],
        }
    }
}

thread_local! {
    /// The card being drawn on this thread prefers these Chinese-character fonts (`prefer_cjk`).
    static CJK: std::cell::Cell<Cjk> = const { std::cell::Cell::new(Cjk::Sc) };
}

/// Sets which Chinese-character fonts this thread's measuring prefers; returns the old choice.
pub fn prefer_cjk(c: Cjk) -> Cjk {
    CJK.with(|x| x.replace(c))
}

/// The system fonts to try for `c` (best first), given the card's Chinese-character choice.
fn scripts_for(c: char, cjk: Cjk) -> Vec<Script> {
    let u = c as u32;
    match u {
        0x0E00..=0x0E7F => vec![Script::Thai, Script::Other],
        0x0590..=0x05FF | 0xFB1D..=0xFB4F => vec![Script::Hebrew, Script::Other],
        0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF => vec![Script::Arabic, Script::Other],
        0x10A0..=0x10FF | 0x1C90..=0x1CBF | 0x2D00..=0x2D2F => vec![Script::Georgian, Script::Other],
        0x0530..=0x058F | 0xFB13..=0xFB17 => vec![Script::Armenian, Script::Other],
        0x0900..=0x097F | 0xA8E0..=0xA8FF => vec![Script::Devanagari, Script::Other],
        0x1100..=0x11FF | 0x3130..=0x318F | 0xA960..=0xA97F | 0xAC00..=0xD7FF => {
            let mut v = vec![Script::Ko];
            v.extend(cjk.scripts().into_iter().filter(|s| *s != Script::Ko));
            v.push(Script::Other);
            v
        }
        0x2E80..=0x2FDF | 0x3000..=0x30FF | 0x31C0..=0x31FF | 0x3200..=0x9FFF | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFFEF | 0x20000..=0x3FFFF => {
            let mut v = cjk.scripts().to_vec();
            v.push(Script::Other);
            v
        }
        _ => vec![Script::Other],
    }
}

/// The system's font files for a script, best first (only those that exist).
fn files_for(s: Script) -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        let dir = PathBuf::from(std::env::var_os("WINDIR").or_else(|| std::env::var_os("SystemRoot")).unwrap_or_else(|| "C:\\Windows".into())).join("Fonts");
        let segoe: &[&str] = &["segoeui.ttf", "seguisb.ttf", "segoeuib.ttf"];
        let names: Vec<&str> = match s {
            Script::Ja => vec!["YuGothR.ttc", "YuGothM.ttc", "YuGothB.ttc", "meiryo.ttc", "meiryob.ttc", "msgothic.ttc"],
            Script::Ko => vec!["malgun.ttf", "malgunbd.ttf", "gulim.ttc"],
            Script::Sc => vec!["msyh.ttc", "msyhbd.ttc", "simsun.ttc"],
            Script::Tc => vec!["msjh.ttc", "msjhbd.ttc", "mingliub.ttc", "mingliu.ttc"],
            Script::Thai => vec!["LeelawUI.ttf", "LeelaUIb.ttf", "leelawad.ttf", "leelawdb.ttf", "tahoma.ttf", "tahomabd.ttf"],
            Script::Arabic => [segoe, &["arial.ttf", "arialbd.ttf", "tahoma.ttf", "tahomabd.ttf"]].concat(),
            Script::Hebrew => [segoe, &["arial.ttf", "arialbd.ttf", "tahoma.ttf"]].concat(),
            Script::Georgian | Script::Armenian => [segoe, &["sylfaen.ttf"]].concat(),
            Script::Devanagari => vec!["Nirmala.ttc", "Nirmala.ttf", "NirmalaS.ttf", "NirmalaB.ttf", "mangal.ttf"],
            Script::Other => [segoe, &["seguisym.ttf", "arial.ttf", "arialbd.ttf"]].concat(),
        };
        names.into_iter().map(|n| dir.join(n)).filter(|p| p.is_file()).collect()
    }
    #[cfg(target_os = "macos")]
    {
        let names: &[&str] = match s {
            // PingFang lives in the system's private font cache on newer macOS; Heiti and
            // Hiragino Sans GB are ordinary files
            Script::Ja => &["ヒラギノ角ゴシック W3.ttc", "ヒラギノ角ゴシック W6.ttc", "Hiragino Sans GB.ttc"],
            Script::Ko => &["AppleSDGothicNeo.ttc"],
            Script::Sc => &["PingFang.ttc", "Hiragino Sans GB.ttc", "STHeiti Medium.ttc", "STHeiti Light.ttc"],
            Script::Tc => &["PingFang.ttc", "STHeiti Medium.ttc", "STHeiti Light.ttc"],
            Script::Thai => &["Supplemental/Thonburi.ttc", "Supplemental/SukhumvitSet.ttc", "ThonburiUI.ttc"],
            Script::Arabic => &["GeezaPro.ttc", "SFArabic.ttf", "Supplemental/Arial Unicode.ttf"],
            Script::Hebrew => &["ArialHB.ttc", "SFHebrew.ttf"],
            Script::Georgian => &["SFGeorgian.ttf", "Supplemental/Arial Unicode.ttf"],
            Script::Armenian => &["SFArmenian.ttf", "NotoSansArmenian.ttc"],
            Script::Devanagari => &["Kohinoor.ttc", "Supplemental/Devanagari Sangam MN.ttc"],
            Script::Other => &["Supplemental/Arial Unicode.ttf", "Apple Symbols.ttf"],
        };
        let dir = PathBuf::from("/System/Library/Fonts");
        names.iter().map(|n| dir.join(n)).filter(|p| p.is_file()).collect()
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        linux_files(s)
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = s;
        Vec::new()
    }
}

/// Linux: the font files under the usual folders whose names match the script (Noto CJK,
/// Noto Sans Thai/Arabic/Hebrew/..., TLWG Thai fonts, DejaVu), else what fontconfig's fc-match
/// picks for the script's language.
#[cfg(all(unix, not(target_os = "macos")))]
fn linux_files(s: Script) -> Vec<PathBuf> {
    static ALL: OnceLock<Vec<PathBuf>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let mut dirs: Vec<PathBuf> = vec!["/usr/share/fonts".into(), "/usr/local/share/fonts".into()];
        if let Some(h) = std::env::var_os("HOME") {
            let h = PathBuf::from(h);
            dirs.push(h.join(".local/share/fonts"));
            dirs.push(h.join(".fonts"));
        }
        let mut out = Vec::new();
        let mut stack: Vec<(PathBuf, u8)> = dirs.into_iter().map(|d| (d, 0)).collect();
        while let Some((d, depth)) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    if depth < 5 {
                        stack.push((p, depth + 1));
                    }
                } else if out.len() < 20_000 && p.extension().is_some_and(|x| matches!(x.to_string_lossy().to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc" | "otc")) {
                    out.push(p);
                }
            }
        }
        out.sort();
        out
    });
    // (name starts, how many files at most)
    let (pats, max): (&[&str], usize) = match s {
        Script::Ja => (&["notosanscjkjp-", "notosanscjk-", "notosanscjk", "notosansjp-", "sourcehansans", "ipagp", "ipaexg", "takaop", "droidsansfallback", "wqy-"], 3),
        Script::Ko => (&["notosanscjkkr-", "notosanscjk-", "notosanscjk", "notosanskr-", "nanumgothic", "unbatang", "droidsansfallback", "wqy-"], 3),
        Script::Sc => (&["notosanscjksc-", "notosanscjk-", "notosanscjk", "notosanssc-", "wqy-microhei", "wqy-zenhei", "droidsansfallback"], 3),
        Script::Tc => (&["notosanscjktc-", "notosanscjk-", "notosanscjk", "notosanstc-", "wqy-microhei", "wqy-zenhei", "droidsansfallback"], 3),
        Script::Thai => (&["notosansthai", "garuda", "loma", "waree", "kinnari", "norasi"], 6),
        Script::Arabic => (&["notosansarabic", "notonaskharabic", "noto-sans-arabic", "vazirmatn", "dejavusans.", "dejavusans-bold."], 6),
        Script::Hebrew => (&["notosanshebrew", "dejavusans.", "dejavusans-bold."], 6),
        Script::Georgian => (&["notosansgeorgian", "dejavusans.", "dejavusans-bold."], 6),
        Script::Armenian => (&["notosansarmenian", "dejavusans.", "dejavusans-bold."], 6),
        Script::Devanagari => (&["notosansdevanagari", "lohit-devanagari", "gargi"], 6),
        Script::Other => (&["dejavusans.", "dejavusans-bold.", "notosans-regular.", "notosans-bold.", "freesans."], 4),
    };
    let wanted = |p: &PathBuf| -> Option<(usize, u8)> {
        let n = p.file_name()?.to_string_lossy().to_ascii_lowercase().replace([' ', '_'], "");
        let i = pats.iter().position(|pat| n.starts_with(pat))?;
        // Regular and Bold before the other weights (a CJK file is 15-20 MB)
        let w = if n.contains("regular") || n.contains("medium") || (n.contains("bold") && !n.contains("extra") && !n.contains("semi")) || !n.contains('-') { 0 } else { 1 };
        if n.contains("mono") || n.contains("serif") || n.contains("condensed") || n.contains("italic") || n.contains("oblique") {
            return None;
        }
        Some((i, w))
    };
    let mut hits: Vec<(usize, u8, &PathBuf)> = all.iter().filter_map(|p| wanted(p).map(|(i, w)| (i, w, p))).collect();
    hits.sort_by_key(|h| (h.1, h.0));
    let mut out: Vec<PathBuf> = hits.into_iter().take(max).map(|h| h.2.clone()).collect();
    if out.is_empty() {
        let lang = match s {
            Script::Ja => "ja",
            Script::Ko => "ko",
            Script::Sc => "zh-cn",
            Script::Tc => "zh-tw",
            Script::Thai => "th",
            Script::Arabic => "ar",
            Script::Hebrew => "he",
            Script::Georgian => "ka",
            Script::Armenian => "hy",
            Script::Devanagari => "hi",
            Script::Other => "en",
        };
        for weight in ["regular", "bold"] {
            if let Ok(o) = std::process::Command::new("fc-match").args(["-f", "%{file}", &format!("sans-serif:lang={lang}:weight={weight}")]).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output() {
                let p = PathBuf::from(String::from_utf8_lossy(&o.stdout).trim());
                if p.is_file() && !out.contains(&p) {
                    out.push(p);
                }
            }
        }
    }
    out
}

/// Family names to prefer inside a collection that holds several languages' faces (Noto CJK).
fn family_hint(s: Script) -> &'static [&'static str] {
    match s {
        Script::Ja => &[" JP", "Japanese", "Hiragino Sans", "Yu Gothic", "Meiryo"],
        Script::Ko => &[" KR", "Korean", "Apple SD Gothic Neo", "Malgun"],
        Script::Sc => &[" SC", "PingFang SC", "Heiti SC", "YaHei", "Hiragino Sans GB"],
        Script::Tc => &[" TC", " HK", "PingFang TC", "Heiti TC", "JhengHei"],
        _ => &[],
    }
}

struct System {
    db: Arc<Database>,
    /// the faces read for each script, in the order of `files_for`
    loaded: HashMap<Script, Vec<ID>>,
    /// files already read (Segoe UI serves several scripts)
    files: HashMap<PathBuf, Vec<ID>>,
    /// advance (in em) of a letter in the fallback font: (letter, weight, Chinese-character choice)
    widths: HashMap<(char, u16, u8), Option<f32>>,
}

fn sys() -> &'static Mutex<System> {
    static S: OnceLock<Mutex<System>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(System { db: Arc::new(bundled().clone()), loaded: HashMap::new(), files: HashMap::new(), widths: HashMap::new() }))
}

impl System {
    /// Reads the script's fonts once (a missing or broken file is skipped).
    fn load(&mut self, s: Script) -> &[ID] {
        if !self.loaded.contains_key(&s) {
            let mut ids = Vec::new();
            for p in files_for(s) {
                if let Some(have) = self.files.get(&p) {
                    ids.extend(have.iter().copied());
                    continue;
                }
                let new: Vec<ID> = match std::fs::read(&p) {
                    Ok(data) if ttf_parser::fonts_in_collection(&data).is_some() || ttf_parser::Face::parse(&data, 0).is_ok() => {
                        Arc::make_mut(&mut self.db).load_font_source(resvg::usvg::fontdb::Source::Binary(Arc::new(data))).into_iter().collect()
                    }
                    _ => Vec::new(),
                };
                ids.extend(new.iter().copied());
                self.files.insert(p, new);
            }
            self.loaded.insert(s, ids);
        }
        &self.loaded[&s]
    }

    /// The system face for `c` at about `weight`: the first script (in `scripts_for` order) with
    /// a face that has it; within it the preferred family, then the nearest weight.
    fn face_for(&mut self, c: char, weight: u16, cjk: Cjk, skip: &[ID]) -> Option<ID> {
        for s in scripts_for(c, cjk) {
            let ids: Vec<ID> = self.load(s).to_vec();
            let hint = family_hint(s);
            let db = &self.db;
            let best = ids
                .iter()
                .filter(|id| !skip.contains(id))
                .filter_map(|id| db.face(*id))
                .filter(|f| has_char(db, f.id, c))
                .min_by_key(|f| {
                    let fam = f.families.first().map(|x| x.0.as_str()).unwrap_or("");
                    let hinted = hint.is_empty() || hint.iter().any(|h| fam.contains(h));
                    let italic = f.style != resvg::usvg::fontdb::Style::Normal;
                    (!hinted as u8, italic as u8, (f.weight.0 as i32 - weight as i32).unsigned_abs() * 2 + (f.weight.0 < weight) as u32)
                })
                .map(|f| f.id);
            if best.is_some() {
                return best;
            }
        }
        None
    }
}

fn has_char(db: &Database, id: ID, c: char) -> bool {
    db.with_face_data(id, |data, i| ttf_parser::Face::parse(data, i).ok().and_then(|f| f.glyph_index(c)).is_some()).unwrap_or(false)
}

/// How wide `c` is (in em) in the system font a card would draw it with, if any.
fn system_width(c: char, weight: u16) -> Option<f32> {
    let cjk = CJK.with(|x| x.get());
    let mut s = sys().lock().unwrap_or_else(|e| e.into_inner());
    let key = (c, weight, cjk as u8);
    if let Some(w) = s.widths.get(&key) {
        return *w;
    }
    let w = s.face_for(c, weight, cjk, &[]).and_then(|id| {
        s.db.with_face_data(id, |data, i| {
            let f = ttf_parser::Face::parse(data, i).ok()?;
            let g = f.glyph_index(c)?;
            Some(f.glyph_hor_advance(g).unwrap_or(0) as f32 / f.units_per_em() as f32)
        })?
    });
    if s.widths.len() < 50_000 {
        s.widths.insert(key, w);
    }
    w
}

/// The renderer's fallback (usvg asks when the first font lacks a letter): letters Barlow has
/// fall back as before (the bundled fonts in order); the rest to Noto at the nearest weight,
/// then to the system's fonts for the script (read the first time one is needed).
pub fn fallback(cjk: Cjk) -> resvg::usvg::FallbackSelectionFn<'static> {
    Box::new(move |c, used, db| {
        let base = db.face(*used.first()?)?;
        let fam = base.families.first().map(|x| x.0.clone()).unwrap_or_default();
        // the titles' and names' fonts look bold
        let weight = if fam.starts_with("Counter-Strike") || fam == "Play" { 700 } else { base.weight.0 };
        let bundled_ids: Vec<ID> = bundled().faces().map(|f| f.id).collect();
        if barlow_has(c) {
            for f in db.faces() {
                if bundled_ids.contains(&f.id) && !used.contains(&f.id) && !f.families.iter().any(|x| x.0.starts_with(NOTO)) && has_char(db, f.id, c) {
                    return Some(f.id);
                }
            }
        }
        let noto = db
            .faces()
            .filter(|f| bundled_ids.contains(&f.id) && !used.contains(&f.id) && f.families.iter().any(|x| x.0.starts_with(NOTO)) && has_char(db, f.id, c))
            .min_by_key(|f| (f.weight.0 as i32 - weight as i32).unsigned_abs())
            .map(|f| f.id);
        if noto.is_some() {
            return noto;
        }
        let mut s = sys().lock().unwrap_or_else(|e| e.into_inner());
        let id = s.face_for(c, weight, cjk, used)?;
        // the shared database grew: hand the renderer the bigger one (the same IDs, more faces)
        if db.face(id).is_none() {
            *db = s.db.clone();
        }
        Some(id)
    })
}

/// Capitals as a card writes them: Greek capitals carry no accents (ΑΓΏΝΑΣ is written ΑΓΩΝΑΣ).
pub trait Caps {
    fn caps(&self) -> String;
}

impl Caps for str {
    fn caps(&self) -> String {
        self.to_uppercase()
            .chars()
            .map(|c| match c {
                'Ά' => 'Α',
                'Έ' => 'Ε',
                'Ή' => 'Η',
                'Ί' => 'Ι',
                'Ό' => 'Ο',
                'Ύ' => 'Υ',
                'Ώ' => 'Ω',
                c => c,
            })
            .collect()
    }
}

/// Whether `t` starts (its first letter) in a right-to-left script (Hebrew, Arabic...).
pub fn rtl(t: &str) -> bool {
    t.chars().find(|c| c.is_alphabetic()).is_some_and(|c| matches!(c as u32, 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF))
}

/// How wide `text` is at `size` px.
pub fn width(text: &str, f: F, size: f32) -> f32 {
    let fs = faces(f);
    let mut w = 0.0;
    for c in text.chars() {
        let hit = fs.0.iter().find_map(|face| face.glyph_index(c).map(|g| (face, g)));
        w += match hit {
            Some((face, g)) => face.glyph_hor_advance(g).unwrap_or(0) as f32 / face.units_per_em() as f32,
            None if c.is_whitespace() => 0.25,
            // zero-width marks (bidi controls, joiners)
            None if matches!(c as u32, 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2069 | 0xFEFF) => 0.0,
            // the system's font for the script; a letter no font has: about an average letter
            None => system_width(c, f.weight()).unwrap_or(0.55),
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
