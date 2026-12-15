//! `loner-strike://` links (P5): the website's "Open in Loner-Strike" opens a Community creation's
//! page in the app. Only one form is understood, checked strictly, and it only ever opens the
//! creation's details page (Tools > Community): installing stays behind Try it and its usual
//! confirm.
//!
//!   loner-strike://community/<mod|mods|spray|sprays>/<GameBanana id>
//!
//! Anything else (another host, more or fewer parts, a query, letters in the id, an id of 0 or
//! over 12 digits) is ignored. A link that arrives while the app runs goes straight to the page
//! (the same window event the macOS menu uses); one that started the app waits here until the
//! page asks for it once it's loaded (POST /api/app/deep-link from the app's own page, which hands it over once).
//!
//! The same slot carries a Career page from a clicked notification (careernotify.rs): in the app
//! (`hand`), or as the link a Windows toast launches when clicked, also from the notification center:
//!
//!   loner-strike://career/<career id>/<page>[/<night id, or a channel with ~ for #>]
//!
//! It only ever opens that page (`career_address` checks it), never acts.

use crate::server::Shared;
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use axum::routing::post;
use axum::{Json, Router};
use serde_json::json;
use std::sync::Mutex;

pub const SCHEME: &str = "loner-strike";

/// A link that came before the page was ready (only the latest is kept).
static PENDING: Mutex<Option<String>> = Mutex::new(None);

/// The app address a link opens ("community:mod:123"), or None for anything not understood.
pub fn address_of(link: &str) -> Option<String> {
    // (control characters anywhere, even at the ends, aren't a link; surrounding spaces are fine)
    if link.len() > 200 || !link.is_ascii() || link.chars().any(|c| c.is_ascii_control()) {
        return None;
    }
    let link = link.trim_matches(' ');
    if link.contains(' ') {
        return None;
    }
    let rest = link.strip_prefix(&format!("{SCHEME}://")).or_else(|| link.strip_prefix(&format!("{}://", SCHEME.to_ascii_uppercase())))?;
    // (a trailing slash is fine; a query, a fragment, user info, a port or extra parts aren't)
    if rest.contains(['?', '#', '@', '%', '\\', ':']) {
        return None;
    }
    let parts: Vec<&str> = rest.trim_end_matches('/').split('/').collect();
    // a Career page from a clicked notification (careernotify.rs): loner-strike://career/<id>/<page>[/<arg>]
    if parts.first().is_some_and(|h| h.eq_ignore_ascii_case("career")) {
        return career_from_link(&parts[1..]);
    }
    // a co-op clan this app plays in as a friend, from a clicked notification: loner-strike://coop/<joined id>
    if parts.first().is_some_and(|h| h.eq_ignore_ascii_case("coop")) {
        let [_, id] = parts.as_slice() else { return None };
        let address = format!("coop:{}", id.to_ascii_lowercase());
        return coop_address(&address).then_some(address);
    }
    let [host, model, id] = parts.as_slice() else { return None };
    if !host.eq_ignore_ascii_case("community") {
        return None;
    }
    let model = match model.to_ascii_lowercase().as_str() {
        "mod" | "mods" => "mod",
        "spray" | "sprays" => "spray",
        _ => return None,
    };
    if id.is_empty() || id.len() > 12 || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u64 = id.parse().ok()?;
    if n == 0 {
        return None;
    }
    Some(format!("community:{model}:{n}"))
}

/// Links the system handed the app: the first one understood waits for the page (true if one
/// did). The caller then nudges the page, which asks for it (also done when the page loads, so a
/// link that came before the page was ready isn't lost).
pub fn open(links: &[String]) -> bool {
    let Some(address) = links.iter().find_map(|l| address_of(l)) else {
        if !links.is_empty() {
            eprintln!("deep link ignored: not one Loner-Strike opens");
        }
        return false;
    };
    *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(address);
    true
}

/// The Career pages a notification opens (careernotify.rs): `career:` (Career), or
/// `career:<id>:<page>[:<arg>]`, the arg a night's id or a Locker room channel.
pub const CAREER_PAGES: &[&str] = &["week", "night", "result", "locker", "league", "team", "m-cup", "m-cabinet", "m-transfers"];

/// A Career address as a link a notification launches (Windows' toasts: the system opens it from
/// the notification center too, and a second start hands it to the running app). A channel's
/// leading # becomes ~ (a # would be the link's fragment).
pub fn career_link(address: &str, scheme: &str) -> Option<String> {
    if coop_address(address) {
        return Some(format!("{scheme}://coop/{}", &address[5..]));
    }
    if !career_address(address) {
        return None;
    }
    let parts: Vec<&str> = address.splitn(4, ':').skip(1).filter(|p| !p.is_empty()).collect();
    let mut link = format!("{scheme}://career");
    for p in parts {
        link.push('/');
        link.push_str(&p.replacen('#', "~", 1));
    }
    Some(link)
}

/// The Career address of a link's parts after "career" (the reverse of career_link), checked
fn career_from_link(parts: &[&str]) -> Option<String> {
    let parts: Vec<String> = parts.iter().map(|p| p.to_ascii_lowercase()).collect();
    let address = match parts.as_slice() {
        [] => "career:".to_string(),
        [id, page] => format!("career:{id}:{page}"),
        [id, page, arg] => format!("career:{id}:{page}:{}", arg.strip_prefix('~').map(|a| format!("#{a}")).unwrap_or_else(|| arg.clone())),
        _ => return None,
    };
    career_address(&address).then_some(address)
}

pub fn career_address(a: &str) -> bool {
    if a == "career:" {
        return true;
    }
    let mut parts = a.splitn(4, ':');
    let (Some("career"), Some(id), Some(page)) = (parts.next(), parts.next(), parts.next()) else { return false };
    let arg = parts.next().unwrap_or("");
    crate::career::save::valid_id(id) && CAREER_PAGES.contains(&page) && arg.len() <= 40 && arg.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'#')) && (parts.next().is_none())
}

/// A co-op clan this app plays in as a friend (career/coop/friend.rs): `coop:<joined id>`, which
/// the Careers page opens (CoopJoined)
pub fn coop_address(a: &str) -> bool {
    a.strip_prefix("coop:").is_some_and(|id| id.starts_with(crate::career::coop::friend::PREFIX) && crate::career::save::valid_id(id))
}

/// What a clicked notification may open: a Career page or a co-op clan
pub fn notice_address(a: &str) -> bool {
    career_address(a) || coop_address(a)
}

/// A page the app itself asks for (a notification clicked): it waits for the page like a link
/// (never anything but a checked Career address)
pub fn hand(address: &str) {
    if notice_address(address) {
        *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(address.to_string());
    }
}

/// The waiting address, left waiting (careernotify's test window watches the page take it)
#[cfg(test)]
pub fn waiting() -> Option<String> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The waiting link, once (the page asks when it has loaded).
pub fn take() -> Option<String> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).take()
}

async fn api_take(h: HeaderMap) -> impl IntoResponse {
    if !crate::panel_api::from_panel(&h) {
        return (axum::http::StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    (axum::http::StatusCode::OK, Json(json!({"open": take()})))
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/app/deep-link", post(api_take))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_community_creation_link_is_understood() {
        for (link, want) in [
            ("loner-strike://community/mod/512345", Some("community:mod:512345")),
            ("loner-strike://community/mods/512345/", Some("community:mod:512345")),
            ("loner-strike://community/spray/77", Some("community:spray:77")),
            ("LONER-STRIKE://Community/MODS/0042", Some("community:mod:42")),
            (" loner-strike://community/sprays/9 ", Some("community:spray:9")),
        ] {
            assert_eq!(address_of(link).as_deref(), want, "{link}");
        }
        for bad in [
            "loner-strike://community/mod/0",
            "loner-strike://community/mod/1234567890123",
            "loner-strike://community/mod/12a",
            "loner-strike://community/mod/-5",
            "loner-strike://community/mod/5?install=1",
            "loner-strike://community/mod/5#x",
            "loner-strike://community/mod/5/extra",
            "loner-strike://community/mod",
            "loner-strike://community/wip/5",
            "loner-strike://community/../settings/5",
            "loner-strike://settings/mod/5",
            "loner-strike://user@community/mod/5",
            "loner-strike://community:80/mod/5",
            "loner-strike://community/mod/%35",
            "loner-strike://community/mod/5\n",
            "loner-strike://community/mod/５",
            "https://community/mod/5",
            "loner-strike:community/mod/5",
            "",
        ] {
            assert_eq!(address_of(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn career_pages_from_notifications() {
        for ok in ["career:", "career:c-1:week", "career:c-1:locker:#clan", "career:c-1:locker:#find-a-scrim", "career:abc:night:w3", "career:abc:m-cup"] {
            assert!(career_address(ok), "{ok}");
        }
        // as links (Windows' toasts launch them): there and back, # as ~
        for a in ["career:", "career:c-1:week", "career:c-1:locker:#clan", "career:c-1:locker:#find-a-scrim", "career:abc:night:w3", "career:c-1:locker:leek"] {
            let link = career_link(a, SCHEME).unwrap();
            assert!(!link.contains('#') && link.starts_with("loner-strike://career"), "{link}");
            assert_eq!(address_of(&link).as_deref(), Some(a), "{link}");
        }
        assert_eq!(career_link("career:c-1:locker:#clan", "loner-strike-notifytest").as_deref(), Some("loner-strike-notifytest://career/c-1/locker/~clan"));
        assert_eq!(career_link("career:c1:settings", SCHEME), None);
        for bad in ["loner-strike://career/c1/settings", "loner-strike://career/c1/night/w1/x", "loner-strike://career/c1", "loner-strike://career/../week", "loner-strike://career/c1/locker/~a~b%", "loner-strike://career/c1/locker/a.b"] {
            assert_eq!(address_of(bad), None, "{bad}");
        }
        for bad in ["career", "career:C1:week", "career:c1:settings", "career:c1:locker:a b", "career:c1:night:w3:x", "career:../x:week", "career:c1:night:<script>", "community:mod:5", "career:c1:locker:#clan%20"] {
            assert!(!career_address(bad), "{bad}");
        }
    }

    /// A co-op clan's notification (career/coop/friend.rs): coop:<joined id>, as a link and back
    #[test]
    fn coop_clans_from_notifications() {
        for ok in ["coop:cj-1a2b3c4d", "coop:cj-x"] {
            assert!(coop_address(ok) && notice_address(ok), "{ok}");
            let link = career_link(ok, SCHEME).unwrap();
            assert_eq!(link, format!("loner-strike://coop/{}", &ok[5..]));
            assert_eq!(address_of(&link).as_deref(), Some(ok), "{link}");
        }
        assert_eq!(address_of("LONER-STRIKE://COOP/CJ-1A2B").as_deref(), Some("coop:cj-1a2b"));
        for bad in ["coop:", "coop:c-1", "coop:cj-1:week", "coop:cj-1/../x", "coop:CJ 1", "coop:cj-1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1"] {
            assert!(!coop_address(bad), "{bad}");
        }
        for bad in ["loner-strike://coop", "loner-strike://coop/c-1", "loner-strike://coop/cj-1/x", "loner-strike://coop/cj-1?x=1"] {
            assert_eq!(address_of(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_link_waits_until_the_page_asks() {
        // (the one PENDING slot: these steps in one test)
        assert!(!open(&["https://evil.example/x".into()]));
        assert_eq!(take(), None);
        assert!(open(&["nope".into(), "loner-strike://community/spray/7".into()]));
        assert_eq!(take().as_deref(), Some("community:spray:7"));
        assert_eq!(take(), None, "handed over once");
        // a notification's Career page: only a checked address waits for the page
        hand("career:c1:settings");
        assert_eq!(take(), None);
        hand("career:c1:result:w2");
        assert_eq!(take().as_deref(), Some("career:c1:result:w2"));
    }

    /// B8 (c12 Linux build): the .deb's menu entry claimed loner-strike:// links but started the app
    /// without the link (Exec had no %u), so a link clicked before the app's first start (which
    /// registers its own handler) went nowhere. The .deb and .rpm entry passes it; the .deb doesn't
    /// list Tauri's own dependencies a second time.
    #[test]
    fn linux_menu_entry_passes_links_to_the_app() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let conf: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("tauri.linux.conf.json")).unwrap()).unwrap();
        let base: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("tauri.conf.json")).unwrap()).unwrap();
        let schemes: Vec<&str> = base["plugins"]["deep-link"]["desktop"]["schemes"].as_array().unwrap().iter().filter_map(|v| v.as_str()).collect();
        assert_eq!(schemes, [SCHEME]);
        for pkg in ["deb", "rpm"] {
            let t = conf["bundle"]["linux"][pkg]["desktopTemplate"].as_str().unwrap_or_else(|| panic!("{pkg}: no desktop template"));
            let text = std::fs::read_to_string(dir.join(t)).unwrap();
            let line = |k: &str| text.lines().find_map(|l| l.strip_prefix(&format!("{k}="))).unwrap_or_else(|| panic!("{pkg}: no {k}"));
            assert_eq!(line("Exec"), "{{exec}} %u", "{pkg}: the link reaches the app");
            for s in &schemes {
                assert!(line("MimeType").split(';').any(|m| m == format!("x-scheme-handler/{s}")), "{pkg}: {s}:// links");
            }
            assert_eq!(line("Type"), "Application");
        }
        let deb = conf["bundle"]["linux"]["deb"]["depends"].as_array().cloned().unwrap_or_default();
        for own in ["libwebkit2gtk-4.1-0", "libgtk-3-0"] {
            assert!(!deb.iter().any(|d| d == own), "{own}: Tauri lists it already");
        }
    }
}
