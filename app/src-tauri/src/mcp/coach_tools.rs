//! The coach for Play games for agents (playcoach.rs): the match reviews list, one review in full
//! (with the coach's answer to "why did we lose round N?"), and turning the coach on or off.
//! "Why do I keep losing on dust2?" works with these alone: coach_reviews, then coach_review.

use super::catalog::{ask, err, get, obj, post, Done, Kind, Spec};
use super::Ctx;
use serde_json::{json, Value};

fn review_id(a: &Value) -> Result<String, super::catalog::Fail> {
    let v = a.get("id").and_then(Value::as_str).unwrap_or("");
    if v.len() < 2 || v.len() > 24 || !v.starts_with('m') || !v[1..].bytes().all(|c| c.is_ascii_digit()) {
        return Err(err("id is a review's id from coach_reviews (m and digits)."));
    }
    Ok(v.to_string())
}

pub fn specs() -> Vec<Spec> {
    use Kind::*;
    vec![
        Spec { name: "coach_reviews", title: "Coach: match reviews", kind: Read, schema: || obj(json!({}), &[]),
            description: "Play > Match reviews: whether the coach is on (off by default; when on, each Classic Quick play game in the person's own game is recorded and reviewed after the map ends), the recordings kept and disk cap, whether a game is being recorded now, and every review (id, when, map, score [you, them], rounds, minutes, bots, the person's kills and deaths, whether Replay still has the recording, and the coach's first note)." },
        Spec { name: "coach_review", title: "Coach: one match review", kind: Read,
            schema: || obj(json!({
                "id": {"type": "string", "description": "The review's id (coach_reviews)"},
                "round": {"type": "integer", "minimum": 1, "description": "Also the coach's answer to why this round (1 = the first) was won or lost"},
            }), &["id"]),
            description: "One match review in full: the score, both sides' players (kills, deaths, headshots, damage, opening duels, clutches, multi-kills), the coach's notes (keep doing this / this cost you / try next time, with their rounds), the biggest swing rounds, tips for the person, and every round: who won and how it ended, your side, each death (seconds in, who killed whom with what, where, traded or not), trades, grenades thrown and HE damage per side, each side's average gear value, money and buy (full, save, force), the plans the bots picked, and why it went that way. Text keys (coach.*, why.*, swing.*, tip.*) come with their values." },
        Spec { name: "coach_set", title: "Coach: on or off", kind: Risky,
            schema: || obj(json!({
                "on": {"type": "boolean", "description": "Record and review the person's next Classic Quick play games"},
                "keep": {"type": "integer", "minimum": 1, "maximum": 100, "description": "Recordings kept for Replay (the newest; reviews stay without them)"},
                "cap_mb": {"type": "integer", "minimum": 50, "maximum": 5000, "description": "The most disk the recordings may use, in MB (the oldest go first)"},
            }), &[]),
            description: "Turns the coach for Play games on or off and sets how many recordings it keeps. It takes effect from the next game started from Play. Keeping fewer recordings or less disk than now deletes the older recordings past it (their reviews stay without Replay), so that asks the person first; on or off and raising them don't." },
    ]
}

pub async fn run(ctx: &Ctx, name: &str, a: &Value) -> Option<Done> {
    Some(match name {
        "coach_reviews" => get(ctx, "/api/coach").await,
        "coach_review" => async {
            let id = review_id(a)?;
            let mut v = get(ctx, &format!("/api/coach/reviews/{id}")).await?;
            if let Some(r) = a.get("round").and_then(Value::as_u64).filter(|r| *r >= 1) {
                v["why"] = get(ctx, &format!("/api/coach/reviews/{id}/why/{}", r - 1)).await?;
            }
            Ok(v)
        }
        .await,
        "coach_set" => async {
            let mut body = serde_json::Map::new();
            for k in ["on", "keep", "cap_mb"] {
                if let Some(v) = a.get(k).filter(|v| !v.is_null()) {
                    body.insert(k.into(), v.clone());
                }
            }
            if body.is_empty() {
                return Err(err("Say on, keep or cap_mb."));
            }
            // (R-038: keeping fewer deletes recordings, as app_call asks too)
            if crate::playcoach::lowers_kept(body.get("keep"), body.get("cap_mb")) {
                ask(ctx, format!("An AI agent wants to {}. Allow it?", crate::playcoach::lower_question(body.get("keep"), body.get("cap_mb")))).await?;
            }
            post(ctx, "/api/coach/settings", Value::Object(body)).await
        }
        .await,
        _ => return None,
    })
}
