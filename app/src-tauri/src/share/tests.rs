//! Share cards: every template renders, the same card gives the same picture, the pictures
//! match the snapshots kept in snapshots/ (small copies, compared with a tolerance so another
//! CPU's rounding doesn't fail them), and the privacy filter hides what it must and nothing else.
//!
//! - `SHARE_SNAPSHOTS=update cargo test share::` rewrites the snapshots (look at them first).
//! - `SHARE_CARDS_OUT=<dir> cargo test share::` also writes every card full size there.

use super::card::{self, CardReq};
use super::privacy::{self, Private};
use serde_json::{json, Value};
use std::path::PathBuf;

fn samples() -> Vec<(String, CardReq)> {
    let v: Value = serde_json::from_str(include_str!("samples.json")).unwrap();
    v.as_object().unwrap().iter().map(|(k, c)| (k.clone(), serde_json::from_value(c.clone()).unwrap())).collect()
}

/// A made-up picture (a sky, a floor, a few boxes), the same every time.
fn picture(w: u32, h: u32, seed: u32) -> String {
    use base64::Engine;
    let img = image::RgbImage::from_fn(w, h, |x, y| {
        let fy = y as f32 / h as f32;
        let mut p = if fy < 0.55 { [(90.0 + 80.0 * fy) as u8, (120.0 + 70.0 * fy) as u8, (160.0 + 50.0 * fy) as u8] } else { [150, 120, 80] };
        let bx = (x / (w / 6).max(1) + seed) % 3;
        if fy > 0.4 && fy < 0.8 && bx == 0 && (x % (w / 6).max(1)) < w / 9 {
            p = [110, 85, 50];
        }
        image::Rgb(p)
    });
    let mut out = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
    base64::engine::general_purpose::STANDARD.encode(out)
}

/// A made-up web page: a dark header with a band, then rows of text-like bars.
fn page(w: u32, h: u32) -> String {
    use base64::Engine;
    let img = image::RgbImage::from_fn(w, h, |x, y| {
        if y < 260 {
            if (100..160).contains(&y) && x > 60 && x < w - 60 { image::Rgb([200, 40, 30]) } else { image::Rgb([20, 20, 30]) }
        } else if (y / 40) % 3 != 2 && x > 60 && x < w - 60 - (y * 37 % 300) {
            image::Rgb([60, 60, 70])
        } else {
            image::Rgb([235, 230, 215])
        }
    });
    let mut out = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
    base64::engine::general_purpose::STANDARD.encode(out)
}

/// The cards the snapshots cover: every template at its usual size, a few at the others.
fn cases() -> Vec<(String, CardReq)> {
    let mut out = Vec::new();
    for (name, mut c) in samples() {
        match c.template.as_str() {
            "highlight" | "looks" | "skin" | "weapon" | "creature" | "map" | "drill" => {
                c.images.insert("main".into(), picture(640, 480, name.len() as u32));
            }
            "clan_site" => {
                c.images.insert("main".into(), page(1000, 2400));
            }
            "screenshot" => {
                c.images.insert("main".into(), picture(1200, 700, 1));
            }
            _ => {}
        }
        out.push((name.clone(), c.clone()));
        if ["match", "season", "irc", "forum", "squad", "rivalry"].contains(&name.as_str()) {
            out.push((format!("{name}-square"), CardReq { size: "square".into(), ..c.clone() }));
        }
        if ["match", "news", "verdict"].contains(&name.as_str()) {
            out.push((format!("{name}-discord"), CardReq { size: "discord".into(), ..c.clone() }));
        }
        if name == "clan_site" {
            let mut full = c.clone();
            full.size = "tall".into();
            full.data["mode"] = json!("full");
            out.push(("clan_site-tall".into(), full));
        }
        if name == "trophy_cabinet" {
            out.push(("trophy_cabinet-story".into(), CardReq { size: "story".into(), ..c.clone() }));
        }
    }
    out
}

fn snap_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/share/snapshots")
}

/// A small copy for the snapshot: 300 px wide.
fn small(png: &[u8]) -> image::RgbaImage {
    let img = image::load_from_memory(png).unwrap().to_rgba8();
    let h = (img.height() as f32 * 300.0 / img.width() as f32).round() as u32;
    image::imageops::resize(&img, 300, h.max(1), image::imageops::FilterType::Triangle)
}

#[test]
fn every_template_has_a_sample_and_renders() {
    let s = samples();
    for (t, _) in card::TEMPLATES {
        assert!(s.iter().any(|(_, c)| c.template == *t), "no sample for {t}");
    }
    for (name, c) in cases() {
        let (png, w, h) = card::render(&c).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(png.starts_with(b"\x89PNG"), "{name}");
        let (ew, eh) = card::size_of(&c.size, &c.template, &card::decode_images(&c.images).unwrap());
        assert_eq!((w, h), (ew, eh), "{name}");
    }
}

#[test]
fn sizes_are_the_social_sizes() {
    let none = Default::default();
    assert_eq!(card::size_of("wide", "match", &none), (1200, 675));
    assert_eq!(card::size_of("", "match", &none), (1200, 675));
    assert_eq!(card::size_of("square", "match", &none), (1080, 1080));
    assert_eq!(card::size_of("discord", "match", &none), (1200, 600));
    assert_eq!(card::size_of("story", "match", &none), (1080, 1920));
    assert_eq!(card::size_of("", "story", &none), (1080, 1920));
    let tall = card::decode_images(&[("main".to_string(), page(1000, 9000))].into_iter().collect()).unwrap();
    assert_eq!(card::size_of("tall", "clan_site", &tall), (1080, 4800), "capped");
}

#[test]
fn the_same_card_gives_the_same_picture() {
    for (name, c) in cases().into_iter().filter(|(n, _)| ["match", "irc", "skin", "story"].contains(&n.as_str())) {
        let a = card::render(&c).unwrap().0;
        let b = card::render(&c).unwrap().0;
        assert!(a == b, "{name}: two renders differ");
    }
}

#[test]
fn cards_match_their_snapshots() {
    let update = std::env::var("SHARE_SNAPSHOTS").is_ok_and(|v| v == "update");
    let out = std::env::var("SHARE_CARDS_OUT").ok().map(PathBuf::from);
    let dir = snap_dir();
    let mut bad = Vec::new();
    for (name, c) in cases() {
        let (png, ..) = card::render(&c).unwrap();
        if let Some(o) = &out {
            std::fs::create_dir_all(o).unwrap();
            std::fs::write(o.join(format!("{name}.png")), &png).unwrap();
        }
        let got = small(&png);
        let file = dir.join(format!("{name}.png"));
        if update {
            std::fs::create_dir_all(&dir).unwrap();
            got.save(&file).unwrap();
            continue;
        }
        let Ok(want) = image::open(&file).map(|i| i.to_rgba8()) else {
            bad.push(format!("{name}: no snapshot (SHARE_SNAPSHOTS=update)"));
            continue;
        };
        if want.dimensions() != got.dimensions() {
            bad.push(format!("{name}: size {:?} != {:?}", got.dimensions(), want.dimensions()));
            continue;
        }
        let (mut sum, mut far, total) = (0u64, 0usize, (got.width() * got.height()) as usize);
        for (a, b) in got.pixels().zip(want.pixels()) {
            let d: u32 = (0..4).map(|i| (a[i] as i32 - b[i] as i32).unsigned_abs()).max().unwrap();
            sum += d as u64;
            if d > 48 {
                far += 1;
            }
        }
        let mean = sum as f64 / total as f64;
        if mean > 2.5 || far * 100 > total {
            bad.push(format!("{name}: mean difference {mean:.2}, {far} of {total} pixels far off"));
        }
    }
    assert!(bad.is_empty(), "cards changed (look, then SHARE_SNAPSHOTS=update):\n{}", bad.join("\n"));
}

#[test]
fn bad_input_is_refused_not_drawn() {
    let mut c = CardReq { template: "nope".into(), ..Default::default() };
    assert!(card::render(&c).is_err());
    c.template = "skin".into();
    c.images.insert("main".into(), "bm90IGEgcGljdHVyZQ==".into());
    assert!(card::render(&c).is_err(), "not PNG or JPEG");
    c.images.clear();
    c.images.insert("../x".into(), picture(8, 8, 0));
    assert!(card::render(&c).is_err(), "picture names are plain");
    // an SVG trick in the data is only text
    c.images.clear();
    c.data = json!({"name": "</text><image href=\"file:///etc/passwd\"/><text>", "facts": [["<b>", "&amp;"]]});
    let svg = card::sample_svg_for_test(&c);
    assert!(!svg.contains("<image href=\"file") && svg.contains("&lt;image"), "escaped");
    assert!(card::render(&c).is_ok());
    // colors are #rrggbb only
    c.template = "roster".into();
    c.data = json!({"clan": {"name": "X", "colors": ["red\" onload=\"x", "#12345g", "#abcdef"]}});
    let svg = card::sample_svg_for_test(&c);
    assert!(!svg.contains("onload") && svg.contains("#abcdef"));
}

#[test]
fn missing_data_still_makes_a_card() {
    for (t, _) in card::TEMPLATES {
        let c = CardReq { template: t.to_string(), ..Default::default() };
        card::render(&c).unwrap_or_else(|e| panic!("{t}: {e}"));
        let c = CardReq { template: t.to_string(), data: json!({"teams": "x", "panels": 3, "rounds": [[1, 2]], "lines": [null], "posts": {}}), ..Default::default() };
        card::render(&c).unwrap_or_else(|e| panic!("{t} (odd data): {e}"));
    }
}

#[test]
fn long_text_is_fitted() {
    use super::text::{fit, width, wrap, F};
    let long = "Supercalifragilistic expialidocious clan name that never ends at all";
    let (t, size) = fit(long, F::Stencil, 80.0, 30.0, 400.0);
    assert!(width(&t, F::Stencil, size) <= 400.5, "{t} {size}");
    assert!(t.ends_with("..."), "the Counter-Strike font has no …: {t}");
    let lines = wrap(long, F::Body, 24.0, 200.0, 2);
    assert!(lines.len() == 2 && lines.iter().all(|l| width(l, F::Body, 24.0) <= 200.5), "{lines:?}");
}

/// The cards' words in a language, as the page sends them (share.json cardLabels: English ->
/// the language's).
fn labels_of(lang: &str) -> Value {
    let read = |l: &str| -> Value {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../ui/src/locales/{l}/share.json"));
        serde_json::from_str::<Value>(&std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))).unwrap()["cardLabels"].clone()
    };
    let (en, here) = (read("en"), read(lang));
    let mut out = serde_json::Map::new();
    for (k, v) in en.as_object().unwrap() {
        if let (Some(e), Some(t)) = (v.as_str(), here[k].as_str()) {
            out.insert(e.to_string(), json!(t));
        }
    }
    Value::Object(out)
}

/// Translated words go on the cards in every script: Latin, Cyrillic and Greek with the bundled
/// fonts, Chinese, Japanese, Korean, Thai, Arabic and Hebrew with the computer's (when it has
/// them); right-to-left text as a right-to-left paragraph.
/// `SHARE_CARDS_OUT=<dir>` writes them (<lang>-match.png, <lang>-verdict.png) to look at.
#[test]
fn cards_in_every_script() {
    use super::text::{bundled_has, F};
    let out = std::env::var("SHARE_CARDS_OUT").ok().map(PathBuf::from);
    let names = [("en", "Viper"), ("ru", "Иван"), ("el", "Γιώργος"), ("ja", "たろう"), ("ko", "김민준"), ("zh-CN", "王伟"), ("th", "สมชาย"), ("ar", "أحمد"), ("he", "דוד")];
    let all = samples();
    let english: Vec<Vec<u8>> = ["match", "verdict"].iter().map(|t| card::render(&all.iter().find(|(n, _)| n == t).unwrap().1).unwrap().0).collect();
    for (lang, name) in names {
        let labels = labels_of(lang);
        for (i, t) in ["match", "verdict"].iter().enumerate() {
            let mut c = all.iter().find(|(n, _)| n == t).unwrap().1.clone();
            c.data["labels"] = labels.clone();
            c.data["lang"] = json!(lang);
            c.data["mvp"]["name"] = json!(name);
            c.data["accused"] = json!(name);
            let svg = card::sample_svg_for_test(&c);
            let word = if *t == "match" { "Player of the match" } else { "Evidence" };
            let tr = labels[word].as_str().unwrap_or(word).to_string();
            let caps: String = super::text::Caps::caps(tr.as_str());
            assert!(svg.contains(&super::text::esc(&caps)) || svg.contains(&super::text::esc(&tr)), "{lang} {t}: the card has its word {tr:?}");
            if ["ar", "he"].contains(&lang) {
                assert!(svg.contains('\u{202B}'), "{lang}: right-to-left paragraphs");
            }
            if ["ru", "el"].contains(&lang) {
                // the bundled Noto has every letter (no system font needed)
                assert!(bundled_has(&tr, F::Body) && bundled_has(name, F::Stencil), "{lang}: bundled letters for {tr} {name}");
            }
            let (png, ..) = card::render(&c).unwrap_or_else(|e| panic!("{lang} {t}: {e}"));
            if lang != "en" {
                assert_ne!(png, english[i], "{lang} {t}: not the English card");
            }
            if let Some(o) = &out {
                std::fs::create_dir_all(o).unwrap();
                std::fs::write(o.join(format!("{lang}-{t}.png")), &png).unwrap();
            }
        }
    }
}

// ---- privacy ----------------------------------------------------------------------------------

fn here() -> Private {
    Private { words: vec!["hunter22".into(), "jsmith_login".into()], names: vec!["Viper".into(), "SteamViper".into()], show_name: true }
}

fn clean(s: &str, p: &Private) -> String {
    privacy::clean_text(s, p).0
}

#[test]
fn private_things_are_hidden() {
    let p = here();
    for (input, gone) in [
        ("mail me at john.doe+cs@example.com", "john.doe"),
        ("join 192.168.1.20:27015 tonight", "192.168.1.20"),
        ("my ip is 85.12.3.4", "85.12.3.4"),
        ("v6 fe80::1ff:fe23:4567:890a here", "fe80::"),
        ("v6 2001:db8:0:0:0:ff00:42:8329", "2001:db8"),
        ("STEAM_0:1:12345 was here", "12345"),
        ("id [U:1:24690] ok", "24690"),
        ("profile 76561198056158890", "76561198056158890"),
        ("VALVE_0:0:777 too", "777"),
        ("sv_password \"letmein\"", "letmein"),
        ("rcon_password s3cr3t!", "s3cr3t!"),
        ("password: opensesame", "opensesame"),
        ("pw=qwerty123", "qwerty123"),
        ("connect play.example.com:27016", "play.example.com"),
        ("hook https://discord.com/api/webhooks/123/abcDEF_ghi-jkl", "abcDEF"),
        ("the server password is hunter22 lol", "hunter22"),
        ("signed in as JSMITH_LOGIN", "JSMITH_LOGIN"),
        // webhooks in every form Discord hands out or people paste
        ("discord.com/api/v10/webhooks/123456/tokTOK_abc-1", "tokTOK"),
        ("https://discordapp.com/api/webhooks/123/zzTOKzz", "zzTOKzz"),
        ("https://ptb.discord.com/api/v9/webhooks/1/ptbTOKEN", "ptbTOKEN"),
        ("canary.discord.com/api/webhooks/1/canTOK", "canTOK"),
        // a server's name with its port
        ("join cs.example.org:27015 tonight", "cs.example.org"),
        ("ip: my-server.de:27016", "my-server.de"),
        // key-like link query values
        ("https://stats.example.com/cb?user=7&token=abc123def", "abc123def"),
        ("see example.com/x?api_key=K3Y99&page=2", "K3Y99"),
        ("img.example.net/a.png?sig=f00ba4", "f00ba4"),
        ("site.org/login?Password=letmein2", "letmein2"),
        // Steam profiles
        ("add me steamcommunity.com/id/viper_cs", "viper_cs"),
        ("https://steamcommunity.com/profiles/76561198056158890/", "76561198056158890"),
        // home folders name the computer's user
        ("demo at /Users/jameson/Desktop/x.dem", "jameson"),
        ("saved to C:\\Users\\Moose\\Documents", "Moose"),
        ("log /home/ubuntu_lad/loner-strike", "ubuntu_lad"),
    ] {
        let out = clean(input, &p);
        assert!(!out.contains(gone), "{input:?} -> {out:?}");
        assert!(out.contains(privacy::HIDDEN), "{input:?} -> {out:?}");
    }
}

#[test]
fn game_text_stays() {
    let p = here();
    for s in [
        "Password Pete planted the bomb",
        "16:14 on de_dust2 at 12:30:45",
        "Round 3: 1v5 clutch",
        "CS 1.6 and Condition Zero",
        "5 kills in 9.4 seconds",
        "Viper took the AWP",
        "fragwire.net headline: bH vs TRJ",
        "www.badhabits-clan.net",
        "Score: 3-0, map 2 of 3",
        "the password round: everyone knife",
        // nothing that only looks like an address, a key or a home folder
        "de_dust2 16:14, cs_office 12:30, de_inferno 3:16",
        "Team.Liquid vs. Na.Vi: 2:1",
        "[NiP] Ninjas in Pyjamas and -=TRJ=- clan",
        "half 2: 15-15 at 45:00",
        "fragwire.net/news?page=2&sort=new",
        "the users and the home team",
        "key round: 1v1 on the token map",
        "the /home/ page",
    ] {
        assert_eq!(clean(s, &p), s, "{s}");
    }
}

#[test]
fn the_players_name_only_if_they_choose() {
    let mut p = here();
    assert_eq!(clean("MVP: Viper (27 kills)", &p), "MVP: Viper (27 kills)");
    p.show_name = false;
    assert_eq!(clean("MVP: Viper (27 kills)", &p), "MVP: Me (27 kills)");
    assert_eq!(clean("steamviper and VIPER", &p), "Me and Me");
    // the filter runs over every string, at any depth
    let mut v = json!({"teams": [{"players": ["Viper", "Moose"]}], "mvp": {"name": "Viper"}});
    let n = privacy::clean(&mut v, &p);
    assert_eq!(n, 2);
    assert_eq!(v["teams"][0]["players"], json!(["Me", "Moose"]));
}

#[test]
fn private_fields_are_dropped_by_name() {
    let p = here();
    let mut v = json!({"map": "de_nuke", "ip": "1.2.3.4", "server": {"name": "My LAN", "rcon_password": "x", "address": "a", "port": 27015}, "players": [{"name": "Moose", "steamid": "STEAM_0:0:1", "email": "m@x.org"}], "webhook": "w", "api_token": "t"});
    let n = privacy::clean(&mut v, &p);
    assert_eq!(v, json!({"map": "de_nuke", "server": {"name": "My LAN"}, "players": [{"name": "Moose"}]}));
    assert_eq!(n, 8);
}

#[test]
fn a_card_with_secrets_in_it_comes_out_clean() {
    let mut p = here();
    p.show_name = false;
    let req = CardReq {
        template: "match".into(),
        caption: "gg! connect 10.0.0.5:27015 pw=hunter22".into(),
        data: json!({"map": "de_dust2", "teams": [{"name": "Viper's team", "score": 16, "players": ["Viper"]}, {"name": "jsmith_login", "score": 3}], "mvp": {"name": "Viper", "line": "STEAM_0:1:42"}, "ip": "10.0.0.5"}),
        ..Default::default()
    };
    let (clean, hidden) = super::cleaned(req, &p);
    let svg = card::sample_svg_for_test(&clean);
    for secret in ["10.0.0.5", "hunter22", "jsmith_login", "STEAM_0", "Viper"] {
        assert!(!svg.contains(secret), "{secret} on the card");
    }
    assert!(hidden >= 6, "{hidden}");
}

#[test]
fn numbers_are_checked_too() {
    let mut p = here();
    p.words.push("424242".into());
    let mut v = json!({"score": 16, "money": 16000, "id": 76561198056158890u64, "account": 1, "packed": 3232235777u64, "pin": 424242, "kd": 1.5, "players": [{"name": "Moose", "uid": 123456789}]});
    let n = privacy::clean(&mut v, &p);
    assert_eq!(v["score"], json!(16));
    assert_eq!(v["money"], json!(16000));
    assert_eq!(v["kd"], json!(1.5));
    assert_eq!(v["id"], json!(privacy::HIDDEN));
    assert_eq!(v["packed"], json!(privacy::HIDDEN));
    assert_eq!(v["pin"], json!(privacy::HIDDEN));
    assert_eq!(v["players"][0]["uid"], json!(privacy::HIDDEN));
    assert!(v.get("account").is_none());
    assert_eq!(n, 5);
}

#[test]
fn file_names_come_from_the_cleaned_card() {
    let mut p = here();
    p.show_name = false;
    let raw = CardReq { template: "skin".into(), data: json!({"name": "hunter22 Viper skin"}), ..Default::default() };
    assert!(super::file_name(&raw).contains("hunter22"), "the raw name would leak");
    let (c, _) = super::cleaned(raw, &p);
    let f = super::clean_file_name(&c, &p);
    assert!(!f.contains("hunter22") && !f.to_lowercase().contains("viper"), "{f}");
    assert!(f.starts_with("loner-strike-skin") && f.ends_with(".png"), "{f}");
    // a name that's all private still gives a file name
    let c = CardReq { template: "match".into(), data: json!({"map": "jsmith_login"}), ..Default::default() };
    let (c, _) = super::cleaned(c, &p);
    let f = super::clean_file_name(&c, &p);
    assert!(!f.contains("jsmith"), "{f}");
}

#[test]
fn server_passwords_are_read_from_cfgs() {
    let cfg = "hostname \"My LAN\"\nsv_password \"letmein\" // for friends\nrcon_password abc123\n// rcon_password old\nsv_lan 1\n";
    assert_eq!(super::cfg_passwords(cfg), vec!["letmein", "abc123"]);
    let vdf = "\"users\"\n{\n\t\"76561198000000000\"\n\t{\n\t\t\"AccountName\"\t\t\"jsmith_login\"\n\t\t\"PersonaName\"\t\t\"Viper\"\n\t}\n}\n";
    assert_eq!(crate::steam::account_names_in(vdf), vec!["jsmith_login"]);
}

#[test]
fn discord_gets_one_message_and_one_picture() {
    let body = super::discord_body("gg @everyone", b"\x89PNGdata", "card.png", "BOUND");
    let t = String::from_utf8_lossy(&body);
    assert!(t.starts_with("--BOUND\r\nContent-Disposition: form-data; name=\"payload_json\""));
    assert!(t.contains("\"allowed_mentions\":{\"parse\":[]}"), "no pings");
    assert!(t.contains("name=\"files[0]\"; filename=\"card.png\"\r\nContent-Type: image/png\r\n\r\n\u{FFFD}PNGdata\r\n--BOUND--\r\n"));
}

#[test]
fn file_names_are_plain() {
    let c = CardReq { template: "match".into(), data: json!({"map": "de_dust2 / B site?"}), ..Default::default() };
    assert_eq!(super::file_name(&c), "loner-strike-match-de_dust2-b-site.png");
    let c = CardReq { template: "irc".into(), ..Default::default() };
    assert_eq!(super::file_name(&c), "loner-strike-irc.png");
}

#[test]
fn agents_are_asked_with_every_word_and_never_send_pictures() {
    use crate::mcp::routes::{policy, Policy};
    let card = json!({"template": "forum", "caption": "lol", "data": {"thread_title": "bH are cheaters", "posts": [{"author": "Moose", "text": "gg no re"}], "replies": 87}});
    for route in ["/api/cards/discord/post", "/api/cards/os-share"] {
        match policy("POST", route, &json!({"card": card, "message": "look"})) {
            Policy::Ask(q) => {
                for w in ["forum", "bH are cheaters", "Moose", "gg no re", "87"] {
                    assert!(q.contains(w), "{route}: {w} not in the question: {q}");
                }
            }
            p => panic!("{route}: {p:?}"),
        }
        // a picture can't be shown in a question: never from an agent
        let mut with = card.clone();
        with["images"] = json!({"main": "iVBORw0KGgo="});
        assert!(matches!(policy("POST", route, &json!({"card": with})), Policy::UserOnly(_)), "{route}");
        // nor a card too long to read in one
        let long = json!({"template": "irc", "data": {"lines": (0..200).map(|i| json!({"nick": "x", "text": format!("line {i} with words")})).collect::<Vec<_>>()}});
        assert!(matches!(policy("POST", route, &json!({"card": long})), Policy::UserOnly(_)), "{route}");
    }
    assert!(matches!(policy("POST", "/api/cards/discord/hook", &json!({"url": "x"})), Policy::UserOnly(_)));
    // render: text only for an agent (and no count of what was hidden: an_agent_gets_no_count...)
    assert_eq!(policy("POST", "/api/cards/render", &card), Policy::Change);
    let mut pic = card.clone();
    pic["images"] = json!({"main": "iVBORw0KGgo="});
    assert!(matches!(policy("POST", "/api/cards/render", &pic), Policy::UserOnly(_)));
    assert!(matches!(policy("POST", "/api/cards/render", &json!({"template": "x", "images": "junk"})), Policy::UserOnly(_)));
    // the clipboard: asked with every word, never a picture
    match policy("POST", "/api/cards/copy", &card) {
        Policy::Ask(q) => {
            for w in ["clipboard", "forum", "bH are cheaters", "Moose", "gg no re", "87", "lol"] {
                assert!(q.contains(w), "{w} not in the question: {q}");
            }
        }
        p => panic!("copy: {p:?}"),
    }
    assert!(matches!(policy("POST", "/api/cards/copy", &pic), Policy::UserOnly(_)));
}

#[test]
fn field_names_in_any_case_are_checked() {
    for k in ["serverIp", "rconPassword", "discordWebhook", "apiKey", "authToken", "steamId", "playerSteamId", "hostName", "APIKey", "server-ip", "Server IP", "joinPassword", "webhookUrl", "clientSecret", "accessToken", "masterIps"] {
        assert!(privacy::is_private_key(k), "{k} got through");
    }
    for k in ["tip", "skip", "zip", "description", "keys", "keys_pressed", "keysPressed", "toolTip", "isVIP", "vip", "map", "mapName", "ship", "clip", "trip_count", "score", "kills", "name", "team_name"] {
        assert!(!privacy::is_private_key(k), "{k} dropped");
    }
    let mut v = json!({"map": "de_nuke", "serverIp": "x", "keysPressed": ["W", "A"], "players": [{"name": "Moose", "steamId": "y", "authToken": "z"}]});
    assert_eq!(privacy::clean(&mut v, &here()), 3);
    assert_eq!(v, json!({"map": "de_nuke", "keysPressed": ["W", "A"], "players": [{"name": "Moose"}]}));
}

#[test]
fn webhooks_and_user_names_are_private_words() {
    let w = super::hook_words("https://discord.com/api/webhooks/123/abcdefghijklmnopqrstuvwxyz");
    assert_eq!(w, vec!["https://discord.com/api/webhooks/123/abcdefghijklmnopqrstuvwxyz", "abcdefghijklmnopqrstuvwxyz"]);
    // the token on its own is hidden too
    let p = Private { words: w, ..Default::default() };
    assert_eq!(clean("tok abcdefghijklmnopqrstuvwxyz here", &p), "tok [hidden] here");
    assert!(super::plain_user_name("jameson"));
    for n in ["admin", "User", "root", "ab", " "] {
        assert!(!super::plain_user_name(n), "{n}");
    }
}

#[test]
fn an_agent_gets_no_picture_and_no_count_of_what_was_hidden() {
    let user = super::render_answer(b"png", 10, 20, 3, "f.png", "match", false);
    assert_eq!(user["hidden"], json!(3));
    assert!(user["png"].as_str().is_some_and(|p| !p.is_empty()));
    assert_eq!(user["file"], json!("f.png"));
    let agent = super::render_answer(b"png", 10, 20, 3, "f.png", "match", true);
    // only that it worked, the template and the size: no picture, file name, text or count
    assert_eq!(agent, json!({"ok": true, "template": "match", "width": 10, "height": 20}));
    let mut h = axum::http::HeaderMap::new();
    assert!(!super::from_agent(&h));
    h.insert(super::AGENT_HEADER, "1".parse().unwrap());
    assert!(super::from_agent(&h));
}

#[test]
fn two_agent_renders_with_and_without_a_private_word_answer_the_same_bytes() {
    let (_, plain) = samples().into_iter().find(|(n, _)| n == "match").expect("match sample");
    let mut secret = plain.clone();
    // an address in the field the file name is built from, and in the caption
    secret.data["map"] = json!("de_dust2 192.168.1.20:27015");
    secret.caption = format!("{} join 192.168.1.20:27015", secret.caption);
    let a = super::make(plain).expect("plain card");
    let b = super::make(secret).expect("card with a private word");
    assert_eq!(a.hidden, 0);
    assert!(b.hidden > 0, "the address wasn't hidden");
    let ra = super::render_answer(&a.png, a.w, a.h, a.hidden, &a.file, "match", true);
    let rb = super::render_answer(&b.png, b.w, b.h, b.hidden, &b.file, "match", true);
    assert_eq!(serde_json::to_vec(&ra).unwrap(), serde_json::to_vec(&rb).unwrap());
    assert_eq!(ra, json!({"ok": true, "template": "match", "width": a.w, "height": a.h}));
}
