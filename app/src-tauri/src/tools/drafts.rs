//! 1.2: unsaved work in Game Mode Studio, Plugin Studio and Creature Studio, kept every few
//! seconds while it's unsaved, so a crash or a power cut doesn't lose it (the Map editor has
//! its own autosave, editor.rs). Each page that's editing (`by`, a random id) has a copy of its
//! own, in the app's folder (drafts/<tool>.<by>.json: `{name, time, data}`, `data` being whatever
//! the tool keeps), so one left from before is never written over or thrown away by new edits:
//! it stays until the person says Recover or Discard.
//!
//! GET /api/tools/drafts/<tool>?by=<id>   {found, id, name, time, data}: the newest copy that isn't
//!                                        the asking page's own
//! POST /api/tools/drafts/<tool>          {by, name, data}: keeps it
//! POST /api/tools/drafts/<tool>/discard  {id}: forgets that one (saved, or the person said no)

use crate::server::Shared;
use axum::extract::{Path as UrlPath, Query};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The tools that keep drafts ("waves": Creature Studio's Waves part; "-modes": Weapon and Class Studio's Modes parts;
/// "skins": Skin Studio's open skin, its pictures in it).
const TOOLS: [&str; 10] = ["studio", "plugins", "creatures", "waves", "weapons", "weapon-modes", "classes", "class-modes", "tactics", "skins"];
/// A Game Mode Studio graph at the node cap is a few MB; plugins are text; a skin's textures are a few MB.
const MAX_BYTES: usize = 24 << 20;

/// One write at a time (two quick ones mustn't interleave).
static WRITING: Mutex<()> = Mutex::new(());

fn dir() -> PathBuf {
    crate::sys::app_dir().join("drafts")
}

/// A copy's file; `by` "" is the one kept before copies had ids.
fn file(dir: &Path, tool: &str, by: &str) -> Option<PathBuf> {
    if !TOOLS.contains(&tool) || by.len() > 40 || !by.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()) {
        return None;
    }
    Some(dir.join(if by.is_empty() { format!("{tool}.json") } else { format!("{tool}.{by}.json") }))
}

/// The copies of a tool's work: (time, id, what's in it), newest first. Not `own`, the page's
/// that asks.
fn copies(dir: &Path, tool: &str, own: &str) -> Vec<(u64, String, Value)> {
    if !TOOLS.contains(&tool) {
        return vec![];
    }
    let mut out: Vec<(u64, String, Value)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let id = name.strip_prefix(tool)?.strip_suffix(".json")?;
            let id = if id.is_empty() { "" } else { id.strip_prefix('.')? };
            if (!own.is_empty() && id == own) || file(dir, tool, id)? != e.path() {
                return None;
            }
            let v: Value = serde_json::from_str(&std::fs::read_to_string(e.path()).ok()?).ok()?;
            Some((v["time"].as_u64().unwrap_or(0), id.to_string(), v))
        })
        .collect();
    out.sort_by(|a, b| (b.0, &b.1).cmp(&(a.0, &a.1)));
    out
}

fn read(dir: &Path, tool: &str, own: &str) -> Value {
    match copies(dir, tool, own).into_iter().next() {
        Some((_, id, v)) => json!({"found": true, "id": id, "name": v["name"], "time": v["time"], "data": v["data"]}),
        None => json!({"found": false}),
    }
}

fn write(dir: &Path, tool: &str, by: &str, name: &str, data: &Value) -> Result<(), String> {
    let Some(path) = file(dir, tool, by) else { return Err(crate::i18n::Msg::new("tools.drafts.unknownTool", "That tool doesn't keep drafts.").en()) };
    let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    std::fs::create_dir_all(dir).map_err(|e| crate::i18n::Msg::new("tools.drafts.couldntMakeFolder", "Couldn't make the folder for recovery copies ({{reason}}).").arg("reason", &e).en())?;
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let name: String = name.chars().take(80).collect();
    let text = json!({"name": name, "time": time, "data": data}).to_string();
    let tmp = path.with_extension("json.ls-tmp");
    std::fs::write(&tmp, text).map_err(|e| crate::i18n::Msg::new("tools.drafts.couldntWrite", "Couldn't write the recovery copy ({{reason}}).").arg("reason", &e).en())?;
    crate::sys::rename_over(&tmp, &path).map_err(|e| crate::i18n::Msg::new("tools.drafts.couldntWrite", "Couldn't write the recovery copy ({{reason}}).").arg("reason", &e).en())
}

fn discard(dir: &Path, tool: &str, id: &str) {
    if let Some(path) = file(dir, tool, id) {
        let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
        let _ = std::fs::remove_file(path);
    }
}

fn forbidden() -> (StatusCode, Json<Value>) {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Whose {
    by: String,
}

async fn api_get(UrlPath(tool): UrlPath<String>, Query(q): Query<Whose>, h: HeaderMap) -> (StatusCode, Json<Value>) {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let v = tokio::task::spawn_blocking(move || read(&dir(), &tool, &q.by)).await.unwrap_or_else(|_| json!({"found": false}));
    (StatusCode::OK, Json(v))
}

async fn api_keep(UrlPath(tool): UrlPath<String>, h: HeaderMap, Json(body): Json<Value>) -> (StatusCode, Json<Value>) {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(move || write(&dir(), &tool, body["by"].as_str().unwrap_or(""), body["name"].as_str().unwrap_or(""), &body["data"])).await;
    match r {
        Ok(Ok(())) => (StatusCode::OK, Json(json!({"ok": true}))),
        Ok(Err(e)) => (StatusCode::OK, Json(json!({"error": e}))),
        Err(_) => (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("tools.drafts.couldntWrite", "Couldn't write the recovery copy ({{reason}}).").arg("reason", "internal error").en()}))),
    }
}

async fn api_discard(UrlPath(tool): UrlPath<String>, h: HeaderMap, Json(body): Json<Value>) -> (StatusCode, Json<Value>) {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    // (a request that names none forgets none: an unanswered copy isn't anyone's to throw away)
    if let Some(id) = body["id"].as_str().map(String::from) {
        let _ = tokio::task::spawn_blocking(move || discard(&dir(), &tool, &id)).await;
    }
    (StatusCode::OK, Json(json!({"ok": true})))
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/drafts/:tool", get(api_get).post(api_keep).layer(axum::extract::DefaultBodyLimit::max(MAX_BYTES)))
        .route("/api/tools/drafts/:tool/discard", post(api_discard))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ls-drafts-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn keeps_reads_and_discards() {
        let d = temp("keep");
        assert_eq!(read(&d, "studio", "")["found"], false);
        write(&d, "studio", "a1", "My mode", &json!({"graph": {"nodes": [1, 2]}})).unwrap();
        let v = read(&d, "studio", "b2");
        assert_eq!((&v["found"], &v["id"], &v["name"]), (&json!(true), &json!("a1"), &json!("My mode")));
        assert_eq!(v["data"]["graph"]["nodes"][1], 2);
        // the page's own copy isn't offered to it
        assert_eq!(read(&d, "studio", "a1")["found"], false);
        // written again: the newer one
        write(&d, "studio", "a1", "My mode", &json!({"graph": {"nodes": []}})).unwrap();
        assert_eq!(read(&d, "studio", "")["data"]["graph"]["nodes"], json!([]));
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1, "no half-written file left");
        discard(&d, "studio", "a1");
        assert_eq!(read(&d, "studio", "")["found"], false);
        // only the known tools and plain ids, never a path
        assert!(write(&d, "../x", "a1", "", &json!({})).is_err());
        assert!(write(&d, "studio", "../x", "", &json!({})).is_err());
        assert_eq!(read(&d, "../settings", "")["found"], false);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A copy nobody has answered stays, whatever else is edited, saved or thrown away.
    #[test]
    fn an_unanswered_copy_stays() {
        let d = temp("stay");
        // from before copies had ids
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("weapons.json"), r#"{"name":"old","time":5,"data":1}"#).unwrap();
        assert_eq!(read(&d, "weapons", "p1")["id"], "");
        write(&d, "weapons", "p1", "new", &json!(2)).unwrap();
        assert_eq!(read(&d, "weapons", "p1")["data"], 1, "new edits leave it alone");
        discard(&d, "weapons", "p1");
        assert_eq!(read(&d, "weapons", "p1")["data"], 1, "and so does saving them");
        // two left: each offered, the newer first
        write(&d, "weapons", "p2", "newer", &json!(3)).unwrap();
        assert_eq!(read(&d, "weapons", "p3")["data"], 3);
        discard(&d, "weapons", "p2");
        assert_eq!(read(&d, "weapons", "p3")["data"], 1);
        discard(&d, "weapons", "");
        assert_eq!(read(&d, "weapons", "p3")["found"], false);
        // (2.0: Skin Studio keeps one too)
        write(&d, "skins", "s1", "My AK", &json!({"weapon": "ak47"})).unwrap();
        assert_eq!(read(&d, "skins", "s2")["data"]["weapon"], "ak47");
        discard(&d, "skins", "s1");
        assert_eq!(read(&d, "skins", "s2")["found"], false);
        // (one tool's name starting another's)
        write(&d, "weapon-modes", "p1", "m", &json!(4)).unwrap();
        assert_eq!(read(&d, "weapons", "")["found"], false);
        let _ = std::fs::remove_dir_all(&d);
    }
}
