//! What the Tactics page draws besides the plans themselves (tactics.rs).
//!
//! GET /api/tools/tactics/<map>/marks   `{marks: [{kind, lo, hi, label}]}`: the map's bomb sites,
//!                                      spawns and zones (overview.rs), for the templates
//! GET /api/tools/tactics/<map>/results `{results: [{side, plan, runs, won}]}`: how its plans did, from
//!                                      the logs of the game and the servers on this computer

use super::health::plans;
use super::{blocking, find_map, json_answer, locate};
use crate::goldsrc::{bsp::Bsp, entities};
use crate::server::Shared;
use axum::extract::{Path, State};
use axum::response::Response;
use axum::routing::get;
use axum::Router;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

async fn api_marks(State(st): State<Shared>, Path(name): Path<String>) -> Response {
    let r = match find_map(&st, &name) {
        Err(f) => Err(f),
        Ok((game, name)) => {
            blocking(move || {
                let m = locate(&game, &name)?;
                let bsp = Bsp::open(&m.bsp, false)?;
                Ok(json!({"marks": super::overview::find_marks(&bsp, &entities::parse(&bsp.entities))}))
            })
            .await
        }
    };
    json_answer(r)
}

/// The newest logs in a folder, and the most read of each.
const LOGS: usize = 40;
const LOG_BYTES: u64 = 2 << 20;

fn newest_logs(dir: &std::path::Path) -> Vec<PathBuf> {
    let mut l: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("log")))
        .filter_map(|p| Some((p.metadata().ok()?.modified().ok()?, p)))
        .collect();
    l.sort_by(|a, b| b.0.cmp(&a.0));
    l.into_iter().take(LOGS).map(|x| x.1).collect()
}

/// Rounds each plan of a map was played, and won, by a log's lines: (side, plan) -> (runs, won).
fn count(text: &str, map: &str, known: &[(String, String)], into: &mut BTreeMap<(&'static str, String), (u32, u32)>) {
    for r in plans::lines(text, "LS_PLANROUND", true).filter(|r| r.map.eq_ignore_ascii_case(map)) {
        for (side, s) in [("t", &r.t), ("ct", &r.ct)] {
            // (only plans the map has, by its file's names)
            if let Some(name) = s.as_ref().and_then(|s| plans::name_of(known, side, &s.plan)) {
                let n = into.entry((side, name.to_string())).or_default();
                n.0 += 1;
                n.1 += u32::from(r.winner == side);
            }
        }
    }
}

fn results(game: &crate::game::Game, map: &str) -> Value {
    let servers = crate::servers::load().into_iter().filter(|e| e.remote.is_none()).map(|e| e.dir.join(&e.game));
    let mut dirs: Vec<PathBuf> = std::iter::once(game.dir.clone()).chain(servers).map(|d| d.join("logs")).collect();
    dirs.sort();
    dirs.dedup();
    let text = std::fs::read(super::tactics::read_path(game, map)).unwrap_or_default();
    let known = plans::known(&super::tactics::format::parse(&String::from_utf8_lossy(&text)).map(|x| x.0).unwrap_or_default());
    let mut all = BTreeMap::new();
    for f in dirs.iter().flat_map(|d| newest_logs(d)) {
        count(&super::health::tail(&f, LOG_BYTES), map, &known, &mut all);
    }
    json!({"results": all.into_iter().map(|((side, plan), (runs, won))| json!({"side": side, "plan": plan, "runs": runs, "won": won})).collect::<Vec<_>>()})
}

async fn api_results(State(st): State<Shared>, Path(name): Path<String>) -> Response {
    let r = match find_map(&st, &name) {
        Err(f) => Err(f),
        Ok((game, name)) => blocking(move || Ok(results(&game, &name))).await,
    };
    json_answer(r)
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/tools/tactics/:name/marks", get(api_marks)).route("/api/tools/tactics/:name/results", get(api_results))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plans_record_is_counted() {
        let mut all = BTreeMap::new();
        let log = "L 12/07/2026 - 10:00:01: LS_PLANROUND {\"round\":1,\"map\":\"de_x\",\"winner\":\"t\",\"t\":{\"plan\":\"Split\"},\"ct\":null}\nL 12/07/2026 - 10:00:02: LS_PLANROUND {\"round\":2,\"map\":\"de_x\",\"winner\":\"ct\",\"t\":{\"plan\":\"Split\"},\"ct\":{\"plan\":\"Stack\"}}\nL 12/07/2026 - 10:00:03: LS_PLANROUND {\"round\":3,\"map\":\"de_y\",\"winner\":\"t\",\"t\":{\"plan\":\"Split\"},\"ct\":null}\nL 12/07/2026 - 10:00:04: LS_PLANSIM {\"round\":4,\"map\":\"de_x\",\"winner\":\"t\",\"t\":{\"plan\":\"Split\"},\"ct\":null}\nL 12/07/2026 - 10:00:05: \"Bob<1><><CT>\" say \"LS_PLANROUND {\"round\":5,\"map\":\"de_x\",\"winner\":\"t\",\"t\":{\"plan\":\"Split\"},\"ct\":null}\nL 12/07/2026 - 10:00:06: LS_PLANROUND {\"round\":6,\"map\":\"de_x\",\"winner\":\"t\",\"t\":{\"plan\":\"Not ours\"},\"ct\":null}\n";
        let known = [("t".to_string(), "Split".to_string()), ("ct".to_string(), "Stack".to_string())];
        count(log, "de_x", &known, &mut all);
        assert_eq!(all.into_iter().collect::<Vec<_>>(), [(("ct", "Stack".to_string()), (1, 1)), (("t", "Split".to_string()), (2, 1))]);
    }
}
