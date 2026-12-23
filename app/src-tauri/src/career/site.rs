//! Clan websites, the league forum and the news feed (CAREER-PLAN.md additions, item 2): things to
//! read and enjoy, never chores. Invented names only.
//!
//! - **Your site**: posts that write themselves after big nights (a clanmate's voice), your own
//!   welcome post, a shoutbox rivals sign (a vandal line after you beat a rival, Drama on), a
//!   visitor counter that grows with reputation and crowds. **Customizer** (a few fun minutes):
//!   theme, colors (from the logo or custom), who poses in the banner (or your own picture), title,
//!   slogan, sidebar blocks and their order, the counter style, and a Winamp-style MP3 player block
//!   with your own file (none shipped; off by default; "Autoplay when the site opens" is a separate
//!   option, off by default, and the app-wide "Mute all site music" overrides it). The clan logo is
//!   always used (banner, tab icon, 88x31 button, avatars when on).
//! - **Rival sites**: generated from their colors and history, no state.
//! - **League forum**: threads from what happened (claims, rumors), replies by name; the
//!   everyday threads (scrims, LF posts, results, roster news...) are scene.rs's.
//! - **News feed** (fragwire.net): your results, the week's upsets and streaks, transfers, cups.
//!
//! State: career extra "site" {posts, shouts, custom, visits}, "forum" [threads], "news" [items].

use super::save::{Career, Night, Outcome};
use serde_json::{json, Map, Value};

pub const THEMES: &[&str] = &["camo", "chrome", "inferno", "plasma", "desert", "carbon"];
pub const BLOCKS: &[&str] = &["nextMatch", "shoutbox", "server", "poll", "sponsors", "online", "music"];
/// Your own files for the site: an MP3 for the player, a banner picture
pub const MAX_MP3: u64 = 15 << 20;
pub const MAX_IMAGE: u64 = 2 << 20;
pub const FILES: &[&str] = &["music.mp3", "banner.png", "banner.jpg", "banner.gif"];
pub const COUNTERS: &[&str] = &["lcd", "odometer", "flames", "hidden"];
const MAX_POSTS: usize = 20;
const MAX_SHOUTS: usize = 12;
/// (the forum has a few new threads a week since scene.rs: about two months of them)
const MAX_THREADS: usize = 24;
const MAX_NEWS: usize = 20;

fn when(c: &Career) -> Value {
    json!({"year": c.year, "season": c.season, "week": c.week})
}

fn push(c: &mut Career, path: &[&str], item: Value, max: usize) {
    let mut v = c.extra.entry(path[0]).or_insert_with(|| if path.len() > 1 { json!({}) } else { json!([]) });
    for p in &path[1..] {
        if !v.is_object() {
            *v = json!({});
        }
        v = v.as_object_mut().unwrap().entry(p.to_string()).or_insert_with(|| json!([]));
    }
    if !v.is_array() {
        *v = json!([]);
    }
    let a = v.as_array_mut().unwrap();
    a.push(item);
    let n = a.len();
    if n > max {
        a.drain(..n - max);
    }
}

pub fn post(c: &mut Career, by: &str, key: &str, args: Value) {
    let item = json!({"by": by, "key": key, "args": args, "when": when(c)});
    push(c, &["site", "posts"], item, MAX_POSTS);
}

pub fn shout(c: &mut Career, who: &str, key: &str, args: Value, vandal: bool) {
    let item = json!({"who": who, "key": key, "args": args, "vandal": vandal, "when": when(c)});
    push(c, &["site", "shouts"], item, MAX_SHOUTS);
}

pub fn news(c: &mut Career, key: &str, args: Value) {
    let item = json!({"key": key, "args": args, "when": when(c)});
    push(c, &["news"], item, MAX_NEWS);
}

/// A forum thread (or a reply to one with the same id)
pub fn forum(c: &mut Career, id: &str, by: &str, key: &str, args: Value) {
    thread(c, id, &format!("{key}.title"), by, key, args);
}

/// A forum thread with its own title key (scene.rs), or a reply to one with the same id. Past
/// `MAX_THREADS` the oldest everyday thread goes first (scene.rs ids start "sc"), so a claim or
/// a rumor stays a while.
pub fn thread(c: &mut Career, id: &str, title: &str, by: &str, key: &str, args: Value) {
    let w = when(c);
    let threads = c.extra.entry("forum").or_insert_with(|| json!([]));
    if !threads.is_array() {
        *threads = json!([]);
    }
    let a = threads.as_array_mut().unwrap();
    if let Some(t) = a.iter_mut().find(|t| t["id"] == json!(id)) {
        if let Some(p) = t["posts"].as_array_mut() {
            p.push(json!({"who": by, "key": key, "args": args, "when": w}));
        }
        return;
    }
    a.push(json!({"id": id, "title": title, "args": args.clone(), "posts": [{"who": by, "key": key, "args": args, "when": w}]}));
    while a.len() > MAX_THREADS {
        let i = a.iter().position(|t| t["id"].as_str().is_some_and(|s| s.starts_with("sc"))).unwrap_or(0);
        a.remove(i);
    }
}

/// Deletes a post or a shoutbox line of yours (the page asks first)
pub fn delete(c: &mut Career, what: &str, index: usize) -> Result<(), String> {
    let list = match what {
        "post" => "posts",
        "shout" => "shouts",
        _ => return Err(crate::i18n::Msg::new("career.badSiteItem", "That isn't on your site.").en()),
    };
    let a = c.extra.get_mut("site").and_then(|s| s.get_mut(list)).and_then(|v| v.as_array_mut()).ok_or_else(|| crate::i18n::Msg::new("career.badSiteItem", "That isn't on your site.").en())?;
    if index >= a.len() {
        return Err(crate::i18n::Msg::new("career.badSiteItem", "That isn't on your site.").en());
    }
    a.remove(index);
    Ok(())
}

fn clean(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control() || *c == '\n').take(max).collect::<String>().trim().to_string()
}

/// The customizer: only known values kept, texts cleaned and capped
pub fn set_custom(c: &mut Career, v: &Value) -> Result<(), String> {
    let mut m = Map::new();
    let theme = v["theme"].as_str().filter(|t| THEMES.contains(t)).unwrap_or("camo");
    m.insert("theme".into(), json!(theme));
    let hex = |x: &Value| x.as_str().filter(|s| s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())).map(String::from);
    m.insert("fromLogo".into(), json!(v["fromLogo"].as_bool().unwrap_or(true)));
    let colors: Vec<String> = v["colors"].as_array().map(|a| a.iter().filter_map(hex).take(3).collect()).unwrap_or_default();
    m.insert("colors".into(), json!(colors));
    let me = c.clan.id.clone();
    let poses: Vec<String> = v["poses"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).filter(|id| *id == "you" || c.player(id).is_some_and(|p| p.clan == me)).take(5).map(String::from).collect()).unwrap_or_default();
    m.insert("poses".into(), json!(poses));
    // (your own banner picture: a file name in the career's folder, set by the upload route)
    if let Some(img) = v["image"].as_str().filter(|s| s.is_empty() || (s.len() < 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-'))) {
        m.insert("image".into(), json!(img));
    }
    m.insert("title".into(), json!(clean(v["title"].as_str().unwrap_or(""), 32)));
    m.insert("slogan".into(), json!(clean(v["slogan"].as_str().unwrap_or(""), 48)));
    let mut blocks: Vec<Value> = Vec::new();
    for b in v["blocks"].as_array().cloned().unwrap_or_default() {
        if let (Some(id), on) = (b["id"].as_str().filter(|i| BLOCKS.contains(i)), b["on"].as_bool().unwrap_or(true)) {
            if !blocks.iter().any(|x| x["id"] == json!(id)) {
                blocks.push(json!({"id": id, "on": on}));
            }
        }
    }
    for id in BLOCKS {
        if !blocks.iter().any(|x| x["id"] == json!(id)) {
            blocks.push(json!({"id": id, "on": !matches!(*id, "online" | "music")}));
        }
    }
    m.insert("blocks".into(), json!(blocks));
    m.insert("welcome".into(), json!(clean(v["welcome"].as_str().unwrap_or(""), 600)));
    // (the MP3 player: the file only comes from the upload; never plays unless asked; "lofi": the
    // page's live 2004 web radio effect, on by default, the file is never re-encoded; "mono": its
    // one-channel part, on by default, a switch of its own)
    let old = c.extra.get("site").and_then(|s| s.get("custom")).and_then(|x| x.get("music")).cloned().unwrap_or(json!({}));
    let mu = &v["music"];
    m.insert(
        "music".into(),
        json!({"file": old["file"].clone(), "title": old["title"].clone(), "on": mu["on"].as_bool().unwrap_or(false), "autoplay": mu["autoplay"].as_bool().unwrap_or(false), "lofi": mu["lofi"].as_bool().unwrap_or(true), "mono": mu["mono"].as_bool().unwrap_or(true), "volume": mu["volume"].as_u64().unwrap_or(30).min(100)}),
    );
    if let Some(img) = c.extra.get("site").and_then(|s| s.get("custom")).and_then(|x| x.get("image")).cloned().filter(|_| !m.contains_key("image")) {
        m.insert("image".into(), img);
    }
    m.insert("logoAvatars".into(), json!(v["logoAvatars"].as_bool().unwrap_or(true)));
    m.insert("counter".into(), json!(v["counter"].as_str().filter(|x| COUNTERS.contains(x)).unwrap_or("lcd")));
    let s = c.extra.entry("site").or_insert_with(|| json!({}));
    if !s.is_object() {
        *s = json!({});
    }
    s["custom"] = Value::Object(m);
    Ok(())
}

fn custom_mut(c: &mut Career) -> &mut Value {
    let s = c.extra.entry("site").or_insert_with(|| json!({}));
    if !s.is_object() {
        *s = json!({});
    }
    if !s["custom"].is_object() {
        s["custom"] = json!({});
    }
    &mut s["custom"]
}

/// What a file's first bytes say it is: "mp3", "png", "jpg", "gif"
pub fn sniff(b: &[u8]) -> Option<&'static str> {
    match b {
        [b'I', b'D', b'3', ..] => Some("mp3"),
        [0xFF, x, ..] if x & 0xE0 == 0xE0 => Some("mp3"),
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [0xFF, 0xD8, 0xFF, ..] => Some("jpg"),
        [b'G', b'I', b'F', b'8', ..] => Some("gif"),
        _ => None,
    }
}

/// Saves your own file for the site into the career's folder (`dir`): `kind` "music" (an MP3,
/// up to 15 MB) or "image" (PNG/JPEG/GIF, up to 2 MB). Checked by its bytes, stored under a fixed
/// name. Returns the stored name.
pub fn save_file(c: &mut Career, dir: &std::path::Path, kind: &str, name: &str, bytes: &[u8]) -> Result<String, String> {
    let bad = || crate::i18n::Msg::new("more.siteFileBad", "That file can't be used here: an MP3 for the music, a PNG, JPEG or GIF picture for the banner.").en();
    let what = sniff(bytes).ok_or_else(bad)?;
    let (file, max) = match (kind, what) {
        ("music", "mp3") => ("music.mp3".to_string(), MAX_MP3),
        ("image", "png" | "jpg" | "gif") => (format!("banner.{what}"), MAX_IMAGE),
        _ => return Err(bad()),
    };
    if bytes.len() as u64 > max {
        return Err(crate::i18n::Msg::new("more.siteFileBig", "That file is too big (music up to 15 MB, pictures up to 2 MB).").en());
    }
    let d = dir.join("site");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    if kind == "image" {
        for f in FILES.iter().filter(|f| f.starts_with("banner.")) {
            let _ = std::fs::remove_file(d.join(f));
        }
    }
    std::fs::write(d.join(&file), bytes).map_err(|e| e.to_string())?;
    let cu = custom_mut(c);
    if kind == "music" {
        if !cu["music"].is_object() {
            cu["music"] = json!({"on": true, "autoplay": false, "volume": 30});
        }
        cu["music"]["file"] = json!(file);
        cu["music"]["title"] = json!(clean(name.rsplit(['/', '\\']).next().unwrap_or(""), 64));
    } else {
        cu["image"] = json!(file);
    }
    Ok(file)
}

/// Removes your own music or banner picture
pub fn remove_file(c: &mut Career, dir: &std::path::Path, kind: &str) -> Result<(), String> {
    let cu = custom_mut(c);
    match kind {
        "music" => {
            let _ = std::fs::remove_file(dir.join("site").join("music.mp3"));
            if cu["music"].is_object() {
                cu["music"]["file"] = Value::Null;
                cu["music"]["title"] = Value::Null;
                cu["music"]["autoplay"] = json!(false);
            }
        }
        "image" => {
            for f in FILES.iter().filter(|f| f.starts_with("banner.")) {
                let _ = std::fs::remove_file(dir.join("site").join(f));
            }
            cu["image"] = json!("");
        }
        _ => return Err(crate::i18n::Msg::new("career.badMore", "That isn't something the clan can do here.").en()),
    }
    Ok(())
}

/// A stored site file's path and content type (only the fixed names)
pub fn file_path(dir: &std::path::Path, name: &str) -> Option<(std::path::PathBuf, &'static str)> {
    let ctype = match name {
        "music.mp3" => "audio/mpeg",
        "banner.png" => "image/png",
        "banner.jpg" => "image/jpeg",
        "banner.gif" => "image/gif",
        _ => return None,
    };
    let p = dir.join("site").join(name);
    p.is_file().then_some((p, ctype))
}

/// The app-wide "Mute all site music" (Career settings): over every career's autoplay
fn mute_file() -> std::path::PathBuf {
    super::save::root().join("site-music-muted")
}

pub fn muted() -> bool {
    mute_file().exists()
}

pub fn set_muted(on: bool) -> Result<(), String> {
    if on {
        std::fs::create_dir_all(super::save::root()).map_err(|e| e.to_string())?;
        std::fs::write(mute_file(), b"1").map_err(|e| e.to_string())
    } else {
        match std::fs::remove_file(mute_file()) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        }
    }
}

/// The visitor counter: grows with nights, crowds and reputation
pub fn visits(c: &Career) -> u64 {
    let crowds: u64 = c.nights.iter().filter_map(|n| n.extra.get("viewers").and_then(|v| v.as_u64())).sum();
    300 + c.nights.iter().filter(|n| n.state == "done").count() as u64 * 37 + crowds / 3 + super::rep::rep(c) as u64 * 20
}

/// After a night: a post on your site for matches and cups, a vandal in the shoutbox after you
/// beat a rival (Drama on), and the news feed's line
pub fn after_night(c: &mut Career, n: &Night, o: &Outcome) {
    if !matches!(n.kind.as_str(), "match" | "cup" | "lan") {
        return;
    }
    let (us, them) = (o.score[0], o.score[1]);
    let vs = c.clan_name(&n.vs);
    let won = us > them;
    let by = super::story::voice(c, "celery", "lead");
    let star = o.teams[0].iter().filter(|l| !l.id.is_empty()).max_by_key(|l| l.k).map(|l| l.name.clone()).unwrap_or_default();
    // (rep::after_night keeps the crowd on the career's copy of the night, not on `n`)
    let viewers = c.night(&n.id).unwrap_or(n).extra.get("viewers").and_then(|v| v.as_u64()).unwrap_or(0);
    // (no "thanks to the 0 who watched": the HLTV line only when someone did)
    let key = if o.how == "noshow" {
        "more.site.post.noShow"
    } else if o.how == "forfeit" {
        "more.site.post.forfeit"
    } else if won && viewers > 0 {
        "more.site.post.won"
    } else if won {
        "more.site.post.wonQuiet"
    } else if us < them {
        "more.site.post.lost"
    } else {
        "more.site.post.tied"
    };
    // (stamped with the week it was played in, not the week after it: "This week" was last week's; K-47)
    let week = c.night(&n.id).and_then(|x| x.extra.get("playedWeek")).and_then(|v| v.as_u64()).map_or(c.week, |w| w as u32);
    let item = json!({"by": by, "key": key, "args": {"us": us, "them": them, "vs": vs, "map": o.map, "star": star, "viewers": viewers}, "when": {"year": c.year, "season": c.season, "week": week}});
    push(c, &["site", "posts"], item, MAX_POSTS);
    let lab = super::rivalry::label(c, &n.vs);
    if won && !lab.is_empty() && super::events::on(c, "drama") {
        if let Some(t) = c.players.iter().filter(|p| p.clan == n.vs).max_by_key(|p| p.stats.aggression).map(|p| p.id.clone()) {
            let i = super::events::roll(c, &format!("vandal/{}", n.id)) % 3;
            shout(c, &t, &format!("more.site.vandal.{i}"), json!({"tag": c.clan.tag}), true);
        }
    }
    let me = c.clan.name.clone();
    // (fragwire.net: from Lively up; the clan site's own post above is there at every level)
    if super::events::feature(c, "news") {
        news(c, if lab.is_empty() { "more.news.result" } else { "more.news.derby" }, json!({"a": me, "b": vs, "us": us, "them": them, "map": o.map}));
    }
}

/// A rival's generated site: theme from its id, its rivalry with you, its looks
pub fn rival_site(c: &Career, clan: &str) -> Value {
    let h = clan.bytes().fold(7u32, |h, b| h.wrapping_mul(31) ^ b as u32);
    json!({"clan": clan, "name": c.clan_name(clan), "theme": THEMES[h as usize % THEMES.len()], "counter": COUNTERS[h as usize % 3], "rivalry": super::rivalry::heat(c, clan), "label": super::rivalry::label(c, clan), "looks": super::looks::rival(c, clan)})
}

pub fn view(c: &Career) -> Value {
    let s = c.extra.get("site").cloned().unwrap_or_else(|| json!({}));
    let mu = &s["custom"]["music"];
    // (autoplay only with a file, the option on and the app not muted; the page also never plays
    // during a night or while the game runs, starts low and fades in)
    let autoplay = mu["file"].is_string() && mu["autoplay"].as_bool() == Some(true) && !muted();
    json!({"posts": s["posts"], "shouts": s["shouts"], "custom": s["custom"], "music": {"autoplay": autoplay, "muted": muted(), "maxMb": MAX_MP3 >> 20}, "visits": visits(c), "themes": THEMES, "blocks": BLOCKS, "counters": COUNTERS,
        "forum": c.extra.get("forum").cloned().unwrap_or(json!([])), "news": c.extra.get("news").cloned().unwrap_or(json!([])),
        "rivalSites": c.others.iter().map(|o| rival_site(c, &o.id)).collect::<Vec<_>>()})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posts_shouts_forum_news_and_the_customizer() {
        let mut c = crate::career::new_career("site1", "cstrike", 1);
        let vs = c.others.first().unwrap().id.clone();
        super::super::rivalry::add(&mut c, &vs, 50, "");
        let n = Night { id: "w2".into(), kind: "match".into(), vs: vs.clone(), ..Default::default() };
        let o = Outcome { score: [16, 11], map: "de_dust2".into(), ..Default::default() };
        after_night(&mut c, &n, &o);
        let v = view(&c);
        assert_eq!(v["posts"].as_array().unwrap().len(), 1);
        // (K-47: the post carries the week the night was played in, once the week has moved on)
        let mut m = n.clone();
        m.id = "w3".into();
        c.nights.push(Night { state: "done".into(), ..m.clone() });
        c.night_mut("w3").unwrap().extra.insert("playedWeek".into(), json!(3));
        c.week = 4;
        after_night(&mut c, &m, &o);
        assert_eq!(view(&c)["posts"].as_array().unwrap().last().unwrap()["when"]["week"], json!(3));
        assert_eq!(v["shouts"][0]["vandal"], json!(true));
        assert_eq!(v["news"][0]["key"], json!("more.news.derby"));
        forum(&mut c, "claim1", "x", "more.forum.claim.0", json!({}));
        forum(&mut c, "claim1", "y", "more.forum.claim.1", json!({}));
        // (the season's own threads are there too since scene.rs: the claim's by its id)
        let claim = view(&c)["forum"].as_array().unwrap().iter().find(|t| t["id"] == json!("claim1")).cloned().unwrap();
        assert_eq!(claim["posts"].as_array().unwrap().len(), 2);
        assert_eq!(claim["title"], json!("more.forum.claim.0.title"));
        delete(&mut c, "shout", 0).unwrap();
        assert!(delete(&mut c, "shout", 5).is_err());
        // customizer: junk dropped, blocks completed, texts capped
        set_custom(&mut c, &json!({"theme": "neon", "colors": ["#1d3466", "red", "#zzzzzz"], "poses": ["you", "ghost"], "title": "x".repeat(80), "blocks": [{"id": "poll", "on": false}, {"id": "evil"}], "counter": "flames", "music": {"on": true, "autoplay": true, "volume": 400}, "image": "../../etc"})).unwrap();
        let cu = &view(&c)["custom"];
        assert_eq!(cu["theme"], json!("camo"));
        assert_eq!(cu["colors"], json!(["#1d3466"]));
        assert_eq!(cu["poses"], json!(["you"]));
        assert_eq!(cu["title"].as_str().unwrap().len(), 32);
        assert_eq!(cu["blocks"][0], json!({"id": "poll", "on": false}));
        assert_eq!(cu["blocks"].as_array().unwrap().len(), BLOCKS.len());
        assert!(cu.get("image").is_none());
        assert_eq!(cu["counter"], json!("flames"));
        assert_eq!(cu["music"]["volume"], json!(100));
        assert!(cu["music"]["file"].is_null() && view(&c)["music"]["autoplay"] == json!(false), "no file: nothing plays");
        // your own MP3: checked by its bytes, stored under a fixed name; the settings keep it
        let dir = std::env::temp_dir().join(format!("ls-site-test-{}", std::process::id()));
        assert!(save_file(&mut c, &dir, "music", "a.mp3", b"<html>").is_err());
        assert!(save_file(&mut c, &dir, "image", "x.png", b"ID3....").is_err(), "an MP3 isn't a banner");
        assert_eq!(save_file(&mut c, &dir, "music", "C:\\music\\Song.mp3", b"ID3\x03\x00rest").unwrap(), "music.mp3");
        assert_eq!(view(&c)["custom"]["music"]["title"], json!("Song.mp3"));
        set_custom(&mut c, &json!({"music": {"on": true}})).unwrap();
        assert_eq!(view(&c)["custom"]["music"]["file"], json!("music.mp3"));
        assert_eq!(view(&c)["custom"]["music"]["autoplay"], json!(false), "autoplay off by default");
        assert_eq!(view(&c)["custom"]["music"]["lofi"], json!(true), "the 2004 web radio effect on by default");
        assert_eq!(view(&c)["custom"]["music"]["mono"], json!(true), "mono with it, by default");
        set_custom(&mut c, &json!({"music": {"on": true, "mono": false}})).unwrap();
        assert_eq!(view(&c)["custom"]["music"]["mono"], json!(false));
        assert!(file_path(&dir, "music.mp3").is_some() && file_path(&dir, "../career.json").is_none());
        remove_file(&mut c, &dir, "music").unwrap();
        assert!(file_path(&dir, "music.mp3").is_none());
        let _ = std::fs::remove_dir_all(&dir);
        assert!(visits(&c) > 300);
    }
}
