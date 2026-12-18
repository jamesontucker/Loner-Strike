//! 2.0 editor extras for agents: Triangulate, background pictures behind the flat views, the
//! compiled map's portals (.prt), animated textures and the view settings, and .rmf/.jmf export,
//! through the routes the editor page uses (tools/editor/extras.rs, /cmd). Same rules as
//! editor_tools.rs: reading is free; edits to the open map need "Allow changes" and are one undo
//! step each; export only writes where the person picks in a save dialog.

use super::catalog::{err, get, limit, none, obj, pick, post, post_bytes, s, vec3, Done, Kind, Spec};
use super::Ctx;
use serde_json::{json, Value};

pub fn specs() -> Vec<Spec> {
    use Kind::*;
    vec![
        // ---- reading -----------------------------------------------------------------
        Spec { name: "editor_portals", title: "Editor: portals (.prt)", kind: Read,
            schema: || obj(json!({
                "near": vec3("Only portals whose middle is within radius of this point [x, y, z]"),
                "radius": {"type": "number", "description": "With near: how far (default 512 units)"},
                "limit": {"type": "integer", "minimum": 1, "maximum": 2000, "description": "Most portals listed with near (default 200)"}}), &[]),
            description: "The open map's portals from its last compile (or a .prt the person loaded for it; another map's are never shown): what VIS works from. Each portal joins two leaves (open spaces the compiler split the map into); many small portals in one place mean many leaves there, which makes VIS slow and views heavy (fix with func_detail on small detail, HINT brushes, or simpler shapes). Without near: loaded, file, from (compile or file), map (the map they came from), shown, leafs, count and the 20 biggest portals (at, area, leaves). With near: the portals round that point with their corners. Compile the map (compile_start) to get them." },
        Spec { name: "editor_animated", title: "Editor: animated textures", kind: Read, schema: none,
            description: "The animated textures the open map uses: each base name (a texture named +0name...+9name plays its frames at 10 per second in the game; +aname...+jname is the toggled set a func_button, func_door or func_wall shows once it's used), how many frames and toggled frames the map's WADs have (up to the first missing one, as the engine plays them), the frame names and how many faces show it; and whether the 3D view is playing them (animate) and showing the toggled set (toggled). editor_view changes those." },
        // ---- edits (one undo step each) ----------------------------------------------
        Spec { name: "editor_triangulate", title: "Editor: triangulate", kind: Change,
            schema: || obj(json!({"brushes": {"type": "array", "items": {"type": "integer"}, "description": "Brush ids: invalid solids (a Checks finding kind bad-brush that says Invalid solid) or brushes with broken planes"}}), &["brushes"]),
            description: "J.A.C.K.'s Triangulate: each brush (an invalid solid that vertex editing left with faces that aren't flat, or not convex; or a brush whose planes are broken round a closed shape) becomes valid convex brushes that fill exactly its shape, keeping its textures, entity and group (the biggest keeps its id; created lists the new ones). One undo step. Refused with why when a shape can't be split (faces crossing each other)." },
        Spec { name: "editor_background", title: "Editor: background picture", kind: Change,
            schema: || obj(json!({
                "view": {"type": "string", "enum": ["top", "front", "side"], "description": "Which flat view"},
                "action": {"type": "string", "enum": ["load", "set", "remove"], "description": "load: a new picture (data) behind the view; set: change its settings; remove: take it away"},
                "data": {"type": "string", "description": "load: the picture file, base64 (PNG, JPEG, BMP, TGA or WebP, at most 32 MB and 16384 pixels a side; kept at most 4096 pixels a side). A message to the app can carry about 1.4 MB of base64: send a bigger picture in pieces (part, more)"},
                "part": {"type": "integer", "minimum": 0, "description": "load in pieces: this piece's number, from 0 (each piece is a run of the file's base64 cut at a multiple of 4 characters, up to 1 000 000 characters)"},
                "more": {"type": "boolean", "description": "load in pieces: true when more pieces follow; the last piece leaves it out, and then the picture is loaded"},
                "name": {"type": "string", "description": "load: the picture's file name, for people"},
                "scale": {"type": "number", "minimum": 0.01, "maximum": 64, "description": "Map units per picture pixel (default 1)"},
                "offset": {"type": "array", "items": {"type": "number"}, "minItems": 2, "maxItems": 2, "description": "Where the picture's middle is, in the view's across and up coordinates (top: x y; front: x z; side: y z). A new picture starts at the middle of the map"},
                "opacity": {"type": "number", "minimum": 0, "maximum": 1, "description": "0 (not seen) to 1 (solid); a new picture starts at 0.5"},
                "visible": {"type": "boolean", "description": "set: show or hide it (it keeps its settings)"}}), &["view", "action"]),
            description: "J.A.C.K.'s background image: a picture drawn behind the map in a flat view (a floor plan or a screenshot to build over), saved with the project. Its settings are undoable (one step each; settings changes in a row on one view fold into one). editor_state shows them under editor.backgrounds." },
        Spec { name: "editor_view", title: "Editor: view settings", kind: Change,
            schema: || obj(json!({
                "animate": {"type": "boolean", "description": "Play animated textures (+0name...) in the 3D view, as the game does"},
                "toggled": {"type": "boolean", "description": "Show the toggled frames (+aname...): what a button or door shows once it's used"},
                "portals": {"type": "boolean", "description": "Draw the compiled map's portals (editor_portals) in the 3D and flat views"}}), &[]),
            description: "What the editor's views show (the person sees the change at once): texture animation, the toggled texture set, and the compile's portals. Nothing in the map changes, so there's nothing to undo; set it back the same way." },
        Spec { name: "editor_export", title: "Editor: export for Hammer or J.A.C.K.", kind: Change,
            schema: || obj(json!({"format": {"type": "string", "enum": ["rmf", "jmf"], "description": "rmf: Hammer 3.4/3.5 (also opens in J.A.C.K.); jmf: J.A.C.K."}}), &["format"]),
            description: "Exports the open map for Hammer (.rmf) or J.A.C.K. (.jmf): brushes with their texture alignment (invalid solids as they are), entities, groups and visgroups (Hammer keeps one visgroup per thing). The person picks where in a save dialog. notes says what didn't fit (Hammer's 254-character values, text the code page can't hold). For the compilers use editor_export_map (.map)." },
    ]
}

/// U-003: an agent's picture in pieces (a message to the app carries about 2 MB): the pieces so
/// far for one view and name; another picture, or 10 minutes, starts over.
struct Pieces {
    view: String,
    name: String,
    next: u64,
    bytes: Vec<u8>,
    at: std::time::Instant,
}

static PIECES: std::sync::Mutex<Option<Pieces>> = std::sync::Mutex::new(None);

/// One piece of a picture (`part`, `more`): Some(the whole file) when it's complete (a picture
/// in one piece is complete at once), None while more pieces are to come.
fn pieces(a: &Value, piece: Vec<u8>) -> Result<Option<Vec<u8>>, super::catalog::Fail> {
    use crate::editor::doc::MAX_PICTURE_FILE;
    let part = a.get("part").and_then(Value::as_u64);
    let more = a.get("more").and_then(Value::as_bool).unwrap_or(false);
    let mut g = PIECES.lock().unwrap_or_else(|e| e.into_inner());
    if part.is_none() && !more {
        *g = None;
        return Ok(Some(piece));
    }
    let (view, name) = (s(a, "view").unwrap_or("").to_string(), s(a, "name").unwrap_or("").to_string());
    let part = part.unwrap_or(0);
    let mut p = match g.take() {
        _ if part == 0 => Pieces { view, name, next: 0, bytes: Vec::new(), at: std::time::Instant::now() },
        Some(p) if p.view == view && p.name == name && p.next == part && p.at.elapsed() < std::time::Duration::from_secs(600) => p,
        _ => return Err(err(format!("Piece {part} doesn't follow the pieces sent (or they were sent over 10 minutes ago): start again with part 0."))),
    };
    if p.bytes.len() + piece.len() > MAX_PICTURE_FILE {
        return Err(err("That picture is too big (over 32 MB)."));
    }
    p.bytes.extend_from_slice(&piece);
    p.next += 1;
    p.at = std::time::Instant::now();
    if more {
        *g = Some(p);
        return Ok(None);
    }
    Ok(Some(p.bytes))
}

pub async fn run(ctx: &Ctx, name: &str, a: &Value) -> Option<Done> {
    Some(match name {
        "editor_portals" => async {
            match a.get("near") {
                None => get(ctx, "/api/tools/editor/portals?summary=1").await,
                Some(_) => {
                    let p = super::catalog::vec3_arg(a, "near")?;
                    let at: Vec<f64> = p.as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
                    let r = a.get("radius").and_then(Value::as_f64).filter(|r| r.is_finite() && *r > 0.0).unwrap_or(512.0);
                    let n = limit(a, 200, 2000);
                    let mut v = get(ctx, "/api/tools/editor/portals").await?;
                    let all = v.get_mut("portals").map(Value::take).unwrap_or(Value::Null);
                    let near: Vec<Value> = all
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|q| {
                            let c: Vec<f64> = q.as_array()?.iter().filter_map(Value::as_f64).collect();
                            let k = c.len() / 3;
                            if k == 0 || at.len() != 3 {
                                return None;
                            }
                            let m: Vec<f64> = (0..3).map(|i| (0..k).map(|j| c[j * 3 + i]).sum::<f64>() / k as f64).collect();
                            let d = ((m[0] - at[0]).powi(2) + (m[1] - at[1]).powi(2) + (m[2] - at[2]).powi(2)).sqrt();
                            (d <= r).then(|| json!({"at": m.iter().map(|x| x.round()).collect::<Vec<_>>(), "corners": c.chunks(3).map(|p| p.to_vec()).collect::<Vec<_>>()}))
                        })
                        .collect();
                    v["near"] = json!({"count": near.len(), "portals": near.into_iter().take(n).collect::<Vec<_>>()});
                    Ok(v)
                }
            }
        }
        .await,
        "editor_animated" => get(ctx, "/api/tools/editor/animated").await,
        "editor_triangulate" => post(ctx, "/api/tools/editor/cmd", json!({"op": "triangulate", "brushes": a.get("brushes").cloned().unwrap_or(json!([]))})).await,
        "editor_background" => async {
            if s(a, "action") != Some("load") {
                return post(ctx, "/api/tools/editor/background", serde_json::Value::Object(pick(a, &["view", "action", "scale", "offset", "opacity", "visible"]))).await;
            }
            // U-003: the picture goes to the app as the file itself (the page's way), so any
            // picture up to the app's 32 MB cap gets there
            use crate::editor::doc::MAX_PICTURE_FILE;
            use base64::Engine;
            let Some(data) = s(a, "data") else { return Err(err("load needs the picture as data (base64).")) };
            if data.len() > MAX_PICTURE_FILE / 3 * 4 + 16 {
                return Err(err("That picture is too big (over 32 MB)."));
            }
            let piece = base64::engine::general_purpose::STANDARD.decode(data.trim()).map_err(|_| err("data isn't base64 (the picture file, base64; a piece cut at a multiple of 4 characters)."))?;
            let Some(bytes) = pieces(a, piece)? else {
                let got = PIECES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map_or(0, |p| p.bytes.len());
                return Ok(json!({"received": got, "more": true, "next": "Send the next piece the same way (part one higher); the last one without more."}));
            };
            let enc = super::debug::enc;
            let mut path = format!("/api/tools/editor/background-upload?view={}", enc(s(a, "view").unwrap_or("")));
            if let Some(n) = s(a, "name") {
                path.push_str(&format!("&name={}", enc(n)));
            }
            for k in ["scale", "opacity"] {
                if let Some(x) = a.get(k).and_then(Value::as_f64) {
                    path.push_str(&format!("&{k}={x}"));
                }
            }
            if let Some(o) = a.get("offset").and_then(Value::as_array) {
                match (o.first().and_then(Value::as_f64), o.get(1).and_then(Value::as_f64), o.len()) {
                    (Some(x), Some(y), 2) => path.push_str(&format!("&x={x}&y={y}")),
                    _ => return Err(err("offset is [across, up], two numbers.")),
                }
            }
            post_bytes(ctx, &path, bytes).await
        }
        .await,
        "editor_view" => post(ctx, "/api/tools/editor/view", serde_json::Value::Object(pick(a, &["animate", "toggled", "portals"]))).await,
        "editor_export" => async {
            match s(a, "format") {
                Some(f @ ("rmf" | "jmf")) => post(ctx, "/api/tools/editor/export-other", json!({"format": f})).await,
                _ => Err(err("format is rmf (Hammer) or jmf (J.A.C.K.).")),
            }
        }
        .await,
        _ => return None,
    })
}
