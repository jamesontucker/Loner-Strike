use super::*;
use crate::editor::geom::{brush_polygons, is_valid};
use crate::editor::doc::MAX_PICTURE_SIDE;
use crate::editor::math::{v3, Vec3};
use crate::editor::ops::make_box;
use crate::tools::editor::tests::T;
use base64::Engine;

/// A portal file as SDHLT writes it: the leaf count, the portal count, a portal a line.
const PRT: &str = "3\n2\n4 0 1 (0 0 0 ) (0 128 0 ) (0 128 128 ) (0 0 128 ) \n4 1 2 (256.5 0 0 ) (256.5 64 0 ) (256.5 64 64 ) (256.5 0 64 ) \n";

#[test]
fn portal_files_are_read() {
    let (leafs, p) = parse_prt(PRT).unwrap();
    assert_eq!(leafs, 3);
    assert_eq!(p.len(), 2);
    assert_eq!(p[1].1, [1, 2]);
    assert_eq!(p[1].0[0], [256.5, 0.0, 0.0]);
    // Quake's tools put PRT1 first
    assert_eq!(parse_prt(&format!("PRT1\n{PRT}")).unwrap().1.len(), 2);
    assert!(parse_prt("PRT2\n1\n1\n").unwrap_err().contains("another engine"));
    // damaged: a count that doesn't match, corners missing, not numbers
    assert!(parse_prt("3\n3\n4 0 1 (0 0 0 ) (0 1 0 ) (0 1 1 ) (0 0 1 )\n").is_err());
    assert!(parse_prt("3\n1\n4 0 1 (0 0 0 ) (0 1 0 )\n").is_err());
    assert!(parse_prt("hello\n").is_err());
    assert!(parse_prt("").is_err());
}

/// A map with a known uid, open in `t`'s editor.
fn open_map(t: &T, name: &str) -> String {
    let mut d = crate::tools::editor::starter_map();
    let uid = crate::editor::doc::new_uid();
    d.editor.uid = Some(uid.clone());
    t.ed.install(d, name.into(), None, &[]);
    uid
}

#[tokio::test]
async fn portals_from_a_compile_and_from_a_file() {
    let _g = TEST_LOCK.lock().await;
    let dir = std::env::temp_dir().join(format!("ls-prt-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("my_map.prt");
    std::fs::write(&f, PRT).unwrap();
    // U-026: a compile's portals are kept only for the map open in the editor (a document that
    // isn't open, or none, leaves what's there)
    set_portals(None);
    from_compile(&f, None, "my_map");
    from_compile(&f, Some("5a0c7a43-0000-4000-8000-000000000000"), "my_map");
    assert!(portals().is_none());
    // as the compile of the open map hands them over after BSP
    let t = T::new();
    let uid = open_map(&t, "my_map");
    let (leafs, polys) = parse_prt(PRT).unwrap();
    set_portals(Some(Portals { file: "my_map.prt".into(), from: "compile", map: "my_map".into(), doc: Some(uid.clone()), leafs, polys }));
    let s = t.get("/api/tools/editor/portals?summary=1").await;
    assert_eq!((s["loaded"].as_bool(), s["count"].as_u64(), s["leafs"].as_u64(), s["map"].as_str()), (Some(true), Some(2), Some(3), Some("my_map")));
    assert!(s.get("portals").is_none());
    assert_eq!(s["biggest"][0]["area"].as_f64(), Some(16384.0));
    let full = t.get("/api/tools/editor/portals").await;
    assert_eq!(full["portals"][0].as_array().unwrap().len(), 12);
    // U-026: another map opened: they aren't its portals, so nothing is drawn over it
    let other = open_map(&t, "de_other");
    assert_eq!(t.get("/api/tools/editor/portals").await["loaded"].as_bool(), Some(false));
    assert_eq!(t.get("/api/tools/editor/portals?summary=1").await["loaded"].as_bool(), Some(false));
    // cleared, then loaded from a file (the dialog's pick, named in test builds): the open map's
    t.post("/api/tools/editor/portals/clear", json!({})).await;
    assert_eq!(t.get("/api/tools/editor/portals").await["loaded"].as_bool(), Some(false));
    let v = t.post("/api/tools/editor/portals/load", json!({"path": f.to_string_lossy()})).await;
    assert_eq!((v["from"].as_str(), v["count"].as_u64(), v["map"].as_str()), (Some("file"), Some(2), Some("my_map")));
    assert_eq!(portals().unwrap().doc.as_deref(), Some(other.as_str()));
    // only .prt files
    std::fs::write(dir.join("x.txt"), PRT).unwrap();
    let e = t.post("/api/tools/editor/portals/load", json!({"path": dir.join("x.txt").to_string_lossy()})).await;
    assert!(e["error"].as_str().unwrap().contains(".prt"));
    // pages that aren't the app's can't change it
    let (st, _) = t.raw("POST", "/api/tools/editor/portals/clear", Some(json!({})), false).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    set_portals(None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// U-072: a portal file within the size cap but with more corners than the editor shows is
/// refused while it's read (never turned into gigabytes for the page).
#[test]
fn huge_portal_files_stop_while_read() {
    let line = format!("256 0 1 {}\n", "(1 2 3 ) ".repeat(256));
    let n = 8000; // 8000 x 256 corners = 2 048 000
    let text = format!("2\n{n}\n{}", line.repeat(n));
    assert!((text.len() as u64) < MAX_PRT);
    assert!(parse_prt(&text).unwrap_err().contains("bigger than this editor shows"));
    // just under the cap reads
    let n = 7800;
    let text = format!("2\n{n}\n{}", line.repeat(n));
    assert_eq!(parse_prt(&text).unwrap().1.len(), n);
}

/// The picture upload as the page sends it: the file itself, with x-panel (or not).
async fn upload(t: &T, query: &str, bytes: Vec<u8>, panel: bool) -> (StatusCode, Value) {
    use tower::ServiceExt;
    let mut req = axum::http::Request::builder().method("POST").uri(format!("/api/tools/editor/background-upload?{query}")).header("host", "127.0.0.1:8027").header("content-type", "application/octet-stream").header("content-length", bytes.len());
    if panel {
        req = req.header("x-panel", "1");
    }
    let res = crate::tools::editor::routes_with(t.ed.clone()).with_state(t.st.clone()).oneshot(req.body(axum::body::Body::from(bytes)).unwrap()).await.unwrap();
    let status = res.status();
    let b = axum::body::to_bytes(res.into_body(), 1 << 20).await.unwrap();
    (status, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

/// A picture of noise (it doesn't compress): a w x h PNG of about 3 bytes a pixel.
fn noise_png(w: u32, h: u32, seed: u32) -> Vec<u8> {
    let mut img = image::RgbImage::new(w, h);
    let mut x = seed | 1;
    for p in img.pixels_mut() {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        *p = image::Rgb([x as u8, (x >> 8) as u8, (x >> 16) as u8]);
    }
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

fn png(w: u32, h: u32, alpha: bool) -> Vec<u8> {
    let mut img = image::RgbaImage::new(w, h);
    for (x, y, p) in img.enumerate_pixels_mut() {
        *p = image::Rgba([(x * 7) as u8, (y * 5) as u8, 90, if alpha && x < w / 2 { 100 } else { 255 }]);
    }
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn pictures_are_kept_small_and_in_a_plain_format() {
    let p = picture_from(&png(64, 32, false), "C:\\plans\\floor.png").unwrap();
    assert_eq!((p.mime.as_str(), p.width, p.height, p.name.as_str()), ("image/jpeg", 64, 32, "floor.png"));
    let a = picture_from(&png(16, 16, true), "x.png").unwrap();
    assert_eq!(a.mime, "image/png");
    // the same picture has the same key
    assert_eq!(picture_key(&p), picture_key(&picture_from(&png(64, 32, false), "other.png").unwrap()));
    assert_ne!(picture_key(&p), picture_key(&a));
    // too big a side is scaled down
    let big = picture_from(&png(MAX_PICTURE_SIDE + 904, 100, false), "wide.png").unwrap();
    assert_eq!(big.width, MAX_PICTURE_SIDE);
    assert!(picture_from(b"not a picture", "x.png").is_err());
}

#[tokio::test]
async fn background_pictures_are_undoable_and_saved_with_the_project() {
    let t = T::new();
    let mut d = crate::tools::editor::starter_map();
    d.insert_brush(make_box(v3(1000.0, 1000.0, 0.0), v3(1064.0, 1064.0, 64.0), "CRATE"));
    t.ed.install(d, "bg_test".into(), None, &[]);
    let data = base64::engine::general_purpose::STANDARD.encode(png(200, 100, false));
    // load into Top (the file itself, U-003): centered on the map, scale 1, half strength
    let (st, v) = upload(&t, "view=top&name=plan.png", png(200, 100, false), true).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["changed"].as_bool(), Some(true), "{v}");
    let b = &v["backgrounds"][0];
    assert_eq!((b["view"].as_str(), b["scale"].as_f64(), b["opacity"].as_f64(), b["width"].as_u64(), b["name"].as_str()), (Some("top"), Some(1.0), Some(0.5), Some(200), Some("plan.png")));
    let key = b["picture"].as_str().unwrap().to_string();
    let (st, bytes) = t.raw("GET", &format!("/api/tools/editor/background/{key}"), None, false).await;
    assert_eq!(st, StatusCode::OK);
    assert!(bytes.starts_with(&[0xFF, 0xD8]), "a JPEG");
    // the doc lists it (without the picture's data)
    let doc = t.get("/api/tools/editor/doc").await;
    assert_eq!(doc["editor"]["backgrounds"][0]["picture"].as_str(), Some(key.as_str()));
    assert!(!doc.to_string().contains(&data[..64]));
    // settings, then undo and redo
    t.post("/api/tools/editor/background", json!({"view": "top", "action": "set", "scale": 2.5, "offset": [128, -64], "opacity": 0.8})).await;
    t.post("/api/tools/editor/background", json!({"view": "top", "action": "set", "opacity": 0.3})).await;
    let doc = t.get("/api/tools/editor/doc").await;
    let b = &doc["editor"]["backgrounds"][0];
    assert_eq!((b["scale"].as_f64(), b["offset"][0].as_f64(), b["opacity"].as_f64()), (Some(2.5), Some(128.0), Some(0.3)));
    // (both slider moves of one view are one undo step)
    t.post("/api/tools/editor/undo", json!({})).await;
    let doc = t.get("/api/tools/editor/doc").await;
    assert_eq!(doc["editor"]["backgrounds"][0]["scale"].as_f64(), Some(1.0));
    t.post("/api/tools/editor/redo", json!({})).await;
    // remove and undo
    t.post("/api/tools/editor/background", json!({"view": "top", "action": "remove"})).await;
    assert_eq!(t.get("/api/tools/editor/doc").await["editor"]["backgrounds"].as_array().map(Vec::len), Some(0));
    t.post("/api/tools/editor/undo", json!({})).await;
    assert_eq!(t.get("/api/tools/editor/doc").await["editor"]["backgrounds"][0]["opacity"].as_f64(), Some(0.3));
    // saved with the project and read back
    let json_text = t.ed.lock().as_ref().unwrap().doc.to_json();
    let back = MapDocument::from_json(&json_text).unwrap();
    assert_eq!(back.editor.backgrounds.len(), 1);
    assert!(back.editor.pictures.contains_key(&key));
    // a picture no view uses isn't saved
    t.post("/api/tools/editor/background", json!({"view": "top", "action": "remove"})).await;
    let json_text = t.ed.lock().as_ref().unwrap().doc.to_json();
    assert!(!json_text.contains("pictures"));
    // bad settings and views are refused
    for bad in [json!({"view": "3d", "action": "set"}), json!({"view": "front", "action": "set", "scale": 2}), json!({"view": "top", "action": "set", "scale": 0}), json!({"view": "top", "action": "set", "opacity": 3})] {
        assert!(t.post("/api/tools/editor/background", bad.clone()).await["error"].is_string(), "{bad}");
    }
    for q in ["view=3d", "view=top&scale=0", "view=top&opacity=3", "view=top&x=5", "view=top&x=1e9&y=0"] {
        let (_, v) = upload(&t, q, png(8, 8, false), true).await;
        assert!(v["error"].is_string(), "{q}: {v}");
    }
    let (_, v) = upload(&t, "view=top", b"!!".to_vec(), true).await;
    assert!(v["error"].as_str().unwrap().contains("isn't a picture"), "{v}");
    let (_, v) = upload(&t, "view=top", vec![], true).await;
    assert!(v["error"].is_string(), "{v}");
    // the old way (base64 in JSON) says where the file goes
    let (st, b) = t.raw("POST", "/api/tools/editor/background", Some(json!({"view": "top", "action": "load", "data": data})), true).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert!(String::from_utf8_lossy(&b).contains("background-upload"));
    // pages that aren't the app's can't send one
    assert_eq!(upload(&t, "view=top", png(8, 8, false), false).await.0, StatusCode::FORBIDDEN);
}

/// U-003: a picture of a few MB (a photo of a floor plan, a big screenshot) gets in: the page
/// and agents send the file itself, up to the 32 MB cap; a bigger one is refused, before it's
/// read when it says its size, and while it's read when it doesn't.
#[tokio::test]
async fn big_pictures_get_in_and_too_big_ones_are_refused() {
    let t = T::new();
    open_map(&t, "bg_big");
    let big = noise_png(1600, 1200, 0x9e37_79b9);
    assert!(big.len() > 3 << 20, "{}", big.len());
    let (st, v) = upload(&t, "view=front&name=scan.png&scale=8&x=0&y=128&opacity=0.7", big, true).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let b = &v["backgrounds"][0];
    assert_eq!((b["view"].as_str(), b["width"].as_u64(), b["scale"].as_f64(), b["offset"][1].as_f64(), b["opacity"].as_f64()), (Some("front"), Some(1600), Some(8.0), Some(128.0), Some(0.7)), "{v}");
    // one undo step takes it away
    t.post("/api/tools/editor/undo", json!({})).await;
    assert_eq!(t.get("/api/tools/editor/doc").await["editor"]["backgrounds"].as_array().map(Vec::len), Some(0));
    // over 32 MB: refused with why (a stated size before anything is read)
    let (st, v) = upload(&t, "view=top", vec![0u8; MAX_PICTURE_FILE + 1], true).await;
    assert_eq!(st, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(v["error"].as_str().unwrap().contains("32 MB"), "{v}");
    // and without a stated size: stopped while it's read
    use tower::ServiceExt;
    let body = axum::body::Body::from(vec![0u8; MAX_PICTURE_FILE + (1 << 20)]);
    let req = axum::http::Request::builder().method("POST").uri("/api/tools/editor/background-upload?view=top").header("host", "127.0.0.1:8027").header("x-panel", "1").body(body).unwrap();
    let res = crate::tools::editor::routes_with(t.ed.clone()).with_state(t.st.clone()).oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

/// U-075: a J.A.C.K. .jmf's background picture comes over: found beside the file (its stored
/// path is another computer's), with its scale, offset and strength; one not found is named.
#[test]
fn jmf_background_pictures_come_over() {
    let dir = std::env::temp_dir().join(format!("ls-jmfbg-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("images")).unwrap();
    std::fs::write(dir.join("images").join("plan.png"), png(40, 20, false)).unwrap();
    let jmf = dir.join("x.jmf");
    let mut im = crate::editor::rmf::read_jmf(&crate::editor::rmf::tests::sample_jmf(122)).unwrap();
    assert_eq!(im.backgrounds.len(), 1);
    attach_jmf_backgrounds(&mut im, &jmf);
    let b = &im.doc.editor.backgrounds;
    assert_eq!(b.len(), 1, "{:?}", im.notes);
    assert_eq!((b[0].view.as_str(), b[0].scale, b[0].offset), ("top", 2.0, [64.0, -32.0]));
    assert!((b[0].opacity - 128.0 / 255.0).abs() < 1e-9);
    let p = &im.doc.editor.pictures[&b[0].picture];
    assert_eq!((p.width, p.height, p.name.as_str()), (40, 20, "plan.png"));
    // not there: named in the notes with its settings
    let _ = std::fs::remove_file(dir.join("images").join("plan.png"));
    let mut im = crate::editor::rmf::read_jmf(&crate::editor::rmf::tests::sample_jmf(122)).unwrap();
    attach_jmf_backgrounds(&mut im, &jmf);
    assert!(im.doc.editor.backgrounds.is_empty());
    let note = im.notes.iter().find(|n| n.contains("background picture")).expect("a note");
    assert!(note.contains("Top view") && note.contains("plan.png") && note.contains("scale 2, offset 64 -32"), "{note}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// U-074: a picture this editor wrote is kept as it is when the project opens again (a JPEG
/// isn't written again, blurrier, each time); one with anything else in it is written again.
#[test]
fn stored_pictures_are_kept_as_they_are() {
    use crate::editor::doc::{Background, Picture};
    for alpha in [false, true] {
        let p = picture_from(&png(64, 48, alpha), "plan.png").unwrap();
        let key = picture_key(&p);
        let mut d = crate::tools::editor::starter_map();
        d.editor.pictures.insert(key.clone(), p.clone());
        d.editor.backgrounds.push(Background { view: "top".into(), picture: key.clone(), scale: 1.0, offset: [0.0, 0.0], opacity: 0.5, visible: true });
        let once = MapDocument::from_json(&d.to_json()).unwrap();
        assert_eq!(once.editor.pictures[&key].data, p.data, "alpha {alpha}: kept byte for byte");
        let twice = MapDocument::from_json(&once.to_json()).unwrap();
        assert_eq!(twice.editor.pictures[&key].data, p.data);
        // the stored size must be the picture's
        let mut wrong = d.clone();
        wrong.editor.pictures.get_mut(&key).unwrap().width = 65;
        let back = MapDocument::from_json(&wrong.to_json()).unwrap();
        assert_eq!(back.editor.pictures[&key].width, 64);
    }
    // a JPEG with a comment part, or bytes after its end: written again
    let p = picture_from(&png(32, 32, false), "a.png").unwrap();
    let raw = base64::engine::general_purpose::STANDARD.decode(p.data.as_bytes()).unwrap();
    assert!(p.verify_stored(&raw));
    let mut tail = raw.clone();
    tail.extend_from_slice(b"<script>alert(1)</script>");
    let mut comment = raw[..2].to_vec();
    comment.extend_from_slice(&[0xFF, 0xFE, 0x00, 0x0A]);
    comment.extend_from_slice(b"<script>");
    comment.extend_from_slice(&raw[2..]);
    for bytes in [tail, comment] {
        let q = Picture { data: base64::engine::general_purpose::STANDARD.encode(&bytes).into(), ..p.clone() };
        assert!(!q.verify_stored(&bytes));
    }
}

#[tokio::test]
async fn view_settings_reach_the_page() {
    let t = T::new();
    t.ed.install(crate::tools::editor::starter_map(), "view_test".into(), None, &[]);
    let before = t.get("/api/tools/editor/view").await["seq"].as_u64().unwrap();
    let v = t.post("/api/tools/editor/view", json!({"toggled": true})).await;
    assert_eq!(v["toggled"].as_bool(), Some(true));
    assert!(v["seq"].as_u64().unwrap() > before);
    // the state the page waits on carries it
    let st = t.get("/api/tools/editor/state").await;
    assert_eq!(st["view"]["toggled"].as_bool(), Some(true));
    t.post("/api/tools/editor/view", json!({"toggled": false})).await;
}

#[test]
fn animated_textures_and_their_frames() {
    let mut d = MapDocument::new();
    let mut b = make_box(Vec3::ZERO, v3(64.0, 64.0, 64.0), "+0LAVA");
    b.faces[1].texture = "+aBUTTON".into();
    b.faces[2].texture = "CRATE".into();
    d.insert_brush(b);
    let known: Vec<String> = ["+0lava", "+1lava", "+2lava", "+4lava", "+alava", "+0button", "+abutton", "+bbutton", "crate"].iter().map(|s| s.to_string()).collect();
    let v = animated(&d, &known);
    let lava = v["textures"].as_array().unwrap().iter().find(|t| t["base"] == "lava").unwrap();
    // frames up to the first gap (the engine stops there), the toggled set too
    assert_eq!((lava["frames"].as_u64(), lava["toggled"].as_u64(), lava["faces"].as_u64()), (Some(3), Some(1), Some(4)));
    let button = v["textures"].as_array().unwrap().iter().find(|t| t["base"] == "button").unwrap();
    assert_eq!((button["frames"].as_u64(), button["toggled"].as_u64()), (Some(1), Some(2)));
    assert_eq!(anim_frame("+jfoo"), Some((19, "foo".into())));
    assert_eq!(anim_frame("+kfoo"), None);
    assert_eq!(anim_frame("-0rand"), None);
}

/// A cube with its top corner pushed in, as J.A.C.K. leaves it.
fn bent_cube() -> crate::editor::doc::Brush {
    let mut b = make_box(Vec3::ZERO, v3(64.0, 64.0, 64.0), "CRATE");
    let mut s = brush_polygons(&b);
    for l in &mut s {
        for p in l.iter_mut() {
            if p.approx_eq(v3(64.0, 64.0, 64.0), 1e-6) {
                *p = v3(40.0, 40.0, 24.0);
            }
        }
    }
    b.shape = Some(s);
    b
}

#[tokio::test]
async fn invalid_solids_triangulate_from_checks_and_by_command() {
    let t = T::new();
    let mut d = MapDocument::new();
    let id = d.insert_brush(bent_cube());
    let other = d.insert_brush(bent_cube());
    t.ed.install(d, "tri_test".into(), None, &[]);
    // the mesh draws the corners as they are (the dent), not the planes
    let doc = t.get("/api/tools/editor/doc").await;
    let docid = doc["docId"].as_u64().unwrap();
    let (m, _) = t.meshes(docid, None).await;
    assert_eq!(m["brushes"][0]["faces"].as_array().unwrap().len(), 6);
    // the check says what it is, and its fix is Triangulate (Delete is the other one)
    let c = t.get("/api/tools/editor/checks").await;
    let i = c["issues"].as_array().unwrap().iter().find(|i| i["code"] == "bad-brush" && i["brush"].as_u64() == Some(id.0)).cloned().unwrap();
    assert!(i["message"].as_str().unwrap().starts_with("Invalid solid"), "{i}");
    assert_eq!(i["fix"].as_str(), Some("triangulate"));
    // a plane tool on it is refused (its planes aren't its shape)
    let e = t.cmd(json!({"op": "hollow", "brushes": [id.0], "thickness": 4})).await;
    assert!(e["error"].as_str().unwrap().contains("Triangulate"), "{e}");
    // the one-click fix
    let r = t.cmd(json!({"op": "fix", "fixes": [{"fix": "triangulate", "brush": id.0}]})).await;
    assert!(r.get("error").is_none(), "{r}");
    let n = t.ed.lock().as_ref().unwrap().doc.brushes.len();
    assert!(n >= 3, "{n}");
    assert!(t.ed.lock().as_ref().unwrap().doc.brushes.iter().filter(|(b, _)| **b != other).all(|(_, b)| b.shape.is_none() && is_valid(b)));
    // undo brings the invalid solid back, as it was
    t.post("/api/tools/editor/undo", json!({})).await;
    assert_eq!(t.ed.lock().as_ref().unwrap().doc.brushes.get(&id), Some(&bent_cube()));
    // the command (the Vertex tool's button, MCP): one undo step for several
    let r = t.cmd(json!({"op": "triangulate", "brushes": [id.0, other.0]})).await;
    assert!(r["note"].as_str().unwrap().starts_with("Made"), "{r}");
    assert!(t.ed.lock().as_ref().unwrap().doc.brushes.values().all(|b| b.shape.is_none()));
    assert_eq!(t.get("/api/tools/editor/state").await["undo"].as_str(), Some("Triangulate"));
}

#[tokio::test]
async fn the_vertex_tool_can_leave_an_invalid_solid() {
    let t = T::new();
    let mut d = MapDocument::new();
    let id = d.insert_brush(make_box(Vec3::ZERO, v3(64.0, 64.0, 64.0), "CRATE"));
    t.ed.install(d, "vert_test".into(), None, &[]);
    // a dent is refused as before
    let pick = json!([[id.0, [64, 64, 64]]]);
    let e = t.cmd(json!({"op": "move_vertices", "picks": pick, "delta": [-16, -16, -32]})).await;
    assert!(e["error"].as_str().unwrap().contains("dent"), "{e}");
    // with "allow invalid solids" it's done, J.A.C.K.'s way
    let r = t.cmd(json!({"op": "move_vertices", "picks": pick, "delta": [-16, -16, -32], "invalid": true})).await;
    assert!(r.get("error").is_none(), "{r}");
    let b = t.ed.lock().as_ref().unwrap().doc.brushes[&id].clone();
    assert!(b.shape.is_some());
    assert!(crate::editor::geom::brush_vertices(&b).iter().any(|p| p.approx_eq(v3(48.0, 48.0, 32.0), 1e-6)));
    // moving the corner back makes it a plain brush again
    let r = t.cmd(json!({"op": "move_vertices", "picks": [[id.0, [48, 48, 32]]], "delta": [16, 16, 32]})).await;
    assert!(r.get("error").is_none(), "{r}");
    let b = t.ed.lock().as_ref().unwrap().doc.brushes[&id].clone();
    assert!(b.shape.is_none() && is_valid(&b));
    assert!((crate::editor::geom::brush_volume(&b) - 64.0f64.powi(3)).abs() < 1e-6);
}

#[test]
fn rmf_and_jmf_export_of_the_open_map_read_back() {
    let mut d = crate::tools::editor::starter_map();
    d.insert_brush(bent_cube());
    for out in [crate::editor::rmfwrite::write_rmf(&d), crate::editor::rmfwrite::write_jmf(&d)] {
        let back = if out.bytes.starts_with(b"JHMF") { crate::editor::rmf::read_jmf(&out.bytes) } else { crate::editor::rmf::read_rmf(&out.bytes) }.unwrap().doc;
        assert_eq!(back.brushes.len(), d.brushes.len());
        assert_eq!(back.entities.len(), d.entities.len());
        assert_eq!(back.brushes.values().filter(|b| b.shape.is_some()).count(), 1);
    }
}

/// Security: a project can't make the app's own pages serve a page or a script. Pictures read
/// from a project are decoded and written again; the route serves only a real PNG or JPEG, not
/// sniffed and sandboxed.
#[tokio::test]
async fn stored_pictures_are_only_ever_served_as_real_images() {
    use crate::editor::doc::{Background, Picture};
    let b64 = |b: &[u8]| base64::engine::general_purpose::STANDARD.encode(b);
    let html = b"<html><script>alert(document.domain)</script></html>".to_vec();
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" onload="alert(1)"/>"#.to_vec();
    let mut polyglot = png(8, 8, false);
    polyglot.extend_from_slice(b"<script>alert(1)</script>");
    let cases: Vec<(&str, &str, Vec<u8>, bool)> = vec![
        ("00000000000000a1", "image/png", html.clone(), false),   // a page dressed as a picture
        ("00000000000000a2", "image/jpeg", svg.clone(), false),   // an SVG dressed as a JPEG
        ("00000000000000a3", "text/html", png(8, 8, false), true), // a real picture with a page's type
        ("00000000000000a4", "image/svg+xml", svg, false),
        ("00000000000000a5", "image/png", polyglot, true),      // a picture with a script stuck on
        ("not-a-key<script>", "image/png", png(8, 8, false), false),
    ];
    for (k, mime, bytes, kept) in cases {
        // as a shared project file would bring it
        let mut d = crate::tools::editor::starter_map();
        d.editor.pictures.insert(k.to_string(), Picture { name: "p.png".into(), mime: mime.to_string(), width: 8, height: 8, data: b64(&bytes).into() });
        d.editor.backgrounds.push(Background { view: "top".into(), picture: k.to_string(), scale: 1.0, offset: [0.0, 0.0], opacity: 0.5, visible: true });
        let back = MapDocument::from_json(&serde_json::to_string(&d).unwrap()).unwrap();
        assert_eq!(back.editor.pictures.contains_key(k), kept, "{k}");
        // a dropped picture takes its background with it
        assert!(back.editor.backgrounds.iter().all(|b| back.editor.pictures.contains_key(&b.picture)));
        for p in back.editor.pictures.values() {
            // written again: a real JPEG, nothing of the file kept
            let (m, out) = p.image_bytes().expect("a real picture");
            assert_eq!(m, "image/jpeg");
            assert!(!String::from_utf8_lossy(&out).contains("<script"), "{k}");
        }
    }
    // the route: whatever is in memory, it serves only a PNG or JPEG matching its bytes, with
    // nosniff and a sandbox; anything else is a 404
    let t = T::new();
    let mut live = crate::tools::editor::starter_map();
    for (k, mime, bytes) in [("00000000000000b1", "text/html", png(8, 8, false)), ("00000000000000b2", "image/png", html.clone()), ("00000000000000b3", "image/png", png(8, 8, true))] {
        live.editor.pictures.insert(k.into(), Picture { name: "x".into(), mime: mime.into(), width: 8, height: 8, data: b64(&bytes).into() });
    }
    t.ed.install(live, "xss_test".into(), None, &[]);
    for k in ["00000000000000b1", "00000000000000b2"] {
        let (st, _) = t.raw("GET", &format!("/api/tools/editor/background/{k}"), None, false).await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{k}");
    }
    let req = axum::http::Request::builder().uri("/api/tools/editor/background/00000000000000b3").header("host", "127.0.0.1:8027").body(axum::body::Body::empty()).unwrap();
    use tower::ServiceExt;
    let res = crate::tools::editor::routes_with(t.ed.clone()).with_state(t.st.clone()).oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let h = res.headers();
    assert_eq!(h.get("content-type").unwrap(), "image/png");
    assert_eq!(h.get("x-content-type-options").unwrap(), "nosniff");
    assert!(h.get("content-security-policy").unwrap().to_str().unwrap().starts_with("sandbox"));
    // a picture loaded through the route is written again too (an HTML file is refused)
    t.ed.install(crate::tools::editor::starter_map(), "xss_load".into(), None, &[]);
    let (_, r) = upload(&t, "view=top&name=evil.html", html.clone(), true).await;
    assert!(r["error"].is_string(), "{r}");
}

/// Security: a project's backgrounds are checked before any picture is decoded: one per view at
/// most, only the pictures those use, each no bigger than a picture file may be; a package to
/// remix brings none at all.
#[test]
fn project_pictures_are_bounded_before_decoding() {
    use crate::editor::doc::{Background, Picture, MAX_PICTURE_FILE};
    let b64 = |b: &[u8]| base64::engine::general_purpose::STANDARD.encode(b);
    let mut d = crate::tools::editor::starter_map();
    let good = Picture { name: "a.png".into(), mime: "image/png".into(), width: 8, height: 8, data: b64(&png(8, 8, false)).into() };
    for (i, k) in ["00000000000000c1", "00000000000000c2", "00000000000000c3", "00000000000000c4"].iter().enumerate() {
        d.editor.pictures.insert(k.to_string(), good.clone());
        // two for Top: only the first counts
        let view = ["top", "top", "front", "side"][i];
        d.editor.backgrounds.push(Background { view: view.into(), picture: k.to_string(), scale: 1.0, offset: [0.0, 0.0], opacity: 0.5, visible: true });
    }
    // a picture no background uses, and garbage in it: never decoded, just gone
    d.editor.pictures.insert("00000000000000c9".into(), Picture { data: "!".repeat(1000).into(), ..good.clone() });
    // a background whose picture is bigger than any picture file: dropped unread
    d.editor.pictures.insert("00000000000000ca".into(), Picture { data: "A".repeat(MAX_PICTURE_FILE / 3 * 4 + 400).into(), ..good.clone() });
    let text = serde_json::to_string(&d).unwrap();
    let back = MapDocument::from_json(&text).unwrap();
    let views: Vec<&str> = back.editor.backgrounds.iter().map(|b| b.view.as_str()).collect();
    assert_eq!(views, vec!["top", "front", "side"]);
    let mut keys: Vec<&String> = back.editor.pictures.keys().collect();
    keys.sort();
    assert_eq!(keys, vec!["00000000000000c1", "00000000000000c3", "00000000000000c4"]);
    // a remix (a community package) brings no pictures and no backgrounds
    let r = MapDocument::from_json_no_pictures(&text).unwrap();
    assert!(r.editor.pictures.is_empty() && r.editor.backgrounds.is_empty());
    assert_eq!(r.brushes.len(), d.brushes.len());
    // an invalid solid with more corners than allowed is read by its planes
    let mut big = crate::tools::editor::starter_map();
    let id = *big.brushes.keys().next().unwrap();
    let faces = big.brushes[&id].faces.len();
    big.brushes.get_mut(&id).unwrap().shape = Some(vec![vec![v3(0.0, 0.0, 0.0); 100]; faces]);
    let back = MapDocument::from_json(&serde_json::to_string(&big).unwrap()).unwrap();
    assert!(back.brushes[&id].shape.is_none());
}
