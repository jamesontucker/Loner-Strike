//! 1.2: unsaved work in Game Mode Studio, Plugin Studio and Creature Studio, kept every few
//! seconds while it's unsaved, so a crash or a power cut doesn't lose it (the Map editor has
//! its own autosave, editor.rs). One draft per tool, in the app's folder (drafts/<tool>.json):
//! `{name, time, data}`, `data` being whatever the tool keeps (its page reads it back).
//!
//! GET /api/tools/drafts/<tool>           {found, name, time, data}
//! POST /api/tools/drafts/<tool>          {name, data}: keeps it
//! POST /api/tools/drafts/<tool>/discard  forgets it (saved, or the person said no)

use crate::server::Shared;
use axum::extract::Path as UrlPath;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The tools that keep drafts ("waves": Creature Studio's Waves part; "-modes": Weapon and Class Studio's Modes parts).
const TOOLS: [&str; 8] = ["studio", "plugins", "creatures", "waves", "weapons", "weapon-modes", "classes", "class-modes"];
/// A Game Mode Studio graph at the node cap is a few MB; plugins are text.
const MAX_BYTES: usize = 24 << 20;

/// One write at a time (two quick ones mustn't interleave).
static WRITING: Mutex<()> = Mutex::new(());

fn dir() -> PathBuf {
    crate::sys::app_dir().join("drafts")
}

fn file(dir: &Path, tool: &str) -> Option<PathBuf> {
    TOOLS.contains(&tool).then(|| dir.join(format!("{tool}.json")))
}

fn read(dir: &Path, tool: &str) -> Value {
    let Some(path) = file(dir, tool) else { return json!({"found": false}) };
    let Some(v) = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return json!({"found": false}) };
    json!({"found": true, "name": v["name"], "time": v["time"], "data": v["data"]})
}

fn write(dir: &Path, tool: &str, name: &str, data: &Value) -> Result<(), String> {
    let Some(path) = file(dir, tool) else { return Err(crate::i18n::Msg::new("tools.drafts.unknownTool", "That tool doesn't keep drafts.").en()) };
    let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    std::fs::create_dir_all(dir).map_err(|e| crate::i18n::Msg::new("tools.drafts.couldntMakeFolder", "Couldn't make the folder for recovery copies ({{reason}}).").arg("reason", &e).en())?;
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let name: String = name.chars().take(80).collect();
    let text = json!({"name": name, "time": time, "data": data}).to_string();
    let tmp = dir.join(format!("{tool}.json.ls-tmp"));
    std::fs::write(&tmp, text).map_err(|e| crate::i18n::Msg::new("tools.drafts.couldntWrite", "Couldn't write the recovery copy ({{reason}}).").arg("reason", &e).en())?;
    crate::sys::rename_over(&tmp, &path).map_err(|e| crate::i18n::Msg::new("tools.drafts.couldntWrite", "Couldn't write the recovery copy ({{reason}}).").arg("reason", &e).en())
}

fn discard(dir: &Path, tool: &str) {
    if let Some(path) = file(dir, tool) {
        let _ = std::fs::remove_file(path);
    }
}

fn forbidden() -> (StatusCode, Json<Value>) {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

async fn api_get(UrlPath(tool): UrlPath<String>, h: HeaderMap) -> (StatusCode, Json<Value>) {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let v = tokio::task::spawn_blocking(move || read(&dir(), &tool)).await.unwrap_or_else(|_| json!({"found": false}));
    (StatusCode::OK, Json(v))
}

async fn api_keep(UrlPath(tool): UrlPath<String>, h: HeaderMap, Json(body): Json<Value>) -> (StatusCode, Json<Value>) {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(move || write(&dir(), &tool, body["name"].as_str().unwrap_or(""), &body["data"])).await;
    match r {
        Ok(Ok(())) => (StatusCode::OK, Json(json!({"ok": true}))),
        Ok(Err(e)) => (StatusCode::OK, Json(json!({"error": e}))),
        Err(_) => (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("tools.drafts.couldntWrite", "Couldn't write the recovery copy ({{reason}}).").arg("reason", "internal error").en()}))),
    }
}

async fn api_discard(UrlPath(tool): UrlPath<String>, h: HeaderMap) -> (StatusCode, Json<Value>) {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let _ = tokio::task::spawn_blocking(move || discard(&dir(), &tool)).await;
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

    #[test]
    fn keeps_reads_and_discards() {
        let d = std::env::temp_dir().join(format!("ls-drafts-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(read(&d, "studio")["found"], false);
        write(&d, "studio", "My mode", &json!({"graph": {"nodes": [1, 2]}})).unwrap();
        let v = read(&d, "studio");
        assert_eq!(v["found"], true);
        assert_eq!(v["name"], "My mode");
        assert_eq!(v["data"]["graph"]["nodes"][1], 2);
        // written again: the newer one
        write(&d, "studio", "My mode", &json!({"graph": {"nodes": []}})).unwrap();
        assert_eq!(read(&d, "studio")["data"]["graph"]["nodes"], json!([]));
        assert!(!d.join("studio.json.ls-tmp").exists());
        discard(&d, "studio");
        assert_eq!(read(&d, "studio")["found"], false);
        // only the known tools, never a path
        assert!(write(&d, "../x", "", &json!({})).is_err());
        assert_eq!(read(&d, "../settings")["found"], false);
        let _ = std::fs::remove_dir_all(&d);
    }
}
