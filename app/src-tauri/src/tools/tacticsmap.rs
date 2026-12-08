//! What the Tactics page draws besides the plans themselves (tactics.rs).
//!
//! GET /api/tools/tactics/<map>/marks   `{marks: [{kind, lo, hi, label}]}`: the map's bomb sites,
//!                                      spawns and zones (overview.rs), for the templates

use super::{blocking, find_map, json_answer, locate};
use crate::goldsrc::{bsp::Bsp, entities};
use crate::server::Shared;
use axum::extract::{Path, State};
use axum::response::Response;
use axum::routing::get;
use axum::Router;
use serde_json::json;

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

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/tools/tactics/:name/marks", get(api_marks))
}
