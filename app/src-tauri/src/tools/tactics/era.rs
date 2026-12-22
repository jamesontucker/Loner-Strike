//! The era playbooks (tools/tactics/era/<map>.lsp, made from the CS 1.6 team-tactics research and the 2008 league
//! demos) are pro play. A level's version (`at_level`) keeps it for the top level and makes it simpler below: the same
//! gating Career uses for its divisions (Open, Main: fewer groups, waits and calls, no fakes in Open, less utility, no
//! meeting-point waits, defaults and rushes weighted up; Premier and up: the whole book).
//!
//! Every game gets two versions beside the maps (setup core-configs): maps/<map>.era.lsp (pro) and <map>.era-main.lsp
//! (Main). The brain plays one where bot_ls_plans_fallback names it (gm_humanbots: Locked In and Gods "era",
//! Matchmaking and LAN party "era-main"; the Open level is Career's) and the map has no maps/<map>.lsp of the
//! person's own: their Tactics always win.

/// The maps and sides whose books are proven not to make bots worse (A/B: each side's book against plain bots, 120
/// rounds, tactics-research HANDOVER-playbook.md): (map, T book, CT book). Only these go beside the maps, with an
/// unproven side's plans and book left out (that side plays as plain bots do). A side joins when its A/B passes.
/// de_dust2 T 72% vs 54% plain, CT 52% vs 54%; de_inferno T 61% vs 55%, CT 59% vs 55% (noise); de_cbble T 68% vs
/// 66%, CT 59% vs 66%; de_nuke T 68% vs 66% (CT 73%, re-weighted 77% vs 69%: no); de_train T 59% vs 57%, CT
/// re-weighted 63% vs 72% (first book 65% vs 57%: no); de_aztec CT 48% vs 73% (T 50%: no); de_tuscan T 75% vs 70%, re-tuned CT 71% vs 70%
/// (first CT 78%: no) - 2026-12-10..12; final nuke CT 69% (vs 66-69%) and aztec T 72% (vs 73%) pass
/// (2026-12-13, 120 r a side vs plain, T win: dust T 74/CT 52 vs 60; mirage CT 58 vs 58 (T 34: no); prodigy T 42 vs 25
/// (CT 36: no); piranesi T 39 vs 34 (CT 52: no); cpl_mill T 62/CT 49 vs 52 (clan1_mill is the same map); cpl_strike CT 62
/// vs 61 (T 45: no); forge CT 75 vs 80 (T 66: no); russka T 56 vs 58 (CT 65: no); contra CT 63 vs 61 (T 52: no);
/// retune round 2026-12-13: mirage T 64, forge T 85, contra T 60, prodigy CT 27 pass; cpl_strike T 50 (vs 61), piranesi CT 50
/// (vs 34), russka CT 70 (vs 58) stay out; cpl_fire on the live clip-fixed nav: CT 32 vs 48 plain passes, T 39 does not)
/// (round 4, 2026-12-16/17, bench, brain ls-120tac4 + the fixed navs of tactics-research navfix-r4, T win %, plain vs book,
/// rounds pooled over replicate runs: every side of every era map proven) cpl_strike T 59 (480 r) vs 63 (the T walkway nav
/// ran into a player clip), CT re-tuned 59 vs 55 (240); cpl_fire T 51 vs 53 (240/240: a finish sent bots back to their
/// spawn exit - brain fix; lobby nav through a func_wall), CT 52 vs 46; russka CT 45 vs 44 (240/240, CT posts off), T 44 vs
/// 66; piranesi (nav v3: 4 T spawns had no nav way out) CT re-tuned 55 vs 56 (240/240), T 55 vs 59
/// (round 4, part 2, 2026-12-17: every core side re-checked on brain ls-120tac4 d3ea0c4d, 120-480 r an arm, bench + PC, T win
/// plain vs book) dust2 T re-weighted 70.8 vs 67.2 (360/360), CT 70.8 vs 70.0; tuscan CT re-weighted 60.8 vs 59.2; forge CT
/// 58.8 vs 56.7, contra CT, prodigy CT 31.9 vs 25.9 re-weighted (eco stacks rarely); inferno, cbble, nuke, aztec, dust,
/// cpl_mill, prodigy T, forge T, mirage T, contra T, train CT, tuscan T pass as they were. NOT proven any more on this brain,
/// after three re-tune rounds each: train T (61.3 vs 55-56 PC, 64 vs 51-55 bench), mirage CT (PC 56.1 vs 60.8, bench 52 vs
/// 65), contra CT (PC 55.0 vs 61-62, bench 50 vs 64-66) - those sides play as plain bots do
/// (round 5, 2026-12-21, PC, plrun3 protocol, T win plain vs book) train T: the gun book is only the five demo-calibrated
/// plays (the research plays stay in the file, out of the gun book): brain r13c 64.4 vs 65.8 (478/479 r), r14 c1cbb411
/// 61.0 vs 63.1 (477/477); final-brain proof on r15 a27b751b (brain-f5b) 58.7 vs 65.6 (479/479 r, 4 lanes an arm: plain
/// 61.7/67.2/58.3/48.3, book 66.7/71.7/66.4/57.5; SE over 15-round halves 5.0) - proven. mirage CT stays
/// out: no book variant held up on new waves (r13c: mirage CT 7.4 worse, contra CT 5.9 worse; brain-f5b: mirage CT with
/// its holds ending at 0:35 8.2 worse, 477/480 r), and on r13c a CT plan with no stops at all was 15.7 / 10.9 worse than
/// plain bots (239/239 r). contra CT re-done on brain-f5b: its book let Ts plant at A in 43-45% of rounds (plain 32-34%)
/// with the A players forward on the diagonal and at the tunnel exit; each A/B hold now on its site (crossfire spots from
/// there), no CT posts, the eco stack out of the gun book: plain 59.5 vs book 53.7 (479/479 r, plain 58.0/61.7/64.2/53.3,
/// book 55.8/56.7/51.3/50.8, SE over halves 4.4) - proven
pub const PROVEN: &[(&str, bool, bool)] = &[("de_dust2", true, true), ("de_inferno", true, true), ("de_cbble", true, true), ("de_nuke", true, true), ("de_train", true, true), ("de_aztec", true, true), ("de_tuscan", true, true), ("de_dust", true, true), ("de_mirage", true, false), ("de_prodigy", true, true), ("de_piranesi", true, true), ("de_cpl_mill", true, true), ("de_clan1_mill", true, true), ("de_cpl_strike", true, true), ("de_forge", true, true), ("de_russka", true, true), ("de_contra", true, true), ("de_cpl_fire", true, true)];

/// Condition Zero's own versions of seven stock maps play their 1.6 map's book (cz-pass, 2026-12-19). Measured from the
/// czero and cstrike .bsp files and navs (scratchpad czpass-navs/geo.py, cztrans.py): dust2_cz, cbble_cz and piranesi_cz have
/// the 1.6 map's world, spawns and bomb zones to the unit, and every point of the book is on the CZ nav (dust2: 93% inside
/// an area, the rest within 64 units: gaps in Valve's coarser nav); dust_cz, inferno_cz and prodigy_cz are the 1.6 map with
/// more around it (the same spawns and bomb zones; 100%, 97% and 89% of the points inside a CZ area); aztec_cz is the 1.6
/// map moved 256 units along x (its bomb zones and T spawns +256/+252: with that offset 100% of the points are inside a CZ
/// area). A point left off the CZ map's floor goes to the nearest point of the nearest CZ area (`moves`, before the offset;
/// inferno's two and prodigy's one). The proven sides are the 1.6 map's.
pub struct CzMap {
    pub map: &'static str,
    /// the 1.6 map whose book it plays
    pub of: &'static str,
    /// added to every point of the book
    pub offset: [f32; 3],
    /// (a point of the 1.6 book, where it goes on the CZ map), offset not included
    pub moves: &'static [([f32; 3], [f32; 3])],
}

pub const CZ_MAPS: &[CzMap] = &[
    CzMap { map: "de_dust2_cz", of: "de_dust2", offset: [0.0, 0.0, 0.0], moves: &[] },
    CzMap { map: "de_cbble_cz", of: "de_cbble", offset: [0.0, 0.0, 0.0], moves: &[] },
    CzMap { map: "de_piranesi_cz", of: "de_piranesi", offset: [0.0, 0.0, 0.0], moves: &[] },
    CzMap { map: "de_dust_cz", of: "de_dust", offset: [0.0, 0.0, 0.0], moves: &[] },
    CzMap { map: "de_inferno_cz", of: "de_inferno", offset: [0.0, 0.0, 0.0], moves: &[([600.0, 2450.0, 176.0], [650.0, 2450.0, 128.0]), ([2050.0, 900.0, 136.0], [2075.0, 900.0, 113.0])] },
    CzMap { map: "de_prodigy_cz", of: "de_prodigy", offset: [0.0, 0.0, 0.0], moves: &[([1968.0, -200.0, -416.0], [1968.0, -225.0, -416.0])] },
    CzMap { map: "de_aztec_cz", of: "de_aztec", offset: [256.0, 0.0, 0.0], moves: &[] },
];

/// The Condition Zero version's entry (any case)
pub fn cz_map(map: &str) -> Option<&'static CzMap> {
    CZ_MAPS.iter().find(|c| c.map.eq_ignore_ascii_case(map))
}

/// A point of the 1.6 book on the CZ map
pub fn cz_point(c: &CzMap, p: [f32; 3]) -> [f32; 3] {
    let p = c.moves.iter().find(|(from, _)| (0..3).all(|i| (from[i] - p[i]).abs() < 0.5)).map(|(_, to)| *to).unwrap_or(p);
    [p[0] + c.offset[0], p[1] + c.offset[1], p[2] + c.offset[2]]
}

fn num(v: f32) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

/// The 1.6 book's text with its points on the CZ map: `stop`/`post` lines' x y z and every `at=x,y,z`
pub fn cz_text(c: &CzMap, text: &str) -> String {
    let at = regex::Regex::new(r"\bat=(-?[0-9.]+),(-?[0-9.]+),(-?[0-9.]+)").unwrap();
    let xyz = regex::Regex::new(r"^(stop|post) (-?[0-9.]+) (-?[0-9.]+) (-?[0-9.]+)").unwrap();
    let f = |s: &str| s.parse::<f32>().unwrap_or(0.0);
    let mut out = String::with_capacity(text.len() + 64);
    for line in text.split_inclusive('\n') {
        let l = xyz.replace(line, |m: &regex::Captures| {
            let p = cz_point(c, [f(&m[2]), f(&m[3]), f(&m[4])]);
            format!("{} {} {} {}", &m[1], num(p[0]), num(p[1]), num(p[2]))
        });
        let l = at.replace_all(&l, |m: &regex::Captures| {
            let p = cz_point(c, [f(&m[1]), f(&m[2]), f(&m[3])]);
            format!("at={},{},{}", num(p[0]), num(p[1]), num(p[2]))
        });
        out.push_str(&l);
    }
    out
}

/// A map's book text: its own, or a Condition Zero version's from its 1.6 map
pub fn book_text(map: &str) -> Option<std::borrow::Cow<'static, str>> {
    if let Some((_, t)) = BOOKS.iter().find(|(m, _)| *m == map) {
        return Some(std::borrow::Cow::Borrowed(t));
    }
    let c = cz_map(map)?;
    let (_, t) = BOOKS.iter().find(|(m, _)| *m == c.of)?;
    Some(if c.offset == [0.0; 3] && c.moves.is_empty() { std::borrow::Cow::Borrowed(t) } else { std::borrow::Cow::Owned(cz_text(c, t)) })
}

/// A map's proven sides (T book, CT book): its own, or a Condition Zero version's 1.6 map's
pub fn proven_sides(map: &str) -> Option<(bool, bool)> {
    let m = cz_map(map).map_or(map, |c| c.of);
    PROVEN.iter().find(|(p, _, _)| *p == m).map(|&(_, t, ct)| (t, ct))
}

/// Every map that gets the books beside it in a game: the proven 1.6 maps, and in Condition Zero its own versions too
pub fn proven_maps(game: &str) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = PROVEN.iter().map(|(m, _, _)| *m).collect();
    if game == "czero" {
        v.extend(CZ_MAPS.iter().filter(|c| PROVEN.iter().any(|(m, _, _)| *m == c.of)).map(|c| c.map));
    }
    v
}

/// A book with only the given sides' plans and books
pub fn sides_only(t: &Tactics, keep_t: bool, keep_ct: bool) -> Tactics {
    let ok = |side: &str| (side == "t" && keep_t) || (side == "ct" && keep_ct);
    Tactics { plans: t.plans.iter().filter(|p| ok(&p.side)).cloned().collect(), books: t.books.iter().filter(|b| ok(&b.side)).cloned().collect(), throws: t.throws.clone(), lines: vec![] }
}

/// The file text for a proven map at a level: only its proven sides (None: no proven side, or no book)
pub fn proven_text(map: &str, level: u8) -> Option<String> {
    let (t, ct) = proven_sides(map)?;
    let text = level_text(map, level)?;
    if t && ct {
        return Some(text);
    }
    let (all, _) = format::parse(&text).ok()?;
    Some(format::write(&sides_only(&all, t, ct)))
}

/// (map, the book)
pub const BOOKS: &[(&str, &str)] = &[
    ("de_aztec", include_str!("era/de_aztec.lsp")),
    ("de_cbble", include_str!("era/de_cbble.lsp")),
    ("de_clan1_mill", include_str!("era/de_clan1_mill.lsp")),
    ("de_contra", include_str!("era/de_contra.lsp")),
    ("de_cpl_fire", include_str!("era/de_cpl_fire.lsp")),
    ("de_cpl_mill", include_str!("era/de_cpl_mill.lsp")),
    ("de_cpl_strike", include_str!("era/de_cpl_strike.lsp")),
    ("de_dust", include_str!("era/de_dust.lsp")),
    ("de_dust2", include_str!("era/de_dust2.lsp")),
    ("de_forge", include_str!("era/de_forge.lsp")),
    ("de_inferno", include_str!("era/de_inferno.lsp")),
    ("de_mirage", include_str!("era/de_mirage.lsp")),
    ("de_nuke", include_str!("era/de_nuke.lsp")),
    ("de_piranesi", include_str!("era/de_piranesi.lsp")),
    ("de_prodigy", include_str!("era/de_prodigy.lsp")),
    ("de_russka", include_str!("era/de_russka.lsp")),
    ("de_train", include_str!("era/de_train.lsp")),
    ("de_tuscan", include_str!("era/de_tuscan.lsp")),
];

use super::format::{self, Book, BookLine, Plan, Tactics};

/// The levels (Career's divisions: Open 0, Main 1, Premier 2, Invite 3)
pub const OPEN: u8 = 0;
pub const MAIN: u8 = 1;
pub const PRO: u8 = 3;

/// The versions every game gets beside the maps: (suffix for bot_ls_plans_fallback, level)
pub const LEVELS: &[(&str, u8)] = &[("era", PRO), ("era-main", MAIN)];

/// How much a plan asks of a team: its groups, the waits on a set time, the calls it can switch to, a fake
pub fn complexity(p: &Plan) -> u32 {
    let waits = p.groups.iter().flat_map(|g| g.stops.iter()).filter(|s| s.opts.contains_key("until")).count() as u32;
    let calls = (p.finish.len() + p.lines.iter().filter(|l| l.starts_with("if ")).count() + usize::from(!p.otherwise.is_empty())) as u32;
    let fake = u32::from(p.name.to_lowercase().contains("fake"));
    p.groups.len() as u32 + (waits + 1) / 2 + calls + 2 * fake
}

/// A lower level's version of a plan: less utility (Open: one flash at most; Main: no smokes), no waiting for the
/// others at a meeting point; T rushes and defaults come up more often
pub fn simplify(p: &mut Plan, level: u8) {
    for g in p.groups.iter_mut() {
        for s in g.stops.iter_mut() {
            if let Some(t) = s.opts.get("throw").cloned() {
                let mut keep: Vec<&str> = t.split(',').filter(|k| if level == OPEN { *k == "flash" } else { *k != "smoke" }).collect();
                if level == OPEN {
                    keep.truncate(1);
                }
                if keep.is_empty() {
                    s.opts.remove("throw");
                } else {
                    s.opts.insert("throw".into(), keep.join(","));
                }
            }
            if s.opts.get("do").is_some_and(|d| d == "wait") {
                s.opts.remove("do");
                s.opts.remove("until");
                s.opts.remove("or");
            }
        }
    }
    let n = p.name.to_lowercase();
    if p.side == "t" && (n.contains("rush") || n.contains("default")) && p.opts.get("often").is_none_or(|o| o != "never") {
        p.opts.insert("often".into(), "often".into());
    }
}

/// A book at a level, with only the plans `also` lets through (Career: a clan's style and the year). A book slot
/// left without a line keeps the full book's lines for it, so no round type goes without a plan; a kept plan's
/// follow-ups (finish, otherwise, its `if` calls) come along.
pub fn at_level(all: &Tactics, level: u8, also: &dyn Fn(&Plan) -> bool) -> Tactics {
    let simple_ok = |p: &Plan| level >= 2 || complexity(p) <= if level == OPEN { 3 } else { 5 };
    let mut keep: Vec<bool> = all.plans.iter().map(|p| also(p) && simple_ok(p)).collect();
    let book_ok = |keep: &[bool], b: &Book, l: &BookLine| all.plans.iter().zip(keep).any(|(p, k)| *k && p.side == b.side && p.name == l.plan);
    let mut books: Vec<Book> = vec![];
    for b in &all.books {
        let mut lines: Vec<BookLine> = b.lines.iter().filter(|l| l.plan.is_empty() || book_ok(&keep, b, l)).cloned().collect();
        for l in &b.lines {
            if !lines.iter().any(|x| x.slot == l.slot) {
                let mut more: Vec<BookLine> = b.lines.iter().filter(|x| x.slot == l.slot).cloned().collect();
                for m in &more {
                    if let Some(i) = all.plans.iter().position(|p| p.side == b.side && p.name == m.plan) {
                        keep[i] = true;
                    }
                }
                lines.append(&mut more);
            }
        }
        books.push(Book { side: b.side.clone(), order: b.order, lines });
    }
    loop {
        let mut grew = false;
        for i in 0..all.plans.len() {
            if !keep[i] {
                continue;
            }
            let p = &all.plans[i];
            let named: Vec<&str> = p.finish.iter().map(String::as_str).chain(std::iter::once(p.otherwise.as_str())).collect();
            for (j, q) in all.plans.iter().enumerate() {
                if !keep[j] && (named.contains(&q.name.as_str()) || p.lines.iter().any(|l| l.ends_with(&format!("name={}", q.name)))) {
                    keep[j] = true;
                    grew = true;
                }
            }
        }
        if !grew {
            break;
        }
    }
    let mut plans: Vec<Plan> = all.plans.iter().zip(&keep).filter(|(_, k)| **k).map(|(p, _)| p.clone()).collect();
    if level < 2 {
        for p in plans.iter_mut() {
            simplify(p, level);
        }
    }
    Tactics { plans, books, throws: all.throws.clone(), lines: vec![] }
}

/// A map's book as a file at a level (None: no book for the map)
pub fn level_text(map: &str, level: u8) -> Option<String> {
    let text = book_text(map)?;
    if level >= 2 {
        return Some(text.into_owned());
    }
    let (all, _) = format::parse(&text).ok()?;
    Some(format::write(&at_level(&all, level, &|_| true)))
}

/// The file name beside the map for a version (`suffix` from LEVELS)
pub fn file_name_for(map: &str, suffix: &str) -> String {
    format!("maps/{map}.{suffix}.lsp")
}

/// The file name beside the map
pub fn file_name(map: &str) -> String {
    format!("maps/{map}.era.lsp")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_era_book_is_a_good_tactics_file() {
        assert!(BOOKS.len() >= 18);
        assert!(PROVEN.iter().all(|(m, _, _)| BOOKS.iter().any(|(b, _)| b == m)));
        // a map with one proven side: the file has that side only, and it's a good file
        let d2 = format::parse(&level_text("de_dust2", PRO).unwrap()).unwrap().0;
        let t_only = sides_only(&d2, true, false);
        assert!(format::problem(&t_only).is_none() && t_only.plans.iter().all(|p| p.side == "t") && t_only.books.iter().all(|b| b.side == "t"));
        assert!(proven_text("de_nomap", PRO).is_none());
        for (map, text) in BOOKS {
            let (t, _) = crate::tools::tactics::format::parse(text).unwrap_or_else(|e| panic!("{map}: {e}"));
            assert!(crate::tools::tactics::format::problem(&t).is_none(), "{map}: {:?}", crate::tools::tactics::format::problem(&t));
            assert!(t.books.iter().any(|b| b.side == "t") && t.books.iter().any(|b| b.side == "ct"), "{map}");
            assert!(text.is_ascii());
        }
        assert_eq!(file_name("de_dust2"), "maps/de_dust2.era.lsp");
        // the lower levels: good files, simpler, every slot still filled
        for (map, _) in BOOKS {
            let pro = format::parse(&level_text(map, PRO).unwrap()).unwrap().0;
            let mut prev = pro.plans.len();
            for level in [MAIN, OPEN] {
                let t = format::parse(&level_text(map, level).unwrap()).unwrap().0;
                assert!(format::problem(&t).is_none(), "{map} {level}");
                assert!(t.plans.len() <= prev, "{map} {level}");
                prev = t.plans.len();
                for b in &t.books {
                    let fb = pro.books.iter().find(|x| x.side == b.side).unwrap();
                    assert!(fb.lines.iter().all(|l| b.lines.iter().any(|x| x.slot == l.slot)), "{map} {level}");
                }
                if level == OPEN {
                    assert!(t.plans.iter().flat_map(|p| p.groups.iter()).flat_map(|g| g.stops.iter()).all(|s| s.opts.get("throw").is_none_or(|x| x == "flash")), "{map}");
                }
            }
        }
    }

    /// cz-pass: Condition Zero's own versions play their 1.6 map's book, its points on the CZ map, its proven sides
    #[test]
    fn condition_zero_maps_play_the_16_books() {
        for c in CZ_MAPS {
            let base = format::parse(BOOKS.iter().find(|(m, _)| *m == c.of).unwrap().1).unwrap().0;
            let cz = format::parse(&book_text(c.map).unwrap()).unwrap().0;
            assert!(format::problem(&cz).is_none(), "{}", c.map);
            assert_eq!((base.plans.len(), base.books.len()), (cz.plans.len(), cz.books.len()), "{}", c.map);
            for (p, q) in base.plans.iter().zip(&cz.plans) {
                assert_eq!(p.name, q.name);
                for (g, h) in p.groups.iter().zip(&q.groups) {
                    for (s, u) in g.stops.iter().chain(&g.post).zip(h.stops.iter().chain(&h.post)) {
                        assert_eq!(cz_point(c, s.at), u.at, "{} {}", c.map, p.name);
                    }
                }
            }
            assert_eq!(proven_sides(c.map), proven_sides(c.of));
            for (_, level) in LEVELS {
                assert!(proven_text(c.map, *level).is_some(), "{}", c.map);
            }
        }
        // aztec_cz: every point 256 units along x, the at= of an `if` line too
        let az = book_text("de_aztec_cz").unwrap();
        assert!(az.contains("stop 2656 -100 -289") && az.contains("at=-284,-1510,-224"), "{}", &az[..400]);
        // inferno_cz's moved points, dust2_cz the very same book
        let inf = book_text("de_inferno_cz").unwrap();
        assert!(!inf.contains(" 600 2450 176") && inf.contains(" 650 2450 128"));
        assert_eq!(book_text("de_dust2_cz").unwrap(), book_text("de_dust2").unwrap());
        assert!(book_text("de_sienna_cz").is_none() && cz_map("DE_DUST2_CZ").is_some());
        assert!(proven_maps("czero").contains(&"de_aztec_cz") && !proven_maps("cstrike").contains(&"de_aztec_cz"));
    }

    /// (a tool, not a check: LS_ERA_DUMP=<dir> cargo test dump_levels -- --ignored writes every map's three versions)
    #[test]
    #[ignore]
    fn dump_levels() {
        let Ok(dir) = std::env::var("LS_ERA_DUMP") else { return };
        for map in BOOKS.iter().map(|(m, _)| *m).chain(CZ_MAPS.iter().map(|c| c.map)) {
            for (suffix, level) in LEVELS {
                std::fs::write(std::path::Path::new(&dir).join(format!("{map}.{suffix}.lsp")), level_text(map, *level).unwrap()).unwrap();
            }
        }
    }

}
