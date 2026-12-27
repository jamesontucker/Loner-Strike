//! Map hints: marks a person (or an imported waypoint file) puts on a map for the bot brain,
//! "like waypoints" but only as hints on top of the nav, never in place of it. One file per
//! map, next to its nav: `maps/<map>.lsh`, a small versioned text format the brain (our
//! ReGameDLL, cs_bot_ls_hints.cpp) reads at map start. No file: the bots play as they always did.
//!
//! ```text
//! lsh 1
//! // comments and blank lines are skipped
//! camp 120 -340 64 yaw=90 team=ct
//! sniper -1020 480 160 yaw=180
//! hold 300 200 0 r=160
//! use 640 -96 40 ent=*12
//! jump 10 20 30 yaw=45
//! duck 10 20 30 r=40
//! avoid 0 0 0 r=200
//! route 0 0 0 ; 200 0 0 ; 400 100 0 team=t
//! base 512 -768 32
//! base 900 -768 32 yaw=90 w=192 l=256
//! ```
//!
//! `base` (a Base spot: where Base Builder's bots build) is read by the gm_botbuild plugin, not
//! the brain, which skips it as a kind it doesn't know. With a size it's a plot on open ground:
//! `w` across and `l` along the way its door faces (`yaw`, to the nearest quarter turn).
//!
//! A line is a kind, its point (a route: two or more points, split by `;`), then `key=value`
//! settings; `note=` takes the rest of the line. Unknown kinds and keys are skipped by both
//! sides, so a newer file still loads. The Nav fixer and the Map editor both edit this file
//! (common/hints.ts); Import turns SyPB / YaPB / E-Bot / PODBot waypoint files into hints
//! (waypoints.rs). Hint files could ship in the nav pack later, next to each .nav and .lsv.

use super::{blocking, find_map, json_answer, Done, Fail};
use crate::server::Shared;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::{get, post};
use axum::Router;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;

/// The format's version (the `lsh N` first line).
pub const VERSION: u32 = 1;
/// What the brain reads at most (the rest is skipped there too).
pub const MAX_HINTS: usize = 2000;
pub const MAX_ROUTE_POINTS: usize = 64;
const MAX_FILE: u64 = 1 << 20;
/// How far from the map's middle a point may be (GoldSrc's world is ±4096; a little more for
/// big custom maps' coordinates, and nothing silly).
const MAX_COORD: f32 = 16384.0;

/// A Base spot's plot, how long a side may be (gm_botbuild.sma).
const PLOT_SIDES: std::ops::RangeInclusive<f32> = 128.0..=512.0;

/// The kinds, in the order the page lists them.
pub const KINDS: [&str; 9] = ["camp", "sniper", "hold", "use", "jump", "duck", "avoid", "route", "base"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hint {
    pub kind: String,
    /// one point; a route: its points in order
    pub pts: Vec<[f32; 3]>,
    /// how far it reaches (units): a zone's size, how close counts as "here"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r: Option<f32>,
    /// which way to look (camp, sniper, hold) or to jump (degrees, GoldSrc: 0 east, 90 north)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yaw: Option<f32>,
    /// "t" or "ct": only that side uses it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<String>,
    /// base: the plot's width and length (units), when it's one
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub l: Option<f32>,
    /// use: the button's model ("*12") or name, when the nearest one isn't it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

fn num(v: f32) -> String {
    let r = (v * 10.0).round() / 10.0;
    if r == r.trunc() {
        format!("{}", r as i64)
    } else {
        format!("{r:.1}")
    }
}

/// Why a hint can't be saved as it is (None: fine).
pub fn problem(h: &Hint) -> Option<String> {
    if !KINDS.contains(&h.kind.as_str()) {
        return Some(crate::i18n::Msg::new("tools.hints.badKind", "\"{{kind}}\" isn't a hint kind.").arg("kind", &h.kind).en());
    }
    let want_route = h.kind == "route";
    if want_route && !(2..=MAX_ROUTE_POINTS).contains(&h.pts.len()) {
        return Some(crate::i18n::Msg::new("tools.hints.routePoints", "A route needs 2 to {{max}} points.").arg("max", MAX_ROUTE_POINTS).en());
    }
    if !want_route && h.pts.len() != 1 {
        return Some(crate::i18n::Msg::new("tools.hints.onePoint", "A hint has one point.").en());
    }
    if h.pts.iter().flatten().any(|c| !c.is_finite() || c.abs() > MAX_COORD) {
        return Some(crate::i18n::Msg::new("tools.hints.outsideMap", "A hint is outside the map.").en());
    }
    if let Some(r) = h.r {
        if !(r.is_finite() && (8.0..=4096.0).contains(&r)) {
            return Some(crate::i18n::Msg::new("tools.hints.badSize", "A hint's size is 8 to 4096 units.").en());
        }
    }
    for side in [h.w, h.l].into_iter().flatten() {
        if !(side.is_finite() && PLOT_SIDES.contains(&side)) {
            return Some(crate::i18n::Msg::new("tools.hints.badPlot", "A base spot's width and length are 128 to 512 units.").en());
        }
    }
    if let Some(y) = h.yaw {
        // (the brain drops a yaw past 100000 too: angle loops never end on one that big)
        if !y.is_finite() || y.abs() > 100_000.0 {
            return Some(crate::i18n::Msg::new("tools.hints.badYaw", "A hint's direction isn't a number.").en());
        }
    }
    if let Some(t) = &h.team {
        if t != "t" && t != "ct" {
            return Some(crate::i18n::Msg::new("tools.hints.badTeam", "A hint's team is t or ct.").en());
        }
    }
    if let Some(e) = &h.ent {
        if e.is_empty() || e.len() > 64 || !e.chars().all(|c| c.is_ascii_alphanumeric() || "*_-.".contains(c)) {
            return Some(crate::i18n::Msg::new("tools.hints.badButton", "A button's name can only use letters, numbers and * _ - .").en());
        }
    }
    None
}

/// The file's text for these hints (checked first: `problem`).
pub fn write(hints: &[Hint]) -> String {
    let mut out = format!("lsh {VERSION}\n// Loner-Strike map hints for the bots (Nav fixer / Map editor). Hints only: the nav still decides where bots can walk.\n");
    for h in hints {
        let pts: Vec<String> = h.pts.iter().map(|p| format!("{} {} {}", num(p[0]), num(p[1]), num(p[2]))).collect();
        out.push_str(&h.kind);
        out.push(' ');
        out.push_str(&pts.join(" ; "));
        if let Some(r) = h.r {
            out.push_str(&format!(" r={}", num(r)));
        }
        if let Some(y) = h.yaw {
            out.push_str(&format!(" yaw={}", num(y.rem_euclid(360.0))));
        }
        if let Some(w) = h.w {
            out.push_str(&format!(" w={}", num(w)));
        }
        if let Some(l) = h.l {
            out.push_str(&format!(" l={}", num(l)));
        }
        if let Some(t) = &h.team {
            out.push_str(&format!(" team={t}"));
        }
        if let Some(e) = &h.ent {
            out.push_str(&format!(" ent={e}"));
        }
        if let Some(n) = h.note.as_deref().map(clean_note).filter(|n| !n.is_empty()) {
            out.push_str(&format!(" note={n}"));
        }
        out.push('\n');
    }
    out
}

fn clean_note(n: &str) -> String {
    n.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().trim().chars().take(120).collect()
}

/// A hints file that came in a download is installed only when it's one: at most 1 MB, text,
/// an `lsh` first line and at least one hint this app can read (archive::plan).
pub fn installable(p: &std::path::Path) -> bool {
    if std::fs::metadata(p).map_or(true, |m| m.len() > MAX_FILE) {
        return false;
    }
    std::fs::read(p).is_ok_and(|b| is_hints(&b))
}

/// A hints file's bytes (one that came in a backup too).
pub fn is_hints(bytes: &[u8]) -> bool {
    bytes.len() as u64 <= MAX_FILE && std::str::from_utf8(bytes).is_ok_and(|text| !text.contains('\0') && parse(text).is_ok_and(|(hints, _)| !hints.is_empty()))
}

/// The hints in a file's text, and what was skipped (lines it couldn't read). A file that
/// isn't a hints file (no `lsh` line) is an error.
pub fn parse(text: &str) -> Result<(Vec<Hint>, Vec<String>), String> {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//"));
    let head = lines.next().unwrap_or("");
    let mut hw = head.split_whitespace();
    if hw.next() != Some("lsh") {
        return Err(crate::i18n::Msg::new("tools.hints.thatIsntALonerStrike", "That isn't a Loner-Strike hints file.").en().into());
    }
    let ver: u32 = hw.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    if ver == 0 {
        return Err(crate::i18n::Msg::new("tools.hints.thatHintsFileHasNo", "That hints file has no version.").en().into());
    }
    let mut hints = vec![];
    let mut skipped = vec![];
    for line in lines {
        if hints.len() >= MAX_HINTS {
            skipped.push(crate::i18n::Msg::new("tools.hints.onlyFirst", "Only the first {{max}} hints are read.").arg("max", MAX_HINTS).en());
            break;
        }
        match parse_line(line) {
            Ok(Some(h)) => hints.push(h),
            Ok(None) => {}
            Err(why) => skipped.push(why),
        }
    }
    Ok((hints, skipped))
}

fn parse_line(line: &str) -> Result<Option<Hint>, String> {
    let (body, note) = match line.find(" note=") {
        Some(i) => (&line[..i], Some(clean_note(&line[i + 6..]))),
        None => (line, None),
    };
    let mut words = body.split_whitespace();
    let kind = words.next().unwrap_or("").to_string();
    if !KINDS.contains(&kind.as_str()) {
        // (a newer kind: skipped, not an error)
        return Ok(None);
    }
    let mut h = Hint { kind, pts: vec![], r: None, yaw: None, team: None, w: None, l: None, ent: None, note: note.filter(|n| !n.is_empty()) };
    let mut cur: Vec<f32> = vec![];
    let bad = || crate::i18n::Msg::new("tools.hints.badLine", "Couldn't read \"{{line}}\".").arg("line", line.chars().take(60).collect::<String>()).en();
    let flush = |cur: &mut Vec<f32>, pts: &mut Vec<[f32; 3]>| -> bool {
        if cur.is_empty() {
            return true;
        }
        let ok = cur.len() == 3;
        if ok {
            pts.push([cur[0], cur[1], cur[2]]);
        }
        cur.clear();
        ok
    };
    for w in words {
        if w == ";" {
            if !flush(&mut cur, &mut h.pts) {
                return Err(bad());
            }
        } else if let Some((k, v)) = w.split_once('=') {
            match k {
                "r" => h.r = v.parse().ok(),
                "yaw" => h.yaw = v.parse().ok(),
                "w" => h.w = v.parse().ok(),
                "l" => h.l = v.parse().ok(),
                "team" => h.team = Some(v.to_ascii_lowercase()),
                "ent" => h.ent = Some(v.to_string()),
                _ => {}
            }
        } else {
            cur.push(w.parse::<f32>().map_err(|_| bad())?);
        }
    }
    if !flush(&mut cur, &mut h.pts) {
        return Err(bad());
    }
    match problem(&h) {
        Some(why) => Err(why),
        None => Ok(Some(h)),
    }
}

// ---- where the file goes ------------------------------------------------------------------

/// Next to the map's .bsp (and nav) when the map is on this computer, else in the game's own
/// maps folder (a map still being made in the editor, not compiled yet).
fn hints_path(game: &crate::game::Game, name: &str) -> PathBuf {
    if let Some(m) = super::mapinfo::locate(game, name) {
        if let Some(p) = m.sibling("lsh") {
            return p;
        }
        if let Some(dir) = m.bsp.parent() {
            return dir.join(format!("{}.lsh", m.name));
        }
    }
    game.dir.join("maps").join(format!("{name}.lsh"))
}

fn read_file(p: &std::path::Path) -> Done<(Vec<Hint>, Vec<String>, bool)> {
    match std::fs::metadata(p) {
        Err(_) => Ok((vec![], vec![], false)),
        Ok(md) if md.len() > MAX_FILE => Err(Fail::new(StatusCode::OK, crate::i18n::Msg::new("tools.hints.fileTooBig", "That map's hints file is too big to read."))),
        Ok(_) => {
            let b = std::fs::read(p).map_err(|e| Fail::new(StatusCode::OK, crate::i18n::Msg::new("tools.hints.couldntRead", "Couldn't read the hints file ({{reason}}).").arg("reason", e)))?;
            let text = String::from_utf8_lossy(&b);
            let (h, s) = parse(&text).map_err(|e| Fail::new(StatusCode::OK, e))?;
            Ok((h, s, true))
        }
    }
}

fn answer(p: &std::path::Path, hints: Vec<Hint>, skipped: Vec<String>, exists: bool) -> Value {
    json!({ "file": p.to_string_lossy(), "exists": exists, "hints": hints, "skipped": skipped, "version": VERSION })
}

/// Writes the hints (none: the file goes, so the map plays as it did without one).
pub fn save_to(p: &std::path::Path, hints: &[Hint]) -> Result<bool, String> {
    if hints.len() > MAX_HINTS {
        return Err(crate::i18n::Msg::new("tools.hints.mapHints", "A map can have up to {{max}} hints.").arg("max", &MAX_HINTS).en());
    }
    if let Some(why) = hints.iter().find_map(problem) {
        return Err(why);
    }
    // hints that are there but can't be read (too big, damaged, not a hints file) were never on
    // the page: saving would put what's on it in their place
    if std::fs::metadata(p).is_ok_and(|m| m.len() > 0) {
        read_file(p).map_err(|f| crate::i18n::Msg::new("tools.hints.notSavedOver", "The map's hints file couldn't be read, so nothing was saved over it ({{reason}}).").arg("reason", &f.msg).en())?;
    }
    if hints.is_empty() {
        if p.is_file() {
            std::fs::remove_file(p).map_err(|e| crate::i18n::Msg::new("tools.hints.couldntRemoveTheHintsFile", "Couldn't remove the hints file ({{reason}}).").arg("reason", &e).en())?;
        }
        return Ok(false);
    }
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir).map_err(|e| crate::i18n::Msg::new("tools.hints.couldntMakeTheMapsFolder", "Couldn't make the maps folder ({{reason}}).").arg("reason", &e).en())?;
    }
    crate::sys::write_atomic(p, write(hints).as_bytes()).map_err(|e| crate::i18n::Msg::new("tools.hints.couldntSaveTheHints", "Couldn't save the hints ({{reason}}).").arg("reason", &e).en())?;
    Ok(true)
}

#[derive(Deserialize)]
struct SaveBody {
    hints: Vec<Hint>,
}

#[derive(Deserialize)]
struct ImportBody {
    /// the file's name (its extension says the format when the bytes don't)
    name: String,
    /// its bytes, base64
    data: String,
}

fn panel(h: &HeaderMap) -> Done<()> {
    if crate::panel_api::from_panel(h) {
        Ok(())
    } else {
        Err(Fail::new(StatusCode::FORBIDDEN, "Only Loner-Strike's own pages can change hints."))
    }
}

async fn api_open(State(st): State<Shared>, Path(name): Path<String>) -> Response {
    let r = match find_map(&st, &name) {
        Err(f) => Err(f),
        Ok((game, name)) => {
            blocking(move || {
                let p = hints_path(&game, &name);
                let (h, s, exists) = read_file(&p)?;
                Ok(answer(&p, h, s, exists))
            })
            .await
        }
    };
    json_answer(r)
}

async fn api_save(State(st): State<Shared>, Path(name): Path<String>, h: HeaderMap, body: axum::body::Bytes) -> Response {
    let r = match (find_map(&st, &name), panel(&h)) {
        (Err(f), _) | (_, Err(f)) => Err(f),
        (Ok((game, name)), Ok(())) => {
            blocking(move || {
                let b: SaveBody = serde_json::from_slice(&body[..body.len().min(4 << 20)]).map_err(|_| Fail::new(StatusCode::BAD_REQUEST, crate::i18n::Msg::new("tools.hints.bodyUnreadable", "Those hints couldn't be read.")))?;
                let p = hints_path(&game, &name);
                let wrote = save_to(&p, &b.hints).map_err(|e| Fail::new(StatusCode::OK, e))?;
                let n = b.hints.len();
                let mut v = answer(&p, b.hints, vec![], wrote);
                v["saved"] = json!(true);
                v["message"] = json!(if wrote { crate::i18n::Msg::plural("tools.hints.savedHints", "Saved {{count}} hint for {{name}}.", "Saved {{count}} hints for {{name}}.").count(n).arg("name", &name).en() } else { crate::i18n::Msg::new("tools.hints.noneLeft", "No hints left: {{name}} plays as it does without them.").arg("name", &name).en() });
                Ok(v)
            })
            .await
        }
    };
    json_answer(r)
}

/// The biggest waypoint file read in (raw bytes; the page and agents check it before sending). The
/// largest real ones (8192 nodes) are under 2 MB.
pub const MAX_WAYPOINT_FILE: usize = 2 << 20;
/// What the import route takes: the file as base64 in JSON (4/3 of it) and the rest of the body
/// (R-060: axum's own limit is 2 MB, less than the file's base64).
const IMPORT_BODY: usize = MAX_WAYPOINT_FILE / 3 * 4 + (1 << 20);

async fn api_import(State(st): State<Shared>, Path(name): Path<String>, h: HeaderMap, body: axum::body::Bytes) -> Response {
    let r = match (find_map(&st, &name), panel(&h)) {
        (Err(f), _) | (_, Err(f)) => Err(f),
        (Ok((game, map)), Ok(())) => {
            blocking(move || {
                let b: ImportBody = serde_json::from_slice(&body[..body.len().min(IMPORT_BODY)]).map_err(|_| Fail::new(StatusCode::BAD_REQUEST, crate::i18n::Msg::new("tools.hints.fileNotSent", "That file couldn't be sent.")))?;
                use base64::Engine;
                let bytes = base64::engine::general_purpose::STANDARD.decode(b.data.as_bytes()).map_err(|_| Fail::new(StatusCode::BAD_REQUEST, crate::i18n::Msg::new("tools.hints.fileNotSent", "That file couldn't be sent.")))?;
                if bytes.len() > MAX_WAYPOINT_FILE {
                    return Err(Fail::new(StatusCode::OK, crate::i18n::Msg::new("tools.hints.waypointTooBig", "That file is too big to be a waypoint file (2 MB at most).").en()));
                }
                let got = super::waypoints::import(&b.name, &bytes).map_err(|e| Fail::new(StatusCode::OK, e))?;
                let mut v = serde_json::to_value(&got).unwrap_or_default();
                // (the links marked jump, test-flown as jump links over this map and its nav: the ones that land
                // are offered as suggested links; the hints stay as they are)
                if !got.jump_pairs.is_empty() {
                    v["jumps"] = suggest_jumps(&game, &map, &got.jump_pairs);
                }
                Ok(v)
            })
            .await
        }
    };
    json_answer(r)
}

/// A waypoint file's jump-marked links (floor points) test-flown as jump links over the map's hulls and nav
/// (jumpfly, the pack's tries): `{tried, links: [...with pick: [takeoff, landing]], why: {reason: count}}`;
/// links between areas the map's .jmp already joins are left out
fn suggest_jumps(game: &crate::game::Game, map: &str, pairs: &[([f32; 3], [f32; 3])]) -> Value {
    let Some(m) = super::mapinfo::locate(game, map) else { return json!({"tried": 0, "links": [], "why": {}}) };
    let nav = m.sibling("nav").and_then(|p| crate::goldsrc::read_capped(&p, "navigation file", crate::goldsrc::nav::MAX_NAV).ok()).and_then(|b| crate::goldsrc::nav::Nav::parse(&b).ok());
    let hulls = crate::goldsrc::read_capped(&m.bsp, "map file", crate::goldsrc::MAX_BSP).ok().and_then(|b| crate::goldsrc::hull::MapHulls::parse(&b).ok());
    let (Some(nav), Some(hulls)) = (nav, hulls) else { return json!({"tried": 0, "links": [], "why": {}, "noNav": true}) };
    let have: std::collections::HashSet<(u32, u32)> = super::jumps::find_file(&m)
        .and_then(|p| crate::goldsrc::read_capped(&p, "jump links file", super::jumps::MAX_JMP).ok())
        .map(|b| super::jumps::parse(&b).links.iter().map(|l| (l.from, l.to)).collect())
        .unwrap_or_default();
    let mut links: Vec<Value> = vec![];
    let mut seen: std::collections::HashSet<(u32, u32)> = Default::default();
    let mut why: std::collections::BTreeMap<&'static str, usize> = Default::default();
    for (a, b) in pairs {
        match super::jumpfly::fly_link(&hulls, &nav, *a, *b) {
            Ok(l) if !have.contains(&(l.from, l.to)) && !seen.contains(&(l.from, l.to)) => {
                seen.insert((l.from, l.to));
                let mut j = super::jumps::links_json(&[l], None)["links"][0].clone();
                j["pick"] = json!([a, b]);
                links.push(j);
            }
            Ok(_) => *why.entry("already").or_default() += 1,
            Err((w, _)) => *why.entry(w.id()).or_default() += 1,
        }
    }
    json!({"tried": pairs.len(), "links": links, "why": why})
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/hints/:name", get(api_open))
        .route("/api/tools/hints/:name/save", post(api_save))
        .route("/api/tools/hints/:name/import", post(api_import).layer(axum::extract::DefaultBodyLimit::max(IMPORT_BODY)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(kind: &str, pts: Vec<[f32; 3]>) -> Hint {
        Hint { kind: kind.into(), pts, r: None, yaw: None, team: None, w: None, l: None, ent: None, note: None }
    }

    /// R-060: a waypoint file up to 2 MB reaches the import as the page sends it (base64 in
    /// JSON is over axum's own 2 MB limit), and a bigger one is refused by size, plainly.
    #[tokio::test]
    async fn big_waypoint_files_reach_the_import() {
        use axum::body::Body;
        use axum::http::Request;
        use base64::Engine;
        use tower::ServiceExt;
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "hints-big-").unwrap();
        let hl = root.join("Half-Life");
        std::fs::create_dir_all(hl.join("cstrike/maps")).unwrap();
        std::fs::create_dir_all(hl.join("valve")).unwrap();
        let g = std::sync::Arc::new(crate::game::Game::with_app_dir(&hl, "cstrike", &root.join("app")));
        let st: Shared = std::sync::Arc::new(crate::server::AppState {
            current: std::sync::RwLock::new(Some(g)),
            hosts: std::sync::RwLock::new(vec!["127.0.0.1:8027".into()]),
            lan_hosts: std::sync::RwLock::new(vec![]),
            token: std::sync::RwLock::new("testtoken0123456789".into()),
            app: std::sync::OnceLock::new(),
            phone: std::sync::Mutex::new(crate::app_api::Phone::default()),
        });
        let send = |n: usize| {
            let st = st.clone();
            async move {
                let data = base64::engine::general_purpose::STANDARD.encode(vec![7u8; n]);
                let body = json!({"name": "de_big.pwf", "data": data}).to_string();
                let req = Request::builder().method("POST").uri("/api/tools/hints/de_big/import").header("x-panel", "1").header("content-type", "application/json").body(Body::from(body)).unwrap();
                let res = routes().with_state(st).oneshot(req).await.unwrap();
                let status = res.status();
                let b = axum::body::to_bytes(res.into_body(), 1 << 20).await.unwrap();
                (status, String::from_utf8_lossy(&b).to_string())
            }
        };
        // (2 MB of nonsense: read, and refused as not a waypoint file, not by the body's size)
        let (status, text) = send(MAX_WAYPOINT_FILE).await;
        assert_ne!(status, StatusCode::PAYLOAD_TOO_LARGE, "{text}");
        assert!(!text.contains("too big"), "{text}");
        let (status, text) = send(MAX_WAYPOINT_FILE + 1000).await;
        assert_ne!(status, StatusCode::PAYLOAD_TOO_LARGE, "{text}");
        assert!(text.contains("too big to be a waypoint file"), "{text}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn hints_round_trip() {
        let mut a = h("camp", vec![[120.0, -340.5, 64.0]]);
        a.yaw = Some(-90.0);
        a.team = Some("ct".into());
        a.note = Some("under the window\nsecond line".into());
        let mut r = h("route", vec![[0.0, 0.0, 0.0], [200.0, 0.0, 0.0], [400.0, 100.0, 8.0]]);
        r.team = Some("t".into());
        let mut u = h("use", vec![[640.0, -96.0, 40.0]]);
        u.ent = Some("*12".into());
        let mut z = h("avoid", vec![[1.0, 2.0, 3.0]]);
        z.r = Some(200.0);
        let all = vec![a, r, u, z];
        let text = write(&all);
        assert!(text.starts_with("lsh 1\n"));
        assert!(text.contains("camp 120 -340.5 64 yaw=270 team=ct note=under the window second line"));
        assert!(text.contains("route 0 0 0 ; 200 0 0 ; 400 100 8 team=t"));
        let (back, skipped) = parse(&text).unwrap();
        assert!(skipped.is_empty(), "{skipped:?}");
        assert_eq!(back.len(), 4);
        assert_eq!(back[0].yaw, Some(270.0));
        assert_eq!(back[0].note.as_deref(), Some("under the window second line"));
        assert_eq!(back[1].pts.len(), 3);
        assert_eq!(back[2].ent.as_deref(), Some("*12"));
        assert_eq!(back[3].r, Some(200.0));
    }

    #[test]
    fn hints_base_spots_round_trip() {
        // (the plugin reads these lines: gm_botbuild.sma read_spots wants "base x y z" first)
        let mut a = h("base", vec![[-512.0, 768.5, -32.0]]);
        a.note = Some("the tunnel".into());
        let mut plot = h("base", vec![[64.0, 64.0, 0.0]]);
        plot.yaw = Some(90.0);
        plot.w = Some(192.0);
        plot.l = Some(256.0);
        let all = vec![a, plot, h("base", vec![[0.0, 0.0, 0.0]])];
        assert!(all.iter().all(|b| problem(b).is_none()));
        let text = write(&all);
        assert!(text.contains("\nbase -512 768.5 -32 note=the tunnel\n"), "{text}");
        assert!(text.contains("\nbase 64 64 0 yaw=90 w=192 l=256\n"), "{text}");
        assert!(text.ends_with("\nbase 0 0 0\n"), "{text}");
        let mut big = h("base", vec![[0.0; 3]]);
        big.w = Some(2000.0);
        assert!(problem(&big).is_some());
        let (back, skipped) = parse(&text).unwrap();
        assert!(skipped.is_empty(), "{skipped:?}");
        assert_eq!(back, all);
        // one point each; a line without all three numbers isn't one
        assert!(problem(&h("base", vec![[0.0; 3], [64.0, 0.0, 0.0]])).is_some());
        let (none, skipped) = parse("lsh 1\nbase 1 2\nbase x y z\nbase\n").unwrap();
        assert!(none.is_empty());
        assert_eq!(skipped.len(), 3, "{skipped:?}");
    }

    /// A download whose hints file only has Base spots still installs it.
    #[test]
    fn hints_base_spots_alone_install() {
        let p = std::env::temp_dir().join(format!("ls-hints-base-{}.lsh", std::process::id()));
        std::fs::write(&p, "lsh 1\nbase 1 2 3\n").unwrap();
        assert!(installable(&p));
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn hints_parse_skips_unknown_and_bad() {
        let text = "// made by hand\nlsh 2\nportal 1 2 3\ncamp 1 2\nsniper 1 2 3 yaw=10 future=yes\nroute 1 2 3\nduck a b c\n";
        let (h, skipped) = parse(text).unwrap();
        assert_eq!(h.len(), 1);
        assert_eq!(h[0].kind, "sniper");
        assert_eq!(skipped.len(), 3, "{skipped:?}");
        assert!(parse("camp 1 2 3\n").is_err());
        assert!(parse("").is_err());
    }

    #[test]
    fn hints_problems() {
        assert!(problem(&h("camp", vec![[0.0, 0.0, 0.0]])).is_none());
        assert!(problem(&h("camp", vec![])).is_some());
        assert!(problem(&h("route", vec![[0.0, 0.0, 0.0]])).is_some());
        assert!(problem(&h("camp", vec![[f32::NAN, 0.0, 0.0]])).is_some());
        assert!(problem(&h("camp", vec![[99999.0, 0.0, 0.0]])).is_some());
        let mut t = h("hold", vec![[0.0, 0.0, 0.0]]);
        t.team = Some("spec".into());
        assert!(problem(&t).is_some());
        let mut e = h("use", vec![[0.0, 0.0, 0.0]]);
        e.ent = Some("bad name; rm".into());
        assert!(problem(&e).is_some());
        let mut r = h("avoid", vec![[0.0, 0.0, 0.0]]);
        r.r = Some(2.0);
        assert!(problem(&r).is_some());
        // a yaw the brain's angle loops would never finish on
        for bad in [f32::INFINITY, 1e38, -2e5] {
            let mut y = h("jump", vec![[0.0, 0.0, 0.0]]);
            y.yaw = Some(bad);
            assert!(problem(&y).is_some(), "{bad}");
        }
        let mut y = h("jump", vec![[0.0, 0.0, 0.0]]);
        y.yaw = Some(-725.0);
        assert!(problem(&y).is_none());
    }

    /// Hints that couldn't be read are never saved over (or removed).
    #[test]
    fn hints_that_cant_be_read_are_kept() {
        let dir = std::env::temp_dir().join(format!("ls-hints-kept-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("de_test.lsh");
        let one = [h("jump", vec![[1.0, 2.0, 3.0]])];
        for bad in ["someone's notes\ncamp 1 2 3\n".to_string(), format!("lsh 1\n{}", "// long\n".repeat(200_000))] {
            std::fs::write(&p, &bad).unwrap();
            assert!(save_to(&p, &one).is_err());
            assert!(save_to(&p, &[]).is_err());
            assert_eq!(std::fs::read_to_string(&p).unwrap(), bad);
        }
        // an empty file has nothing to lose
        std::fs::write(&p, "").unwrap();
        assert!(save_to(&p, &one).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn hints_save_and_clear() {
        let dir = std::env::temp_dir().join(format!("ls-hints-test-{}", std::process::id()));
        let p = dir.join("maps").join("de_test.lsh");
        assert!(save_to(&p, &[h("jump", vec![[1.0, 2.0, 3.0]])]).unwrap());
        let (back, _, exists) = read_file(&p).unwrap();
        assert!(exists);
        assert_eq!(back.len(), 1);
        // none left: no file, so the map plays as it does without hints
        assert!(!save_to(&p, &[]).unwrap());
        assert!(!p.exists());
        let (none, _, exists) = read_file(&p).unwrap();
        assert!(none.is_empty() && !exists);
        assert!(save_to(&p, &[h("camp", vec![])]).is_err());
        let _ = std::fs::remove_dir(dir.join("maps"));
        let _ = std::fs::remove_dir(&dir);
    }
}
