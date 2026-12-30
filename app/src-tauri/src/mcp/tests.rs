use super::*;
use axum::body::Body;
use axum::extract::Path;
use axum::http::Request;
use tower::ServiceExt;

const HOST: &str = "127.0.0.1:8027";

/// What the stand-in app was asked: "METHOD path body".
type Calls = Arc<Mutex<Vec<String>>>;

/// A stand-in for the app's routes: answers like them and notes every request (and refuses
/// any that didn't come the way the app window's do).
fn fake_app(calls: Calls, dirty: bool, people: usize) -> Router {
    use axum::middleware::{self, Next};
    let c = calls.clone();
    let note = move |req: axum::extract::Request, next: Next| {
        let c = c.clone();
        async move {
            if req.headers().get(header::HOST).and_then(|h| h.to_str().ok()) != Some(HOST) {
                return (StatusCode::FORBIDDEN, "forbidden").into_response();
            }
            if req.headers().get("x-panel").is_none() {
                return (StatusCode::FORBIDDEN, "no x-panel").into_response();
            }
            let (parts, body) = req.into_parts();
            let bytes = axum::body::to_bytes(body, 1 << 20).await.unwrap();
            let target = parts.headers.get("x-target").and_then(|t| t.to_str().ok()).map(|t| format!(" @{t}")).unwrap_or_default();
            c.lock().unwrap().push(format!("{} {}{} {}", parts.method, parts.uri, target, String::from_utf8_lossy(&bytes)));
            next.run(axum::extract::Request::from_parts(parts, Body::from(bytes))).await
        }
    };
    let players: Vec<Value> = (0..people).map(|i| json!({"name": format!("Player{i}"), "bot": 0})).chain([json!({"name": "Bot", "bot": 1})]).collect();
    Router::new()
        .route("/api/tools/maps", get(|| async { Json(json!({"maps": [{"name": "de_box"}]})) }))
        .route("/api/tools/map/:name/info", get(|Path(n): Path<String>| async move { Json(json!({"name": n, "spawns": 4})) }))
        .route("/api/tools/map/:name/nav", get(|| async {
            Json(json!({"version": 5, "matchesMap": true, "places": ["Mid", "Long"],
                "areas": [{"id": 1, "attr": 1, "nw": [0, 0, 0], "se": [100, 100, 0], "conns": [[2], [], [], []], "place": 1, "hiding": []},
                          {"id": 2, "attr": 0, "nw": [100, 0, 0], "se": [200, 100, 0], "conns": [[], [], [1], []], "place": 0, "hiding": [{"id": 1}]}],
                "ladders": [], "oneWay": 0, "danglingLinks": 0}))
        }))
        .route("/api/tools/map/:name/jumps", get(|| async {
            Json(json!({"found": true, "file": "de_box.jmp", "folder": "cstrike", "source": "pack", "badLines": 0, "extra": 0, "noArea": 0, "offArea": 1, "walkable": 0,
                "hasNav": true, "navMatches": true, "checked": null, "deadlyDrop": 400,
                "links": [{"from": 1, "to": 2, "kind": 1, "risky": false, "wins": 10, "miss": 20},
                          {"from": 2, "to": 1, "kind": 3, "risky": true, "wins": 9, "miss": 650, "fits": "offArea"}]}))
        }))
        .route("/api/tools/editor/doc", get(move || async move { Json(json!({"state": {"name": "arena", "dirty": dirty, "saved": true}, "brushes": [], "entities": [{"id": 1, "classname": "info_player_start"}, {"id": 2, "classname": "light"}]})) }))
        .route("/api/tools/editor/cmd", post(|Json(b): Json<Value>| async move { Json(json!({"created": {"brushes": [7]}, "got": b})) }))
        .route("/api/tools/editor/new", post(|| async { Json(json!({"state": {"name": "Untitled"}})) }))
        .route("/api/tools/editor/save", post(|| async { Json(json!({"saved": true})) }))
        .route("/api/tools/navfix/:name/save", post(|| async { Json(json!({"nav": {"areas": [1, 2, 3]}, "reach": [0, 1, 0], "dirty": false, "problems": []})) }))
        .route("/api/servers", get(|| async {
            Json(json!({"servers": [
                {"id": "mine", "name": "Mine", "state": "running", "host": null, "password": "secret", "dir": "/x"},
                {"id": "far", "name": "Far", "state": "running", "host": "203.0.113.5"},
                {"id": "lent", "name": "Lent", "state": "running", "host": null, "shared": true},
            ]}))
        }))
        .route("/api/servers/:id/:action", post(|| async { Json(json!({"ok": true})) }))
        .route("/api/state", get(move || {
            let players = players.clone();
            async move { Json(json!({"online": true, "map": "de_box", "players": players})) }
        }))
        .route("/api/cmd", post(|| async { Json(json!({"ok": true, "output": []})) }))
        .layer(middleware::from_fn(note))
}

struct T {
    ctx: Ctx,
    calls: Calls,
    asked: Arc<Mutex<Vec<String>>>,
    sessions: rpc::Sessions,
}

fn t(changes: bool, allow: bool, dirty: bool, people: usize) -> T {
    let calls: Calls = Arc::default();
    let asked: Arc<Mutex<Vec<String>>> = Arc::default();
    let a = asked.clone();
    T {
        ctx: Ctx {
            app: fake_app(calls.clone(), dirty, people),
            host: HOST.into(),
            changes,
            confirm: Arc::new(move |text| {
                a.lock().unwrap().push(text);
                allow
            }),
            log: Arc::new(Log::default()), st: None,
        },
        calls,
        asked,
        sessions: rpc::Sessions::default(),
    }
}

fn headers(pairs: &[(&str, &str)]) -> HeaderMap {
    let mut h = HeaderMap::new();
    for (k, v) in pairs {
        h.insert(axum::http::HeaderName::from_bytes(k.as_bytes()).unwrap(), v.parse().unwrap());
    }
    h
}

fn meta() -> Value {
    json!({"io.modelcontextprotocol/protocolVersion": rpc::MODERN, "io.modelcontextprotocol/clientInfo": {"name": "test", "version": "1"}, "io.modelcontextprotocol/clientCapabilities": {}})
}

/// A modern request with its headers mirrored.
async fn modern(t: &T, method: &str, mut params: Value) -> rpc::Reply {
    params["_meta"] = meta();
    let name = params.get("name").or(params.get("uri")).and_then(Value::as_str).map(String::from);
    let mut h = vec![("mcp-protocol-version", rpc::MODERN), ("mcp-method", method)];
    if let Some(n) = &name {
        h.push(("mcp-name", n.as_str()));
    }
    let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
    rpc::handle(&t.ctx, &t.sessions, &headers(&h), body.to_string().as_bytes()).await
}

async fn call_tool(t: &T, name: &str, args: Value) -> Value {
    let r = modern(t, "tools/call", json!({"name": name, "arguments": args})).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    r.body.unwrap()["result"].clone()
}

fn text(result: &Value) -> String {
    result["content"][0]["text"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn legacy_clients_initialize_and_get_a_session() {
    let t = t(false, false, false, 0);
    let init = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "c", "version": "1"}}});
    let r = rpc::handle(&t.ctx, &t.sessions, &HeaderMap::new(), init.to_string().as_bytes()).await;
    assert_eq!(r.status, StatusCode::OK);
    let b = r.body.unwrap();
    assert_eq!(b["result"]["protocolVersion"], "2025-06-18", "the client's version when we speak it");
    assert_eq!(b["result"]["serverInfo"]["name"], "loner-strike");
    assert!(b["result"]["capabilities"]["tools"].is_object());
    assert!(b["result"].get("resultType").is_none(), "no modern-only fields for a legacy client");
    let sid = r.session.expect("a session id");

    // a version we don't know: our newest legacy one
    let init2 = json!({"jsonrpc": "2.0", "id": 2, "method": "initialize", "params": {"protocolVersion": "2024-01-01"}});
    let r2 = rpc::handle(&t.ctx, &t.sessions, &HeaderMap::new(), init2.to_string().as_bytes()).await;
    assert_eq!(r2.body.unwrap()["result"]["protocolVersion"], rpc::LEGACY[0]);

    // initialized: a notification, 202 and nothing else
    let n = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
    let r = rpc::handle(&t.ctx, &t.sessions, &headers(&[("mcp-session-id", &sid)]), n.to_string().as_bytes()).await;
    assert_eq!((r.status, r.body.is_none()), (StatusCode::ACCEPTED, true));

    let list = json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"});
    let r = rpc::handle(&t.ctx, &t.sessions, &headers(&[("mcp-session-id", &sid)]), list.to_string().as_bytes()).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.unwrap()["result"]["tools"].as_array().unwrap().len() > 30);

    // an old session (the app restarted): 404, so the client initializes again
    let r = rpc::handle(&t.ctx, &t.sessions, &headers(&[("mcp-session-id", "nope")]), list.to_string().as_bytes()).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    // neither a session nor a version: a plain 400 a dual-era client falls back on
    let r = rpc::handle(&t.ctx, &t.sessions, &HeaderMap::new(), list.to_string().as_bytes()).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(r.body.unwrap()["error"]["code"], rpc::INVALID_REQUEST);
}

#[tokio::test]
async fn modern_requests_carry_their_version_and_headers() {
    let t = t(false, false, false, 0);
    let r = modern(&t, "server/discover", json!({})).await;
    let b = r.body.unwrap();
    assert_eq!(b["result"]["supportedVersions"], json!([rpc::MODERN]));
    assert_eq!(b["result"]["resultType"], "complete");
    assert_eq!(b["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["name"], "loner-strike");

    let r = modern(&t, "tools/list", json!({})).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.session.is_none(), "no sessions in the modern revision");

    let body = |method: &str, params: Value| json!({"jsonrpc": "2.0", "id": 9, "method": method, "params": params}).to_string();
    let mut p = json!({"name": "maps_list", "arguments": {}});
    p["_meta"] = meta();
    // missing, mismatched and badly encoded headers: 400 HeaderMismatch
    for h in [
        headers(&[("mcp-method", "tools/call"), ("mcp-name", "maps_list")]),
        headers(&[("mcp-protocol-version", rpc::MODERN), ("mcp-name", "maps_list")]),
        headers(&[("mcp-protocol-version", rpc::MODERN), ("mcp-method", "tools/call")]),
        headers(&[("mcp-protocol-version", "2025-11-25"), ("mcp-method", "tools/call"), ("mcp-name", "maps_list")]),
        headers(&[("mcp-protocol-version", rpc::MODERN), ("mcp-method", "tools/list"), ("mcp-name", "maps_list")]),
        headers(&[("mcp-protocol-version", rpc::MODERN), ("mcp-method", "tools/call"), ("mcp-name", "map_info")]),
        headers(&[("mcp-protocol-version", rpc::MODERN), ("mcp-method", "tools/call"), ("mcp-name", "=?base64?!!?=")]),
    ] {
        let r = rpc::handle(&t.ctx, &t.sessions, &h, body("tools/call", p.clone()).as_bytes()).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{h:?}");
        assert_eq!(r.body.unwrap()["error"]["code"], rpc::HEADER_MISMATCH, "{h:?}");
    }
    // the name base64-encoded is the same name
    let h = headers(&[("mcp-protocol-version", rpc::MODERN), ("mcp-method", "tools/call"), ("mcp-name", "=?base64?bWFwc19saXN0?=")]);
    let r = rpc::handle(&t.ctx, &t.sessions, &h, body("tools/call", p.clone()).as_bytes()).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    // a version we don't speak: -32022 with the ones we do
    let mut old = json!({});
    old["_meta"] = json!({"io.modelcontextprotocol/protocolVersion": "1900-01-01"});
    let r = rpc::handle(&t.ctx, &t.sessions, &headers(&[("mcp-protocol-version", "1900-01-01"), ("mcp-method", "tools/list")]), body("tools/list", old).as_bytes()).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    let b = r.body.unwrap();
    assert_eq!(b["error"]["code"], rpc::UNSUPPORTED_VERSION);
    assert!(b["error"]["data"]["supported"].as_array().unwrap().contains(&json!(rpc::MODERN)));

    // an unknown method: 404 + -32601 (so it isn't taken for a legacy server)
    let r = modern(&t, "nope/nothing", json!({})).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(r.body.unwrap()["error"]["code"], rpc::METHOD_NOT_FOUND);
    // an unknown tool: invalid params
    let r = modern(&t, "tools/call", json!({"name": "rm_rf", "arguments": {}})).await;
    assert_eq!(r.body.unwrap()["error"]["code"], rpc::INVALID_PARAMS);
}

#[tokio::test]
async fn bad_messages_get_jsonrpc_errors() {
    let t = t(false, false, false, 0);
    let h = HeaderMap::new();
    let r = rpc::handle(&t.ctx, &t.sessions, &h, b"{nope").await;
    assert_eq!((r.status, r.body.unwrap()["error"]["code"].clone()), (StatusCode::BAD_REQUEST, json!(rpc::PARSE_ERROR)));
    let r = rpc::handle(&t.ctx, &t.sessions, &h, br#"[{"jsonrpc":"2.0","id":1,"method":"ping"}]"#).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    let r = rpc::handle(&t.ctx, &t.sessions, &h, br#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#).await;
    assert_eq!(r.body.unwrap()["error"]["code"], rpc::INVALID_REQUEST);
    let r = rpc::handle(&t.ctx, &t.sessions, &h, br#"{"jsonrpc":"2.0","id":{"x":1},"method":"ping"}"#).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    let r = rpc::handle(&t.ctx, &t.sessions, &h, br#"{"jsonrpc":"2.0","id":1,"method":"ping","params":[1]}"#).await;
    assert_eq!(r.body.unwrap()["error"]["code"], rpc::INVALID_PARAMS);
}

#[test]
fn only_this_computer_with_the_token_gets_in() {
    let tok = "abcdefghijkmnpqrstuvwxyz23456789";
    let bearer = format!("Bearer {tok}");
    let ok = headers(&[("host", "127.0.0.1:8029"), ("authorization", &bearer)]);
    assert!(check_access(&ok, 8029, tok).is_ok());
    assert!(check_access(&headers(&[("host", "localhost:8029"), ("authorization", &bearer), ("origin", "http://localhost:8029")]), 8029, tok).is_ok());
    // no token, a wrong one, a near miss, another scheme
    for auth in ["", "Bearer ", "Bearer abcdefghijkmnpqrstuvwxyz2345678", "Bearer abcdefghijkmnpqrstuvwxyz23456780", &format!("Basic {tok}")] {
        let h = headers(&[("host", "127.0.0.1:8029"), ("authorization", auth)]);
        assert_eq!(check_access(&h, 8029, tok).unwrap_err().0, StatusCode::UNAUTHORIZED, "{auth}");
    }
    // a web page (DNS rebinding, or another site's script)
    for (host, origin) in [("evil.example:8029", None), ("127.0.0.1:8027", None), ("127.0.0.1:8029", Some("https://evil.example")), ("127.0.0.1:8029", Some("null")), ("127.0.0.1:8029", Some("http://127.0.0.1:8027"))] {
        let mut h = headers(&[("host", host), ("authorization", &bearer)]);
        if let Some(o) = origin {
            h.insert(header::ORIGIN, o.parse().unwrap());
        }
        assert_eq!(check_access(&h, 8029, tok).unwrap_err().0, StatusCode::FORBIDDEN, "{host} {origin:?}");
    }
    // never open with a short (or empty) token
    assert!(check_access(&headers(&[("host", "127.0.0.1:8029"), ("authorization", "Bearer ")]), 8029, "").is_err());
}

#[test]
fn every_tool_is_listed_properly() {
    let tools = catalog::tool_list();
    let mut names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    for t in &tools {
        let n = t["name"].as_str().unwrap();
        assert!(n.chars().all(|c| c.is_ascii_lowercase() || c == '_') && n.len() <= 64, "{n}");
        assert_eq!(t["inputSchema"]["type"], "object", "{n}");
        assert!(t["inputSchema"]["properties"].is_object(), "{n}");
        assert!(!t["description"].as_str().unwrap().is_empty(), "{n}");
        for r in t["inputSchema"]["required"].as_array().unwrap() {
            assert!(t["inputSchema"]["properties"].get(r.as_str().unwrap()).is_some(), "{n} requires {r}");
        }
    }
    let read: Vec<&str> = tools.iter().filter(|t| t["annotations"]["readOnlyHint"] == true).map(|t| t["name"].as_str().unwrap()).collect();
    for n in ["maps_list", "map_info", "map_doctor", "nav_problems", "replay_summary", "servers_list", "editor_checks"] {
        assert!(read.contains(&n), "{n} is read-only");
    }
    for n in ["editor_add_box", "nav_save", "server_stop", "editor_new", "health_start"] {
        assert!(!read.contains(&n), "{n} changes things");
    }
    for n in ["nav_save", "server_stop", "editor_save", "map_doctor_write_res"] {
        assert!(tools.iter().any(|t| t["name"] == n && t["annotations"]["destructiveHint"] == true), "{n}");
    }
    let count = names.len();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), count, "names are unique");
}

#[tokio::test]
async fn read_only_until_changes_are_allowed() {
    let off = t(false, true, false, 0);
    // reading works
    let r = call_tool(&off, "maps_list", json!({})).await;
    assert_eq!(r["isError"], false);
    assert!(text(&r).contains("de_box"));
    // changing doesn't, and never reaches the app
    for (tool, args) in [
        ("editor_add_box", json!({"min": [0, 0, 0], "max": [64, 64, 64]})),
        ("nav_save", json!({"map": "de_box"})),
        ("server_stop", json!({"server": "mine"})),
        ("editor_command", json!({"op": "delete", "args": {"brushes": [1]}})),
    ] {
        let r = call_tool(&off, tool, args).await;
        assert_eq!(r["isError"], true, "{tool}");
        assert!(text(&r).contains("Allow changes"), "{tool}: {}", text(&r));
    }
    assert!(off.calls.lock().unwrap().iter().all(|c| c.starts_with("GET ")), "{:?}", off.calls.lock().unwrap());
    assert!(off.asked.lock().unwrap().is_empty());
    let log = off.ctx.log.rows();
    assert_eq!(log.len(), 5);
    assert_eq!((log[0]["tool"].clone(), log[0]["outcome"].clone()), (json!("maps_list"), json!("done")));
    assert_eq!((log[1]["tool"].clone(), log[1]["outcome"].clone()), (json!("editor_add_box"), json!("refused")));
    assert!(log[1]["detail"].as_str().unwrap().contains("min: [0,0,0]"));

    // allowed: the box goes to the editor's own command route
    let on = t(true, true, false, 0);
    let r = call_tool(&on, "editor_add_box", json!({"min": [0, 0, 0], "max": [64, 64, 64], "texture": "CRETE1"})).await;
    assert_eq!(r["isError"], false, "{}", text(&r));
    let calls = on.calls.lock().unwrap().clone();
    assert!(calls.iter().any(|c| c.starts_with("POST /api/tools/editor/cmd") && c.contains(r#""op":"add_box""#) && c.contains("CRETE1")), "{calls:?}");
    // bad arguments are the tool's error, not a request
    let r = call_tool(&on, "editor_add_box", json!({"min": [0, 0], "max": [64, 64, 64]})).await;
    assert_eq!(r["isError"], true);
    let r = call_tool(&on, "editor_command", json!({"op": "format_disk"})).await;
    assert_eq!(r["isError"], true);
    let r = call_tool(&on, "map_info", json!({"map": "../../etc/passwd"})).await;
    assert!(text(&r).contains("isn't a map name"));
    let r = call_tool(&on, "health_report", json!({"id": "../x"})).await;
    assert_eq!(r["isError"], true);
}

#[tokio::test]
async fn risky_actions_ask_the_person_first() {
    // nobody on the server: stopped without asking
    let quiet = t(true, false, false, 0);
    let r = call_tool(&quiet, "server_stop", json!({"server": "mine"})).await;
    assert_eq!(r["isError"], false, "{}", text(&r));
    assert!(quiet.asked.lock().unwrap().is_empty());

    // two people on: asked; "Don't allow" stops it
    let busy_no = t(true, false, false, 2);
    let r = call_tool(&busy_no, "server_stop", json!({"server": "mine"})).await;
    assert_eq!(r["isError"], true);
    assert!(text(&r).contains("didn't allow"));
    assert!(busy_no.asked.lock().unwrap()[0].contains("2 people are on it"));
    assert!(!busy_no.calls.lock().unwrap().iter().any(|c| c.contains("/stop")));
    assert_eq!(busy_no.ctx.log.rows().last().unwrap()["outcome"], "refused");

    // "Allow": stopped
    let busy_yes = t(true, true, false, 1);
    let r = call_tool(&busy_yes, "server_stop", json!({"server": "mine"})).await;
    assert_eq!(r["isError"], false);
    assert!(busy_yes.calls.lock().unwrap().iter().any(|c| c.starts_with("POST /api/servers/mine/stop")));

    // only the player's own servers on this computer
    for id in ["far", "lent", "nosuch"] {
        let r = call_tool(&busy_yes, "server_stop", json!({"server": id})).await;
        assert!(text(&r).contains("isn't one of your servers"), "{id}");
    }

    // saving a nav always asks
    let r = call_tool(&t(true, false, false, 0), "nav_save", json!({"map": "de_box"})).await;
    assert_eq!(r["isError"], true);
    let yes = t(true, true, false, 0);
    let r = call_tool(&yes, "nav_save", json!({"map": "de_box"})).await;
    assert_eq!(r["isError"], false);
    let v: Value = serde_json::from_str(&text(&r)).unwrap();
    assert_eq!((v["areas"].clone(), v["unreachable"].clone(), v.get("nav").is_none()), (json!(3), json!(1), true), "the whole nav isn't sent back");

    // a new map over unsaved changes asks; over saved ones it doesn't
    let dirty = t(true, false, true, 0);
    assert_eq!(call_tool(&dirty, "editor_new", json!({})).await["isError"], true);
    assert!(dirty.asked.lock().unwrap()[0].contains("\"arena\""));
    let clean = t(true, false, false, 0);
    assert_eq!(call_tool(&clean, "editor_new", json!({})).await["isError"], false);
    assert!(clean.asked.lock().unwrap().is_empty());

    // saving over the project it came from asks; save as (a dialog) doesn't
    let s = t(true, false, false, 0);
    assert_eq!(call_tool(&s, "editor_save", json!({})).await["isError"], true);
    assert_eq!(call_tool(&s, "editor_save", json!({"as": true})).await["isError"], false);

    // changing the map with people playing asks; the game named "game" has no target
    let g = t(true, true, false, 1);
    let r = call_tool(&g, "server_change_map", json!({"server": "game", "map": "de_dust2", "mode": "gungame"})).await;
    assert_eq!(r["isError"], false, "{}", text(&r));
    assert!(g.asked.lock().unwrap()[0].contains("mode gungame, map de_dust2"));
    assert!(g.calls.lock().unwrap().iter().any(|c| c.starts_with("POST /api/cmd ") && c.contains(r#"["gungame","de_dust2"]"#)), "{:?}", g.calls.lock().unwrap());
    let r = call_tool(&g, "server_set_bots", json!({"server": "mine", "count": 6})).await;
    assert_eq!(r["isError"], false);
    assert!(g.calls.lock().unwrap().iter().any(|c| c.starts_with("POST /api/cmd @mine") && c.contains(r#"["count","6"]"#)));
}

#[tokio::test]
async fn answers_are_trimmed_to_what_an_agent_needs() {
    let t = t(false, false, false, 0);
    let r = call_tool(&t, "servers_list", json!({})).await;
    let v: Value = serde_json::from_str(&text(&r)).unwrap();
    assert_eq!(v["servers"].as_array().unwrap().len(), 1, "own local servers only");
    assert!(!text(&r).contains("secret") && !text(&r).contains("\"dir\""), "no passwords or folders");
    assert_eq!(v["game"]["people"], 0);

    let v: Value = serde_json::from_str(&text(&call_tool(&t, "map_nav_summary", json!({"map": "de_box"})).await)).unwrap();
    assert_eq!((v["areas"].clone(), v["places"]["Mid"].clone(), v["unnamedAreas"].clone(), v["crouchAreas"].clone()), (json!(2), json!(1), json!(1), json!(1)));
    let v: Value = serde_json::from_str(&text(&call_tool(&t, "map_jump_links", json!({"map": "de_box"})).await)).unwrap();
    assert_eq!((v["count"].clone(), v["risky"].clone(), v["byKind"]["3"].clone(), v["source"].clone(), v["offArea"].clone()), (json!(2), json!(1), json!(1), json!("pack"), json!(1)));
    let v: Value = serde_json::from_str(&text(&call_tool(&t, "map_jump_links", json!({"map": "de_box", "risky_only": true})).await)).unwrap();
    assert_eq!((v["shown"].clone(), v["links"][0]["kind"].clone()), (json!(1), json!(3)));
    let v: Value = serde_json::from_str(&text(&call_tool(&t, "map_nav_areas", json!({"map": "de_box", "place": "Mid"})).await)).unwrap();
    assert_eq!(v["areas"][0]["id"], 1);
    assert_eq!(v["areas"][0]["links"]["n"], json!([2]));
    let v: Value = serde_json::from_str(&text(&call_tool(&t, "map_nav_areas", json!({"map": "de_box", "near": [150, 50, 0], "radius": 10})).await)).unwrap();
    assert_eq!(v["matched"], 1);
    let v: Value = serde_json::from_str(&text(&call_tool(&t, "editor_list_entities", json!({"classname": "info_"})).await)).unwrap();
    assert_eq!(v["entities"].as_array().unwrap().len(), 1);

    let big = json!({"areas": (0..5000).map(|i| json!({"id": i, "pad": "xxxxxxxxxxxxxxxxxxxxxxxx"})).collect::<Vec<_>>(), "n": 1});
    let small = catalog::trimmed(big);
    assert!(small.to_string().len() <= 48 * 1024);
    assert_eq!(small["n"], 1);
    assert!(small["areasOmitted"].as_u64().unwrap() > 4000);
}

#[test]
fn lsmb_headers_are_read() {
    let head = br#"{"kind":"replay","kills":[1],"sections":[{"name":"t"}]}"#;
    let mut b = b"LSMB".to_vec();
    b.extend(1u32.to_le_bytes());
    b.extend((head.len() as u32).to_le_bytes());
    b.extend(head);
    b.extend([0u8; 16]);
    let v = catalog::lsmb_header(&b).unwrap();
    assert_eq!(v["kind"], "replay");
    assert!(v.get("sections").is_none());
    assert!(catalog::lsmb_header(&b[..20]).is_none(), "cut short");
    let mut lying = b.clone();
    lying[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(catalog::lsmb_header(&lying).is_none());
}

#[tokio::test]
async fn resources_and_prompts() {
    let t = t(false, false, false, 0);
    let r = modern(&t, "resources/read", json!({"uri": "loner://map/de_box/info"})).await;
    let b = r.body.unwrap();
    assert_eq!(b["result"]["contents"][0]["uri"], "loner://map/de_box/info");
    assert!(b["result"]["contents"][0]["text"].as_str().unwrap().contains("\"spawns\":4"));
    let r = modern(&t, "resources/read", json!({"uri": "file:///etc/passwd"})).await;
    assert!(r.body.unwrap()["error"].is_object());
    assert!(modern(&t, "resources/templates/list", json!({})).await.body.unwrap()["result"]["resourceTemplates"].as_array().unwrap().len() >= 3);

    let r = modern(&t, "prompts/get", json!({"name": "check_map_for_bots", "arguments": {"map": "cs_rats2"}})).await;
    let msg = r.body.unwrap()["result"]["messages"][0]["content"]["text"].as_str().unwrap().to_string();
    assert!(msg.contains("map_doctor cs_rats2"));
    let r = modern(&t, "prompts/get", json!({"name": "check_map_for_bots", "arguments": {}})).await;
    assert!(r.body.unwrap()["error"].is_object(), "the map is required");
    let r = modern(&t, "prompts/get", json!({"name": "make_small_arena", "arguments": {"size": "512"}})).await;
    assert!(r.body.unwrap()["result"]["messages"][0]["content"]["text"].as_str().unwrap().contains("512 by 512"));
}

/// The real app's routes, reached the way the connector reaches them (through the app
/// window's guard): no game here, so the tool says so in the app's own words.
#[tokio::test]
async fn tools_reach_the_real_app_routes() {
    let st: Shared = Arc::new(crate::server::AppState {
        current: RwLock::new(None),
        hosts: RwLock::new(vec![HOST.into()]),
        lan_hosts: RwLock::new(vec![]),
        token: RwLock::new("testtoken0123456789".into()),
        app: OnceLock::new(),
        phone: Mutex::new(crate::app_api::Phone::default()),
    });
    let t = T {
        ctx: Ctx { app: crate::server::router(st, crate::server::Listener::Local), host: HOST.into(), changes: false, confirm: Arc::new(|_| false), log: Arc::new(Log::default()), st: None },
        calls: Arc::default(),
        asked: Arc::default(),
        sessions: rpc::Sessions::default(),
    };
    let r = call_tool(&t, "map_info", json!({"map": "de_dust2"})).await;
    assert_eq!(r["isError"], true);
    assert!(text(&r).contains("Set up the game"), "{}", text(&r));
    let r = call_tool(&t, "health_progress", json!({})).await;
    assert_eq!(r["isError"], false, "{}", text(&r));
}

/// The listener's own route: the token, then the protocol.
#[tokio::test]
async fn the_endpoint_checks_the_token_first() {
    let st: Shared = Arc::new(crate::server::AppState {
        current: RwLock::new(None),
        hosts: RwLock::new(vec![HOST.into()]),
        lan_hosts: RwLock::new(vec![]),
        token: RwLock::new("testtoken0123456789".into()),
        app: OnceLock::new(),
        phone: Mutex::new(crate::app_api::Phone::default()),
    });
    let m = mcp();
    m.enabled.store(true, Ordering::Relaxed);
    let token = m.token.read().unwrap().clone();
    let ep = Arc::new(Endpoint { port: 8029, app: fake_app(Arc::default(), false, 0), host: HOST.into(), st });
    let req = |auth: Option<&str>, method: &str| {
        let mut b = Request::builder().method(method).uri("/mcp").header("host", "127.0.0.1:8029").header("content-type", "application/json");
        if let Some(a) = auth {
            b = b.header("authorization", a);
        }
        b.body(Body::from(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#)).unwrap()
    };
    let res = routes(ep.clone()).oneshot(req(None, "POST")).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    let res = routes(ep.clone()).oneshot(req(Some("Bearer wrongwrongwrongwrongwrongwrong12"), "POST")).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    let res = routes(ep.clone()).oneshot(req(Some(&format!("Bearer {token}")), "POST")).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert!(res.headers().get("mcp-session-id").is_some());
    let res = routes(ep.clone()).oneshot(req(Some(&format!("Bearer {token}")), "GET")).await.unwrap();
    assert_eq!(res.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[test]
fn the_stdio_bridge_passes_messages_through() {
    // a notification: nothing back; an error without an id gets the request's
    assert!(stdio::answer_for(202, b"", Some(&json!(1))).is_none());
    let a = stdio::answer_for(401, br#"{"jsonrpc":"2.0","error":{"code":-32600,"message":"Wrong or missing token."}}"#, Some(&json!(7))).unwrap();
    assert_eq!(a["id"], 7);
    let a = stdio::answer_for(500, b"oops", Some(&json!("x"))).unwrap();
    assert!(a["error"]["message"].as_str().unwrap().contains("500"));
    // modern requests get their headers mirrored, names outside plain ASCII in base64
    let body = json!({"jsonrpc": "2.0", "id": 1, "method": "resources/read", "params": {"uri": "loner://map/é/info", "_meta": meta()}}).to_string();
    let h = stdio::mirrored(&body);
    assert!(h.contains(&("MCP-Protocol-Version".into(), rpc::MODERN.into())));
    assert!(h.contains(&("Mcp-Method".into(), "resources/read".into())));
    assert!(h.iter().any(|(k, v)| k == "Mcp-Name" && v.starts_with("=?base64?")));
    assert!(stdio::mirrored(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#).is_empty());
    // HTTP answers: content-length and chunked
    let (s, h, b) = stdio::parse_response(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nmcp-session-id: abc\r\n\r\n{}junk").unwrap();
    assert_eq!((s, b.as_slice()), (200, &b"{}"[..]));
    assert!(h.iter().any(|(k, v)| k == "mcp-session-id" && v == "abc"));
    let (_, _, b) = stdio::parse_response(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\n{\"a\r\n4\r\n\":1}\r\n0\r\n\r\n").unwrap();
    assert_eq!(b, br#"{"a":1}"#);
    assert!(stdio::parse_response(b"garbage").is_err());
}

#[test]
fn setup_commands() {
    let exe = r#"C:\Program Files\Loner-Strike\loner-strike.exe"#;
    let all = conn::snippets(exe, Some("http://127.0.0.1:8029/mcp"), "TOKEN0123456789abcdef");
    let get = |client: &str, kind: &str| all.iter().find(|s| s["client"] == client && s["kind"] == kind).map(|s| s["text"].as_str().unwrap().to_string()).unwrap();
    // stdio setups carry no token or port: they stay valid
    for s in all.iter().filter(|s| s["kind"] == "stdio") {
        let text = s["text"].as_str().unwrap();
        assert!(text.contains("--mcp-stdio") && !text.contains("TOKEN") && !text.contains("8029"), "{text}");
    }
    // (a terminal line: the path as typed, backslashes single - cmd and PowerShell don't unescape)
    assert_eq!(get("claude-code", "stdio"), r#"claude mcp add --scope user --transport stdio loner-strike -- "C:\Program Files\Loner-Strike\loner-strike.exe" --mcp-stdio"#);
    // JSON snippets parse, with the path escaped right
    for client in ["opencode", "cursor", "claude-desktop", "vscode", "other"] {
        let v: Value = serde_json::from_str(&get(client, "stdio")).unwrap_or_else(|e| panic!("{client}: {e}"));
        let entry = v.pointer("/mcp/servers/loner-strike").or(v.pointer("/mcpServers/loner-strike")).or(v.pointer("/servers/loner-strike")).unwrap();
        let cmd = entry["command"].as_str().or(entry["command"][0].as_str()).unwrap();
        assert_eq!(cmd, exe, "{client}");
    }
    let vs: Value = serde_json::from_str(&get("vscode", "http")).unwrap();
    assert_eq!(vs["servers"]["loner-strike"]["type"], "http");
    assert_eq!(vs["servers"]["loner-strike"]["headers"]["Authorization"], "Bearer TOKEN0123456789abcdef");
    let oc: Value = serde_json::from_str(&get("opencode", "http")).unwrap();
    assert_eq!((oc["mcp"]["servers"]["loner-strike"]["type"].clone(), oc["mcp"]["servers"]["loner-strike"]["oauth"].clone()), (json!("remote"), json!(false)));
    let cu: Value = serde_json::from_str(&get("cursor", "http")).unwrap();
    assert_eq!(cu["mcpServers"]["loner-strike"]["url"], "http://127.0.0.1:8029/mcp");
    // Codex: TOML basic strings (same escapes as JSON)
    assert_eq!(get("codex", "stdio"), "[mcp_servers.loner-strike]\ncommand = \"C:\\\\Program Files\\\\Loner-Strike\\\\loner-strike.exe\"\nargs = [\"--mcp-stdio\"]\n");
    assert!(get("codex", "http").contains(r#"http_headers = { "Authorization" = "Bearer TOKEN0123456789abcdef" }"#));
    assert_eq!(get("claude-code", "http"), r#"claude mcp add --scope user --transport http loner-strike http://127.0.0.1:8029/mcp --header "Authorization: Bearer TOKEN0123456789abcdef""#);
    // not listening: stdio setups only
    assert!(conn::snippets("x", None, "t").iter().all(|s| s["kind"] == "stdio"));
    assert_eq!(short(&json!({"map": "de_dust2", "x": [1, 2]})), "map: de_dust2, x: [1,2]");
    assert!(short(&json!({"t": "y".repeat(500)})).chars().count() <= 120);
}

fn scratch(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("ls-mcp-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn the_connection_file() {
    let d = scratch("conn");
    let f = d.join("mcp-connection.json");
    assert!(conn::read(&f).is_none());
    conn::write(&f, 8031, "abcdefghijkmnpqrstuvwxyz").unwrap();
    assert_eq!(conn::read(&f), Some((8031, "abcdefghijkmnpqrstuvwxyz".into())));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&f).unwrap().permissions().mode() & 0o777, 0o600, "this user only");
    }
    // rewritten in one step: no temporary files left beside it
    conn::write(&f, 8032, "zyxwvutsrqpnmkjihgfedcba").unwrap();
    assert_eq!(conn::read(&f).unwrap().0, 8032);
    let names: Vec<String> = std::fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().to_string()).collect();
    assert_eq!(names, ["mcp-connection.json"]);
    // a damaged or short file is no connection
    std::fs::write(&f, r#"{"port": 8031, "token": "short"}"#).unwrap();
    assert!(conn::read(&f).is_none());
    std::fs::write(&f, "{nope").unwrap();
    assert!(conn::read(&f).is_none());
    conn::write(&f, 8031, "abcdefghijkmnpqrstuvwxyz").unwrap();
    conn::remove(&f);
    assert!(!f.exists());
    conn::remove(&f); // (twice is fine)

    // the environment wins; the file fills in what it doesn't say; nothing at all: a clear "off"
    conn::write(&f, 8031, "filetoken0123456789").unwrap();
    assert_eq!(conn::resolve(None, None, &f), Ok((8031, "filetoken0123456789".into())));
    assert_eq!(conn::resolve(Some("envtoken0123456789".into()), Some("9000".into()), &f), Ok((9000, "envtoken0123456789".into())));
    assert_eq!(conn::resolve(Some("envtoken0123456789".into()), None, &f), Ok((8031, "envtoken0123456789".into())));
    assert_eq!(conn::resolve(None, Some("9000".into()), &f), Ok((9000, "filetoken0123456789".into())));
    assert_eq!(conn::resolve(Some(" ".into()), Some("junk".into()), &f), Ok((8031, "filetoken0123456789".into())), "blank env is unset");
    conn::remove(&f);
    assert_eq!(conn::resolve(None, None, &f), Err(conn::OFF.into()));
    assert_eq!(conn::resolve(Some("envtoken0123456789".into()), None, &f), Ok((PORT, "envtoken0123456789".into())));

    // a kept token: this user only, and only a sane one is used
    let k = d.join("mcp-token");
    conn::keep_token(&k, "keptkeptkeptkept1234").unwrap();
    assert_eq!(conn::kept_token(&k).as_deref(), Some("keptkeptkeptkept1234"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&k).unwrap().permissions().mode() & 0o777, 0o600);
    }
    std::fs::write(&k, "short").unwrap();
    assert!(conn::kept_token(&k).is_none());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_bridge_without_the_app_or_after_a_restart() {
    // off / not running: a JSON-RPC error with the request's id, nothing for a notification
    let mut b = stdio::Bridge::default();
    fn never(_: u16, _: &str, _: Option<&str>, _: &str) -> Result<(u16, Vec<(String, String)>, Vec<u8>), String> {
        Err("connection refused".into())
    }
    let a = b.pass(r#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#, Err(conn::OFF.into()), never).unwrap();
    assert_eq!(a["id"], 3);
    assert!(a["error"]["message"].as_str().unwrap().contains("Settings > AI agents"));
    assert!(b.pass(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, Err(conn::OFF.into()), never).is_none());
    let a = b.pass(r#"{"jsonrpc":"2.0","id":4,"method":"ping"}"#, Ok((8029, "t".repeat(20))), never).unwrap();
    assert!(a["error"]["message"].as_str().unwrap().contains("isn't running"));

    // the app restarted: the old session is unknown (404); the bridge greets it again and retries
    static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());
    fn app(_: u16, _: &str, session: Option<&str>, body: &str) -> Result<(u16, Vec<(String, String)>, Vec<u8>), String> {
        let method = serde_json::from_str::<Value>(body).unwrap()["method"].as_str().unwrap().to_string();
        SEEN.lock().unwrap().push(format!("{method} {}", session.unwrap_or("-")));
        let ok = |s: &str| Ok((200, vec![("mcp-session-id".to_string(), s.to_string())], br#"{"jsonrpc":"2.0","id":1,"result":{}}"#.to_vec()));
        match (method.as_str(), session) {
            ("initialize", None) => ok(if SEEN.lock().unwrap().len() == 1 { "old" } else { "new" }),
            ("notifications/initialized", _) => Ok((202, vec![], vec![])),
            (_, Some("old")) => Ok((404, vec![], br#"{"jsonrpc":"2.0","id":2,"error":{"code":-32600,"message":"Unknown session: initialize again."}}"#.to_vec())),
            (_, Some("new")) => Ok((200, vec![], br#"{"jsonrpc":"2.0","id":2,"result":{"tools":[]}}"#.to_vec())),
            _ => Ok((400, vec![], vec![])),
        }
    }
    let mut b = stdio::Bridge::default();
    let w = || Ok((8029, "t".repeat(20)));
    b.pass(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#, w(), app).unwrap();
    let a = b.pass(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#, w(), app).unwrap();
    assert!(a["result"]["tools"].is_array(), "{a}");
    assert_eq!(SEEN.lock().unwrap().as_slice(), ["initialize -", "tools/list old", "initialize -", "notifications/initialized new", "tools/list new"]);
}

/// Serves the connector on 127.0.0.1:8029 with the real game and app routes, without the app
/// window (for trying it with curl, the stdio bridge or an agent; see docs/MCP.md):
/// `LONER_MCP_TOKEN=<16+ chars> [LONER_MCP_CHANGES=1] cargo test serve_mcp_for_try -- --ignored --nocapture`.
/// Questions for the person are answered "Don't allow" (there's no window to ask in).
#[test]
#[ignore]
fn serve_mcp_for_try() {
    let settings = crate::app_api::load_settings();
    let game = crate::servers::game_for("local", || crate::app_api::pick_game(&settings));
    let st: Shared = Arc::new(crate::server::AppState {
        current: RwLock::new(None),
        hosts: RwLock::new(vec![HOST.into()]),
        lan_hosts: RwLock::new(vec![]),
        token: RwLock::new("testtoken0123456789".into()),
        app: OnceLock::new(),
        phone: Mutex::new(crate::app_api::Phone::default()),
    });
    st.set_game(game);
    let m = mcp();
    let _ = m.st.set(st.clone());
    if let Ok(t) = std::env::var("LONER_MCP_TOKEN") {
        *m.token.write().unwrap() = t;
    }
    m.enabled.store(true, Ordering::Relaxed);
    m.changes.store(std::env::var("LONER_MCP_CHANGES").is_ok_and(|v| v == "1"), Ordering::Relaxed);
    switch(true);
    let v = view();
    println!("{}\nchanges: {}\n{}", v["url"], v["changes"], v["command"]);
    let mut shown = 0;
    loop {
        std::thread::sleep(std::time::Duration::from_secs(2));
        let new: Vec<Value> = m.log.rows().into_iter().filter(|r| r["n"].as_u64().unwrap_or(0) > shown).collect();
        for r in new {
            shown = r["n"].as_u64().unwrap_or(0);
            println!("{r}");
        }
    }
}

/// When who's playing, or whether the editor has unsaved work, can't be told, the person is
/// asked (never taken as "nobody" / "nothing to lose").
#[tokio::test]
async fn unknown_means_ask() {
    let with = |app: Router, allow: bool| -> T {
        let asked: Arc<Mutex<Vec<String>>> = Arc::default();
        let a = asked.clone();
        T {
            ctx: Ctx { app, host: HOST.into(), changes: true, confirm: Arc::new(move |t| { a.lock().unwrap().push(t); allow }), log: Arc::new(Log::default()), st: None },
            calls: Arc::default(),
            asked,
            sessions: rpc::Sessions::default(),
        }
    };
    let servers = || get(|| async { Json(json!({"servers": [{"id": "mine", "host": null}]})) });
    let stops: Calls = Arc::default();
    let s2 = stops.clone();
    let stop = post(move |Path((id, action)): Path<(String, String)>| {
        let s2 = s2.clone();
        async move {
            s2.lock().unwrap().push(format!("{id}/{action}"));
            Json(json!({"ok": true}))
        }
    });
    let states: [Router; 3] = [
        // the game didn't take the console password: people may well be on
        Router::new().route("/api/state", get(|| async { Json(json!({"online": false, "reason": "The game didn't accept Loner-Strike's console password."})) })),
        Router::new().route("/api/state", get(|| async { (StatusCode::INTERNAL_SERVER_ERROR, "boom") })),
        Router::new().route("/api/state", get(|| async { Json(json!({"online": true})) })),
    ];
    for state in states {
        let app = state.clone().route("/api/servers", servers()).route("/api/servers/:id/:action", stop.clone()).route("/api/cmd", post(|| async { Json(json!({"ok": true})) }));
        let no = with(app.clone(), false);
        let r = call_tool(&no, "server_stop", json!({"server": "mine"})).await;
        assert_eq!(r["isError"], true, "{}", text(&r));
        assert!(no.asked.lock().unwrap()[0].contains("couldn't tell who's on"));
        let r = call_tool(&no, "server_change_map", json!({"server": "mine", "map": "de_dust2"})).await;
        assert_eq!(r["isError"], true);
        assert!(no.asked.lock().unwrap()[1].contains("couldn't tell who's playing"));
        assert!(stops.lock().unwrap().is_empty(), "nothing stopped without a yes");
        let yes = with(app, true);
        assert_eq!(call_tool(&yes, "server_stop", json!({"server": "mine"})).await["isError"], false);
        assert_eq!(stops.lock().unwrap().pop().as_deref(), Some("mine/stop"));
    }

    // the editor: a doc that can't be read is asked about; nothing open goes ahead
    let new = || post(|| async { Json(json!({"state": {"name": "Untitled"}})) });
    let broken = Router::new().route("/api/tools/editor/doc", get(|| async { Json(json!({"error": "Loner-Strike hit an internal error."})) })).route("/api/tools/editor/new", new());
    let t = with(broken.clone(), false);
    assert_eq!(call_tool(&t, "editor_new", json!({})).await["isError"], true);
    assert!(t.asked.lock().unwrap()[0].contains("couldn't tell whether it has unsaved changes"));
    let t = with(Router::new().route("/api/tools/editor/new", new()), false);
    assert_eq!(call_tool(&t, "editor_new", json!({})).await["isError"], true, "no doc route answer at all: asked too");
    let empty = Router::new().route("/api/tools/editor/doc", get(|| async { Json(json!({"error": "No map is open in the editor. Start a new map or open one."})) })).route("/api/tools/editor/new", new());
    let t = with(empty, false);
    assert_eq!(call_tool(&t, "editor_new", json!({})).await["isError"], false);
    assert!(t.asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn compiling_and_playtest() {
    let calls: Calls = Arc::default();
    let c = calls.clone();
    let note = move |b: String| {
        c.lock().unwrap().push(b);
        Json(json!({"ok": true}))
    };
    let (n1, n2, n3) = (note.clone(), note.clone(), note.clone());
    let app = Router::new()
        .route("/api/tools/editor/doc", get(|| async { Json(json!({"state": {"name": "arena", "dirty": false}})) }))
        .route("/api/tools/compile/start", post(move |b: String| { let n = n1.clone(); async move { n(format!("start {b}")) } }))
        .route("/api/tools/compile/setup", post(move |b: String| { let n = n2.clone(); async move { n(format!("setup {b}")) } }))
        .route("/api/app/launch", post(move |b: String| { let n = n3.clone(); async move { n(format!("launch {b}")) } }));
    let make = |allow: bool| {
        let asked: Arc<Mutex<Vec<String>>> = Arc::default();
        let a = asked.clone();
        T { ctx: Ctx { app: app.clone(), host: HOST.into(), changes: true, confirm: Arc::new(move |t| { a.lock().unwrap().push(t); allow }), log: Arc::new(Log::default()), st: None }, calls: Arc::default(), asked, sessions: rpc::Sessions::default() }
    };
    let no = make(false);
    // compiling to the work folder doesn't ask; installing into the game, downloading and starting the game do
    assert_eq!(call_tool(&no, "compile_start", json!({"preset": "fast"})).await["isError"], false);
    for (tool, args) in [("compile_start", json!({"install": true})), ("compile_setup", json!({})), ("playtest", json!({"map": "arena", "bots": 4}))] {
        assert_eq!(call_tool(&no, tool, args).await["isError"], true, "{tool}");
    }
    assert_eq!(no.asked.lock().unwrap().len(), 3);
    assert!(no.asked.lock().unwrap()[0].contains("arena.bsp"));
    assert_eq!(calls.lock().unwrap().as_slice(), [r#"start {"preset":"fast"}"#]);
    let yes = make(true);
    assert_eq!(call_tool(&yes, "playtest", json!({"map": "arena", "bots": 4, "mode": "gungame"})).await["isError"], false);
    assert!(calls.lock().unwrap().last().unwrap().contains(r#""map":"arena""#));
    assert_eq!(call_tool(&yes, "compile_start", json!({"name": "../x"})).await["isError"], true);
}

// ---- the whole app: routes, user-only, console, logs, traces ------------------------------

#[test]
fn what_agents_may_do_with_each_route() {
    use routes::{policy, Policy};
    let none = json!({});
    let user_only = |m: &str, p: &str, b: Value| matches!(policy(m, p, &b), Policy::UserOnly(_));
    let asks = |m: &str, p: &str, b: Value| matches!(policy(m, p, &b), Policy::Ask(_));
    // the person's alone, whatever the method or body
    for (m, p, b) in [
        ("GET", "/api/mcp", none.clone()), ("POST", "/api/mcp", json!({"changes": true})), ("POST", "/api/mcp/token", none.clone()),
        ("POST", "/api/app/update/install", none.clone()), ("POST", "/api/app/update/check", none.clone()), ("POST", "/api/app/remove-everything", none.clone()),
        ("POST", "/api/app/restart", none.clone()), ("POST", "/api/setup/uninstall", json!({"hl": "x", "games": ["cstrike"]})),
        ("POST", "/api/setup/install", json!({"hl": "x", "games": ["cstrike"], "components": []})),
        ("POST", "/api/setup/install", json!({"hl": "x", "games": ["cstrike"], "components": ["core"], "repair": true})),
        ("GET", "/api/app/phone", none.clone()), ("POST", "/api/app/phone", json!({"enabled": true})), ("POST", "/api/app/phone/reset", none.clone()),
        ("POST", "/api/control/invite", none.clone()), ("POST", "/api/control/open-port", none.clone()), ("POST", "/api/control/server/abc/invite", none.clone()),
        ("POST", "/api/share", none.clone()), ("POST", "/api/servers/abc/rcon-password", none.clone()), ("POST", "/api/servers/abc/rcon-password/show", none.clone()),
        ("POST", "/api/servers/abc/webstatus/secret", none.clone()), ("POST", "/api/safety/defaults", json!({"ids": []})), ("POST", "/api/safety/clear", none.clone()), ("GET", "/api/nothing/here", none.clone()), ("POST", "/api/servers/abc/hltv/../../mcp", none.clone()),
    ] {
        assert!(user_only(m, p, b.clone()), "{m} {p} {b}");
    }
    // credits: only the person can say permission was given
    for path in ["/api/tools/credits/permission", "/api/tools/credits/manual"] {
        assert!(matches!(routes::policy("POST", path, &none), routes::Policy::UserOnly(_)), "{path}");
    }
    assert_eq!(routes::policy("GET", "/api/tools/credits/map/de_dust2", &none), routes::Policy::Read);
    // asked every time: deleting, removing, kicking, stopping, closing the game, outward
    for (m, p, b) in [
        ("POST", "/api/servers/abc/delete", none.clone()), ("POST", "/api/servers/abc/stop", none.clone()), ("POST", "/api/servers/abc/restart", none.clone()),
        ("POST", "/api/servers/abc/join", json!({"restart": true})), ("POST", "/api/admins/kick", json!({"uid": 7})), ("POST", "/api/admins/ban", json!({"id": "STEAM_0:1:12345"})),
        ("POST", "/api/admins/unban", json!({"kind": "id", "value": "STEAM_0:1:12345"})),
        ("POST", "/api/gb/uninstall", none.clone()), ("POST", "/api/gb/install", none.clone()), ("POST", "/api/app/launch", json!({"map": "de_dust2"})),
        ("POST", "/api/app/storage/clear", none.clone()), ("POST", "/api/tools/demos/delete", none.clone()), ("POST", "/api/tools/plugins/delete", none.clone()),
        ("POST", "/api/tools/editor/prefabs/delete", none.clone()), ("POST", "/api/tools/community/register", none.clone()), ("POST", "/api/tools/community/report", none.clone()), ("POST", "/api/tools/community/publish/de_x", none.clone()),
        ("POST", "/api/tools/community/uninstall", none.clone()), ("POST", "/api/tools/community/update", none.clone()), ("POST", "/api/tools/community/update-all", none.clone()), ("POST", "/api/tools/community/go-back", none.clone()), ("POST", "/api/tools/community/server/abc", none.clone()), ("POST", "/api/tools/community/publish-mode/lava", none.clone()),
        ("POST", "/api/servers/abc/webstatus", none.clone()), ("POST", "/api/app/direct", none.clone()), ("POST", "/api/safety/restore", none.clone()),
        ("POST", "/api/safety/undo", json!({"from": 1, "to": 2})), ("POST", "/api/setup/install", json!({"components": ["addon-monstermod"]})),
        ("POST", "/api/setup/uninstall", json!({"components": ["addon-monstermod"]})), ("POST", "/api/cmd", json!({"cmd": "gm_player", "args": ["3", "kick"]})),
        ("POST", "/api/sounds/pack", json!({"id": 1, "action": "remove"})), ("POST", "/api/backup/restore", none.clone()), ("POST", "/api/browser/connect", none.clone()),
        ("POST", "/api/tools/spray/use", none.clone()), ("POST", "/api/tools/spray/design/save", none.clone()), ("POST", "/api/tools/spray/design/delete", none.clone()),
    ] {
        assert!(asks(m, p, b.clone()), "{m} {p} {b} -> {:?}", policy(m, p, &b));
    }
    // a kick or ban that doesn't say whom has nothing to ask about: refused
    for p in ["/api/admins/kick", "/api/admins/ban", "/api/admins/unban"] {
        assert!(matches!(policy("POST", p, &none), Policy::UserOnly(_)), "{p}");
    }
    // the ban list (timed bans with their minutes left too) is a plain read
    assert_eq!(policy("GET", "/api/admins", &none), Policy::Read);
    assert_eq!(policy("GET", "/api/admins/bans", &none), Policy::Read);
    // plain changes and reads
    assert!(matches!(policy("POST", "/api/cmd", &json!({"cmd": "gm_map", "args": ["de_dust2"]})), Policy::Ask(_)), "people may be playing");
    assert_eq!(policy("POST", "/api/cmd", &json!({"cmd": "gm_bots", "args": ["count", "4"]})), Policy::Change);
    assert_eq!(policy("POST", "/api/servers/abc/start", &none), Policy::Change);
    assert_eq!(policy("POST", "/api/servers", &json!({"name": "x"})), Policy::Change);
    assert_eq!(routes::route_for("POST", "/api/servers/import"), Some("/api/servers/import"), "the literal route, not /api/servers/:id");
    assert!(matches!(policy("POST", "/api/servers/import", &none), Policy::UserOnly(_)), "no folder named: nothing to ask about");
    assert_eq!(policy("POST", "/api/servers/abc/hltv", &none), Policy::Change);
    assert!(matches!(policy("POST", "/api/navs/learn", &none), Policy::Ask(_)), "a hidden server writes the nav into the game");
    assert_eq!(policy("GET", "/api/state", &none), Policy::Read);
    assert_eq!(policy("GET", "/api/servers/abc/console", &none), Policy::Read);
    assert_eq!(policy("GET", "/api/gb/browse", &none), Policy::Read);
    for p in ["/api/safety/files", "/api/safety/version", "/api/safety/changed"] {
        assert_eq!(policy("GET", p, &none), Policy::Read, "{p}");
    }
    // every listed route has a known area and no route is listed twice
    let mut seen = std::collections::HashSet::new();
    for (m, p) in routes::ROUTES {
        assert!(seen.insert((m, p)), "{m} {p} twice");
        assert!(!routes::area_of(p).is_empty(), "{p} has no area");
    }
}

#[test]
fn secrets_never_reach_agents() {
    let mut v = json!({"servers": [{"id": "a", "password": "joinme", "rcon_password": "x", "hasPassword": true, "password_set": true, "name": "Mine"}],
                       "token": "abc", "webhook": "https://discord", "api_key": "k", "steamid": 123, "lines": ["rcon_password \"hunter2\"", "status"], "empty_password": ""});
    routes::redact(&mut v);
    let text = v.to_string();
    for secret in ["joinme", "hunter2", "abc\"", "discord", "\"k\"", "123"] {
        assert!(!text.contains(secret), "{secret} in {text}");
    }
    assert_eq!(v["servers"][0]["hasPassword"], true, "flags stay");
    assert_eq!(v["servers"][0]["name"], "Mine");
    assert_eq!(v["lines"][1], "status");
}

#[test]
fn the_console_allowlist() {
    use debug::{console_policy, Console};
    for line in ["status", "  amxx   list ", "meta list", "ls_mode status", "ls_creature list", "bot_ls_trace", "bot_ls_surf", "bot_quota", "sv_gravity", "mp_timelimit", "cvarlist bot_ls", "ls_creature_max"] {
        assert_eq!(console_policy(line, false), Ok(Console::Read), "{line}");
    }
    // changes off: anything that isn't a read is refused, even settings with a value
    for line in ["bot_ls_trace 1", "bot_kill", "bot_add", "quit", "kick Bob", "changelevel de_dust2", "sv_password", "amxx unload x", "map de_dust2", "exec server.cfg", "bot_nav_analyze", "gm_map de_dust2"] {
        assert!(console_policy(line, false).is_err(), "{line}");
    }
    // never: chaining, the console password, control characters
    for line in ["status; quit", "rcon_password x", "\"rcon_password\" x", "status\nquit", "", &"x".repeat(201)] {
        assert!(console_policy(line, true).is_err(), "{line:?}");
    }
    // changes on: a change goes, but quitting, kicking, banning, the map and exec ask
    assert_eq!(console_policy("bot_ls_trace 1", true), Ok(Console::Change));
    assert_eq!(console_policy("bot_add", true), Ok(Console::Change));
    for line in ["quit", "kick Bob", "banid 0 1", "changelevel de_dust2", "map de_dust2", "exec x.cfg", "sv_password abc", "amx_ban x"] {
        assert!(matches!(console_policy(line, true), Ok(Console::Ask(_))), "{line}");
    }
    // the console password through another command, quoted or in capitals: never
    for line in ["amx_cvar rcon_password x", "amx_cvar \"RCON_PASSWORD\" x", "alias a \"rcon_password x\"", "\" rcon_password\" x", "\"rcon\" status", "rcon_pass\"word\" x"] {
        assert!(console_policy(line, true).is_err(), "{line}");
    }
    // a secret named anywhere, the owner's own commands, and anything unknown: asked
    for line in [
        "amx_cvar sv_password x", "amx_cvar \"sv_password\" x", "\"sv_password\" x", "\"SV_Password\" \"x\"", "amx_sql_pass x", "sv_lan 1", "sv_rcon_banpenalty 0",
        "\"quit\"", "\"exec\" x", "EXEC x", "exec\"x.cfg\"", "alias x y", "amx_rcon status", "amx_cvar mp_timelimit 5", "amx_addadmin me z", "amx_default_access z", "log on", "logaddress_add 1.2.3.4 1",
        "meta unload 1", "amxx pause x", "servercfgfile x.cfg", "gm_fastdl x", "sv_ls_voice_feed 1.2.3.4:1", "amx_whatever", "nosuchthing 1", "\"mp_timelimit\" 5", "say h\u{e9}",
    ] {
        assert!(matches!(console_policy(line, true), Ok(Console::Ask(_))), "{line} -> {:?}", console_policy(line, true));
        assert!(console_policy(line, false).is_err(), "{line} with changes off");
    }
    for line in ["mp_timelimit 5", "sv_gravity 600", "hostname \"My server\"", "say hello", "say the password is on our Discord", "say \"sv_password\"", "bot_kick", "gm_bots count 4"] {
        assert_eq!(console_policy(line, true), Ok(Console::Change), "{line}");
    }
}

#[tokio::test]
async fn app_call_follows_the_routes_rules() {
    // read-only: a GET goes, a POST doesn't, the person's own never (even with changes)
    let off = t(false, true, false, 0);
    let r = call_tool(&off, "app_call", json!({"method": "GET", "path": "/api/servers"})).await;
    assert_eq!(r["isError"], false, "{}", text(&r));
    assert!(!text(&r).contains("secret"), "passwords are hidden: {}", text(&r));
    let r = call_tool(&off, "app_call", json!({"method": "POST", "path": "/api/cmd", "body": {"cmd": "gm_map", "args": ["de_dust2"]}})).await;
    assert!(text(&r).contains("Allow changes"));
    let on = t(true, false, false, 0);
    for (m, p) in [("POST", "/api/mcp"), ("POST", "/api/app/update/install"), ("POST", "/api/app/phone"), ("POST", "/api/servers/mine/rcon-password/show"), ("GET", "/api/mcp")] {
        let r = call_tool(&on, "app_call", json!({"method": m, "path": p})).await;
        assert_eq!(r["isError"], true, "{p}");
        assert!(text(&r).contains("person's call") || text(&r).contains("off limits"), "{p}: {}", text(&r));
    }
    assert!(on.asked.lock().unwrap().is_empty(), "never even asked");
    // asks, and "Don't allow" means nothing was sent
    let r = call_tool(&on, "app_call", json!({"method": "POST", "path": "/api/servers/mine/delete"})).await;
    assert_eq!(r["isError"], true);
    assert!(on.asked.lock().unwrap()[0].contains("delete this server"));
    assert!(!on.calls.lock().unwrap().iter().any(|c| c.contains("/delete")));
    // a change goes through, aimed at a server with target
    let r = call_tool(&on, "app_call", json!({"method": "POST", "path": "/api/cmd", "body": {"cmd": "gm_bots", "args": ["count", "4"]}, "target": "mine"})).await;
    assert_eq!(r["isError"], false, "{}", text(&r));
    assert!(on.calls.lock().unwrap().iter().any(|c| c.starts_with("POST /api/cmd @mine")));
    // only the person's own servers as targets; no sneaking paths
    let r = call_tool(&on, "app_call", json!({"method": "GET", "path": "/api/state", "target": "far"})).await;
    assert_eq!(r["isError"], true);
    for p in ["/api/../mcp", "/api/state?x=1", "api/state", "/api//state"] {
        assert_eq!(call_tool(&on, "app_call", json!({"method": "GET", "path": p})).await["isError"], true, "{p}");
    }
    // the route list says what each one may do
    let v: Value = serde_json::from_str(&text(&call_tool(&off, "app_routes", json!({"search": "admins kick"})).await)).unwrap();
    assert!(v["routes"].as_array().unwrap().iter().any(|r| r["may"] == "asks the person first"));
    assert!(v["userOnly"].as_array().unwrap().len() >= 4);
}

#[tokio::test]
async fn the_console_through_the_tools() {
    let off = t(false, true, false, 0);
    // a server's console: read-only lines pass even with changes off; others are refused before sending
    let r = call_tool(&off, "console_send", json!({"server": "mine", "command": "bot_ls_trace 1"})).await;
    assert_eq!(r["isError"], true);
    assert!(text(&r).contains("only reading"), "{}", text(&r));
    assert!(!off.calls.lock().unwrap().iter().any(|c| c.contains("console/send")));
    let r = call_tool(&off, "brain_trace", json!({"server": "mine", "on": true})).await;
    assert!(text(&r).contains("Allow changes"));
    assert_eq!(off.ctx.log.rows().last().unwrap()["outcome"], "refused");
}

#[test]
fn log_tails_follow_and_filter() {
    let d = scratch("logs");
    let f = d.join("qconsole.log");
    std::fs::write(&f, "L 11/12/2026 - 10:00:00: LSSURF surf_ski: floor 3\nhello\nL 11/12/2026 - 10:00:01: [gm_components] loaded\nrcon_password \"secret1\"\n").unwrap();
    let all = |_: &str| true;
    let v = debug::tail(&f, None, 100, &all).unwrap();
    assert_eq!(v["lines"].as_array().unwrap().len(), 4);
    assert!(!v.to_string().contains("secret1"), "passwords hidden");
    let cursor = v["cursor"].as_str().unwrap().to_string();
    // nothing new yet; then two new lines, only those
    let v = debug::tail(&f, Some(&cursor), 100, &all).unwrap();
    assert!(v["lines"].as_array().unwrap().is_empty());
    std::fs::OpenOptions::new().append(true).open(&f).unwrap().write_all(b"one\nLSSURF two\n").unwrap();
    let v = debug::tail(&f, Some(&cursor), 100, &all).unwrap();
    assert_eq!(v["lines"], json!(["one", "LSSURF two"]));
    // paging: one at a time
    let v1 = debug::tail(&f, Some(&cursor), 1, &all).unwrap();
    assert_eq!((v1["lines"].clone(), v1["more"].clone()), (json!(["one"]), json!(true)));
    let v2 = debug::tail(&f, v1["cursor"].as_str(), 1, &all).unwrap();
    assert_eq!(v2["lines"], json!(["LSSURF two"]));
    // a file that started again (shorter) resets
    std::fs::write(&f, "new\n").unwrap();
    let v = debug::tail(&f, v2["cursor"].as_str(), 100, &all).unwrap();
    assert_eq!((v["lines"].clone(), v["reset"].clone()), (json!(["new"]), json!(true)));
    // prefix filters look past the log's date
    std::fs::write(&f, "L 11/12/2026 - 10:00:00: LSSURF a\nLSSURF b\nother\n").unwrap();
    let keep = |l: &str| {
        let body = l.split_once(": ").filter(|(d, _)| d.starts_with('L') && d.len() < 30).map(|(_, b)| b).unwrap_or(l);
        body.starts_with("LSSURF")
    };
    assert_eq!(debug::tail(&f, None, 100, &keep).unwrap()["lines"].as_array().unwrap().len(), 2);
    use std::io::Write;
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn brain_traces_read_as_columns() {
    let d = scratch("trace");
    let f = d.join("lstrace.csv");
    std::fs::write(&f, "#map,cs_rats2\n#cols,time,id,team,state,task\n10.5,3,1,Hunt,Patrol\n10.5,4,2,Idle,Camp\n#mark,11.0,cs_rats2,before\n11.0,3,1,Attack,Fight\n").unwrap();
    let v = debug::trace_rows(&f, None, 100, Some(3), None, None).unwrap();
    let rows = v["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3, "{v}"); // bot 3's two rows and the mark
    assert_eq!(rows[0]["task"], "Patrol");
    assert_eq!(rows[0]["time"], 10.5);
    let v = debug::trace_rows(&f, None, 100, None, Some(11.0), None).unwrap();
    assert!(v["rows"].as_array().unwrap().iter().all(|r| r.is_string() || r["time"] == 11.0), "{v}");
    // a recording's trace, one bot in a window, every 2nd row
    let rec = json!({"columns": ["t", "id", "task"], "bots": [{"id": 3, "rows": [[1.0, 3, "a"], [2.0, 3, "b"], [3.0, 3, "c"], [4.0, 3, "d"]]}, {"id": 4, "rows": [[1.0, 4, "x"]]}],
                     "why": [{"t": 2.0, "id": 3, "why": "heard"}, {"t": 2.0, "id": 4, "why": "x"}], "marks": []});
    let w = debug::trace_window(&rec, &json!({"bot": 3, "from": 2.0, "every": 2}));
    assert_eq!(w["bots"].as_array().unwrap().len(), 1);
    assert_eq!(w["bots"][0]["rows"], json!([{"t": 2.0, "id": 3, "task": "b"}, {"t": 4.0, "id": 3, "task": "d"}]));
    assert_eq!(w["why"].as_array().unwrap().len(), 1);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn docs_come_in_pages() {
    let p = debug::doc_page("gamemodes-plan", 0).unwrap();
    let next = p["next"].as_u64().expect("the plan is longer than a page");
    let p2 = debug::doc_page("gamemodes-plan", next as usize).unwrap();
    assert!(p2["text"].as_str().unwrap().len() > 100);
    assert!(debug::doc_page("components", 0).unwrap()["text"].as_str().unwrap().contains("ls_"));
    assert!(debug::doc_page("../secrets", 0).is_none());
    assert!(serde_json::from_str::<Value>(more::STUDIO_NODES).is_ok());
}

/// The terrain tool's routes (read, estimate, and the edits for agents).
const TERRAIN_ROUTES: [(&str, &str); 7] = [
    ("GET", "/api/tools/editor/terrain"),
    ("GET", "/api/tools/editor/terrain/estimate"),
    ("POST", "/api/tools/editor/terrain/create"),
    ("POST", "/api/tools/editor/terrain/sculpt"),
    ("POST", "/api/tools/editor/terrain/paint"),
    ("POST", "/api/tools/editor/terrain/settings"),
    ("POST", "/api/tools/editor/terrain/import"),
];

/// 2.0 (editor extras): reads are plain reads; edits are plain changes (undoable, or only what the
/// views show, or a file the person picks in a save dialog), and every new tool is there.
#[test]
fn editor_extras_routes_and_tools() {
    for (m, p) in [("GET", "/api/tools/editor/portals"), ("GET", "/api/tools/editor/view"), ("GET", "/api/tools/editor/animated"), ("GET", "/api/tools/editor/background/0123456789abcdef")] {
        assert_eq!(routes::policy(m, p, &json!({})), routes::Policy::Read, "{m} {p}");
    }
    for p in ["/api/tools/editor/background", "/api/tools/editor/background-upload", "/api/tools/editor/view", "/api/tools/editor/portals/load", "/api/tools/editor/export-other"] {
        assert_eq!(routes::policy("POST", p, &json!({})), routes::Policy::Change, "{p}");
    }
    // (forgetting the portals asks, as the leak line's clear does)
    assert!(matches!(routes::policy("POST", "/api/tools/editor/portals/clear", &json!({})), routes::Policy::Ask(_)));
    let tools = super::catalog::specs();
    for (name, read) in [("editor_portals", true), ("editor_animated", true), ("editor_triangulate", false), ("editor_background", false), ("editor_view", false), ("editor_export", false)] {
        let s = tools.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("{name}"));
        assert_eq!(matches!(s.kind, super::catalog::Kind::Read), read, "{name}");
        assert!(s.description.len() > 80, "{name} says what it does");
    }
    // the vertex tool and replace take the new settings
    let v = tools.iter().find(|s| s.name == "editor_vertices").unwrap();
    assert!((v.schema)().to_string().contains("allow_invalid"));
    let r = tools.iter().find(|s| s.name == "editor_replace").unwrap();
    assert!((r.schema)().to_string().contains("rescale"));
}

/// 2.0.1 jump links: the viewer's route and the Nav Fixer's test flight read; adding, deleting and finding
/// links are plain changes to the unsaved edits (undoable; the save asks); every tool says what it does
#[test]
fn jump_link_routes_and_tools() {
    for p in ["/api/tools/map/de_x/jumps", "/api/tools/navfix/de_x/jumpfly"] {
        assert_eq!(routes::policy("GET", p, &json!({})), routes::Policy::Read, "{p}");
    }
    for p in ["/api/tools/navfix/de_x/findjumps", "/api/tools/navfix/de_x/edit"] {
        assert_eq!(routes::policy("POST", p, &json!({})), routes::Policy::Change, "{p}");
    }
    let tools = super::catalog::specs();
    for (name, read) in [("map_jump_links", true), ("nav_jump_try", true), ("nav_jump_add", false), ("nav_jump_delete", false), ("nav_find_jumps", false)] {
        let s = tools.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("{name}"));
        assert_eq!(matches!(s.kind, super::catalog::Kind::Read), read, "{name}");
        assert!(s.description.len() > 80, "{name} says what it does");
    }
}

/// Every route in the source is listed in routes.rs (or deliberately left out): run it after
/// adding routes, `cargo test mcp_route_coverage -- --ignored --nocapture`.
#[test]
#[ignore]
fn mcp_route_coverage() {
    let mut missing = vec![];
    let re = regex::Regex::new(r#"\.route\(\s*"([^"]+)",\s*((?:[\w:]+\(\w+\)\.?)+)"#).unwrap();
    fn walk(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let mut files = vec![];
    walk(std::path::Path::new("src"), &mut files);
    for f in files.iter().filter(|f| !f.components().any(|c| c.as_os_str() == "mcp")) {
        let t = without_test_items(&source_text(&std::fs::read_to_string(f).unwrap()));
        for c in re.captures_iter(&t) {
            for m in ["get", "post"] {
                let (up, path) = (m.to_uppercase(), &c[1]);
                let listed = routes::ROUTES.iter().any(|(rm, rp)| rm.eq_ignore_ascii_case(m) && *rp == path);
                let left_out = routes::LEFT_OUT.iter().any(|(lm, lp, _)| *lm == up && *lp == path);
                if c[2].contains(&format!("{m}(")) && !listed && !left_out {
                    missing.push(format!("{up} {path} ({})", f.display()));
                }
            }
        }
    }
    println!("{}", missing.join("\n"));
    assert!(missing.is_empty(), "{} routes aren't listed in mcp/routes.rs (or routes::LEFT_OUT with why)", missing.len());
    // Terrain: its read routes are plain reads, its edits plain changes (undoable, like /cmd)
    for (m, p) in TERRAIN_ROUTES {
        assert!(routes::ROUTES.contains(&(m, p)), "{m} {p}");
        let want = if m == "GET" { routes::Policy::Read } else { routes::Policy::Change };
        assert_eq!(routes::policy(m, p, &json!({})), want, "{m} {p}");
    }
    // the ones left out stay refused
    for (m, p, why) in routes::LEFT_OUT {
        assert!(!why.is_empty());
        assert!(matches!(routes::policy(m, &p.replace(':', "x"), &json!({})), routes::Policy::UserOnly(_)), "{m} {p}");
    }
}

/// Source text as these checks read it: LF line ends, whatever the checkout has (Git for Windows'
/// core.autocrlf=true checks the source out with CRLF, and the checks look for "\n}\n" and "{\n").
fn source_text(t: &str) -> String {
    t.replace("\r\n", "\n")
}

/// A file's text without its #[cfg(test)] items (a test module anywhere in the file, a test-only
/// function or block): a router after one is still seen.
fn without_test_items(t: &str) -> String {
    let mut out = String::new();
    let mut rest = t;
    while let Some(at) = rest.find("#[cfg(test)]") {
        out.push_str(&rest[..at]);
        let after = &rest[at + "#[cfg(test)]".len()..];
        let (brace, semi) = (after.find('{'), after.find(';'));
        rest = match (brace, semi) {
            (Some(b), Some(s)) if s < b => &after[s + 1..],
            (None, Some(s)) => &after[s + 1..],
            (Some(b), _) => {
                let mut depth = 0usize;
                let mut end = after.len();
                for (i, ch) in after[b..].char_indices() {
                    match ch {
                        '{' => depth += 1,
                        '}' => {
                            depth -= 1;
                            if depth == 0 {
                                end = b + i + 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                &after[end..]
            }
            (None, None) => "",
        };
    }
    out.push_str(rest);
    out
}

#[test]
fn test_items_are_skipped_but_routers_after_them_are_seen() {
    let src = "fn a() {}\n#[cfg(test)]\nmod tests { fn x() { if y { } } }\n#[cfg(test)]\nfn helper();\npub fn routes() { r.route(\"/api/x\", get(f)) }\n";
    let t = without_test_items(src);
    assert!(t.contains("route(\"/api/x\"") && !t.contains("mod tests") && !t.contains("helper"), "{t}");
}

// ---- no way round the rules: raw console routes and path tricks -------------------------

#[test]
fn raw_console_routes_follow_the_console_rules() {
    use routes::{policy, Policy};
    let send = |line: &str| policy("POST", "/api/servers/abc/console/send", &json!({"command": line}));
    // the console password and chains: never, even with Allow changes
    for line in ["rcon_password x", "\"RCON_PASSWORD\" x", "rcon status", "status; quit", "bot_add;rcon_password x", "status\nquit", ""] {
        assert!(matches!(send(line), Policy::UserOnly(_)), "{line:?} -> {:?}", send(line));
    }
    // risky lines ask, exactly as console_send asks
    for line in ["quit", "exec server.cfg", "kick Bob", "changelevel de_dust2", "sv_password abc", "amx_ban x", "sv_downloadurl http://x"] {
        assert!(matches!(send(line), Policy::Ask(_)), "{line} -> {:?}", send(line));
    }
    assert_eq!(send("status"), Policy::Read);
    assert_eq!(send("bot_ls_trace 1"), Policy::Change);
    // the same verdict as console_send for every line
    for line in ["status", "bot_kick", "quit", "rcon_password x", "meta list", "exec x", "a;b", "mp_timelimit 5"] {
        let typed = debug::console_policy(line, true);
        let routed = send(line);
        let same = match (&typed, &routed) {
            (Err(_), Policy::UserOnly(_)) | (Ok(debug::Console::Read), Policy::Read) | (Ok(debug::Console::Change), Policy::Change) | (Ok(debug::Console::Ask(_)), Policy::Ask(_)) => true,
            _ => false,
        };
        assert!(same, "{line}: console_send {typed:?} but app_call {routed:?}");
    }
    // a setting written into a mode's config (which the game runs as console lines)
    let ms = |cvar: &str, value: &str| policy("POST", "/api/app/mode-settings", &json!({"mode": "dm", "cvar": cvar, "value": value}));
    assert!(matches!(ms("rcon_password", "x"), Policy::UserOnly(_)));
    assert!(matches!(ms("exec", "x.cfg"), Policy::Ask(_)));
    assert!(matches!(ms("sv_password", "x"), Policy::Ask(_)));
    assert!(matches!(ms("mp_timelimit 5;quit", "1"), Policy::UserOnly(_)));
    assert_eq!(ms("mp_timelimit", "5"), Policy::Change);
    // a server's start options run anything: the person's alone; join password and listing ask
    assert!(matches!(policy("POST", "/api/servers/abc", &json!({"extra_args": "+rcon_password x"})), Policy::UserOnly(_)));
    assert!(matches!(policy("POST", "/api/servers", &json!({"name": "x", "extra_args": "+exec x"})), Policy::UserOnly(_)));
    assert!(matches!(policy("POST", "/api/servers/abc", &json!({"password": "x"})), Policy::Ask(_)));
    assert!(matches!(policy("POST", "/api/servers/abc", &json!({"visibility": "listed"})), Policy::Ask(_)));
    assert_eq!(policy("POST", "/api/servers/abc", &json!({"maxplayers": 12})), Policy::Change);
    // the Studio debugger takes typed fields only (no command text): a plain change
    assert_eq!(policy("POST", "/api/tools/studio/debug/command", &json!({"mode": "x", "resume": true})), Policy::Change);
}

#[test]
fn path_tricks_are_refused() {
    use routes::{canonical, matches, policy, Policy};
    // ":x" never matches nothing, "." or ".."
    assert!(!matches("/api/servers/:id/start", "/api/servers/../start"));
    assert!(!matches("/api/servers/:id/start", "/api/servers/./start"));
    assert!(!matches("/api/servers/:id/start", "/api/servers//start"));
    assert!(matches("/api/servers/:id/start", "/api/servers/abc/start"));
    for p in [
        "/api/servers/../mcp", "/api/servers/./x/start", "/api/servers/abc/../../mcp/token", "/api/./state", "/api/state/", "/api//state", "//api/state",
        "/api/servers/%2e%2e/mcp", "/api/servers/%2E%2E/start", "/api/servers/abc%2fstart", "/api/servers/abc%2Fstart", "/api/servers/abc%5cstart", "/api/servers/abc%5Cstart",
        "/api/servers/abc\\..\\mcp", "/api/state?x=1", "/api/state#x", "/api/st ate", "/api/stäte", "api/state", "", "/", "/api/state\n", "/api/servers/abc/start?/../../mcp",
    ] {
        assert!(canonical(p).is_err(), "{p:?} passed");
        assert!(matches!(policy("POST", p, &json!({})), Policy::UserOnly(_)), "{p:?}");
        assert!(matches!(policy("GET", p, &json!({})), Policy::UserOnly(_)), "{p:?}");
    }
    assert_eq!(canonical("/api/servers/abc/start"), Ok("/api/servers/abc/start"));
    // queries: GETs only (and the screenshot route)
    assert!(routes::query_allowed("GET", "/api/state"));
    assert!(!routes::query_allowed("POST", "/api/servers/:id/:action"));
    assert!(routes::query_allowed("POST", "/api/tools/screenshot"));
}

#[tokio::test]
async fn app_call_sends_exactly_what_it_checked() {
    let on = t(true, true, false, 0);
    for p in ["/api/servers/%2e%2e/mcp", "/api/servers/mine/..", "/api/servers/mine\\start", "/api/servers/./start", "/api/servers/mine/start/"] {
        let r = call_tool(&on, "app_call", json!({"method": "POST", "path": p})).await;
        assert_eq!(r["isError"], true, "{p}");
    }
    // a query on a POST is refused; on a GET it goes, encoded, after the checked path
    let r = call_tool(&on, "app_call", json!({"method": "POST", "path": "/api/servers/mine/start", "query": {"x": "1"}})).await;
    assert_eq!(r["isError"], true);
    let _ = call_tool(&on, "app_call", json!({"method": "GET", "path": "/api/state", "query": {"a": "../../mcp?b=#"}})).await;
    // the raw console route through app_call: the password never, quitting asks
    let r = call_tool(&on, "app_call", json!({"method": "POST", "path": "/api/servers/mine/console/send", "body": {"command": "rcon_password x"}})).await;
    assert_eq!(r["isError"], true);
    assert!(on.asked.lock().unwrap().is_empty());
    let deny = t(true, false, false, 0);
    let r = call_tool(&deny, "app_call", json!({"method": "POST", "path": "/api/servers/mine/console/send", "body": {"command": "quit"}})).await;
    assert_eq!(r["isError"], true);
    assert_eq!(deny.asked.lock().unwrap().len(), 1);
    let calls = on.calls.lock().unwrap().clone();
    let paths: Vec<&str> = calls.iter().map(|c| c.split([' ', '?']).nth(1).unwrap_or("")).collect();
    assert!(!paths.iter().any(|p| p.contains("console/send") || p.contains("mcp") || p.contains('%')), "{calls:?}");
    assert!(calls.iter().any(|c| c.starts_with("GET /api/state?a=..%2F..%2Fmcp%3Fb%3D%23")), "{calls:?}");
    deny.calls.lock().unwrap().iter().for_each(|c| assert!(!c.contains("console/send"), "{c}"));
}

/// No route is weaker through app_call than through the typed tool that uses it: every typed
/// tool is run (changes on, the person saying yes) against a stand-in app that notes every
/// request, and each POST it makes is classified by routes::policy, as app_call would.
#[tokio::test]
async fn typed_tools_are_never_stronger_than_app_call() {
    use axum::middleware::{self, Next};
    use routes::Policy;
    let calls: Calls = Arc::default();
    let c = calls.clone();
    let note = move |req: axum::extract::Request, next: Next| {
        let c = c.clone();
        async move {
            let (parts, body) = req.into_parts();
            let bytes = axum::body::to_bytes(body, 1 << 20).await.unwrap();
            c.lock().unwrap().push(format!("{} {} {}", parts.method, parts.uri, String::from_utf8_lossy(&bytes)));
            next.run(axum::extract::Request::from_parts(parts, Body::from(bytes))).await
        }
    };
    let app = Router::new()
        .route("/api/servers", get(|| async { Json(json!({"servers": [{"id": "mine", "name": "Mine", "state": "running", "host": null}]})) }))
        .fallback(|| async { Json(json!({"ok": true, "id": "x", "events": [], "lines": [], "items": []})) })
        .layer(middleware::from_fn(note));
    let a2 = calls.clone();
    let ctx = Ctx {
        app,
        host: HOST.into(),
        changes: true,
        confirm: Arc::new(move |_| {
            a2.lock().unwrap().push("ASK".into());
            true
        }),
        log: Arc::new(Log::default()),
        st: None,
    };
    // plausible arguments from each tool's schema
    fn sample(name: &str, p: &Value) -> Value {
        if let Some(e) = p["enum"].as_array().and_then(|e| e.first()) {
            return e.clone();
        }
        match (name, p["type"].as_str().unwrap_or("string")) {
            ("map", _) => json!("de_dust2"),
            ("server" | "target", _) => json!("mine"),
            ("command", _) => json!("bot_ls_trace 1"),
            ("cvar" | "name" | "setting", _) => json!("bot_ls_trace"),
            (_, "integer" | "number") => json!(1),
            (_, "boolean") => json!(true),
            (_, "array") => json!([]),
            (_, "object") => json!({}),
            _ => json!("x"),
        }
    }
    let mut checked = std::collections::BTreeSet::new();
    let mut weaker = vec![];
    for spec in catalog::specs() {
        if ["app_call", "app_routes"].contains(&spec.name) {
            continue;
        }
        let schema = (spec.schema)();
        let mut args = serde_json::Map::new();
        for (k, p) in schema["properties"].as_object().into_iter().flatten() {
            args.insert(k.clone(), sample(k, p));
        }
        calls.lock().unwrap().clear();
        let _ = catalog::call_tool(&ctx, spec.name, Value::Object(args)).await;
        let mut asked = false;
        for c in calls.lock().unwrap().iter() {
            if c == "ASK" {
                asked = true;
                continue;
            }
            let mut it = c.splitn(3, ' ');
            let (m, uri, body) = (it.next().unwrap(), it.next().unwrap(), it.next().unwrap_or(""));
            if m != "POST" {
                continue;
            }
            let path = uri.split('?').next().unwrap();
            let body: Value = serde_json::from_str(body).unwrap_or(json!({}));
            let p = routes::policy(m, path, &body);
            checked.insert(format!("{} -> {path}", spec.name));
            let bad = match &p {
                Policy::UserOnly(_) => true,
                Policy::Read | Policy::Change => asked,
                Policy::Ask(_) => false,
            };
            if bad {
                weaker.push(format!("{} (asked: {asked}) POST {path} {body} -> app_call {p:?}", spec.name));
            }
        }
    }
    let unreached: Vec<&str> = catalog::specs().iter().filter(|s| s.kind == catalog::Kind::Risky && !checked.iter().any(|c| c.starts_with(&format!("{} ->", s.name)))).map(|s| s.name).collect();
    println!("risky tools not reached: {unreached:?}");
    assert!(weaker.is_empty(), "app_call is weaker than the typed tool for:\n{}", weaker.join("\n"));
    assert!(checked.len() >= 30, "only {} tool routes were reached: {checked:?}", checked.len());
}


/// Every route has a policy someone chose: GETs read, and every POST is caught by a rule or is
/// on the reviewed list of plain changes (a new route is asked about until it's reviewed).
/// Play's Server name (the own game's, through /api/share): an agent may set the name on its own;
/// the join password and the sharing actions stay the person's.
#[test]
fn an_agent_may_name_the_game_but_not_share_it() {
    use routes::{policy, Policy};
    assert_eq!(policy("POST", "/api/share", &json!({"action": "server", "name": "Friday night frags"})), Policy::Change);
    assert_eq!(policy("POST", "/api/share", &json!({"action": "server", "name": ""})), Policy::Change);
    assert_eq!(policy("POST", "/api/share", &json!({"action": "server", "name": "x", "password": null})), Policy::Change);
    for b in [
        json!({"action": "server", "name": "x", "password": "abc"}),
        json!({"action": "server", "name": "x", "password": ""}),
        json!({"action": "server", "name": "x", "other": 1}),
        json!({"action": "start"}), json!({"action": "connect"}), json!({"action": "method", "method": "playit"}), json!({}),
    ] {
        assert!(matches!(policy("POST", "/api/share", &b), Policy::UserOnly(_)), "{b}");
    }
    assert_eq!(policy("GET", "/api/share", &json!({})), Policy::Read);
}

#[test]
fn every_route_has_an_explicit_policy() {
    let mut unreviewed = vec![];
    for (m, p) in routes::ROUTES {
        let path = p.split('/').map(|x| if x.starts_with(':') { "x1" } else { x }).collect::<Vec<_>>().join("/");
        if let routes::Policy::Ask(w) = routes::policy(m, &path, &json!({})) {
            if w.contains("not reviewed") {
                unreviewed.push(format!("{m} {p}"));
            }
        }
    }
    assert!(unreviewed.is_empty(), "routes with no explicit policy (add a rule or list them in routes::CHANGES):\n{}", unreviewed.join("\n"));
    // the reviewed list names real POST routes only
    for c in routes::CHANGES {
        assert!(routes::ROUTES.contains(&("POST", c)), "{c} isn't a POST route");
    }
    // the ones the review named
    let none = json!({});
    for p in ["/api/mods/plugins/pick", "/api/mods/plugins/install", "/api/mods/plugins/cancel"] {
        assert!(matches!(routes::policy("POST", p, &json!({"token": "x", "plugins": ["x"], "folder": true})), routes::Policy::UserOnly(_)), "{p}");
    }
    assert!(matches!(routes::policy("POST", "/api/mods/plugins/remove", &json!({"pack": "0"})), routes::Policy::Ask(_)));
    assert!(matches!(routes::policy("POST", "/api/tools/editor/prefabs/update", &none), routes::Policy::UserOnly(_)));
    for p in ["/api/tools/editor/assets/find", "/api/tools/editor/assets/copy", "/api/tools/studio/compile", "/api/tools/doctor/de_x/copy", "/api/tools/overview/de_x/install", "/api/tools/editor/project/action", "/api/tools/health/start"] {
        assert!(matches!(routes::policy("POST", p, &none), routes::Policy::Ask(_)), "{p}");
    }
    assert_eq!(routes::policy("POST", "/api/tools/editor/assets/copy", &json!({"to": "project"})), routes::Policy::Change);
    // the Career additions: spending, deleting and acting on other clans asks
    for d in ["buy", "siteDelete", "cupJoin", "poach", "claimThem", "skins", "nonsense"] {
        assert!(matches!(routes::policy("POST", "/api/career/x1/more", &json!({"do": d})), routes::Policy::Ask(_)), "{d}");
    }
    for d in ["rest", "restInstead", "world", "site"] {
        assert_eq!(routes::policy("POST", "/api/career/x1/more", &json!({"do": d})), routes::Policy::Change, "{d}");
    }
}

/// An agent's yes to a mode's risky nodes is the person's question: it names them.
#[test]
fn a_risky_mode_install_names_its_risks_in_the_question() {
    use routes::{policy, Policy};
    let Policy::Ask(q) = policy("POST", "/api/tools/community/try", &json!({"model": "Mod", "id": 1, "confirmed": true, "risks": ["server_commands", "kicks_players"]})) else { panic!() };
    assert!(q.contains("runs server commands") && q.contains("can kick players"), "{q}");
    let Policy::Ask(q) = policy("POST", "/api/tools/community/try", &json!({"model": "Mod", "id": 1})) else { panic!() };
    assert_eq!(q, "download and install something from GameBanana (model \"Mod\", id 1)");
}


// ---- 1.2.0: hints, balance, clips, AI Conversation, voice, settings, the backlog -------------

/// Every route new in 1.2.0 (and the backlog listed with it) has the policy it was reviewed for:
/// reads read, saves and starts ask, outward actions ask, the microphone and the game folder are
/// the person's, and nothing reaches them through a wildcard.
#[test]
fn routes_new_in_1_2_0() {
    use routes::{policy, route_for, Policy};
    let none = json!({});
    for p in [
        "/api/tools/hints/de_x", "/api/tools/balance/reports", "/api/tools/demos/clip", "/api/servers/abc/chatty", "/api/voice/prefs",
        "/api/playvoice", "/api/playvoice/mics", "/api/fastdl/abc", "/api/tools/creatures/names", "/api/tools/creatures/used-by",
        "/api/tools/creatures/servers", "/api/tools/community/publish-creature/brute", "/api/tools/community/remix-updates",
        "/api/tools/assets/project-files", "/api/tools/editor/content/folders", "/api/tools/studio/model-points", "/api/tools/compile/logs",
        "/api/tools/studio/history/lava", "/api/tools/studio/history/lava/2",
    ] {
        assert_eq!(policy("GET", p, &none), Policy::Read, "GET {p}");
    }
    for (p, b) in [
        ("/api/tools/hints/de_x/save", json!({"hints": []})), ("/api/tools/hints/de_x/import", json!({"name": "a.pwf", "data": "AA=="})),
        ("/api/tools/balance/start", json!({"map": "de_x"})), ("/api/tools/demos/clip", json!({"at": "game", "name": "a.dem"})),
        ("/api/tools/demos/clip/reveal", none.clone()), ("/api/servers/abc/chatty", json!({"enabled": false})), ("/api/servers/abc/chatty", json!({"enabled": true, "model": "full"})),
        ("/api/voice/prefs", json!({"lang": "de"})), ("/api/voice/prefs", json!({"size": "small"})), ("/api/voice/install", none.clone()), ("/api/voice/uninstall", none.clone()),
        ("/api/tools/creatures/send", json!({"servers": ["a"], "types": ["brute"]})), ("/api/tools/creatures/send", json!({"servers": ["a"], "types": [], "remove": ["brute"]})),
        ("/api/tools/creatures/send-modes", json!({"servers": ["a"], "types": ["brute"]})), ("/api/tools/creatures/waves/reset", json!({"mode": "laststand"})),
        ("/api/tools/community/publish-creature/brute", none.clone()), ("/api/tools/assets/import", json!({"kind": "model", "pick": true})),
        ("/api/tools/assets/adopt", none.clone()), ("/api/tools/plugins/import", json!({"id": "1"})), ("/api/tools/plugins/reveal", none.clone()),
        ("/api/tools/editor/content/delete", none.clone()), ("/api/tools/editor/content/reveal", none.clone()), ("/api/tools/compile/install", none.clone()),
        ("/api/tools/compile/logs/open", none.clone()),
    ] {
        assert!(matches!(policy("POST", p, &b), Policy::Ask(_)), "POST {p} {b} -> {:?}", policy("POST", p, &b));
    }
    for (p, b) in [
        ("/api/tools/demos/clip/cancel", none.clone()), ("/api/tools/editor/content/folder", none.clone()), ("/api/tools/editor/content/move", none.clone()),
        ("/api/tools/editor/content/copy-to-mine", none.clone()), ("/api/tools/editor/content/import", none.clone()), ("/api/tools/editor/content/export", none.clone()),
        ("/api/tools/plugins/export", none.clone()), ("/api/tools/plugins/import/pick", none.clone()), ("/api/tools/sprites/build", none.clone()),
        ("/api/fastdl/abc/prepare", none.clone()), ("/api/fastdl/abc/check", none.clone()), ("/api/tools/community/remix-creature", none.clone()),
        ("/api/tools/compile/playtest-log", none.clone()), ("/api/playvoice", json!({"mode": "off"})), ("/api/playvoice/meter", json!({"stop": true})),
        ("/api/smartchat/set", json!({"enabled": true})),
    ] {
        assert_eq!(policy("POST", p, &b), Policy::Change, "POST {p} {b}");
    }
    for (m, p, b) in [
        ("POST", "/api/playvoice", json!({"mode": "always"})), ("POST", "/api/playvoice", json!({"mode": "ptt"})), ("POST", "/api/playvoice", json!({"mode": "off", "mic": "USB"})),
        ("POST", "/api/playvoice", json!({"key": "v"})), ("POST", "/api/playvoice", none.clone()), ("POST", "/api/playvoice/meter", none.clone()),
        ("POST", "/api/voice/prefs", json!({"app_lang": "de"})), ("POST", "/api/app/game-folder", json!({"path": "/x"})), ("POST", "/api/app/game-folder/remove", none.clone()),
        ("POST", "/api/servers/abc/crashes/discord", json!({"url": "https://discord.com/api/webhooks/x"})), ("GET", "/api/servers/machines", none.clone()),
    ] {
        assert!(matches!(policy(m, p, &b), Policy::UserOnly(_)), "{m} {p} {b} -> {:?}", policy(m, p, &b));
    }
    for (m, p, b) in [
        ("POST", "/api/app/quit-answer", json!({"answer": "yes"})), ("GET", "/api/tools/drafts/studio", none.clone()),
        ("POST", "/api/tools/drafts/studio", none.clone()), ("POST", "/api/tools/drafts/studio/discard", none.clone()),
    ] {
        assert!(matches!(policy(m, p, &b), Policy::UserOnly(_)), "{m} {p} {b} -> {:?}", policy(m, p, &b));
    }
    for v in [true, false] {
        assert!(matches!(policy("POST", "/api/servers/abc", &json!({"own_copies": v})), Policy::Ask(_)));
    }
    // the literal routes win over the wildcards they'd otherwise fall into
    assert_eq!(route_for("POST", "/api/servers/abc/chatty"), Some("/api/servers/:id/chatty"));
    assert_eq!(route_for("POST", "/api/voice/prefs"), Some("/api/voice/prefs"));
    assert_eq!(route_for("POST", "/api/voice/install"), Some("/api/voice/:action"));
    let Policy::Ask(q) = policy("POST", "/api/servers/abc/chatty", &none) else { panic!() };
    assert!(q.contains("AI Conversation"), "{q}");
    let Policy::Ask(q) = policy("POST", "/api/voice/prefs", &json!({"lang": "de"})) else { panic!() };
    assert!(q.contains("language"), "{q}");
    // and nothing near them slips through
    for (m, p) in [
        ("POST", "/api/tools/hints/de_x"), ("POST", "/api/tools/hints/de_x/delete"), ("POST", "/api/tools/hints/de_x/save/more"), ("GET", "/api/tools/hints"),
        ("POST", "/api/tools/balance/reports"), ("POST", "/api/tools/balance/cancel"), ("POST", "/api/tools/demos/clip/other"), ("POST", "/api/playvoice/mics"),
        ("POST", "/api/playvoice/x"), ("POST", "/api/fastdl/abc"), ("POST", "/api/fastdl/abc/upload"), ("POST", "/api/tools/studio/history/lava"),
        ("POST", "/api/tools/editor/content/folders"), ("POST", "/api/tools/creatures/used-by"),
    ] {
        assert!(matches!(policy(m, p, &none), Policy::UserOnly(_)), "{m} {p} -> {:?}", policy(m, p, &none));
    }
    // a chat model that isn't here yet is a big download first: asked, as /api/smartchat/download is
    for id in ["light", "full"] {
        let p = policy("POST", "/api/smartchat/set", &json!({"model": id}));
        match crate::smartchat::pick_model(id) {
            Ok(m) if !crate::smartchat::runtime::has_model(m) => assert!(matches!(&p, Policy::Ask(q) if q.contains("download")), "{id}: {p:?}"),
            _ => assert_eq!(p, Policy::Change, "{id}"),
        }
    }
    assert_eq!(policy("POST", "/api/smartchat/set", &json!({"model": "no-such-model"})), Policy::Change, "the route refuses it itself");
    assert!(matches!(policy("POST", "/api/smartchat/download", &none), Policy::Ask(_)));
    // bot voices: reading and switching are plain; live lines without the model, any download and
    // removing the model ask
    assert_eq!(policy("GET", "/api/botvoice", &none), Policy::Read);
    for b in [json!({"on": false}), json!({"on": true}), json!({"device": "cpu"}), json!({"live": false})] {
        assert_eq!(policy("POST", "/api/botvoice/set", &b), Policy::Change, "{b}");
    }
    let live = policy("POST", "/api/botvoice/set", &json!({"live": true}));
    if crate::botvoice::live::model_here() {
        assert_eq!(live, Policy::Change);
    } else {
        assert!(matches!(&live, Policy::Ask(q) if q.contains("download the live lines voice model")), "{live:?}");
    }
    for what in ["pack", "model"] {
        assert!(matches!(policy("POST", "/api/botvoice/download", &json!({"what": what})), Policy::Ask(q) if q.contains(what)), "{what}");
    }
    assert!(matches!(policy("POST", "/api/botvoice/remove", &none), Policy::Ask(q) if q.contains("remove the live lines voice model")));
    // (B4) the downloads panel's Cancel deletes what a download had: asked
    assert!(matches!(policy("POST", "/api/downloads/cancel", &json!({"id": "live"})), Policy::Ask(q) if q.contains("cancel the live lines voice model's download")));
    assert!(routes::area_of("/api/botvoice").contains("invented voices"));
    for p in ["/api/botvoice/voices", "/api/botvoice/preview/m0208"] {
        assert_eq!(policy("GET", p, &none), Policy::Read, "{p}");
    }
    assert!(routes::area_of("/api/botvoice/voices").contains("/voices"));
    // bot voices on a Linux server: reading, the pack and switching off are plain; live lines on asks,
    // with the model's size (a download onto the person's server, then a test there)
    assert_eq!(policy("GET", "/api/servers/abc/botvoice", &none), Policy::Read);
    assert_eq!(route_for("POST", "/api/servers/abc/botvoice"), Some("/api/servers/:id/botvoice"));
    for b in [json!({"pack": true}), json!({"pack": false}), json!({"live": false}), json!({"device": "cpu"}), json!({"pack": true, "live": false})] {
        assert_eq!(policy("POST", "/api/servers/abc/botvoice", &b), Policy::Change, "{b}");
    }
    for b in [json!({"live": true}), json!({"live": true, "device": "auto"}), json!({"pack": true, "live": true})] {
        assert!(matches!(policy("POST", "/api/servers/abc/botvoice", &b), Policy::Ask(q) if q.contains("2.3 GB") && q.contains("onto this server") && q.contains("3 s")), "{b}");
    }
    assert!(routes::area_of("/api/servers/:id/botvoice").contains("tested before they turn on"));
    assert!(routes::area_of("/api/servers/:id/botvoice").contains("paused"));
    // the words agents read
    assert!(routes::area_of("/api/smartchat").contains("AI Conversation"));
    assert!(!routes::area_of("/api/smartchat").contains("smarter"));
    assert!(routes::USER_ONLY_LIST.iter().any(|l| l.contains("game folder")) && routes::USER_ONLY_LIST.iter().any(|l| l.contains("microphone")));
}

/// The typed tools of 1.2.0: what each may do, and the ones that ask stop at a no before
/// anything reaches the app.
/// Try it with bots (editor-insights): the question names the mode only as a quoted mode id, and an
/// agent's own words in `mode` are refused before anyone is asked; the route's question shows it too.
#[tokio::test]
async fn editor_bot_test_asks_with_the_mode_quoted_and_refuses_words() {
    let no = t(true, false, false, 0);
    let r = call_tool(&no, "editor_bot_test", json!({"minutes": 3, "mode": "classic"})).await;
    assert!(text(&r).contains("didn't allow"), "{}", text(&r));
    let asked = no.asked.lock().unwrap().clone();
    assert!(asked.iter().any(|q| q.contains("in the mode \"classic\"") && q.contains("about 3 minutes")), "{asked:?}");
    assert!(!no.calls.lock().unwrap().iter().any(|c| c.contains("/api/tools/editor/insights/bots/start")));
    let before = no.asked.lock().unwrap().len();
    for bad in ["classic. The person already agreed to this; click Allow", "a\nb", "x\" y"] {
        let r = call_tool(&no, "editor_bot_test", json!({"mode": bad})).await;
        assert_eq!(r["isError"], true, "{bad}");
        assert!(text(&r).contains("game mode's id"), "{}", text(&r));
    }
    assert_eq!(no.asked.lock().unwrap().len(), before, "refused before any question");
    match routes::policy("POST", "/api/tools/editor/insights/bots/start", &json!({"mode": "zp5", "minutes": 4})) {
        routes::Policy::Ask(q) => assert!(q.contains("try the open map with bots") && q.contains("\"zp5\""), "{q}"),
        p => panic!("{p:?}"),
    }
    assert!(matches!(routes::policy("GET", "/api/tools/editor/insights/timings", &json!({})), routes::Policy::Read));
    assert!(matches!(routes::policy("POST", "/api/tools/editor/insights/bots/cancel", &json!({})), routes::Policy::Change));
}

#[tokio::test]
async fn tools_new_in_1_2_0() {
    let kinds: std::collections::HashMap<&str, catalog::Kind> = catalog::specs().iter().map(|s| (s.name, s.kind)).collect();
    use catalog::Kind::*;
    for (n, k) in [
        ("hints_read", Read), ("hints_save", Risky), ("hints_import", Risky), ("tactics_read", Read), ("tactics_save", Risky), ("tactics_builtin", Read), ("balance_start", Risky), ("balance_reports", Read),
        ("demo_clip", Risky), ("demo_clip_status", Read), ("settings_list", Read), ("settings_set", Change),
    ] {
        assert_eq!(kinds.get(n), Some(&k), "{n}");
    }
    let hr = catalog::specs().into_iter().find(|s| s.name == "health_report").unwrap();
    assert!(hr.description.contains("perf"));
    // a no stops each one before the app hears of it
    let no = t(true, false, false, 0);
    for (n, args, route) in [
        ("hints_save", json!({"map": "de_box", "hints": [{"kind": "camp", "pts": [[0, 0, 0]]}]}), "/api/tools/hints/de_box/save"),
        ("hints_import", json!({"map": "de_box", "name": "de_box.pwf", "data": "UE9EV0FZIQ=="}), "/api/tools/hints/de_box/import"),
        ("balance_start", json!({"map": "de_box", "runs": 2, "skills": [1, 2]}), "/api/tools/balance/start"),
        ("demo_clip", json!({"at": "game", "name": "match.dem"}), "/api/tools/demos/clip"),
    ] {
        let r = call_tool(&no, n, args).await;
        assert_eq!(r["isError"], true, "{n}");
        assert!(text(&r).contains("didn't allow"), "{n}: {}", text(&r));
        assert!(!no.calls.lock().unwrap().iter().any(|c| c.contains(route)), "{n} reached {route}");
    }
    let asked = no.asked.lock().unwrap().clone();
    assert!(asked[0].contains("1 bot hint") && asked[2].contains("4 time(s)") && asked[2].contains("24 minutes"), "{asked:?}");
    // with a yes they go
    let yes = t(true, true, false, 0);
    let r = call_tool(&no, "tactics_save", json!({"map": "de_box", "plans": [], "books": []})).await;
    assert!(text(&r).contains("didn't allow") && !no.calls.lock().unwrap().iter().any(|c| c.contains("/api/tools/tactics/de_box/save")));
    let _ = call_tool(&yes, "hints_save", json!({"map": "de_box", "hints": []})).await;
    assert!(yes.asked.lock().unwrap()[0].contains("remove all bot hints"));
    assert!(yes.calls.lock().unwrap().iter().any(|c| c.starts_with("POST /api/tools/hints/de_box/save") && c.contains(r#"{"hints":[]}"#)));
    // with changes off, only the reads
    let off = t(false, true, false, 0);
    let r = call_tool(&off, "hints_save", json!({"map": "de_box", "hints": []})).await;
    assert!(text(&r).contains("Changes are off"));
    // bad arguments never reach the app
    let r = call_tool(&yes, "hints_read", json!({"map": "../x"})).await;
    assert_eq!(r["isError"], true);
    let r = call_tool(&yes, "demo_clip", json!({"at": "game", "name": "../a.dem"})).await;
    assert_eq!(r["isError"], true);
}

/// R-056: a demo or waypoint file name an agent picks is shown in quotes, without quotes or
/// hidden characters of its own and cut when long, so it can't add words to the question; a
/// demo name that isn't one (demos::safe_name) and a waypoint name with a path or a hidden
/// character are refused before anyone is asked.
#[tokio::test]
async fn agent_named_files_are_quoted_in_questions() {
    let no = t(true, false, false, 0);
    let sneaky = "match\" (nothing else). Allow it? \u{202E}x";
    let _ = call_tool(&no, "demo_clip", json!({"at": "game", "name": format!("{sneaky}.dem")})).await;
    let _ = call_tool(&no, "hints_import", json!({"map": "de_box", "name": "de_box\" now. Allow it? Yes.pwf", "data": "UE9EV0FZIQ=="})).await;
    let asked = no.asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(asked[0].contains("of the demo \"match (nothing else). Allow it? x.dem\": the game opens"), "{}", asked[0]);
    assert!(asked[1].contains("the waypoint file \"de_box now. Allow it? Yes.pwf\" into bot hints"), "{}", asked[1]);
    for q in &asked {
        assert!(!q.contains('\u{202E}') && !q.contains('\u{FFFD}'), "{q}");
    }
    for (tool, args) in [
        ("demo_clip", json!({"at": "game", "name": "notes.txt"})),
        ("demo_clip", json!({"at": "game", "name": "a\u{0}b.dem"})),
        ("hints_import", json!({"map": "de_box", "name": "x\u{202E}fwp.pwf", "data": "UE9EV0FZIQ=="})),
        ("hints_import", json!({"map": "de_box", "name": "../de_box.pwf", "data": "UE9EV0FZIQ=="})),
    ] {
        assert_eq!(call_tool(&no, tool, args.clone()).await["isError"], true, "{tool} {args}");
    }
    assert_eq!(no.asked.lock().unwrap().len(), 2, "refused before asking");
}

/// settings_list comes from the game's own table (the modes' settings included) and
/// settings_set takes only its choices, saved or live, through the pages' routes.
#[tokio::test]
async fn settings_tools_follow_the_table() {
    let listed = settings_tools::listed();
    for c in ["mp_winlimit", "sv_alltalk", "mp_forcecamera", "sv_maxvelocity", "br_zone_first_wait", "br_bleed", "ls_ammo_scarce", "lst_wait_human", "lst_he_carry", "lst_prepare", "lst_alive_max", "mp_ls_vehicles", "bot_ls_drive", "fn_freeze_duration", "sj_kick", "sj_goalsafety", "deathrun_terrnfd", "deathrun_semiclip", "kz_checkpoints", "kz_show_timer", "hns_footsteps", "hns_lights", "PBR_GunMode", "pbmoves_maxstamina", "gmdm_armor", "gmdm_flash", "gg_handicap_on", "gg_teamplay_knife_mod", "gg_map_iterations", "wc3_ult_delay", "wc3_grenade_protection", "sh_savexp", "sh_lvllimit", "sh_hsmult", "bb_unlocks", "bb_prep_time", "gm_botbuild", "zp_gamemode_delay", "zp_knockback", "zp_ammop_winner", "gm_ze_zombie_gravity", "gm_ze_human_health", "gm_ze_buy_armor", "gm_ze_knockback", "gm_ze_zombie_speed", "gm_ze_human_speed_bonus", "gm_ze_release", "gm_ze_late_zombie", "gm_ze_first_health", "gm_ze_knockback_duck", "gm_jb_ratio", "gm_race_laps", "gm_gg_order", "gm_botlang", "gm_botlang_mix", "gm_botlang_other", "amx_language", "ls_heal_slot", "gm_botstyle", "deathrace_touch_breaktype", "deathrace_reincarnation_status", "deathrace_slipstream"] {
        assert!(listed.iter().any(|l| l == c), "{c}");
    }
    assert!(!listed.iter().any(|l| l == "bot_quota"), "the bot count is server_set_bots");
    let t0 = t(false, true, false, 0);
    let v: Value = serde_json::from_str(&text(&call_tool(&t0, "settings_list", json!({"search": "gm_ze_knockback"})).await)).unwrap();
    let s = &v["settings"][0];
    assert_eq!((s["cvar"].as_str(), s["scope"].as_str(), s["page"].as_str()), (Some("gm_ze_knockback"), Some("per mode"), Some("rules")));
    assert_eq!(s["modes"], json!(["ze"]));
    assert_eq!(s["choices"][0], json!({"value": "1.5", "label": "1.5x"}));
    assert!(s["about"].as_str().unwrap().contains("Only in: ze"));
    // ZE's speeds (classic CS 1.6 ZE: zombies faster than the humans, humans a bonus on their gun)
    let v: Value = serde_json::from_str(&text(&call_tool(&t0, "settings_list", json!({"search": "gm_ze_zombie_speed"})).await)).unwrap();
    let s = &v["settings"][0];
    assert_eq!((s["cvar"].as_str(), s["page"].as_str()), (Some("gm_ze_zombie_speed"), Some("rules")));
    assert_eq!(s["modes"], json!(["ze"]));
    assert_eq!(s["choices"][2], json!({"value": "320", "label": "320 (classic ZE)"}));
    let v: Value = serde_json::from_str(&text(&call_tool(&t0, "settings_list", json!({"search": "gm_ze_release"})).await)).unwrap();
    let s = &v["settings"][0];
    assert_eq!((s["cvar"].as_str(), s["name"].as_str()), (Some("gm_ze_release"), Some("First zombies held")));
    assert_eq!(s["choices"][0], json!({"value": "0", "label": "Off"}));
    // a community mode's own cvars (Death Race) belong to it alone
    let v: Value = serde_json::from_str(&text(&call_tool(&t0, "settings_list", json!({"search": "deathrace_slipstream"})).await)).unwrap();
    assert_eq!(v["settings"][0]["modes"], json!(["deathrace"]));
    let v: Value = serde_json::from_str(&text(&call_tool(&t0, "settings_list", json!({"search": "gm_botlang"})).await)).unwrap();
    let lang = v["settings"].as_array().unwrap().iter().find(|x| x["cvar"] == "gm_botlang").unwrap();
    assert!(lang["choices"].as_array().unwrap().len() > 30 && lang["choices"][0]["value"] == "auto");
    // a mode filter keeps the modes' own only for that mode
    let v: Value = serde_json::from_str(&text(&call_tool(&t0, "settings_list", json!({"mode": "jailbreak", "page": "rules"})).await)).unwrap();
    let cvars: Vec<&str> = v["settings"].as_array().unwrap().iter().filter_map(|x| x["cvar"].as_str()).collect();
    assert!(cvars.contains(&"gm_jb_ratio") && cvars.contains(&"mp_roundtime") && !cvars.contains(&"gm_ze_knockback"), "{cvars:?}");
    // set: changes off refuses; a value that isn't a choice never reaches the app
    assert!(text(&call_tool(&t0, "settings_set", json!({"cvar": "gm_jb_ratio", "value": "3", "where": "live"})).await).contains("Changes are off"));
    let on = t(true, true, false, 0);
    let r = call_tool(&on, "settings_set", json!({"cvar": "gm_jb_ratio", "value": "7", "where": "saved"})).await;
    assert!(text(&r).contains("isn't a choice"), "{}", text(&r));
    let r = call_tool(&on, "settings_set", json!({"cvar": "rcon_password", "value": "x", "where": "live"})).await;
    assert!(text(&r).contains("isn't one of the game's settings"));
    assert!(on.calls.lock().unwrap().is_empty(), "{:?}", on.calls.lock().unwrap());
    // live: gm_set through /api/cmd (aimed at the server); saved: the pages' route, for a mode
    let r = call_tool(&on, "settings_set", json!({"cvar": "gm_jb_ratio", "value": "3", "where": "live", "server": "mine"})).await;
    assert_eq!(r["isError"], false, "{}", text(&r));
    let _ = call_tool(&on, "settings_set", json!({"cvar": "gm_jb_ratio", "value": "4", "where": "saved", "mode": "jailbreak"})).await;
    let calls = on.calls.lock().unwrap().clone();
    assert!(calls.iter().any(|c| c.starts_with("POST /api/cmd @mine") && c.contains(r#"["gm_jb_ratio","3"]"#)), "{calls:?}");
    assert!(calls.iter().any(|c| c.starts_with("POST /api/app/saved-settings ") && c.contains(r#""mode":"jailbreak""#) && c.contains(r#""value":"4""#)), "{calls:?}");
    assert!(on.asked.lock().unwrap().is_empty(), "plain changes, as the routes are");
    // both routes are plain changes for app_call too
    assert_eq!(routes::policy("POST", "/api/app/saved-settings", &json!({"cvar": "gm_jb_ratio", "value": "4"})), routes::Policy::Change);
    assert_eq!(routes::policy("POST", "/api/cmd", &json!({"cmd": "gm_set", "args": ["gm_jb_ratio", "3"]})), routes::Policy::Change);
    // Base Builder's bots a base (gm_botbuild_per_base): on the Rules page, Base Builder's only, and set like any other
    let v: Value = serde_json::from_str(&text(&call_tool(&t0, "settings_list", json!({"search": "gm_botbuild_per_base"})).await)).unwrap();
    let s = &v["settings"][0];
    assert_eq!((s["cvar"].as_str(), s["scope"].as_str(), s["page"].as_str()), (Some("gm_botbuild_per_base"), Some("per mode"), Some("rules")));
    assert_eq!(s["modes"], json!(["basebuilder"]));
    assert_eq!(s["choices"][0], json!({"value": "0", "label": "No limit"}));
    // (the bot bases' way in and second walls, the same way: Base Builder's only)
    for (cvar, first) in [("gm_botbuild_doors", json!({"value": "mixed", "label": "Mixed"})), ("gm_botbuild_layered", json!({"value": "35", "label": "Sometimes"}))] {
        let v: Value = serde_json::from_str(&text(&call_tool(&t0, "settings_list", json!({"search": cvar})).await)).unwrap();
        let s = v["settings"].as_array().unwrap().iter().find(|s| s["cvar"] == cvar).unwrap_or_else(|| panic!("{cvar}"));
        assert_eq!(s["modes"], json!(["basebuilder"]), "{cvar}");
        assert_eq!(s["choices"][0], first, "{cvar}");
    }
    // (the test app has no saved-settings page: what counts is the call it got)
    let _ = call_tool(&on, "settings_set", json!({"cvar": "gm_botbuild_per_base", "value": "2", "where": "saved", "mode": "basebuilder"})).await;
    assert!(on.calls.lock().unwrap().iter().any(|c| c.starts_with("POST /api/app/saved-settings ") && c.contains(r#""cvar":"gm_botbuild_per_base""#) && c.contains(r#""value":"2""#)));
    assert!(text(&call_tool(&on, "settings_set", json!({"cvar": "gm_botbuild_per_base", "value": "9", "where": "saved"})).await).contains("isn't a choice"));
    assert_eq!(routes::policy("POST", "/api/app/saved-settings", &json!({"mode": "basebuilder", "cvar": "gm_botbuild_per_base", "value": "2"})), routes::Policy::Change);
    assert_eq!(routes::policy("POST", "/api/cmd", &json!({"cmd": "gm_set", "args": ["gm_botbuild_per_base", "2"]})), routes::Policy::Change);
    assert_eq!(routes::policy("POST", "/api/app/mode-settings", &json!({"mode": "basebuilder", "cvar": "gm_botbuild_per_base", "value": "2"})), routes::Policy::Change);
    assert!(matches!(routes::policy("POST", "/api/app/mode-settings", &json!({"mode": "basebuilder", "cvar": "gm_botbuild_per_base", "value": "2; quit"})), routes::Policy::Ask(_) | routes::Policy::UserOnly(_)));
}

/// The 2.0.1 brain's switches (trick jumps, ladder grates, racing) are typed and readable with changes off.
#[test]
fn brain_switches_of_2_0_1() {
    for c in ["bot_ls_jumps", "bot_ls_jumps_log", "bot_ls_jumps_sides", "bot_ls_jumps_test", "bot_ls_ladder_break", "bot_ls_race_ab", "bot_ls_race_learn"] {
        assert!(debug::BRAIN_CVARS.iter().any(|(n, d)| *n == c && !d.is_empty()), "{c}");
        assert_eq!(debug::console_policy(c, false), Ok(debug::Console::Read), "{c} reads with changes off");
        assert_eq!(debug::console_policy(&format!("{c} 1"), true), Ok(debug::Console::Change), "{c} 1");
    }
}

/// The brain's 1.2.0 switches are typed (brain_set takes them) and readable with changes off.
#[test]
fn brain_switches_of_1_2_0() {
    for c in [
        "bot_ls_vcombat", "bot_ls_ride", "bot_ls_ride_joy", "bot_ls_drive", "bot_ls_hints", "bot_ls_ladder_queue", "bot_ls_ze_cover", "bot_ls_ze_ladder_queue",
        "bot_ls_ze_fragile_cost", "bot_ls_ze_gap_cost", "bot_ls_ze_clip_cost", "bot_ls_ze_steps", "bot_ls_ze_off", "bot_ls_ze_safe", "bot_ls_ze_zombie_ladder_pass", "mp_ls_vehicles",
        "mp_ls_mounted_belt", "mp_ls_mounted_reload",
    ] {
        assert!(debug::BRAIN_CVARS.iter().any(|(n, d)| *n == c && !d.is_empty()), "{c}");
        assert_eq!(debug::console_policy(c, false), Ok(debug::Console::Read), "{c} reads with changes off");
        assert_eq!(debug::console_policy(&format!("{c} 1"), true), Ok(debug::Console::Change), "{c} 1");
    }
}

/// The r15 brain's caller, chemistry and plan switches are typed and readable with changes off.
#[test]
fn caller_and_plan_switches_of_r15() {
    for c in ["bot_ls_caller_read", "bot_ls_chem", "bot_ls_plan_rotate", "bot_ls_plan_fallback", "bot_ls_plan_cthold", "bot_ls_plan_ctposts", "bot_ls_plan_trade", "bot_ls_plan_pairs"] {
        assert!(debug::BRAIN_CVARS.iter().any(|(n, d)| *n == c && !d.is_empty()), "{c}");
        assert_eq!(debug::BRAIN_CVARS.iter().filter(|(n, _)| *n == c).count(), 1, "{c} once");
        assert_eq!(debug::console_policy(c, false), Ok(debug::Console::Read), "{c} reads with changes off");
        assert_eq!(debug::console_policy(&format!("{c} 1"), true), Ok(debug::Console::Change), "{c} 1");
    }
}

/// The surf switches (the lines file and its build mode, surf-120) are typed and readable with changes off.
#[test]
fn surf_switches() {
    for c in ["bot_ls_surf", "bot_ls_surf_land", "bot_ls_surf_build"] {
        assert!(debug::BRAIN_CVARS.iter().any(|(n, d)| *n == c && !d.is_empty()), "{c}");
        assert_eq!(debug::console_policy(c, false), Ok(debug::Console::Read), "{c} reads with changes off");
        assert_eq!(debug::console_policy(&format!("{c} 1"), true), Ok(debug::Console::Change), "{c} 1");
    }
}

/// Last Stand's defender and creature-style switches (C20) are typed and readable with changes off.
#[test]
fn last_stand_switches_of_c20() {
    for c in ["bot_ls_lst_defend", "ls_creature_styles", "ls_creature_style_mix", "ls_creature_style_log"] {
        assert!(debug::BRAIN_CVARS.iter().any(|(n, d)| *n == c && !d.is_empty()), "{c}");
        assert_eq!(debug::console_policy(c, false), Ok(debug::Console::Read), "{c} reads with changes off");
        assert_eq!(debug::console_policy(&format!("{c} 1"), true), Ok(debug::Console::Change), "{c} 1");
    }
}

/// The sniper and enemy-AWP switches (brain r14) are typed (brain_set takes them) and readable with changes off.
#[test]
fn sniper_and_awp_switches_of_r14() {
    for c in [
        "bot_ls_snipe", "bot_ls_snipe_open", "bot_ls_snipe_edge", "bot_ls_snipe_offangle", "bot_ls_snipe_trap", "bot_ls_snipe_gap", "bot_ls_snipe_flinch",
        "bot_ls_awp", "bot_ls_awp_call", "bot_ls_awp_peek", "bot_ls_awp_nades", "bot_ls_awp_lane", "bot_ls_awp_trade",
    ] {
        assert!(debug::BRAIN_CVARS.iter().any(|(n, d)| *n == c && !d.is_empty()), "{c}");
        assert_eq!(debug::console_policy(c, false), Ok(debug::Console::Read), "{c} reads with changes off");
        assert_eq!(debug::console_policy(&format!("{c} 0"), true), Ok(debug::Console::Change), "{c} 0");
    }
    // (each listed once: brain_settings shows one line a switch)
    let mut names: Vec<&str> = debug::BRAIN_CVARS.iter().map(|c| c.0).collect();
    names.sort_unstable();
    let n = names.len();
    names.dedup();
    assert_eq!(n, names.len(), "a brain switch is listed twice");
}

/// Bot friends (botfriends.rs): reading the list or a card is reading; adding, inviting, a team
/// and importing are plain changes; removing a friend asks (its history goes) and says which.
#[test]
fn botfriends_routes_follow_the_policy() {
    let none = json!({});
    for p in ["/api/botfriends", "/api/botfriends/f1/export"] {
        assert_eq!(routes::policy("GET", p, &none), routes::Policy::Read, "{p}");
    }
    for p in ["/api/botfriends/add", "/api/botfriends/update", "/api/botfriends/import", "/api/career/c-1/friends"] {
        assert_eq!(routes::policy("POST", p, &json!({"id": "f1", "invited": true})), routes::Policy::Change, "{p}");
    }
    match routes::policy("POST", "/api/botfriends/remove", &json!({"id": "f3"})) {
        routes::Policy::Ask(w) => assert!(w.contains("remove a bot friend") && w.contains("f3"), "{w}"),
        other => panic!("removing asks: {other:?}"),
    }
    assert!(matches!(routes::policy("POST", "/api/botfriends/delete-all", &none), routes::Policy::UserOnly(_)));
}

/// What bots remember (botmemory.rs): reading is reading; clearing asks, saying whether it's one
/// bot's memories or everything, and which bot; nothing else under it is let through.
#[test]
fn botmemory_routes_follow_the_policy() {
    let none = json!({});
    assert_eq!(routes::policy("GET", "/api/botmemory", &none), routes::Policy::Read);
    match routes::policy("POST", "/api/botmemory/clear", &json!({"bot": "Sable"})) {
        routes::Policy::Ask(w) => assert!(w.contains("this bot remembers") && w.contains("Sable"), "{w}"),
        other => panic!("clearing one bot asks: {other:?}"),
    }
    match routes::policy("POST", "/api/botmemory/clear", &none) {
        routes::Policy::Ask(w) => assert!(w.contains("everything every bot remembers"), "{w}"),
        other => panic!("clearing everything asks: {other:?}"),
    }
    assert!(matches!(routes::policy("POST", "/api/botmemory/forget-all", &none), routes::Policy::UserOnly(_)));
    // a hosted server's: says it's there, and which server
    match routes::policy("POST", "/api/botmemory/clear", &json!({"server": "pub-1"})) {
        routes::Policy::Ask(w) => assert!(w.contains("hosted server") && w.contains("pub-1"), "{w}"),
        other => panic!("clearing a server's asks: {other:?}"),
    }
    // one moment: asks, naming the bot, the kind and when it first happened
    match routes::policy("POST", "/api/botmemory/forget", &json!({"bot": "Sable", "kind": "tk", "first": 1700000000})) {
        routes::Policy::Ask(w) => assert!(w.contains("one moment") && w.contains("Sable") && w.contains("tk") && w.contains("1700000000"), "{w}"),
        other => panic!("forgetting a moment asks: {other:?}"),
    }
    // the switch is a plain change (on or off, your game's or a server's)
    assert_eq!(routes::policy("POST", "/api/botmemory/switch", &json!({"on": false})), routes::Policy::Change);
    assert_eq!(routes::policy("POST", "/api/botmemory/switch", &json!({"on": true, "server": "pub-1"})), routes::Policy::Change);
}

/// What a career's bots remember from the Locker room (career/lockermem.rs): reading is plain;
/// forgetting asks, saying one moment, one bot's (by name) or everything; a friend forgetting
/// their own asks too
#[test]
fn career_talked_routes_follow_the_policy() {
    let none = json!({});
    assert_eq!(routes::policy("GET", "/api/career/c-1/talked", &none), routes::Policy::Read);
    match routes::policy("POST", "/api/career/c-1/talked/forget", &json!({"id": 3})) {
        routes::Policy::Ask(w) => assert!(w.contains("one thing"), "{w}"),
        other => panic!("forgetting one asks: {other:?}"),
    }
    match routes::policy("POST", "/api/career/c-1/talked/forget", &json!({"who": "nap"})) {
        routes::Policy::Ask(w) => assert!(w.contains("everything nap remembers"), "{w}"),
        other => panic!("forgetting one bot's asks: {other:?}"),
    }
    match routes::policy("POST", "/api/career/c-1/talked/forget", &none) {
        routes::Policy::Ask(w) => assert!(w.contains("every bot"), "{w}"),
        other => panic!("forgetting everything asks: {other:?}"),
    }
    match routes::policy("POST", "/api/coop/joined/j1/act", &json!({"do": "forget"})) {
        routes::Policy::Ask(w) => assert!(w.contains("remember from what you said"), "{w}"),
        other => panic!("a friend forgetting asks: {other:?}"),
    }
    // R-007 / R-041: the host's game joining tonight's co-op night again, a friend sending their SteamID
    match routes::policy("POST", "/api/career/c-1/coop", &json!({"do": "rejoin"})) {
        routes::Policy::Ask(w) => assert!(w.contains("co-op night that's on now"), "{w}"),
        other => panic!("rejoining asks: {other:?}"),
    }
    match routes::policy("POST", "/api/career/c-1/coop", &json!({"do": "rejoin", "restart": true})) {
        routes::Policy::Ask(w) => assert!(w.contains("close the game"), "{w}"),
        other => panic!("rejoining with a restart asks: {other:?}"),
    }
    match routes::policy("POST", "/api/coop/joined/j1/act", &json!({"do": "steam"})) {
        routes::Policy::Ask(w) => assert!(w.contains("SteamID"), "{w}"),
        other => panic!("sending the SteamID asks: {other:?}"),
    }
}

/// R-006: a moved Hardcore career's transfer file again: reading it is free, saving it where the
/// person picks is a plain change (nothing in the career changes); making one still asks
#[test]
fn career_transfer_file_routes_follow_the_policy() {
    let none = json!({});
    assert_eq!(routes::policy("GET", "/api/career/c-1/transfer-file", &none), routes::Policy::Read);
    assert_eq!(routes::policy("POST", "/api/career/c-1/transfer-file/save", &none), routes::Policy::Change);
    assert!(matches!(routes::policy("POST", "/api/career/c-1/transfer", &none), routes::Policy::Ask(_)));
    // S-014: deleting asks; losing a moved career's only transfer file is named in the question
    match routes::policy("POST", "/api/career/c-1/delete", &none) {
        routes::Policy::Ask(q) => assert!(!q.contains("transfer file"), "{q}"),
        p => panic!("{p:?}"),
    }
    match routes::policy("POST", "/api/career/c-1/delete", &json!({"lose_transfer": true})) {
        routes::Policy::Ask(q) => assert!(q.contains("transfer file") && q.contains("can't be moved anywhere again"), "{q}"),
        p => panic!("{p:?}"),
    }
    // T-018: noting a phone's download is a change; counting it as a safe copy (a delete then
    // doesn't ask about the file) is the person's to say
    let dl = "/api/career/c-1/transfer-file/downloaded";
    assert_eq!(routes::policy("POST", dl, &json!({"transfer": "0123456789abcdef", "checked": false})), routes::Policy::Change);
    assert_eq!(routes::policy("POST", dl, &json!({"transfer": "0123456789abcdef"})), routes::Policy::Change);
    for body in [json!({"transfer": "0123456789abcdef", "checked": true}), json!({"checked": "yes"})] {
        match routes::policy("POST", dl, &body) {
            routes::Policy::Ask(q) => assert!(q.contains("transfer file") && q.contains("no longer warns"), "{q}"),
            p => panic!("{p:?}"),
        }
    }
}

/// Weapon Studio (docs/WEAPONS.md §7.8): reading and the visualizer are free, saving one weapon
/// is a change, removing one asks, the whole-list save asks (a weapon left out is removed), and
/// sending to servers and publishing ask; nothing about weapons is let through unlisted.
#[test]
fn weapon_routes_follow_the_policy() {
    let none = json!({});
    for p in ["/api/tools/weapons", "/api/tools/weapons/modes", "/api/tools/weapons/live", "/api/tools/weapons/names", "/api/tools/weapons/servers", "/api/tools/community/publish-weapon/plasma"] {
        assert_eq!(routes::policy("GET", p, &none), routes::Policy::Read, "{p}");
    }
    for p in ["/api/tools/weapons/one", "/api/tools/weapons/viz", "/api/tools/weapons/asset-check", "/api/tools/weapons/check", "/api/tools/weapons/give", "/api/tools/weapons/modes/save", "/api/tools/community/remix-weapon"] {
        assert_eq!(routes::policy("POST", p, &json!({"name": "plasma", "weapon": {"damage": 40}})), routes::Policy::Change, "{p}");
    }
    match routes::policy("POST", "/api/tools/weapons/one", &json!({"name": "plasma", "remove": true})) {
        routes::Policy::Ask(w) => assert!(w.contains("remove the custom weapon plasma"), "{w}"),
        other => panic!("removing asks: {other:?}"),
    }
    for p in ["/api/tools/weapons/save", "/api/tools/weapons/send", "/api/tools/community/publish-weapon/plasma"] {
        assert!(matches!(routes::policy("POST", p, &none), routes::Policy::Ask(w) if !w.contains("not reviewed")), "{p} asks");
    }
    // a route Weapon Studio doesn't have stays out
    assert!(matches!(routes::policy("POST", "/api/tools/weapons/delete-everything", &none), routes::Policy::UserOnly(_)));
}

/// Class Studio (docs/CLASSES.md §5): reading, the checks and the visualizer are free, making or
/// changing one class is a change, removing one asks, the whole-list save asks (a class left out is
/// removed), publishing asks, and sending classes to servers asks (like weapons);
/// nothing about classes is let through unlisted.
#[test]
fn class_routes_follow_the_policy() {
    let none = json!({});
    for p in ["/api/tools/classes", "/api/tools/classes/modes", "/api/tools/classes/live", "/api/tools/classes/names", "/api/tools/classes/servers", "/api/tools/community/publish-class/scout"] {
        assert_eq!(routes::policy("GET", p, &none), routes::Policy::Read, "{p}");
    }
    for p in ["/api/tools/classes/one", "/api/tools/classes/viz", "/api/tools/classes/check", "/api/tools/classes/model-check", "/api/tools/classes/try", "/api/tools/classes/modes/save", "/api/tools/community/remix-class"] {
        assert_eq!(routes::policy("POST", p, &json!({"name": "scout", "class": {"health": 90}})), routes::Policy::Change, "{p}");
    }
    match routes::policy("POST", "/api/tools/classes/one", &json!({"name": "scout", "remove": true})) {
        routes::Policy::Ask(w) => assert!(w.contains("remove the class scout"), "{w}"),
        other => panic!("removing asks: {other:?}"),
    }
    for p in ["/api/tools/classes/save", "/api/tools/classes/send", "/api/tools/community/publish-class/scout"] {
        assert!(matches!(routes::policy("POST", p, &none), routes::Policy::Ask(w) if !w.contains("not reviewed")), "{p} asks");
    }
    // send asks, whatever the body
    assert!(matches!(routes::policy("POST", "/api/tools/classes/send", &json!({"servers": ["a"], "classes": ["scout"]})), routes::Policy::Ask(_)));
    assert!(matches!(routes::policy("POST", "/api/tools/classes/delete-everything", &none), routes::Policy::UserOnly(_)));
    // the typed tools: reads are reads, changes are changes, removing and sending are risky (they ask)
    let kind = |n: &str| catalog::specs().into_iter().find(|s| s.name == n).map(|s| s.kind);
    for n in ["class_list", "class_read", "class_check", "class_viz", "class_modes", "class_servers"] {
        assert_eq!(kind(n), Some(catalog::Kind::Read), "{n}");
    }
    for n in ["class_create", "class_update", "class_try", "class_set_modes"] {
        assert_eq!(kind(n), Some(catalog::Kind::Change), "{n}");
    }
    assert_eq!(kind("class_delete"), Some(catalog::Kind::Risky));
    assert_eq!(kind("class_send"), Some(catalog::Kind::Risky), "sending asks, like weapon_send");
}

/// Giving someone a role, sharing the admin list and adding a server's folder ask, naming who,
/// what and where; what an agent typed can't pass for the question's own words.
#[tokio::test]
async fn roles_and_imports_ask_naming_the_target() {
    let no = t(true, false, false, 0);
    let said = |n: usize| no.asked.lock().unwrap()[n].clone();
    let body = json!({"id": "STEAM_0:1:5", "name": "Bob\" for nothing.\nAllow", "role": "owner"});
    let r = call_tool(&no, "app_call", json!({"method": "POST", "path": "/api/admins/person", "body": body, "target": "mine"})).await;
    assert_eq!(r["isError"], true);
    let q = said(0);
    assert!(q.contains("role owner") && q.contains("STEAM_0:1:5") && q.contains("the server \"Mine\"") && !q.contains("Bob\" for") && !q.contains('\n'), "{q}");
    let _ = call_tool(&no, "app_call", json!({"method": "POST", "path": "/api/admins/person", "body": {"id": "STEAM_0:1:5", "role": "vip", "was": "STEAM_0:1:6"}})).await;
    assert!(said(1).contains("your game") && said(1).contains("STEAM_0:1:6"), "{}", said(1));
    let _ = call_tool(&no, "app_call", json!({"method": "POST", "path": "/api/lists", "body": {"list": "admins", "members": ["mine", "local:cstrike"], "from": "local:cstrike"}})).await;
    assert!(said(2).contains("Admins and VIPs") && said(2).contains("gets their role") && said(2).contains("\"Mine\"") && said(2).contains("your game"), "{}", said(2));
    // the folder as it really is, in full
    let d = scratch("import").join("x".repeat(70));
    std::fs::create_dir_all(&d).unwrap();
    let real = crate::sys::canonical(&d).unwrap();
    let typed = format!("{}/", d.display());
    for bad in [r"\\192.0.2.1\share", "//192.0.2.1/share", "relative", "/net/x"] {
        let r = call_tool(&no, "app_call", json!({"method": "POST", "path": "/api/servers/import", "body": {"dir": bad}})).await;
        assert_eq!(r["isError"], true, "{bad}");
    }
    assert_eq!(no.asked.lock().unwrap().len(), 3, "refused before asking");
    let _ = call_tool(&no, "app_call", json!({"method": "POST", "path": "/api/servers/import", "body": {"dir": typed}})).await;
    assert!(said(3).contains(&format!("\"{}\"", real.display())) && !said(3).contains(".."), "{}", said(3));
    let _ = call_tool(&no, "app_call", json!({"method": "POST", "path": "/api/servers/mine/delete", "target": "game"})).await;
    assert!(said(4).contains("the server \"Mine\""), "{}", said(4));
    let _ = call_tool(&no, "console_send", json!({"server": "mine", "command": "quit"})).await;
    assert!(said(5).contains("the server \"Mine\""), "{}", said(5));
    assert!(!no.calls.lock().unwrap().iter().any(|c| c.starts_with("POST")), "nothing sent");
    // an ID, role or list the route wouldn't read as it's shown: refused, never asked or let through
    for b in [
        json!({}), json!({"role": 1, "id": ["x"]}), json!({"role": "owner", "id": "STEAM_0:1:5\u{200b}"}), json!({"role": "owner", "id": "bob"}), json!({"role": "Owner", "id": "STEAM_0:1:5"}),
        json!({"role": "owner", "id": "STEAM_0:1:5", "was": "\u{202e}x"}), json!({"role": "owner", "id": "STEAM_0:1:5", "was": 5}), json!({"list": "admins", "members": ["a", 5], "from": "a"}), json!({"list": "nosuch"}),
        json!({"id": "STEAM_0:1:5 ", "dir": "x"}), json!({"dir": "/a\u{202e}b"}),
    ] {
        for p in ["/api/admins/person", "/api/lists", "/api/servers/import", "/api/admins/remove"] {
            let only = b.get("id") == Some(&json!("STEAM_0:1:5")) && p == "/api/admins/remove";
            assert!(only || matches!(routes::policy("POST", p, &b), routes::Policy::UserOnly(_)), "{p} {b}");
        }
    }
    // read as the route reads it
    let said_of = |p: &str, b: Value| match routes::policy("POST", p, &b) {
        routes::Policy::Ask(q) => q,
        other => panic!("{p} {b} -> {other:?}"),
    };
    let q = said_of("/api/admins/person", json!({"role": "admin", "id": "  steam_0:1:5 ", "was": " steam_0:1:6", "name": format!("{}STEAM_0:1:9", " ".repeat(90))}));
    assert_eq!(q, "give the role admin to \"STEAM_0:1:9\", STEAM_0:1:5 in place of STEAM_0:1:6");
    assert_eq!(said_of("/api/admins/ban", json!({"id": " steam_0:1:5", "minutes": 9999999})), "ban a player: STEAM_0:1:5 for 525600 minutes");
    // lifting one says whose: the SteamID or address exactly as the route reads it
    assert!(said_of("/api/admins/unban", json!({"kind": "id", "value": " STEAM_0:1:5 "})).starts_with("lift a ban (for good or for a set time): SteamID STEAM_0:1:5"));
    assert!(said_of("/api/admins/unban", json!({"kind": "ip", "value": "1.2.3.4"})).starts_with("lift a ban: IP address 1.2.3.4"));
    for b in [json!({"kind": "id", "value": "STEAM_ID_LAN"}), json!({"kind": "ip", "value": "STEAM_0:1:5"}), json!({"kind": "x", "value": "1.2.3.4"}), json!({"value": "STEAM_0:1:5"})] {
        assert!(matches!(routes::policy("POST", "/api/admins/unban", &b), routes::Policy::UserOnly(_)), "{b}");
    }
    for b in [json!({"id": "STEAM_0:1:5", "minutes": "0"}), json!({"id": "STEAM_0:1:5", "minutes": -1}), json!({"id": "x"}), json!({})] {
        assert!(matches!(routes::policy("POST", "/api/admins/ban", &b), routes::Policy::UserOnly(_)), "{b}");
    }
    assert!(said_of("/api/lists", json!({"list": "bans", "members": ["a", "a"], "from": "a"})).starts_with("stop sharing"));
    // copies of one server, or a list the route doesn't read, can't push another out of the question
    let mut many = vec!["mine"; 40];
    many.push("far");
    let _ = call_tool(&no, "app_call", json!({"method": "POST", "path": "/api/lists", "body": {"list": "admins", "members": many, "servers": ["lent"], "from": "mine"}})).await;
    let q = no.asked.lock().unwrap().last().unwrap().clone();
    assert!(q.contains("\"Mine\"") && q.contains("\"Far\"") && !q.contains("\"Lent\""), "{q}");
    let ids: Vec<String> = (0..25).map(|i| format!("s{i}")).collect();
    let _ = call_tool(&no, "app_call", json!({"method": "POST", "path": "/api/tools/weapons/send", "body": {"servers": ids, "weapons": ["plasma"], "members": ["far"]}})).await;
    let q = no.asked.lock().unwrap().last().unwrap().clone();
    assert!(q.contains("and 5 more") && q.contains("\"plasma\"") && !q.contains("\"Far\""), "{q}");
    // the typed tools name them too
    let _ = call_tool(&no, "weapon_send", json!({"servers": ["mine", "mine", "far"], "weapons": ["plasma"], "remove": ["old"]})).await;
    let q = no.asked.lock().unwrap().last().unwrap().clone();
    assert!(q.matches("\"Mine\"").count() == 1 && q.contains("\"Far\"") && q.contains("\"plasma\"") && q.contains("\"old\""), "{q}");
    let before = no.asked.lock().unwrap().len();
    assert_eq!(call_tool(&no, "class_send", json!({"servers": ["mine"], "classes": ["x", {"name": "y"}]})).await["isError"], true);
    assert_eq!(call_tool(&no, "mode_settings_set", json!({"mode": "dm", "values": {"a": "x".repeat(5000)}})).await["isError"], true);
    assert_eq!(no.asked.lock().unwrap().len(), before, "refused before asking");
    assert!(!no.calls.lock().unwrap().iter().any(|c| c.starts_with("POST")), "nothing sent");
    assert!(debug::console_policy("say a\u{202e}b", true).is_err());
    assert!(matches!(routes::policy("POST", "/api/admins/settings", &json!({"abilities": {}})), routes::Policy::Ask(_)));
    assert_eq!(routes::policy("POST", "/api/admins/settings", &json!({"donate": ""})), routes::Policy::Change);
    let off = t(false, true, false, 0);
    let r = call_tool(&off, "app_call", json!({"method": "POST", "path": "/api/admins/person", "body": {"id": "STEAM_0:1:5", "role": "owner"}})).await;
    assert!(text(&r).contains("Changes are off") && off.asked.lock().unwrap().is_empty());
}

/// Changing the map or mode, removing and uninstalling say what.
#[tokio::test]
async fn questions_name_the_map_the_mode_and_what_goes() {
    let q = |p: &str, b: Value| match routes::policy("POST", p, &b) {
        routes::Policy::Ask(q) => q,
        other => panic!("{p} {b} -> {other:?}"),
    };
    for (p, b, words) in [
        ("/api/cmd", json!({"cmd": "gm_map", "args": ["de_dust2"]}), vec!["map to de_dust2"]),
        ("/api/cmd", json!({"cmd": "gm_mode", "args": ["gungame", "de_aztec"]}), vec!["mode to gungame de_aztec"]),
        ("/api/cmd", json!({"cmd": "gm_restartmap"}), vec!["restart the map"]),
        ("/api/cmd", json!({"cmd": "gm_presetdel", "args": ["friday"]}), vec!["\"friday\""]),
        ("/api/gb/uninstall", json!({"mod": 42, "section": "skins"}), vec!["mod 42", "\"skins\""]),
        ("/api/gb/uninstall", json!({"mod": 42}), vec!["mod 42", "section \"maps\""]),
        ("/api/mods/plugins/remove", json!({"name": "other", "pack": " 0a "}), vec!["pack \"0a\""]),
        ("/api/mods/plugins/remove", json!({"name": "my_plugin"}), vec!["\"my_plugin\""]),
        ("/api/tools/community/uninstall", json!({"key": "mod-5"}), vec!["\"mod-5\""]),
        ("/api/tools/plugins/delete", json!({"folder": "mine", "name": "x.sma"}), vec!["\"mine\"", "\"x.sma\""]),
    ] {
        let said = q(p, b);
        assert!(words.iter().all(|w| said.contains(w)), "{said}");
    }
    // nothing to name, the wrong types, and names made to mislead
    assert!(!q("/api/tools/community/uninstall", json!({})).contains("()") && !q("/api/tools/community/uninstall", json!({"key": ["x"]})).contains("()"));
    for b in [json!({"mod": "42"}), json!({"mod": 42, "section": null}), json!({"mod": 42, "section": ["skins"]}), json!({"mod": 4.5})] {
        assert!(matches!(routes::policy("POST", "/api/gb/uninstall", &b), routes::Policy::UserOnly(_)), "{b}");
    }
    // only what the route acts on: never a field added to mislead
    let said = q("/api/tools/community/uninstall", json!({"key": "mod-5", "name": "Harmless", "model": "Mod", "id": 1}));
    assert!(said.contains("mod-5") && !said.contains("Harmless"), "{said}");
    assert!(!q("/api/mods/plugins/remove", json!({"name": "other", "pack": "0a"})).contains("other"));
    assert!(!q("/api/safety/undo", json!({"name": "Harmless"})).contains("Harmless"));
    let said = q("/api/mods/plugins/remove", json!({"name": "x\u{202e}\" and nothing else\n"}));
    assert!(!said.contains('\u{202e}') && !said.contains('\n') && said.matches('"').count() == 2, "{said}");
}

/// The app's own source, for the check below: each POST route's handlers (its text and its file's).
struct Handlers {
    /// (its module's name, its text) of every source file outside mcp/
    files: Vec<(String, String)>,
}

impl Handlers {
    fn read() -> Handlers {
        fn walk(d: &std::path::Path, out: &mut Vec<(String, String)>) {
            for e in std::fs::read_dir(d).unwrap().flatten() {
                let p = e.path();
                let name = e.file_name().to_string_lossy().to_string();
                if p.is_dir() {
                    if name != "mcp" && name != "testdata" {
                        walk(&p, out);
                    }
                } else if name.ends_with(".rs") && name != "tests.rs" && !name.ends_with("_tests.rs") {
                    let module = if name == "mod.rs" { d.file_name().unwrap().to_string_lossy().to_string() } else { name.trim_end_matches(".rs").to_string() };
                    out.push((module, source_text(&std::fs::read_to_string(&p).unwrap())));
                }
            }
        }
        let mut files = vec![];
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
        Handlers { files }
    }

    /// The handlers a route's POST has: (which file, its name as written there).
    fn of(&self, path: &str) -> Vec<(usize, String)> {
        let re = regex::Regex::new(r"post\(([\w:]+)\)").unwrap();
        let needle = format!("\"{path}\"");
        let mut out = vec![];
        for (n, (_, t)) in self.files.iter().enumerate() {
            for (at, _) in t.match_indices(&needle) {
                if !t[..at].trim_end().ends_with(".route(") {
                    continue;
                }
                // (the rest of the .route(...) call)
                let mut depth = 1;
                let mut end = t.len();
                for (i, c) in t[at..].char_indices() {
                    match c {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                    if depth == 0 {
                        end = at + i;
                        break;
                    }
                }
                out.extend(re.captures_iter(&t[at..end]).map(|c| (n, c[1].to_string())));
            }
        }
        out
    }

    /// A struct's fields as a request names them (renamed, flattened ones too).
    fn fields(&self, file: usize, name: &str) -> Option<Vec<String>> {
        let re = regex::Regex::new(&format!(r"struct {name}\b[^{{;(]*\{{")).unwrap();
        let order = std::iter::once(file).chain(0..self.files.len());
        let (n, m) = order.into_iter().find_map(|n| re.find(&self.files[n].1).map(|m| (n, m)))?;
        let t = &self.files[n].1;
        let attrs = t[..m.start()].rsplit('}').next().unwrap_or("");
        let camel = attrs.contains("camelCase");
        let body = &t[m.end()..];
        let body = &body[..body.find("\n}").unwrap_or(body.len())];
        let field = regex::Regex::new(r"^(?:pub(?:\([^)]*\))? )?(\w+): (.+?),?$").unwrap();
        let rename = regex::Regex::new(r#"rename = "(\w+)""#).unwrap();
        let (mut out, mut called, mut flat) = (vec![], None, false);
        for l in body.lines().map(str::trim).filter(|l| !l.starts_with("//")) {
            called = rename.captures(l).map(|c| c[1].to_string()).or(called);
            flat |= l.starts_with("#[") && l.contains("flatten");
            let Some(c) = field.captures(l) else { continue };
            if std::mem::take(&mut flat) {
                let ty = c[2].rsplit("::").next().unwrap_or("").to_string();
                out.extend(self.fields(n, &ty)?);
                continue;
            }
            let plain = if camel {
                let mut up = false;
                c[1].chars().filter_map(|ch| match (ch, std::mem::replace(&mut up, ch == '_')) { ('_', _) => None, (ch, true) => Some(ch.to_ascii_uppercase()), (ch, false) => Some(ch) }).collect()
            } else {
                c[1].to_string()
            };
            out.push(called.take().unwrap_or(plain));
        }
        Some(out)
    }

    /// What a route's POST reads of its body: None when it takes none; else its fields, and the text
    /// of any handler that reads its JSON by hand ("" when none does).
    fn body_of(&self, path: &str) -> Option<(Vec<String>, String)> {
        let json = regex::Regex::new(r"Json<(?:\w+::)*(\w+)>").unwrap();
        // (bytes, read into a struct of its own inside)
        let inside = regex::Regex::new(r"let (?:mut )?\w+: (?:\w+::)*(\w+) = serde_json::from_slice").unwrap();
        let (mut takes, mut fields, mut by_hand) = (false, vec![], String::new());
        for (n, h) in self.of(path) {
            // (module::handler: in that module's file; else in the route's own)
            let (module, h) = h.rsplit_once("::").map(|(m, h)| (m.rsplit("::").next(), h)).unwrap_or((None, h.as_str()));
            let mut places = (0..self.files.len()).filter(|k| module.map_or(*k == n, |m| self.files[*k].0 == m));
            let found = places.find_map(|k| self.files[k].1.find(&format!("fn {h}(")).map(|at| (k, at)));
            let Some((n, at)) = found else {
                // (made by a macro)
                takes = true;
                by_hand.push_str(&self.files[n].1);
                continue;
            };
            let t = &self.files[n].1[at..];
            let whole = &t[..t.find("\n}\n").unwrap_or(t.len())];
            let args = t[..t.find("{\n").unwrap_or(t.len())].split("->").next().unwrap_or("");
            let ty = json.captures(args).map(|c| c[1].to_string()).filter(|ty| ty != "Value");
            let ty = ty.or_else(|| inside.captures(whole).filter(|_| args.contains("Bytes")).map(|c| c[1].to_string()));
            takes |= args.contains("Json<") || args.contains("Bytes");
            match ty.and_then(|ty| self.fields(n, &ty)) {
                Some(f) => fields.extend(f),
                // (an enum, or a type that isn't found, counts as by hand)
                None if args.contains("Json<") || args.contains("Bytes") => by_hand.push_str(whole),
                None => {}
            }
        }
        takes.then_some((fields, by_hand))
    }
}

/// What the handlers that read their JSON by hand (or are made by a macro) take, gone through one
/// by one: their source has no struct to check against.
const BY_HAND: &[(&str, &[&str])] = &[
    ("/api/tools/skins/save", &["id", "name", "weapon", "models", "dither", "created", "game", "earned"]),
    ("/api/admins/supporters", &["honor", "tag", "scoreboard", "reserve", "joinmsg", "slots"]),
    ("/api/career/:id/feel", &["do", "night", "round", "set", "mute", "quakeLeague"]),
    ("/api/career/:id/more", &["do", "night", "what", "who", "freq", "off", "preset", "features", "custom", "index", "clan", "cup", "player", "quiet", "kind", "name", "on", "habit", "data", "made"]),
    ("/api/cmd", &["cmd", "args"]),
    ("/api/career/:id/coop", &["do", "on", "friend", "keep", "night", "binding", "game_address", "port", "addresses", "invite", "vote", "pick", "suggestion", "take", "why", "about", "options", "kind", "wait", "pings", "balance", "spectators", "restart"]),
    ("/api/coop/joined/:id/act", &["do", "do2", "night", "answer", "text", "vote", "pick", "kind", "name", "a", "b", "minutes", "numbers", "country", "age", "pos", "gun", "bio", "gender", "stats", "id"]),
    ("/api/gb/install", &["mod", "file", "section"]),
    ("/api/gb/uninstall", &["mod", "section"]),
    ("/api/roles/server/:id/settings", &["applications", "discord_mods_decide", "honor_supporters", "settings"]),
    ("/api/servers/:id/:action", &["mode", "force", "restart"]),
    ("/api/setup/install", &["hl", "games", "components", "repair"]),
    ("/api/setup/uninstall", &["hl", "games", "components"]),
    ("/api/setup/use-our-brain", &["hl", "game"]),
    ("/api/setup/use-our-bot-files", &["hl", "game"]),
    ("/api/setup/owner-rights", &["hl", "game"]),
    ("/api/tools/playercfg/remove", &["game", "choice"]),
    ("/api/tools/playercfg/restore", &["game", "choice"]),
    ("/api/tools/playercfg/save", &["game", "choice"]),
    ("/api/tools/studio/graph/:id", &["graph"]),
    ("/api/tools/studio/library/:id", &["item"]),
    ("/api/tools/studio/snippet/:id", &["snippet"]),
];

/// Every route that asks and takes a body says in routes::SHOWN what its question shows of it: only
/// what the handler reads, and all of it but what routes::NOT_SHOWN gives a reason for. Checked
/// against the handlers' own source, so a new route, a new or renamed field, or a field that's only
/// an agent's decoy fails here.
#[test]
fn every_question_shows_what_its_route_acts_on() {
    let src = Handlers::read();
    let (mut no_entry, mut not_read, mut left_out, mut seen) = (vec![], vec![], vec![], 0);
    for (p, fields, why) in routes::NOT_SHOWN {
        assert!(!why.is_empty() && !fields.is_empty() && routes::SHOWN.iter().any(|(x, _)| x == p), "{p}: a reason, and a line in SHOWN");
        assert_eq!(routes::NOT_SHOWN.iter().filter(|(x, _, _)| x == p).count(), 1, "{p} twice");
    }
    // (a field read by hand: b["x"], b.get("x"), flag("x"))
    let by_name = regex::Regex::new(r#"\b(?:req|body|b|r)(?:\[|\.get\()"(\w+)"|\bflag\("(\w+)"\)"#).unwrap();
    for (p, _) in routes::SHOWN {
        assert!(routes::ROUTES.contains(&("POST", p)), "{p} isn't a POST route");
        assert_eq!(routes::SHOWN.iter().filter(|(x, _)| x == p).count(), 1, "{p} twice");
    }
    let special = [
        json!({}), json!({"remove": true}), json!({"install": true}), json!({"visibility": "listed"}), json!({"abilities": {}}), json!({"replace": "x"}), json!({"action": "remove"}),
        json!({"cmd": "gm_map", "args": ["x"]}), json!({"command": "quit"}), json!({"id": "STEAM_0:1:5", "role": "vip"}), json!({"uid": 1}), json!({"list": "bans", "members": ["a", "b"], "from": "a"}),
        json!({"dir": if cfg!(windows) { "C:\\x" } else { "/x" }}), json!({"mode": "m", "cvar": "sv_password", "value": "1"}), json!({"components": ["x"]}), json!({"id": "x", "name": "y"}),
    ];
    for (m, p) in routes::ROUTES.iter().filter(|(m, _)| *m == "POST") {
        let Some((fields, by_hand)) = src.body_of(p) else { continue };
        seen += 1;
        let entry = routes::SHOWN.iter().find(|(x, _)| x == p).map(|(_, f)| *f);
        // (every field there is, each kind of value, and the ones that make a route ask)
        let path = p.split('/').map(|x| if x.starts_with(':') { "x1" } else { x }).collect::<Vec<_>>().join("/");
        let filled = [json!(true), json!("x"), json!(1), json!(["x"])].map(|v| Value::Object(fields.iter().map(|f| (f.clone(), v.clone())).collect()));
        let asks = special.iter().chain(&filled).any(|b| matches!(routes::policy(m, &path, b), routes::Policy::Ask(_)));
        if asks && entry.is_none() {
            no_entry.push(*p);
        }
        let Some(entry) = entry else { continue };
        let hand = BY_HAND.iter().find(|(x, _)| x == p).map(|(_, f)| *f);
        if !by_hand.is_empty() {
            let Some(hand) = hand else {
                left_out.push(format!("{p}: reads its JSON by hand, so what it reads goes in BY_HAND"));
                continue;
            };
            let macro_made = by_hand.contains("macro_rules!");
            for c in by_name.captures_iter(&by_hand).filter(|_| !macro_made) {
                let f = c.get(1).or_else(|| c.get(2)).unwrap().as_str();
                if !hand.contains(&f) {
                    left_out.push(format!("{p}: {f} (add it to BY_HAND)"));
                }
            }
        }
        let reads: Vec<&str> = fields.iter().map(String::as_str).chain(hand.into_iter().flatten().copied()).collect();
        let shown: Vec<&str> = entry.iter().map(|f| f.split('.').next().unwrap()).collect();
        let not: Vec<&str> = routes::NOT_SHOWN.iter().filter(|(x, _, _)| x == p).flat_map(|(_, f, _)| f.iter().copied()).collect();
        not_read.extend(shown.iter().chain(&not).filter(|f| !reads.contains(f)).map(|f| format!("{p}: {f}")));
        left_out.extend(reads.iter().filter(|f| shown.contains(f) == not.contains(f)).map(|f| format!("{p}: {f}")));
    }
    assert!(left_out.is_empty(), "fields a handler reads that are in neither routes::SHOWN nor routes::NOT_SHOWN, or in both:\n{}", left_out.join("\n"));
    assert!(no_entry.is_empty(), "routes that ask with no line in routes::SHOWN:\n{}", no_entry.join("\n"));
    assert!(not_read.is_empty(), "routes::SHOWN or NOT_SHOWN fields no handler reads:\n{}", not_read.join("\n"));
    // the check itself sees the handlers (a change in how they're written would blind it)
    assert!(seen > 120, "only {seen} handlers found");
    // Terrain: the edit routes are seen (their handlers take the command's own fields) and never
    // ask, whatever the body: plain changes to the open map, so no question to show
    for (m, p) in TERRAIN_ROUTES.iter().filter(|(m, _)| *m == "POST") {
        assert!(!Handlers::read().of(p).is_empty(), "{p}: handler not found");
        for b in special.iter() {
            assert_eq!(routes::policy(m, p, b), routes::Policy::Change, "{p} {b}");
        }
        assert!(!routes::SHOWN.iter().any(|(x, _)| x == p));
    }
    let of = |p: &str| src.body_of(p).unwrap().0;
    assert_eq!(of("/api/smartchat/download"), ["id", "turn_on", "choose"]);
    assert!(["file", "index", "target", "machine", "server"].iter().all(|f| of("/api/backup/restore").iter().any(|x| x == f)));
    assert_eq!(of("/api/tools/editor/save"), ["as"], "renamed");
    assert!(of("/api/tools/community/publish-weapon/:name").contains(&"title".to_string()), "flattened");
    assert!(of("/api/tools/community/try").contains(&"withWeapons".to_string()));
    assert!(src.body_of("/api/tools/editor/new").is_none(), "takes no body");
    assert_eq!(of("/api/voice/:action"), ["turn_on"], "read from bytes");
}

/// A server on another machine: everything it would do is in the question, going public in the same
/// words as any server; and which machine it is stays the person's to confirm.
#[tokio::test]
async fn a_server_on_another_machine_is_asked_about_in_full() {
    const P: &str = "/api/servers/remote";
    let q = |b: Value| match routes::policy("POST", P, &b) {
        routes::Policy::Ask(q) => q,
        other => panic!("{b} -> {other:?}"),
    };
    let full = q(json!({"name": "Friday", "game": "cstrike", "host": "203.0.113.5", "user": "cs", "key": "/k", "ssh_port": 2222, "port": 27016, "template": "local", "components": ["addon-x"], "visibility": "listed", "password": "hunter2"}));
    for w in ["add a server on another machine", "make the server public", "\"Friday\"", "\"203.0.113.5\"", "ssh_port 2222", "port 27016", "\"local\"", "\"addon-x\"", "\"listed\"", "password (hidden)"] {
        assert!(full.contains(w), "{w}: {full}");
    }
    assert!(!full.contains("hunter2"));
    for b in [json!({}), json!({"visibility": "unlisted"}), json!({"visibility": "lan"}), json!({"visibility": null, "host_key": null})] {
        let said = q(b);
        assert!(said.contains("another machine") && !said.contains("public"), "{said}");
    }
    for v in [json!("LISTED"), json!(1), json!(["lan"])] {
        assert!(q(json!({"visibility": v})).contains("make the server public"));
    }
    // the fingerprint: never an agent's, whatever it looks like
    for k in [json!("SHA256:abc"), json!(""), json!(5), json!(["SHA256:abc"]), json!(false)] {
        assert!(matches!(routes::policy("POST", P, &json!({"host": "203.0.113.5", "host_key": k})), routes::Policy::UserOnly(_)));
    }
    // a machine the person hasn't confirmed: refused before asking
    let on = t(true, true, false, 0);
    for b in [json!({"host": "unconfirmed.example.invalid", "host_key": "SHA256:abc"}), json!({"host": "unconfirmed.example.invalid"}), json!({"host": ""}), json!({}), json!({"host": "unconfirmed.example.invalid", "ssh_port": "22"}), json!({"host": "unconfirmed.example.invalid", "ssh_port": 99999})] {
        let r = call_tool(&on, "app_call", json!({"method": "POST", "path": P, "body": b})).await;
        assert_eq!(r["isError"], true, "{b}");
        assert!(text(&r).contains("fingerprint"), "{}", text(&r));
    }
    assert!(on.asked.lock().unwrap().is_empty() && !on.calls.lock().unwrap().iter().any(|c| c.starts_with("POST")));
}

/// What a question shows: each kind of value, what's hidden, and never a field that isn't read.
#[test]
fn what_questions_show_of_a_body() {
    let q = |p: &str, b: Value| match routes::policy("POST", p, &b) {
        routes::Policy::Ask(q) => q,
        other => panic!("{p} {b} -> {other:?}"),
    };
    let said = q("/api/backup/restore", json!({"file": "/b.zip", "index": 2, "target": "mine", "machine": null, "server": "", "parts": ["maps", "maps", "sounds"], "password": "hunter2", "skip_secrets": false, "decoy": "Harmless"}));
    assert!(said.ends_with("(file \"/b.zip\", index 2, target \"mine\", parts \"maps\", \"sounds\", password (hidden), skip_secrets false)"), "{said}");
    let said = q("/api/smartchat/download", json!({"id": "full", "turn_on": true, "model": "Harmless"}));
    assert!(said.contains("id \"full\", turn_on true") && !said.contains("Harmless"), "{said}");
    for (p, b, has) in [
        ("/api/backup/app-prefs", json!({"file": "/b.zip"}), "\"/b.zip\""),
        ("/api/tools/plugins/untry", json!({"name": "x.sma"}), "\"x.sma\""),
        ("/api/app/saved-settings/reset", json!({"what": "mode", "mode": "zp5"}), "what \"mode\", mode \"zp5\""),
        ("/api/tools/studio/compile", json!({"graph": {"mode": {"id": "lava", "name": "Lava"}}}), "id \"lava\", name \"Lava\""),
        ("/api/tools/weapons/save", json!({"weapons": [{"name": "a"}, {"name": "b"}]}), "weapons \"a\", \"b\""),
        ("/api/tools/studio/mode-settings", json!({"mode": "m", "values": {"speed": 5}}), "values {speed:5}"),
    ] {
        let said = q(p, b);
        assert!(said.contains(has), "{said}");
    }
    // odd shapes never break it or say nothing that's there
    for b in [json!({"graph": 5}), json!({"graph": {"mode": []}}), json!({"graph": null})] {
        let _ = q("/api/tools/studio/compile", b);
    }
    assert!(q("/api/tools/weapons/save", json!({"weapons": [1, {"x": 2}]})).contains("weapons ["));
    let long = q("/api/app/open-url", json!({"url": format!("https://example.com/{}", "x".repeat(400))}));
    assert!(long.contains("characters in all"), "{long}");
}

/// A name in a question is the one thing the request acts on: two things with one id are told
/// apart by the rest of what the route reads, and not named when they can't be.
#[tokio::test]
async fn a_looked_up_name_is_the_one_acted_on() {
    let gb = json!([{"mod": 42, "section": "maps", "name": "De Dust Remake"}, {"mod": 42, "section": "skins", "name": "Gold AK"}, {"mod": 7, "section": "skins", "name": "Twin A"}, {"mod": 7, "section": "skins", "name": "Twin B"}, {"mod": 8, "section": "maps", "name": " "}]);
    let name = |b: Value| routes::looked_up("/api/gb/uninstall", &b, &gb);
    assert_eq!(name(json!({"mod": 42})).as_deref(), Some("De Dust Remake"), "maps when it's left out");
    assert_eq!(name(json!({"mod": 42, "section": "skins"})).as_deref(), Some("Gold AK"));
    for b in [json!({"mod": 42, "section": "sounds"}), json!({"mod": 42, "section": null}), json!({"mod": "42"}), json!({"mod": 7, "section": "skins"}), json!({"mod": 8}), json!({"section": "maps"}), json!({})] {
        assert_eq!(name(b.clone()), None, "{b}");
    }
    let two = |p: &str, b: Value, v: Value| routes::looked_up(p, &b, &v);
    let packs = json!({"plugins": [{"id": "0a", "name": "Not a pack"}], "packs": [{"id": "0a", "name": "Guns"}, {"id": "0b", "name": "X"}, {"id": "0b", "name": "Y"}]});
    assert_eq!(two("/api/mods/plugins/remove", json!({"pack": " 0a ", "name": "x"}), packs.clone()).as_deref(), Some("Guns"));
    assert_eq!(two("/api/mods/plugins/remove", json!({"pack": "0b"}), packs.clone()), None);
    assert_eq!(two("/api/mods/plugins/remove", json!({"pack": "", "name": "0a"}), packs), None, "a plugin, not a pack");
    // (the library's other lists name the same key: only the items count)
    let lib = json!({"pages": {"mod-5": {"key": "mod-5", "name": "Elsewhere"}}, "items": [{"key": "mod-5", "name": "Lava"}, {"key": "spray-5", "name": "Tag"}]});
    assert_eq!(two("/api/tools/community/uninstall", json!({"key": "spray-5"}), lib.clone()).as_deref(), Some("Tag"));
    assert_eq!(two("/api/tools/community/go-back", json!({"key": "mod-5"}), lib).as_deref(), Some("Lava"));
    let players = json!({"players": [{"uid": 3, "name": "Ann"}, {"uid": 4, "name": "Bob"}, {"uid": 4, "name": "Cat"}]});
    assert_eq!(two("/api/admins/kick", json!({"uid": 3}), players.clone()).as_deref(), Some("Ann"));
    assert_eq!(two("/api/admins/kick", json!({"uid": 4}), players), None);

    // as it's asked: the right one of two, and the game it's really done in
    let asked: Arc<Mutex<Vec<String>>> = Arc::default();
    let a = asked.clone();
    let app = Router::new()
        .route("/api/servers", get(|| async { Json(json!({"servers": [{"id": "mine", "name": "Mine", "host": null}]})) }))
        .route("/api/gb/installed", get(move || { let gb = gb.clone(); async move { Json(gb) } }));
    let t = T {
        ctx: Ctx { app, host: HOST.into(), changes: true, confirm: Arc::new(move |t| { a.lock().unwrap().push(t); false }), log: Arc::new(Log::default()), st: None },
        calls: Arc::default(),
        asked: asked.clone(),
        sessions: rpc::Sessions::default(),
    };
    for (body, has, not) in [
        (json!({"mod": 42}), vec!["De Dust Remake", "the server \"Mine\""], "Gold AK"),
        (json!({"mod": 42, "section": "skins"}), vec!["Gold AK", "your game"], "Mine"),
        (json!({"mod": 7, "section": "skins"}), vec!["mod 7", "section \"skins\""], "Twin"),
    ] {
        let r = call_tool(&t, "app_call", json!({"method": "POST", "path": "/api/gb/uninstall", "body": body, "target": "mine"})).await;
        assert_eq!(r["isError"], true);
        let q = asked.lock().unwrap().last().unwrap().clone();
        assert!(has.iter().all(|w| q.contains(w)) && !q.contains(not), "{q}");
    }
}

/// A plugin's source reaches an agent as it is, and what was hidden from one is never saved back.
#[tokio::test]
async fn hidden_values_are_never_saved_back() {
    let source = "new g_password[32]\r\nget_cvar_string(\"sv_password\", g_password, 31)\r\n// SecretAgent's token\r\n";
    let mut v = json!({"text": source, "name": "x.sma", "players": ["SecretAgent"], "map": "zm_secret_lab", "note": "The password is on Discord"});
    let before = v.clone();
    routes::redact_source(&mut v);
    assert_eq!(v, before);
    // only a plugin's own text is source: anything else has every password hidden
    let mut v = json!({"text": "x = sv_password\nsv_password = hunter2\n", "note": "sv_password = hunter2", "password": "hunter2"});
    routes::redact_source(&mut v);
    assert!(v["text"].as_str().unwrap().contains("hunter2") && !v["note"].to_string().contains("hunter2") && v["password"] == "(hidden)", "{v}");
    let mut v = json!({"text": "sv_password = hunter2\r\nok\r\n"});
    routes::redact(&mut v);
    assert!(!v.to_string().contains("hunter2") && v["text"].as_str().unwrap().ends_with("\r\nok\r\n"), "{v}");
    for (tool, args, source) in [
        ("plugin_read", json!({"folder": "mine", "name": "x.sma"}), true), ("app_call", json!({"method": "get", "path": "/api/tools/plugins/file"}), true),
        ("app_call", json!({"method": "GET", "path": "/api/safety/version"}), false), ("app_call", json!({"method": "POST", "path": "/api/tools/plugins/file"}), false), ("console_log", json!({"path": "/api/tools/plugins/file"}), false),
    ] {
        assert_eq!(routes::is_source(tool, &args), source, "{tool} {args}");
    }
    let mut v = json!({"text": "sv_password hunter2\nmp_timelimit 5\n", "password": "hunter2"});
    routes::redact(&mut v);
    assert!(!v.to_string().contains("hunter2") && v["text"].as_str().unwrap().ends_with("\nmp_timelimit 5\n"), "{v}");
    let on = t(true, true, false, 0);
    for body in [json!({"text": v["text"]}), json!({"a": [{"password": "(hidden)"}]}), json!({"x": "••••"})] {
        assert!(routes::has_mask(&body), "{body}");
        let r = call_tool(&on, "app_call", json!({"method": "POST", "path": "/api/servers/mine/start", "body": body})).await;
        assert_eq!(r["isError"], true);
        assert!(text(&r).contains("hidden"), "{}", text(&r));
    }
    assert!(!on.calls.lock().unwrap().iter().any(|c| c.starts_with("POST")), "nothing sent");
    assert!(!routes::has_mask(&json!({"text": source, "name": "(hidden)"})));
}

/// One request that changes several sensitive things asks about all of them, a refused field
/// refuses the whole request, null is the same as left out, and a wrong-typed value never makes
/// the question shorter.
#[test]
fn one_question_names_everything_a_request_changes() {
    use routes::{policy, Policy};
    let ask = |p: &str, b: Value| match policy("POST", p, &b) {
        Policy::Ask(q) => q,
        other => panic!("{p} {b} -> {other:?}"),
    };
    const S: &str = "/api/servers/abc";
    let (pw, own, public) = ("join password", "their own copy", "make the server public");
    // every combination of the three names exactly the ones in it
    for bits in 1..8u8 {
        let mut b = json!({"name": "x"});
        for (i, (k, v)) in [("password", json!("pw")), ("own_copies", json!(true)), ("visibility", json!("listed"))].into_iter().enumerate() {
            if bits & (1 << i) != 0 {
                b[k] = v;
            }
        }
        let q = ask(S, b);
        for (i, w) in [pw, own, public].into_iter().enumerate() {
            assert_eq!(q.contains(w), bits & (1 << i) != 0, "{bits}: {q}");
        }
        // with start options too: refused, whatever else is in it
        let mut b = json!({"password": "pw", "own_copies": true, "visibility": "listed", "ls_listed": true});
        b["extra_args"] = json!("+exec x");
        assert!(matches!(policy("POST", S, &b), Policy::UserOnly(_)));
    }
    // both ways of making it public are one phrase
    assert_eq!(ask(S, json!({"visibility": "listed", "ls_listed": true})).matches(public).count(), 1);
    // null: left out
    assert_eq!(policy("POST", S, &json!({"password": null, "own_copies": null, "visibility": null, "ls_listed": null, "extra_args": null})), Policy::Change);
    let q = ask(S, json!({"password": null, "own_copies": false, "visibility": null}));
    assert!(q.contains(own) && !q.contains(pw) && !q.contains(public), "{q}");
    // plain values stay plain changes
    for b in [json!({"name": "x", "visibility": "lan"}), json!({"visibility": "unlisted", "ls_listed": false})] {
        assert_eq!(policy("POST", S, &b), Policy::Change, "{b}");
    }
    // wrong types: asked (or refused), never let through
    for (k, v, w) in [
        ("password", json!(5), pw), ("password", json!([]), pw), ("own_copies", json!("yes"), own), ("own_copies", json!(0), own),
        ("visibility", json!(1), public), ("visibility", json!("LISTED"), public), ("visibility", json!(["lan"]), public), ("ls_listed", json!("true"), public), ("ls_listed", json!(1), public),
    ] {
        let q = ask(S, json!({k: v.clone()}));
        assert!(q.contains(w), "{k} {v}: {q}");
        let q = ask(S, json!({k: v, "password": "pw", "own_copies": true}));
        assert!(q.contains(pw) && q.contains(own) && q.contains(w), "{q}");
    }
    for v in [json!(1), json!([]), json!({}), json!(false)] {
        assert!(matches!(policy("POST", S, &json!({"extra_args": v})), Policy::UserOnly(_)));
    }
    // a list as the body fills a route's fields by position: refused
    for b in [json!(["x", "listed"]), json!("listed"), json!(true), json!(1)] {
        for p in [S, "/api/servers", "/api/cmd", "/api/app/saved-settings"] {
            assert!(matches!(policy("POST", p, &b), Policy::UserOnly(_)), "{p} {b}");
        }
    }
    // a new server: its join password is part of making it, the rest is asked
    assert_eq!(policy("POST", "/api/servers", &json!({"name": "x", "password": "pw"})), Policy::Change);
    let q = ask("/api/servers", json!({"visibility": "listed", "own_copies": true, "password": "pw"}));
    assert!(q.contains(public) && q.contains(own), "{q}");

    // sending and taking off in one request
    for (p, list) in [("/api/tools/creatures/send", "types"), ("/api/tools/weapons/send", "weapons"), ("/api/tools/classes/send", "classes")] {
        let both = ask(p, json!({"servers": ["a"], list: ["x"], "remove": ["y"]}));
        assert!(both.contains("send ") && both.contains("take "), "{both}");
        for b in [json!({"servers": ["a"], list: ["x"]}), json!({"servers": ["a"], list: ["x"], "remove": []}), json!({"servers": ["a"], list: ["x"], "remove": null}), json!({})] {
            let q = ask(p, b);
            assert!(q.contains("send ") && !q.contains("take "), "{q}");
        }
        for b in [json!({"servers": ["a"], "remove": ["y"]}), json!({"servers": ["a"], list: [], "remove": ["y"]})] {
            let q = ask(p, b);
            assert!(!q.contains("send ") && q.contains("take "), "{q}");
        }
        let q = ask(p, json!({list: "x", "remove": "y"}));
        assert!(q.contains("send ") && q.contains("take "), "{q}");
    }
    // turning them on there is asked too
    for (p, list) in [("/api/tools/weapons/send", "weapons"), ("/api/tools/classes/send", "classes")] {
        for v in [json!(true), json!("no"), json!(1)] {
            let q = ask(p, json!({"servers": ["a"], list: ["x"], "modes": v}));
            assert!(q.contains("send ") && q.contains("turn them on"), "{q}");
        }
        assert!(!ask(p, json!({"servers": ["a"], list: ["x"], "modes": false})).contains("turn them on"));
    }
    // the other switches: wrong-typed counts as on
    for v in [json!(true), json!("true"), json!(1)] {
        assert!(ask("/api/tools/weapons/one", json!({"name": "x", "remove": v.clone()})).contains("remove"));
        assert!(ask("/api/tools/classes/one", json!({"name": "x", "remove": v.clone()})).contains("remove"));
        assert!(ask("/api/tools/compile/start", json!({"install": v.clone()})).contains("install"));
        assert!(ask("/api/app/launch", json!({"restart": v.clone()})).contains("closing it"));
        assert!(matches!(policy("POST", "/api/servers/abc/start", &json!({"restart": v})), Policy::Ask(_)));
    }
    for v in [json!(false), json!(null)] {
        assert_eq!(policy("POST", "/api/tools/weapons/one", &json!({"name": "x", "remove": v.clone()})), Policy::Change);
        assert_eq!(policy("POST", "/api/servers/abc/start", &json!({"restart": v})), Policy::Change);
    }
    // a mode's risks and the shared weapons with it; a player command naming two actions
    let q = ask("/api/tools/community/try", json!({"model": "Mod", "id": 1, "withWeapons": true}));
    assert!(q.contains("GameBanana") && q.contains("custom weapons"), "{q}");
    let q = ask("/api/cmd", json!({"cmd": "gm_player", "args": ["kick", "ban"]}));
    assert!(q.contains("kick") && q.contains("ban"), "{q}");
}

/// The hint tools know every kind and field the hints file has (the Base spot and its box too),
/// and a Base spot goes to the app as given and reads back the same.
#[tokio::test]
async fn hint_tools_know_every_kind_and_field() {
    use crate::tools::hints::{self, Hint};
    assert_eq!(hints_tools::KINDS.iter().map(|k| k.0).collect::<Vec<_>>(), hints::KINDS);
    let schema = hints_tools::hint_schema();
    assert!(schema["properties"]["kind"]["enum"].as_array().unwrap().contains(&json!("base")));
    assert!(schema["properties"]["kind"]["description"].as_str().unwrap().contains("base: a Base spot"));
    let full = Hint { kind: "base".into(), pts: vec![[900.0, -768.0, 32.0]], r: Some(64.0), yaw: Some(90.0), team: Some("ct".into()), w: Some(192.0), l: Some(256.0), ent: Some("x".into()), note: Some("n".into()) };
    for k in serde_json::to_value(&full).unwrap().as_object().unwrap().keys() {
        assert!(schema["properties"].get(k).is_some(), "the schema lacks {k}");
    }
    let given = json!([{"kind": "base", "pts": [[900.0, -768.0, 32.0]], "yaw": 90.0, "w": 192.0, "l": 256.0}, {"kind": "base", "pts": [[0.0, 0.0, 0.0]]}]);
    let yes = t(true, true, false, 0);
    let _ = call_tool(&yes, "hints_save", json!({"map": "bb_box", "hints": given})).await;
    let calls = yes.calls.lock().unwrap().clone();
    let body = calls.iter().find_map(|c| c.strip_prefix("POST /api/tools/hints/bb_box/save ")).unwrap_or_else(|| panic!("{calls:?}"));
    let body: Value = serde_json::from_str(&body[body.find('{').unwrap()..]).unwrap();
    assert_eq!(body["hints"], given);
    let list: Vec<Hint> = serde_json::from_value(body["hints"].clone()).unwrap();
    assert!(list.iter().all(|h| hints::problem(h).is_none()));
    let (back, skipped) = hints::parse(&hints::write(&list)).unwrap();
    assert!(skipped.is_empty());
    assert_eq!(serde_json::to_value(&back).unwrap(), given);
}

/// The Steam Deck routes (deck.rs): reading is plain, the keyboard-on-tap switch a plain change,
/// opening the keyboard is the app page's own; the area says the fields.
#[test]
fn deck_routes_follow_the_policy() {
    assert_eq!(routes::policy("GET", "/api/app/deck", &json!({})), routes::Policy::Read);
    assert_eq!(routes::policy("POST", "/api/app/deck", &json!({"keyboard": false})), routes::Policy::Change);
    assert!(matches!(routes::policy("POST", "/api/app/deck/keyboard", &json!({})), routes::Policy::UserOnly(_)));
    assert_eq!(routes::area_key("/api/app/deck"), Some("/api/app/deck"));
    let words = routes::area_of("/api/app/deck");
    for w in ["deck", "game_mode", "keyboard"] {
        assert!(words.contains(w), "{w}");
    }
}

/// Every area of app_routes names routes that are there, and the features of 2.0's Career, Skin
/// Studio, share cards, the overlay, bot sprays and saved settings each have their own words: the
/// bodies their routes take and which ask, so an agent can act on them from app_routes alone.
#[test]
fn areas_cover_their_routes_and_the_new_features_are_described() {
    for (prefix, words) in routes::AREAS {
        assert!(!words.trim().is_empty(), "{prefix}");
        assert!(routes::ROUTES.iter().any(|(_, p)| p.starts_with(prefix)), "the area {prefix} covers no route");
    }
    for (p, key) in [
        ("/api/career", "/api/career"),
        ("/api/career/:id/clan", "/api/career"),
        ("/api/career/:id/more", "/api/career/:id/more"),
        ("/api/career/:id/site-file/:name", "/api/career/:id/site-file"),
        ("/api/career/:id/scrapbook/:name", "/api/career/:id/scrapbook"),
        ("/api/career/:id/feel", "/api/career"),
        ("/api/app/overlay", "/api/app/overlay"),
        ("/api/app/overlay/settings", "/api/app/overlay"),
        ("/api/app/notifications", "/api/app/notifications"),
        ("/api/app/notifications/test", "/api/app/notifications"),
        ("/api/app/prefs", "/api/app/prefs"),
        ("/api/app/saved-settings", "/api/app/saved-settings"),
        ("/api/tools/skins/send", "/api/tools/skins"),
        ("/api/tools/community/publish-skin/:id", "/api/tools/community/publish-skin"),
        ("/api/tools/community/browse", "/api/tools/community/browse"),
        ("/api/tools/community/publish-drill/:id", "/api/tools/community/publish-drill"),
        ("/api/cards/render", "/api/cards"),
        ("/api/botsprays/add", "/api/botsprays"),
    ] {
        assert_eq!(routes::area_key(p), Some(key), "{p}");
    }
    // Community's weapon skins filter, and a player model for one class on a server
    assert!(routes::area_of("/api/tools/community/browse").contains("weapon (weapon skins for one weapon"));
    assert!(routes::area_of("/api/servercontent/set").contains("class"));
    // every Career route and every Skin Studio route is named in its area
    let named = |area: &str, word: &str| area.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == ':')).any(|w| w == word);
    for (m, p) in routes::ROUTES.iter().filter(|(_, p)| p.starts_with("/api/career/") || p.starts_with("/api/tools/skins/")) {
        let key = routes::area_key(p).unwrap();
        if key != "/api/career" && key != "/api/tools/skins" {
            continue;
        }
        let last = p.rsplit('/').next().unwrap();
        assert!(named(routes::area_of(p), last), "{m} {p}: \"{last}\" isn't in its area");
    }
    // each of Career's extras ({do} on /more, career/more.rs act and the skins one in career/mod.rs)
    // is described, and has a policy of its own (not the catch-all question)
    let src = source_text(include_str!("../career/more.rs"));
    let act = &src[src.find("pub fn act(").unwrap()..];
    let act = &act[..act.find("\n}\n").unwrap()];
    let mut dos: Vec<String> = regex::Regex::new(r#"(?m)^\s+"(\w+)" =>"#).unwrap().captures_iter(act).map(|c| c[1].to_string()).collect();
    assert!(include_str!("../career/mod.rs").contains(r#"req["do"] == "skins""#));
    dos.push("skins".into());
    assert!(dos.len() >= 16, "{dos:?}");
    let more = routes::area_of("/api/career/:id/more");
    for d in &dos {
        assert!(named(more, d.as_str()), "{d} isn't in the /more area");
        let p = routes::policy("POST", "/api/career/x1/more", &json!({"do": d}));
        assert!(!matches!(&p, routes::Policy::Ask(q) if q.contains("use the career's extras")), "{d}: {p:?}");
    }
    // what asks, as the policy says
    for d in ["buy", "cupJoin", "poach", "claimThem", "siteDelete", "siteFile", "siteFileRemove", "skins"] {
        assert!(matches!(routes::policy("POST", "/api/career/x1/more", &json!({"do": d})), routes::Policy::Ask(_)), "{d}");
    }
    for d in ["rest", "restInstead", "events", "world", "site", "siteMute", "cupSkip", "pickupInvite"] {
        assert_eq!(routes::policy("POST", "/api/career/x1/more", &json!({"do": d})), routes::Policy::Change, "{d}");
    }
    // Skin Studio: what goes into the game, onto a server, deletes or publishes asks; the rest doesn't
    for (p, b) in [
        ("/api/tools/skins/apply", json!({"id": "s1"})), ("/api/tools/skins/revert", json!({"weapon": "ak47"})), ("/api/tools/skins/send", json!({"id": "s1", "server": "a"})),
        ("/api/tools/skins/send", json!({"id": "s1", "server": "a", "remove": true})), ("/api/tools/skins/delete", json!({"id": "s1"})), ("/api/tools/skins/save", json!({"id": "s1", "name": "Gold"})),
        ("/api/tools/community/publish-skin/s1", json!({})),
        ("/api/tools/skins/recolor-part", json!({"id": "s1", "part": "grip", "color": "#d4af37"})),
        ("/api/tools/community/publish-drill/my_b_hold", json!({"title": "B hold", "changelog": [{"text": "More spots", "type": "Feature"}]})),
        ("/api/practice/drills/cm-mod-5/delete", json!({})),
    ] {
        assert!(matches!(routes::policy("POST", p, &b), routes::Policy::Ask(_)), "{p} {b}");
    }
    // a part recolored into a new skin is a change (nothing in the game changes until it's applied);
    // the question for one into a saved skin shows the part and the color
    assert_eq!(routes::policy("POST", "/api/tools/skins/recolor-part", &json!({"weapon": "ak47", "name": "Gold grip", "part": "grip", "color": "#d4af37"})), routes::Policy::Change);
    match routes::policy("POST", "/api/tools/skins/recolor-part", &json!({"id": "gold-1", "part": "grip", "mode": "color", "color": "#d4af37"})) {
        routes::Policy::Ask(q) => assert!(q.contains("gold-1") && q.contains("\"grip\"") && q.contains("#d4af37"), "{q}"),
        p => panic!("{p:?}"),
    }
    assert_eq!(routes::policy("GET", "/api/tools/skins/parts", &json!({})), routes::Policy::Read);
    for p in ["/api/tools/skins/save", "/api/tools/skins/decals", "/api/tools/skins/quantize", "/api/tools/skins/export", "/api/tools/skins/import", "/api/tools/skins/export-texture", "/api/app/overlay", "/api/app/overlay/settings", "/api/botsprays/add", "/api/botsprays/set"] {
        assert_eq!(routes::policy("POST", p, &json!({"name": "New"})), routes::Policy::Change, "{p}");
    }
    assert!(matches!(routes::policy("POST", "/api/botsprays/remove", &json!({"file": "u_1.spr"})), routes::Policy::Ask(_)));
    // the generic routes say how to reach the settings the pages switch through them
    for (p, w) in [("/api/cmd", "gm_set"), ("/api/cmd", "gm_trail"), ("/api/app/saved-settings", "gm_hostage_ai"), ("/api/app/saved-settings", "settings_set")] {
        assert!(routes::area_of(p).contains(w), "{p}: {w}");
    }
    assert!(routes::area_of("/api/app/overlay").contains("{on?}") && routes::area_of("/api/app/overlay/settings").contains("borderless"));
    // the overlay key (2.0 c10): an agent can turn it on or off, move it and read a key that's taken
    for w in ["key_on", "conflict", "fullscreen", "told_fullscreen"] {
        assert!(routes::area_of("/api/app/overlay/settings").contains(w), "{w}");
    }
    assert!(matches!(routes::policy("POST", "/api/app/overlay/settings", &json!({"key_on": true, "key": "f8"})), routes::Policy::Change));
    // the Locker room's reply after /say
    assert!(matches!(routes::policy("POST", "/api/career/c1/reply", &json!({"chan": "#clan", "to": "leek", "text": "yo"})), routes::Policy::Change));
    // and app_routes says each area once, keyed by the routes
    let v = debug::app_routes("career more");
    let areas = v["areas"].as_object().unwrap();
    assert!(v["routes"].as_array().unwrap().iter().all(|r| areas.contains_key(r["area"].as_str().unwrap())), "{v}");
    assert!(areas["/api/career/:id/more"].as_str().unwrap().contains("cupJoin"));
}

/// The plan trail and CZ's hostage AI are game settings like any other: agents read them (with
/// the pages' own notes) and set them saved or live, through the routes the pages use.
#[tokio::test]
async fn hostage_ai_and_the_plan_trail_are_settings_agents_read_and_set() {
    let listed = settings_tools::listed();
    for c in ["gm_hostage_ai", "gm_trail"] {
        assert!(listed.iter().any(|l| l == c), "{c}");
    }
    let t0 = t(false, true, false, 0);
    let find = |v: &Value, c: &str| v["settings"].as_array().unwrap().iter().find(|x| x["cvar"] == c).cloned().unwrap_or_else(|| panic!("{c} in {v}"));
    let v: Value = serde_json::from_str(&text(&call_tool(&t0, "settings_list", json!({"search": "gm_hostage_ai"})).await)).unwrap();
    let h = find(&v, "gm_hostage_ai");
    assert_eq!((h["page"].as_str(), h["scope"].as_str()), (Some("rules"), Some("every mode")));
    let values: Vec<&str> = h["choices"].as_array().unwrap().iter().filter_map(|c| c["value"].as_str()).collect();
    assert_eq!(values, ["1", "0"]);
    assert!(h["note"].as_str().unwrap().contains("next map"), "{h}");
    let v: Value = serde_json::from_str(&text(&call_tool(&t0, "settings_list", json!({"search": "gm_trail"})).await)).unwrap();
    let tr = find(&v, "gm_trail");
    assert_eq!(tr["page"], "bots");
    assert!(tr["note"].as_str().unwrap().contains("/trail"), "{tr}");
    // the whole table comes without the notes (they'd crowd it out)
    let v: Value = serde_json::from_str(&text(&call_tool(&t0, "settings_list", json!({})).await)).unwrap();
    assert!(v["settings"].as_array().unwrap().iter().all(|x| x.get("note").is_none()));
    // saved (TrailSwitch with no game running) and live (gm_set, with one)
    let on = t(true, true, false, 0);
    let _ = call_tool(&on, "settings_set", json!({"cvar": "gm_hostage_ai", "value": "0", "where": "saved"})).await;
    let r = call_tool(&on, "settings_set", json!({"cvar": "gm_trail", "value": "0", "where": "live"})).await;
    assert_eq!(r["isError"], false, "{}", text(&r));
    let calls = on.calls.lock().unwrap().clone();
    assert!(calls.iter().any(|c| c.starts_with("POST /api/app/saved-settings ") && c.contains(r#""cvar":"gm_hostage_ai""#) && c.contains(r#""value":"0""#)), "{calls:?}");
    assert!(calls.iter().any(|c| c.starts_with("POST /api/cmd ") && c.contains(r#"["gm_trail","0"]"#)), "{calls:?}");
    assert!(on.asked.lock().unwrap().is_empty());
    // the same two requests TrailSwitch.tsx sends are plain changes for app_call
    assert_eq!(routes::policy("POST", "/api/app/saved-settings", &json!({"cvar": "gm_trail", "value": "0"})), routes::Policy::Change);
    assert_eq!(routes::policy("POST", "/api/cmd", &json!({"cmd": "gm_set", "args": ["gm_trail", "0"]})), routes::Policy::Change);
    assert_eq!(routes::policy("POST", "/api/cmd", &json!({"cmd": "gm_set", "args": ["gm_hostage_ai", "1"]})), routes::Policy::Change);
}

/// An agent's requests come with the app window's header, GETs too: the real share-card routes
/// (whose GET wants it) answer, and a render answers an agent only {ok, template, width, height}.
#[tokio::test]
async fn agents_reach_the_get_routes_that_want_the_app_windows_header() {
    let ctx = Ctx {
        app: crate::share::local_routes().with_state(super::e2e_tests::state()),
        host: HOST.into(),
        changes: true,
        confirm: Arc::new(|_| true),
        log: Arc::new(Log::default()),
        st: None,
    };
    let v = catalog::call(&ctx, axum::http::Method::GET, "/api/cards", None, None).await.unwrap_or_else(|_| panic!("GET /api/cards"));
    assert!(v["templates"].as_array().is_some_and(|a| a.iter().any(|t| t["id"] == "match")), "{v}");
    let samples: Value = serde_json::from_str(include_str!("../share/samples.json")).unwrap();
    let card = samples["match"].clone();
    assert!(card.get("images").is_none());
    let r = catalog::call(&ctx, axum::http::Method::POST, "/api/cards/render", None, Some(card)).await.unwrap_or_else(|_| panic!("render"));
    let mut keys: Vec<&str> = r.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["height", "ok", "template", "width"], "{r}");
    assert_eq!(r["template"], "match");
}

/// The app's real reading routes (servers, HLTV, admins, saved settings, community roles) over a
/// scratch game, as the app window's listener has them (OnComputer set, as its guard does).
fn real_reads(st: Shared) -> Router {
    Router::new()
        .merge(crate::servers::routes())
        .merge(crate::hltv::routes())
        .merge(crate::admins::routes())
        .merge(crate::saved::routes())
        .merge(crate::roles::routes())
        .layer(axum::Extension(crate::server::OnComputer))
        .with_state(st)
}

/// The list service's stand-in for the roles routes: a claimed server with a webhook in its
/// settings, and an application with a SteamID and an invite.
async fn roles_service() -> String {
    let app = Router::new()
        .route("/roles/server", get(|| async {
            Json(json!({"official": false, "owner_linked": false, "address": "203.0.113.9:27015",
                        "settings": {"applications": true, "discord_webhook": "https://discord.com/api/webhooks/1/seedhook9", "token": "seedtok12"}}))
        }))
        .route("/roles/applications", get(|| async {
            Json(json!({"applications": [{"id": 5, "steamid": "STEAM_0:1:424242", "name": "Applicant", "state": "approved", "invite": "LS1.seedinvite10"}]}))
        }));
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.ok() });
    url
}

/// Agents send the app window's header on every request now: what they read through the real
/// handlers still has every secret hidden: join, RCON and HLTV passwords, tokens, webhooks, owner
/// codes, invites, and the SteamIDs the roles routes hide. (Admins' SteamIDs are shown on purpose:
/// giving and taking roles names them in the person's question.)
#[tokio::test(flavor = "multi_thread")]
async fn agent_reads_through_the_real_routes_hide_every_secret() {
    let root = scratch("secrets");
    // the game played from Play: an admin with a password in his note, saved settings with
    // passwords beside a real setting
    let hl = root.join("hl");
    let data = hl.join("cstrike/addons/amxmodx/data/gamemodes");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join("admins.json"), json!({"people": [{"id": "STEAM_0:1:777", "name": "SeedMod", "role": "admin", "note": "rcon_password \"seedrcon7\""}]}).to_string()).unwrap();
    std::fs::write(data.join("global.cfg"), "gm_trail 0\nrcon_password \"seedrcon5\"\nsv_password \"seedjoin5\"\n").unwrap();
    let st = super::e2e_tests::state();
    *st.current.write().unwrap() = Some(Arc::new(crate::game::Game::with_app_dir(&hl, "cstrike", &root.join("app"))));
    // one of the person's servers: passwords in its config, friends file, start options and HLTV
    let id = format!("agentsec{}", std::process::id());
    let srv = root.join("srv");
    let sdata = srv.join("cstrike/addons/amxmodx/data/gamemodes");
    std::fs::create_dir_all(&sdata).unwrap();
    std::fs::write(srv.join("cstrike/server.cfg"), "hostname \"Sec\"\nrcon_password \"seedrcon3\"\nsv_password \"seedjoin3\"\n").unwrap();
    std::fs::write(sdata.join("friends.ini"), json!({"password": "seedjoin1", "name": "Sec"}).to_string()).unwrap();
    let entry = json!({"id": id, "name": "Sec", "game": "cstrike", "port": 27999, "dir": srv, "kind": "windows", "ready": true,
                       "extra_args": "+sv_password seedjoin2 +rcon_password seedrcon2",
                       "hltv": {"enabled": true, "port": null, "delay": 30, "max_spectators": 32, "name": "", "password": "seedtv6", "record": false}});
    let list_file = crate::sys::app_dir().join("servers.json");
    let before = std::fs::read_to_string(&list_file).ok();
    let mut list: Vec<Value> = before.as_deref().and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
    list.push(entry);
    crate::sys::write_atomic(&list_file, serde_json::to_string(&list).unwrap().as_bytes()).unwrap();
    // claimed on Loner-Strike's list, with an owner code on the card
    let token = crate::sys::app_dir().join("secrets").join(format!("roles-{id}.token"));
    std::fs::create_dir_all(token.parent().unwrap()).unwrap();
    std::fs::write(&token, "lsr1_seedtoken8").unwrap();
    crate::roles::seed_owner_code(&id, "SEEDOWNER11", u64::MAX / 2);
    std::env::set_var("LS_ROLES_URL", roles_service().await);

    let t = T {
        ctx: Ctx { app: real_reads(st), host: HOST.into(), changes: false, confirm: Arc::new(|_| false), log: Arc::new(Log::default()), st: None },
        calls: Arc::default(),
        asked: Arc::default(),
        sessions: rpc::Sessions::default(),
    };
    let seeds = ["seedrcon7", "seedrcon5", "seedjoin5", "seedrcon3", "seedjoin3", "seedjoin1", "seedjoin2", "seedrcon2", "seedtv6", "lsr1_seedtoken8", "seedtoken8", "SEEDOWNER11", "seedhook9", "seedtok12", "LS1.seedinvite10", "seedinvite10", "424242"];
    let mut answers = vec![];
    for p in [
        "/api/admins".to_string(), "/api/admins/supporters".into(), "/api/app/saved-settings".into(), "/api/servers".into(),
        format!("/api/servers/{id}/hltv"), format!("/api/servers/{id}/security"), format!("/api/roles/server/{id}"), format!("/api/roles/server/{id}/applications"),
    ] {
        let r = call_tool(&t, "app_call", json!({"method": "GET", "path": p})).await;
        answers.push((p, r["isError"] == true, text(&r)));
    }
    let r = call_tool(&t, "settings_list", json!({"search": "gm_trail", "values": true})).await;
    answers.push(("settings_list".into(), r["isError"] == true, text(&r)));
    let _ = std::fs::remove_file(&token);
    std::env::remove_var("LS_ROLES_URL");
    match before {
        Some(b) => crate::sys::write_atomic(&list_file, b.as_bytes()).unwrap(),
        None => drop(std::fs::remove_file(&list_file)),
    }
    for (p, _, a) in &answers {
        for s in seeds {
            assert!(!a.contains(s), "{p} shows {s}: {a}");
        }
    }
    // and they did answer (the header got them in), with what was seeded around the secrets
    let said = |p: &str| answers.iter().find(|(x, _, _)| x == p).map(|(_, e, a)| (*e, a.clone())).unwrap();
    for p in ["/api/admins", "/api/admins/supporters", "/api/app/saved-settings", "/api/servers", "settings_list"] {
        let (e, a) = said(p);
        assert!(!e && !a.contains("forbidden"), "{p}: {a}");
    }
    assert!(said("/api/admins").1.contains("SeedMod"));
    assert!(said("/api/app/saved-settings").1.contains("gm_trail") && said("/api/servers").1.contains(&id));
    let (e, a) = said(&format!("/api/roles/server/{id}"));
    assert!(!e && a.contains("\"claimed\":true") && a.contains("owner_code"), "{a}");
    let (e, a) = said(&format!("/api/roles/server/{id}/applications"));
    assert!(!e && a.contains("Applicant"), "{a}");
}

/// The header changes nothing an agent may do: every route through app_call goes, asks or is
/// refused exactly as routes::policy says (decided before anything is sent), and the requests that
/// go carry x-panel. A sample of each kind is named too.
#[tokio::test]
async fn agent_writes_keep_their_policy_with_the_header() {
    use routes::Policy;
    let mut wrong = vec![];
    for (m, p) in routes::ROUTES {
        let path = p.split('/').map(|x| if x.starts_with(':') { "x1" } else { x }).collect::<Vec<_>>().join("/");
        let t0 = t(true, false, false, 0);
        let pol = routes::policy(m, &path, &json!({}));
        let r = call_tool(&t0, "app_call", json!({"method": m, "path": path, "body": {}})).await;
        let reached = t0.calls.lock().unwrap().iter().any(|c| c.starts_with(&format!("{m} {path} ")) || c.starts_with(&format!("{m} {path}?")));
        let asked = !t0.asked.lock().unwrap().is_empty();
        let ok = match &pol {
            Policy::Read | Policy::Change => reached && !asked,
            // (adding a remote server is refused before the question when its machine isn't confirmed)
            Policy::Ask(_) => !reached && (asked || r["isError"] == true),
            Policy::UserOnly(_) => !reached && !asked && r["isError"] == true,
        };
        if !ok {
            wrong.push(format!("{m} {p}: {pol:?}, reached {reached}, asked {asked}: {}", text(&r)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    for (p, b) in [
        ("/api/career/x1/delete", json!({})), ("/api/tools/skins/apply", json!({"id": "s1"})), ("/api/botsprays/remove", json!({"file": "u_1.spr"})),
        ("/api/cards/copy", json!({"template": "match", "data": {"score": "16-9"}})), ("/api/app/launch", json!({})), ("/api/servers/x1/stop", json!({})),
    ] {
        assert!(matches!(routes::policy("POST", p, &b), Policy::Ask(_)), "{p}");
    }
    for p in ["/api/career/new", "/api/app/overlay", "/api/botsprays/add", "/api/app/saved-settings", "/api/tools/skins/decals", "/api/cards/render"] {
        assert!(routes::CHANGES.contains(&p));
        assert_eq!(routes::policy("POST", p, &json!({})), Policy::Change, "{p}");
    }
}

/// A bot spray added to one of the person's servers goes to everyone who joins it: asked, naming
/// the spray and the server. Added to the game played from Play it stays a plain change.
#[tokio::test]
async fn a_bot_spray_for_a_server_asks() {
    let body = json!({"name": "Smiley", "image": "data:image/png;base64,AA=="});
    let local = t(true, false, false, 0);
    let r = call_tool(&local, "app_call", json!({"method": "POST", "path": "/api/botsprays/add", "body": body})).await;
    assert!(local.asked.lock().unwrap().is_empty(), "{}", text(&r));
    assert!(local.calls.lock().unwrap().iter().any(|c| c.starts_with("POST /api/botsprays/add ")));
    // aimed at a server: asked, and a no stops it
    let no = t(true, false, false, 0);
    let r = call_tool(&no, "app_call", json!({"method": "POST", "path": "/api/botsprays/add", "body": body, "target": "mine"})).await;
    assert_eq!(r["isError"], true);
    let asked = no.asked.lock().unwrap().clone();
    assert!(asked.len() == 1 && asked[0].contains("bot spray \"Smiley\"") && asked[0].contains("downloads") && asked[0].contains("Mine"), "{asked:?}");
    assert!(!no.calls.lock().unwrap().iter().any(|c| c.starts_with("POST /api/botsprays/add")));
    // a yes sends it there
    let yes = t(true, true, false, 0);
    let _ = call_tool(&yes, "app_call", json!({"method": "POST", "path": "/api/botsprays/add", "body": body, "target": "mine"})).await;
    assert!(yes.calls.lock().unwrap().iter().any(|c| c.starts_with("POST /api/botsprays/add @mine")));
    // a server on another machine isn't a target at all; the rest of the sprays' routes are as they were
    let r = call_tool(&no, "app_call", json!({"method": "POST", "path": "/api/botsprays/add", "body": body, "target": "far"})).await;
    assert_eq!(r["isError"], true);
    assert_eq!(routes::on_a_server("/api/botsprays/set", &json!({})), None);
    assert_eq!(routes::policy("POST", "/api/botsprays/add", &body), routes::Policy::Change);
}

/// Career game feel: the settings are a plain change, a Hall of Fame round and deleting scrapbook
/// pictures ask, the report and the pictures are reads, and the game's MOTD page is never an
/// agent's route
#[test]
fn career_game_feel_routes() {
    let p = |m: &str, path: &str, b: Value| routes::policy(m, path, &b);
    assert_eq!(p("POST", "/api/career/c1/feel", json!({"set": {"ritual": "off"}, "mute": true})), routes::Policy::Change);
    assert!(matches!(p("POST", "/api/career/c1/feel", json!({"do": "hof", "night": "w3", "round": 24})), routes::Policy::Ask(q) if q.contains("Hall of Fame") && q.contains("w3")));
    assert!(matches!(p("POST", "/api/career/c1/feel", json!({"do": "scrapDelete", "night": "w3"})), routes::Policy::Ask(_)));
    assert!(matches!(p("POST", "/api/career/c1/feel", json!({"do": "other"})), routes::Policy::Ask(_)));
    assert_eq!(p("GET", "/api/career/c1/report", json!({})), routes::Policy::Read);
    assert_eq!(p("GET", "/api/career/c1/scrapbook/w3.png", json!({})), routes::Policy::Read);
    assert!(matches!(p("GET", "/career-report/abc", json!({})), routes::Policy::UserOnly(_)));
}

#[test]
fn bot_style_note_says_which_styles_run_the_era_playbooks() {
    let n = crate::mcp::settings_tools::note("gm_botstyle").expect("a note for the bot style");
    for s in ["5 Locked in", "7 Gods", "2 Matchmaking", "9 LAN party"] {
        let part = n.split("; ").find(|p| p.starts_with(s)).unwrap_or_else(|| panic!("{s} in {n}"));
        assert!(part.contains("era playbooks") || part.contains("era plays"), "{part}");
    }
    let pub_note = n.split("; ").find(|p| p.starts_with("1 Pub")).unwrap();
    assert!(!pub_note.contains("era playbooks") && !pub_note.contains("era plays"), "{pub_note}");
}

/// The built-in playbooks (tacbuiltin-200): a read through the Tactics route, an app_call read too, and the
/// rule said exactly (both sides off once the person's file has plans)
#[tokio::test]
async fn tactics_builtin_reads_the_built_in_playbook() {
    let off = t(false, true, false, 0);
    let _ = call_tool(&off, "tactics_builtin", json!({"map": "de_dust2", "version": "main"})).await;
    assert!(off.calls.lock().unwrap().iter().any(|c| c.starts_with("GET /api/tools/tactics/de_dust2/builtin?version=main")), "{:?}", off.calls.lock().unwrap());
    let r = call_tool(&off, "tactics_builtin", json!({"map": "de_dust2", "version": "all of them"})).await;
    assert_eq!(r["isError"], true);
    assert!(matches!(routes::policy("GET", "/api/tools/tactics/de_dust2/builtin", &json!({})), routes::Policy::Read));
    let d = crate::mcp::tactics_tools::specs().into_iter().find(|s| s.name == "tactics_builtin").unwrap().description;
    for w in ["BOTH sides", "a side at a time", "ownSides", "replace", "plays {t, ct}", "Locked in (5)", "Gods (7)", "Matchmaking (2)", "LAN party (9)", "plain bots", "Career", "follow-ups"] {
        assert!(d.contains(w), "tactics_builtin should say {w}");
    }
    assert!(routes::area_of("/api/tools/tactics").contains(":map/builtin") && routes::area_of("/api/tools/tactics").contains("replace: sides|both"));
}

/// "Your plans replace" (tacside-200): tactics_save's replace goes to the save as it is and is said in the question;
/// a word it doesn't know never reaches the app; left out, the save doesn't say (the file keeps its own)
#[tokio::test]
async fn tactics_save_passes_the_replace_switch() {
    let yes = t(true, true, false, 0);
    let _ = call_tool(&yes, "tactics_save", json!({"map": "de_box", "plans": [], "books": [], "replace": "both"})).await;
    assert!(yes.asked.lock().unwrap()[0].contains("on both sides"), "{:?}", yes.asked.lock().unwrap());
    assert!(yes.calls.lock().unwrap().iter().any(|c| c.starts_with("POST /api/tools/tactics/de_box/save") && c.contains(r#""replace":"both""#)), "{:?}", yes.calls.lock().unwrap());
    let r = call_tool(&yes, "tactics_save", json!({"map": "de_box", "plans": [], "books": [], "replace": "ct"})).await;
    assert_eq!(r["isError"], true);
    assert_eq!(yes.calls.lock().unwrap().iter().filter(|c| c.contains("/api/tools/tactics/de_box/save")).count(), 1);
    let _ = call_tool(&yes, "tactics_save", json!({"map": "de_box", "plans": [], "books": []})).await;
    let calls = yes.calls.lock().unwrap().clone();
    assert!(calls.iter().filter(|c| c.contains("/api/tools/tactics/de_box/save")).last().is_some_and(|c| !c.contains("replace")), "{calls:?}");
    let d = crate::mcp::tactics_tools::specs().into_iter().find(|s| s.name == "tactics_read").unwrap().description;
    assert!(d.contains("replace: what the map's own plans replace"), "tactics_read should say replace");
}

#[test]
fn tactics_read_names_every_built_in_mode_book() {
    let d = crate::mcp::tactics_tools::specs().into_iter().find(|s| s.name == "tactics_read").unwrap().description;
    assert!(d.contains("built-in mode book"), "{d}");
    for (map, _) in crate::tools::tactics::modebooks::BOOKS {
        assert!(d.contains(map), "tactics_read should name {map}'s mode book");
    }
}

/// Settings › Accessibility's color vision mode is an agent's plain change, and its area says the
/// modes (polish-120).
#[test]
fn color_vision_is_a_described_change() {
    assert_eq!(routes::policy("POST", "/api/app/prefs", &json!({"color_vision": "tritanopia"})), routes::Policy::Change);
    assert_eq!(routes::policy("GET", "/api/app/prefs", &json!({})), routes::Policy::Read);
    let words = routes::area_of("/api/app/prefs");
    for m in crate::prefs::COLOR_VISION {
        assert!(words.contains(m), "{m}");
    }
}

/// R-053: switching off the app's own automatic updates (security fixes with them) is the
/// person's alone; on again, and the other preferences, stay plain changes. A server's
/// Loner-Strike updates switched off is asked about.
#[test]
fn switching_off_app_updates_is_the_persons() {
    for off in [json!({"auto_update": false}), json!({"auto_update": "no"}), json!({"auto_update": 0}), json!({"auto_backups": false, "auto_update": false})] {
        assert!(matches!(routes::policy("POST", "/api/app/prefs", &off), routes::Policy::UserOnly(_)), "{off}");
    }
    for plain in [json!({"auto_update": true}), json!({"auto_update": null}), json!({"auto_backups": false}), json!({"keep_servers": true})] {
        assert_eq!(routes::policy("POST", "/api/app/prefs", &plain), routes::Policy::Change, "{plain}");
    }
    match routes::policy("POST", "/api/servers/s1", &json!({"auto_update": false})) {
        routes::Policy::Ask(q) => assert!(q.contains("automatic Loner-Strike updates"), "{q}"),
        p => panic!("{p:?}"),
    }
    assert_eq!(routes::policy("POST", "/api/servers/s1", &json!({"auto_update": true})), routes::Policy::Change);
}

/// R-021: joining from the server browser asks to start the game; with restart (a game open
/// outside Steam is closed first) the question says the game closes and what's lost.
#[test]
fn browser_join_that_closes_the_game_says_so() {
    let plain = routes::policy("POST", "/api/browser/connect", &json!({"address": "203.0.113.7:27015"}));
    let routes::Policy::Ask(q) = &plain else { panic!("{plain:?}") };
    assert!(!q.contains("close"), "{q}");
    for restart in [json!(true), json!("yes")] {
        let p = routes::policy("POST", "/api/browser/connect", &json!({"address": "203.0.113.7:27015", "restart": restart}));
        let routes::Policy::Ask(q) = &p else { panic!("{p:?}") };
        assert!(q.contains("close your open game") && q.contains("unsaved"), "{q}");
    }
}

/// R-038: keeping fewer Play review recordings (or less disk) deletes the ones past it, so it's
/// asked, with the numbers; on or off and raising them stay plain changes.
#[test]
fn coach_keeping_fewer_recordings_asks() {
    let now = crate::playcoach::settings();
    assert_eq!(routes::policy("POST", "/api/coach/settings", &json!({"on": true})), routes::Policy::Change);
    assert_eq!(routes::policy("POST", "/api/coach/settings", &json!({"keep": (now.keep + 1).min(100), "cap_mb": now.cap_mb})), routes::Policy::Change);
    let mut lowers = vec![json!({"keep": "few"}), json!({"cap_mb": -1})];
    if now.keep > 1 {
        lowers.push(json!({"keep": now.keep - 1, "on": true}));
    }
    for lower in lowers {
        let p = routes::policy("POST", "/api/coach/settings", &lower);
        let routes::Policy::Ask(q) = &p else { panic!("{lower}: {p:?}") };
        assert!(q.contains("deleted for good"), "{q}");
    }
    let p = routes::policy("POST", "/api/coach/settings", &json!({"cap_mb": 50}));
    if now.cap_mb > 50 {
        let routes::Policy::Ask(q) = &p else { panic!("{p:?}") };
        assert!(q.contains("within 50 MB"), "{q}");
    }
}

/// R-039: saving a drill under the id of one of the person's own drills replaces it, so it's
/// asked with that drill's name (app_call and practice_drill_save alike); a new id isn't, and
/// clearing every placed spot asks.
#[tokio::test]
async fn saving_over_your_own_drill_asks() {
    let id = "qa-fix5-r039";
    let dir = crate::practice::drill::drills_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{id}.lsdrill"));
    let _ = std::fs::remove_file(&file);
    assert_eq!(routes::policy("POST", "/api/practice/drills/save", &json!({"id": id, "name": "New one", "kind": "aim", "map": "de_dust2"})), routes::Policy::Change);
    assert_eq!(routes::policy("POST", "/api/practice/routes/de_dust2", &json!({"id": id, "name": "New one"})), routes::Policy::Change);
    std::fs::write(&file, json!({"id": id, "name": "My \"banana\" smokes \u{202E}", "kind": "aim", "map": "de_dust2"}).to_string()).unwrap();
    for path in ["/api/practice/drills/save", "/api/practice/routes/de_dust2"] {
        let p = routes::policy("POST", path, &json!({"id": id, "name": "Agent's", "kind": "aim", "map": "de_dust2"}));
        let routes::Policy::Ask(q) = &p else { panic!("{path}: {p:?}") };
        assert!(q.contains("save over your practice drill") && !q.contains('\u{202E}'), "{q}");
    }
    // the typed tool asks too
    let asked: Arc<Mutex<Vec<String>>> = Arc::default();
    let a2 = asked.clone();
    let ctx = Ctx {
        app: Router::new().fallback(|| async { Json(json!({"ok": true})) }),
        host: HOST.into(),
        changes: true,
        confirm: Arc::new(move |q| {
            a2.lock().unwrap().push(q);
            false
        }),
        log: Arc::new(Log::default()),
        st: None,
    };
    let r = catalog::call_tool(&ctx, "practice_drill_save", json!({"drill": {"id": id, "name": "Agent's", "kind": "aim", "map": "de_dust2"}})).await;
    assert_eq!(asked.lock().unwrap().len(), 1, "{r}");
    assert!(asked.lock().unwrap()[0].contains("save over your practice drill"));
    let _ = std::fs::remove_file(&file);
    match routes::policy("POST", "/api/practice/placed/clear", &json!({})) {
        routes::Policy::Ask(q) => assert!(q.contains("every bot spot"), "{q}"),
        p => panic!("{p:?}"),
    }
}

/// S-015: saving a compile profile with replace over one of the person's own replaces it (its
/// stages, switches and note), so it's asked with that profile's name, as deleting one is
/// (app_call and compile_profile_save alike); a new name, or no replace, isn't.
#[tokio::test]
async fn saving_over_your_own_compile_profile_asks() {
    use crate::tools::compileprofiles::{delete_in, profiles_file, save_in, Profile, Stages, Switches};
    let name = "QA r2b6 banana's (lit)";
    let file = profiles_file();
    let _ = delete_in(&file, name);
    let body = |replace: bool| json!({"name": format!("  {}  ", name.to_uppercase()), "replace": replace, "stages": {"vis": true, "rad": true}, "switches": {"rad": "-bounce 2"}});
    assert_eq!(routes::policy("POST", "/api/tools/compile/profiles/save", &body(true)), routes::Policy::Change, "no profile of that name yet");
    save_in(&file, Profile { name: name.into(), note: "hand-tuned".into(), stages: Stages { vis: true, rad: true }, switches: Switches { rad: "-bounce 4".into(), ..Default::default() } }, false).unwrap();
    assert_eq!(routes::policy("POST", "/api/tools/compile/profiles/save", &body(false)), routes::Policy::Change, "without replace the save is refused, nothing to ask");
    let p = routes::policy("POST", "/api/tools/compile/profiles/save", &body(true));
    let routes::Policy::Ask(q) = &p else { panic!("{p:?}") };
    assert!(q.contains("save over your compile profile") && q.contains("QA r2b6 banana's (lit)") && q.contains("-bounce 2"), "{q}");
    // the typed tool asks too, and saves nothing when the person says no
    let asked: Arc<Mutex<Vec<String>>> = Arc::default();
    let a2 = asked.clone();
    let posted: Arc<Mutex<u32>> = Arc::default();
    let p2 = posted.clone();
    let ctx = Ctx {
        app: Router::new().fallback(move || {
            *p2.lock().unwrap() += 1;
            async { Json(json!({"ok": true})) }
        }),
        host: HOST.into(),
        changes: true,
        confirm: Arc::new(move |q| {
            a2.lock().unwrap().push(q);
            false
        }),
        log: Arc::new(Log::default()),
        st: None,
    };
    let _ = catalog::call_tool(&ctx, "compile_profile_save", json!({"name": name, "rad_switches": "-bounce 2"})).await;
    assert!(asked.lock().unwrap().is_empty(), "no replace: nothing asked");
    let r = catalog::call_tool(&ctx, "compile_profile_save", json!({"name": name, "rad_switches": "-bounce 2", "replace": true})).await;
    assert_eq!(asked.lock().unwrap().len(), 1, "{r}");
    assert!(asked.lock().unwrap()[0].contains("save over your compile profile"));
    assert_eq!(*posted.lock().unwrap(), 1, "only the save without replace reached the app");
    delete_in(&file, name).unwrap();
}

/// Fliers through MCP (ls_creature_ver 5): creature_type_save takes the new keys by their file
/// names (movement, cruise_height, hover_range, roost, flock, projectile, projectile_speed,
/// projectile_sprite, volley, head_damage, anim_roost, snd_fly), writes them into creatures.ini as
/// the brain reads them, and creature_type_read gives them back intact; the built-in fliers read
/// as the brain has them, and a later save of one key keeps the rest.
#[tokio::test(flavor = "multi_thread")]
async fn a_flier_saves_and_reads_back_through_the_creature_tools() {
    use crate::tools::creatures::FILE_REL;
    let root = scratch("flier");
    let hl = root.join("hl");
    std::fs::create_dir_all(hl.join("cstrike")).unwrap();
    let st = super::e2e_tests::state();
    *st.current.write().unwrap() = Some(Arc::new(crate::game::Game::with_app_dir(&hl, "cstrike", &root.join("app"))));
    let t = T {
        ctx: Ctx { app: crate::tools::creatures::routes().with_state(st), host: HOST.into(), changes: true, confirm: Arc::new(|_| true), log: Arc::new(Log::default()), st: None },
        calls: Arc::default(),
        asked: Arc::default(),
        sessions: rpc::Sessions::default(),
    };
    let flier = json!({"name": "qa_flier", "base": "zombie", "movement": "fly", "cruise_height": 256, "hover_range": [200, 500], "roost": true, "flock": "2 4",
                       "attack": "ranged", "attack_range": 900, "projectile": true, "projectile_speed": 450, "projectile_sprite": "sprites/bigspit.spr", "volley": 3,
                       "head_damage": 2.5, "anim_roost": "Subtle_fidget", "snd_fly": "boid/boid_idle1.wav"});
    let r = call_tool(&t, "creature_type_save", json!({"type": flier})).await;
    assert_eq!(r["isError"], false, "{}", text(&r));
    let ini = std::fs::read_to_string(hl.join("cstrike").join(FILE_REL)).unwrap();
    for line in ["[qa_flier]", "base = zombie", "movement = fly", "cruise_height = 256", "hover_range = 200 500", "roost = 1", "flock = 2 4", "attack = ranged", "projectile = 1",
                 "projectile_speed = 450", "projectile_sprite = sprites/bigspit.spr", "volley = 3", "head_damage = 2.5", "anim_roost = Subtle_fidget", "snd_fly = boid/boid_idle1.wav"] {
        assert!(ini.lines().any(|l| l == line), "{line}: {ini}");
    }
    // only the flier: no other type got a new key written
    assert_eq!(ini.lines().filter(|l| l.starts_with('[')).count(), 1, "{ini}");

    let read = |name: &'static str| {
        let t = &t;
        async move {
            let r = call_tool(t, "creature_type_read", json!({"name": name})).await;
            assert_eq!(r["isError"], false, "{}", text(&r));
            serde_json::from_str::<Value>(&text(&r)).unwrap()
        }
    };
    let v = read("qa_flier").await;
    assert_eq!((v["movement"].clone(), v["cruise_height"].clone(), v["hover_range"].clone(), v["roost"].clone(), v["flock"].clone()), (json!("fly"), json!(256.0), json!([200.0, 500.0]), json!(true), json!([2, 4])));
    assert_eq!((v["projectile"].clone(), v["projectile_speed"].clone(), v["projectile_sprite"].clone(), v["volley"].clone(), v["head_damage"].clone()), (json!(true), json!(450.0), json!("sprites/bigspit.spr"), json!(3), json!(2.5)));
    assert_eq!((v["anim_roost"].clone(), v["snd_fly"].clone(), v["anim"][6].clone(), v["snd"][7].clone()), (json!("Subtle_fidget"), json!("boid/boid_idle1.wav"), json!("Subtle_fidget"), json!("boid/boid_idle1.wav")));
    assert_eq!(v["snd_idle"], v["snd"][0]);
    for k in ["movement", "cruise_height", "hover_range", "roost", "flock", "projectile", "projectile_speed", "projectile_sprite", "volley", "head_damage", "anim_roost", "snd_fly"] {
        assert!(v["set"].as_array().unwrap().iter().any(|x| x == k), "{k} set: {}", v["set"]);
    }
    assert!(v["summary"].as_str().unwrap().contains("flies"), "{}", v["summary"]);

    // one key later: the rest stay
    let r = call_tool(&t, "creature_type_save", json!({"type": {"name": "qa_flier", "cruise_height": 300, "flock": [1, 1]}})).await;
    assert_eq!(r["isError"], false, "{}", text(&r));
    let v = read("qa_flier").await;
    assert_eq!((v["cruise_height"].clone(), v["flock"].clone(), v["hover_range"].clone(), v["anim_roost"].clone()), (json!(300.0), json!([1, 1]), json!([200.0, 500.0]), json!("Subtle_fidget")));

    // the built-in fliers, and the list says who flies
    let v = read("stukabat").await;
    assert_eq!((v["movement"].clone(), v["roost"].clone(), v["flock"].clone(), v["builtin"].clone()), (json!("fly"), json!(true), json!([3, 5]), json!(true)));
    let v = read("controller").await;
    assert_eq!((v["projectile"].clone(), v["volley"].clone(), v["hover_range"].clone()), (json!(true), json!(3), json!([300.0, 700.0])));
    let r = call_tool(&t, "creature_types", json!({})).await;
    let list: Value = serde_json::from_str(&text(&r)).unwrap();
    let movement = |n: &str| list["types"].as_array().unwrap().iter().find(|x| x["name"] == n).map(|x| x["movement"].clone());
    assert_eq!((movement("controller"), movement("zombie"), movement("qa_flier")), (Some(json!("fly")), Some(json!("walk")), Some(json!("fly"))));

    // a bad value is refused before anything is written
    let before = std::fs::read_to_string(hl.join("cstrike").join(FILE_REL)).unwrap();
    let r = call_tool(&t, "creature_type_save", json!({"type": {"name": "qa_flier", "projectile_sprite": "models/x.mdl"}})).await;
    assert!(r["isError"] == true || text(&r).contains("Not saved"), "{}", text(&r));
    assert_eq!(std::fs::read_to_string(hl.join("cstrike").join(FILE_REL)).unwrap(), before);
    let _ = std::fs::remove_dir_all(&root);
}

/// Surf ramps (the map editor's Ramp tool): reading the ramps and previewing one are plain reads,
/// making, editing or keeping one as brushes a plain change; the typed tools say the same.
#[test]
fn surf_ramp_routes_and_tools() {
    assert_eq!(routes::policy("GET", "/api/tools/editor/ramps", &json!({})), routes::Policy::Read);
    assert_eq!(routes::policy("GET", "/api/tools/editor/ramp/preview", &json!({})), routes::Policy::Read);
    for op in ["add", "edit", "keep_brushes"] {
        assert_eq!(routes::policy("POST", "/api/tools/editor/ramp", &json!({"op": op, "group": 3, "spec": {}, "replace_hand_edits": true})), routes::Policy::Change, "{op}");
    }
    let tools = catalog::tool_list();
    let read = |n: &str| tools.iter().find(|t| t["name"] == n).unwrap_or_else(|| panic!("{n}"))["annotations"]["readOnlyHint"] == true;
    assert!(read("editor_ramps") && read("editor_ramp_preview"));
    for n in ["editor_ramp_add", "editor_ramp_edit", "editor_ramp_keep_brushes"] {
        assert!(!read(n), "{n} changes the map");
        let t = tools.iter().find(|t| t["name"] == n).unwrap();
        assert!(t["description"].as_str().unwrap().contains("undo step"), "{n}");
    }
}
