//! What the Tactics page has besides the plans themselves (tactics.rs).
//!
//! GET  /api/tools/tactics/<map>/marks       `{marks: [{kind, lo, hi, label}]}`: the map's bomb sites,
//!                                           spawns and zones (overview.rs), for the templates
//! GET  /api/tools/tactics/<map>/results     `{results: [{side, plan, runs, won}]}`: how its plans did, in
//!                                           your game and the servers on this computer
//! GET  /api/tools/tactics/<map>/shared      `{plans: [{side, name}], throws}`: what came with the map and
//!                                           isn't among your own yet
//! POST /api/tools/tactics/<map>/shared/add  adds it to them
//!
//! Plans published with a map are in its package as maps/<map>.shared.lsp, which the bots don't read:
//! they're the person's to add. (archive.rs installs a package's maps/<map>.lsp by that name too.)
//!
//! A plan's record: gm_tactics keeps addons/amxmodx/data/gamemodes/plans/<map>.txt, a line a plan,
//! `<t|ct> <runs> <won> <plan name>`.

use super::health::plans;
use super::mapinfo::MapFile;
use super::tactics::format::{self, plain, Stop, Tactics};
use super::{blocking, find_map, json_answer, locate, Fail};
use crate::goldsrc::{bsp::Bsp, entities};
use crate::server::Shared;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::{get, post};
use axum::Router;
use crate::i18n::Msg;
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
                Ok(json!({"marks": super::overview::find_marks(&name, &bsp, &entities::parse(&bsp.entities))}))
            })
            .await
        }
    };
    json_answer(r)
}

// ---- how the plans did ----------------------------------------------------------------------

/// The most read of a record (128 lines of a side, two numbers and a name of 40 bytes).
const MAX_RECORD: u64 = 16 << 10;

type Record = BTreeMap<(&'static str, String), (u32, u32)>;

/// Adds a record file's lines to the count: only plans the map has (`known`), by its file's names.
fn count(text: &str, known: &[(String, String)], into: &mut Record) {
    for l in text.lines().take(128) {
        let mut w = l.trim().splitn(4, ' ');
        let side = match w.next() {
            Some("t") => "t",
            Some("ct") => "ct",
            _ => continue,
        };
        let (Some(runs), Some(won)) = (w.next().and_then(|n| n.parse::<u32>().ok()), w.next().and_then(|n| n.parse::<u32>().ok())) else { continue };
        let Some(name) = w.next().and_then(|n| plans::name_of(known, side, n)) else { continue };
        if won <= runs && runs < 1_000_000 {
            let n = into.entry((side, name.to_string())).or_default();
            *n = (n.0 + runs, n.1 + won);
        }
    }
}

fn read_tactics(p: &std::path::Path) -> Tactics {
    let text = std::fs::metadata(p).ok().filter(|m| m.len() <= format::MAX_FILE as u64).and_then(|_| std::fs::read(p).ok()).unwrap_or_default();
    format::parse(&String::from_utf8_lossy(&text)).map(|x| x.0).unwrap_or_default()
}

fn results(game: &crate::game::Game, map: &str) -> Value {
    let servers = crate::servers::load().into_iter().filter(|e| e.remote.is_none()).map(|e| e.dir.join(&e.game));
    let mut dirs: Vec<PathBuf> = std::iter::once(game.dir.clone()).chain(servers).collect();
    dirs.sort();
    dirs.dedup();
    let known = plans::known(&read_tactics(&super::tactics::read_path(game, map)));
    let mut all = Record::new();
    for d in dirs {
        let f = d.join("addons/amxmodx/data/gamemodes/plans").join(format!("{map}.txt"));
        if std::fs::metadata(&f).is_ok_and(|m| m.len() <= MAX_RECORD) {
            count(&String::from_utf8_lossy(&std::fs::read(&f).unwrap_or_default()), &known, &mut all);
        }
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

// ---- shared with the map ----------------------------------------------------------------------

/// Plans that can be shared, or that came shared: a tactics file the page itself would save, with
/// something in it.
pub fn shareable(bytes: &[u8]) -> Option<Tactics> {
    if !format::is_tactics(bytes) {
        return None;
    }
    let mut t = format::parse(std::str::from_utf8(bytes).ok()?).ok()?.0;
    // (a newer app's lines outside the plans stay home; a side of another mode is nothing to add here)
    t.lines.clear();
    t.plans.retain(|p| p.side == "t" || p.side == "ct");
    t.books.retain(|b| b.side == "t" || b.side == "ct");
    (format::problem(&t).is_none() && (!t.plans.is_empty() || !t.throws.is_empty())).then_some(t)
}

/// A map's own plans as its package brings them, and how many there are.
pub fn for_package(m: &MapFile) -> Option<(Vec<u8>, usize)> {
    let own = m.hl.join(&m.game).join("maps").join(format!("{}.lsp", m.name));
    let p = if own.is_file() { own } else { m.sibling("lsp")? };
    let t = shareable(&std::fs::read(p).ok()?)?;
    Some((format::write(&t).into_bytes(), t.plans.len())).filter(|x| x.1 > 0)
}

/// The name a package's tactics file is installed by: one the bots don't read.
pub fn shared_name(rel: &str) -> String {
    let low = rel.to_ascii_lowercase();
    match low.strip_suffix(".lsp") {
        Some(stem) if !stem.ends_with(".shared") => format!("{}.shared.lsp", &rel[..stem.len()]),
        _ => rel.to_string(),
    }
}

fn shared(game: &crate::game::Game, map: &str) -> Option<Tactics> {
    let own = game.dir.join("maps").join(format!("{map}.shared.lsp"));
    let p = if own.is_file() { own } else { super::mapinfo::locate(game, map)?.sibling("shared.lsp")? };
    let len = std::fs::metadata(&p).ok()?.len();
    shareable(&std::fs::read(p).ok().filter(|_| len <= format::MAX_FILE as u64)?)
}

fn same_plan(a: &format::Plan, b: &format::Plan) -> bool {
    a.side == b.side && plain(&a.name) == plain(&b.name)
}

/// Adds what came shared to one's own: plans and throws by a name that isn't there yet, and a
/// playbook for a side that has none.
fn add(mine: &mut Tactics, theirs: Tactics) {
    let id = |x: &format::Throw| x.opts.get("id").cloned().unwrap_or_default();
    let mut next = mine.throws.iter().filter_map(|x| id(x).parse::<u32>().ok()).max().unwrap_or(0);
    // (their throws' ids here: plans name a throw by it)
    let mut ids: BTreeMap<String, String> = BTreeMap::new();
    for mut x in theirs.throws {
        let was = id(&x);
        if let Some(y) = mine.throws.iter().find(|y| plain(&y.name) == plain(&x.name)) {
            ids.insert(was, id(y));
        } else if mine.throws.len() < format::MAX_THROWS {
            next = next.saturating_add(1);
            x.opts.insert("id".into(), next.to_string());
            ids.insert(was, next.to_string());
            mine.throws.push(x);
        }
    }
    let fix = |s: &mut Stop| {
        if let Some(v) = s.opts.remove("throw") {
            let new: Vec<String> = v.split(',').filter_map(|w| w.strip_prefix('#').map_or(Some(w.to_string()), |i| ids.get(i).map(|n| format!("#{n}")))).collect();
            if !new.is_empty() {
                s.opts.insert("throw".into(), new.join(","));
            }
        }
    };
    for mut p in theirs.plans {
        if mine.plans.len() >= format::MAX_PLANS || mine.plans.iter().any(|q| same_plan(q, &p)) {
            continue;
        }
        p.groups.iter_mut().flat_map(|g| g.stops.iter_mut().chain(g.post.iter_mut())).for_each(fix);
        mine.plans.push(p);
    }
    for b in theirs.books {
        if !mine.books.iter().any(|x| x.side == b.side) {
            mine.books.push(b);
        }
    }
}

async fn api_shared(State(st): State<Shared>, Path(name): Path<String>) -> Response {
    let r = match find_map(&st, &name) {
        Err(f) => Err(f),
        Ok((game, name)) => {
            blocking(move || {
                let t = shared(&game, &name).unwrap_or_default();
                let mine = read_tactics(&super::tactics::read_path(&game, &name));
                let new: Vec<Value> = t.plans.iter().filter(|p| !mine.plans.iter().any(|q| same_plan(q, p))).map(|p| json!({"side": p.side, "name": p.name})).collect();
                let throws = t.throws.iter().filter(|x| !mine.throws.iter().any(|y| plain(&y.name) == plain(&x.name))).count();
                Ok(json!({"plans": new, "throws": throws}))
            })
            .await
        }
    };
    json_answer(r)
}

async fn api_shared_add(State(st): State<Shared>, Path(name): Path<String>, h: HeaderMap) -> Response {
    let r = match find_map(&st, &name) {
        _ if !crate::panel_api::from_panel(&h) => Err(Fail::new(StatusCode::FORBIDDEN, super::tactics::ONLY_PAGES)),
        Err(f) => Err(f),
        Ok((game, name)) => {
            blocking(move || {
                let theirs = shared(&game, &name).ok_or_else(|| Fail::new(StatusCode::OK, Msg::new("tools.tactics.noShared", "This map didn't come with plans that can be added.").en()))?;
                // (one's own that can't be read is never saved over; a newer app's stays its version)
                let super::tactics::Read { t: mut mine, version, .. } = super::tactics::read_file(&super::tactics::read_path(&game, &name))?;
                let had = mine.plans.len();
                let fresh = theirs.plans.iter().filter(|p| !mine.plans.iter().any(|q| same_plan(q, p))).count();
                add(&mut mine, theirs);
                let text = format::write_as(&mine, version);
                let why = format::problem(&mine).or_else(|| (text.len() > format::MAX_FILE).then(|| Msg::new("tools.tactics.tooBig", "That's more than a map's tactics file can hold.").en()));
                if let Some(why) = why {
                    return Err(Fail::new(StatusCode::OK, why));
                }
                let to = game.dir.join("maps").join(format!("{name}.lsp"));
                if to.is_file() {
                    crate::safety::before("Tactics", &crate::i18n::Msg::new("tools.tacticsmap.history.added", "Added the plans that came with {{name}}").arg("name", &name).en(), &to);
                }
                std::fs::create_dir_all(game.dir.join("maps")).map_err(|e| Fail::new(StatusCode::OK, Msg::new("tools.tactics.couldntMakeFolder", "Couldn't make the maps folder ({{reason}}).").arg("reason", e).en()))?;
                crate::sys::write_atomic(&to, text.as_bytes()).map_err(|e| Fail::new(StatusCode::OK, Msg::new("tools.tactics.couldntSave", "Couldn't save the tactics ({{reason}}).").arg("reason", e).en()))?;
                // (a map has room for so many: those past it weren't added)
                let added = mine.plans.len() - had;
                Ok(json!({"ok": true, "added": added, "full": fresh.saturating_sub(added)}))
            })
            .await
        }
    };
    json_answer(r)
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/tactics/:name/marks", get(api_marks))
        .route("/api/tools/tactics/:name/results", get(api_results))
        .route("/api/tools/tactics/:name/shared", get(api_shared))
        .route("/api/tools/tactics/:name/shared/add", post(api_shared_add))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plans_record_is_counted() {
        let known = [("t".to_string(), "Split".to_string()), ("ct".to_string(), "Stack A".to_string())];
        let mut all = Record::new();
        count("t 9 6 Split\r\nct 2 1 stack a\nct 1 1 Split\nt 5 5 Not ours\nt 1 2 Split\nt x 1 Split\nboth 1 1 Split\n\n", &known, &mut all);
        // (a server's on top)
        count("t 1 0 Split\n", &known, &mut all);
        assert_eq!(all.into_iter().collect::<Vec<_>>(), [(("ct", "Stack A".to_string()), (2, 1)), (("t", "Split".to_string()), (10, 6))]);
    }

    const THEIRS: &str = "lsp 1\nweather rain\nthrow id=1 kind=smoke name=Mid\nthrow id=2 kind=flash name=Long\nbook t pistol name=Rush\nplan t name=Rush\ngroup 1\nstop 1 2 3 throw=#1,flash\nplan t name=Split\ngroup 1\nstop 1 2 3 throw=#2\nplan zombies name=Swarm\ngroup 1\nstop 1 2 3\n";

    #[test]
    fn shared_plans_are_added_once() {
        let theirs = shareable(THEIRS.as_bytes()).unwrap();
        assert!(theirs.lines.is_empty() && theirs.plans.len() == 2);
        let mut mine = format::parse("lsp 1\nthrow id=1 kind=he name=Pit\nthrow id=7 kind=flash name=LONG\nbook t gun\nplan t name=split\ngroup 2\nstop 9 9 9\n").unwrap().0;
        add(&mut mine, theirs.clone());
        // your own plan of that name stays; the other comes, with its throw by its id here
        assert_eq!(mine.plans.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["split", "Rush"]);
        assert_eq!(mine.plans[0].groups[0].count, 2);
        assert_eq!(mine.plans[1].groups[0].stops[0].opts["throw"], "#8,flash");
        assert_eq!(mine.throws.iter().map(|x| x.opts["id"].as_str()).collect::<Vec<_>>(), ["1", "7", "8"]);
        assert_eq!(mine.books.len(), 1);
        assert_eq!(mine.books[0].lines[0].slot, "gun");
        assert!(format::problem(&mine).is_none());
        let once = mine.clone();
        add(&mut mine, theirs);
        assert_eq!(mine, once);
    }

    #[test]
    fn only_sound_plans_are_shared() {
        assert!(shareable(b"lsp 1\n").is_none() && shareable(b"\0\x01").is_none() && shareable(&vec![b'a'; format::MAX_FILE + 1]).is_none());
        // (no groups, too many bots, a name that could get out of a console command)
        assert!(shareable(b"lsp 1\nplan t name=A\n").is_none());
        assert!(shareable(b"lsp 1\nplan t name=A\ngroup 99\nstop 1 2 3\n").is_none());
        assert!(shareable(b"lsp 1\nplan t name=A\"; quit\ngroup 1\nstop 1 2 3\n").is_none());
        assert_eq!(shared_name("maps/De_X.LSP"), "maps/De_X.shared.lsp");
        assert_eq!(shared_name("maps/de_x.shared.lsp"), "maps/de_x.shared.lsp");
        assert_eq!(shared_name("maps/de_x.lsh"), "maps/de_x.lsh");
    }
}
