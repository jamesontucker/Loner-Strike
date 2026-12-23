//! The tactics file's text: read, check, write. Every line is a kind, then `key=value` words, then
//! `name=` and the rest of the line. What this app doesn't know (a newer one's words, whole lines) is
//! kept and written back where it was: `opts` holds every setting, known or not, and `lines` the lines
//! under a plan or group (or the file) it can't read.

use crate::i18n::Msg;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const VERSION: u32 = 1;
pub const MAX_FILE: usize = 256 * 1024;
pub const MAX_PLANS: usize = 128;
pub const MAX_GROUPS: usize = 5;
pub const MAX_STOPS: usize = 12;
pub const MAX_THROWS: usize = 64;
pub const MAX_FINISH: usize = 6;
pub const MAX_BOOK: usize = 64;
/// A name's length, in bytes of UTF-8 (the brain's NAME_LEN).
pub const MAX_NAME: usize = 40;
const MAX_COORD: f32 = 16384.0;
pub const SLOTS: [&str; 6] = ["pistol", "won", "lost", "gun", "slump", "last"];

pub type Opts = BTreeMap<String, String>;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Stop {
    pub at: [f32; 3],
    /// do, throw, for, until, group, or, on, yaw
    #[serde(default)]
    pub opts: Opts,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Group {
    #[serde(default)]
    pub name: String,
    pub count: u32,
    /// for, pri, need, gun, move, knife, job, rotate
    #[serde(default)]
    pub opts: Opts,
    /// a bot by name, "" none
    #[serde(default)]
    pub who: String,
    /// the first is where it sets off from
    pub stops: Vec<Stop>,
    /// its spots once the bomb's planted
    #[serde(default)]
    pub post: Vec<Stop>,
    #[serde(default)]
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub name: String,
    /// "t", "ct", or another mode's side
    pub side: String,
    /// when, often, modes, size, min, extras, buy, deadline, limit
    #[serde(default)]
    pub opts: Opts,
    pub groups: Vec<Group>,
    /// names of plans the caller can finish it with
    #[serde(default)]
    pub finish: Vec<String>,
    /// the plan for past its deadline, "" none
    #[serde(default)]
    pub otherwise: String,
    #[serde(default)]
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Throw {
    pub name: String,
    /// id, kind, at, view, vel, pv, land, how
    pub opts: Opts,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BookLine {
    /// SLOTS
    pub slot: String,
    /// a plan's name, "" a round of normal play
    #[serde(default)]
    pub plan: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Book {
    pub side: String,
    /// gun rounds in order (else a weighted mix)
    #[serde(default)]
    pub order: bool,
    #[serde(default)]
    pub lines: Vec<BookLine>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tactics {
    pub plans: Vec<Plan>,
    #[serde(default)]
    pub books: Vec<Book>,
    #[serde(default)]
    pub throws: Vec<Throw>,
    /// lines of the file itself this app doesn't know
    #[serde(default)]
    pub lines: Vec<String>,
}

fn num(v: f32) -> String {
    let r = (v * 10.0).round() / 10.0;
    if r == r.trunc() {
        format!("{}", r as i64)
    } else {
        format!("{r:.1}")
    }
}

/// How names are compared (the brain's Plain): letters and digits, lowercase, single spaces.
pub fn plain(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars().filter(|c| *c != '\'') {
        if c.is_ascii_alphanumeric() || !c.is_ascii() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
    }
    out.trim_end().to_string()
}

/// A name that can't be one: too long, or with what a file's line or a console command minds.
pub(crate) fn bad_name(n: &str) -> bool {
    n.trim() != n || n.len() > MAX_NAME || n.chars().any(|c| c.is_control() || "\"\\;%".contains(c))
}

fn word(s: &str) -> bool {
    !s.is_empty() && s.len() <= 24 && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn bad_opts(o: &Opts) -> bool {
    o.len() > 24 || o.iter().any(|(k, v)| !word(k) || k == "name" || v.is_empty() || v.len() > 80 || v.chars().any(|c| c.is_whitespace() || c.is_control() || "\"\\;%".contains(c)))
}

fn bad_line(l: &str) -> bool {
    let known = ["lsp", "plan", "group", "who", "stop", "post", "finish", "else", "book", "throw"];
    l.len() > 400 || l.trim() != l || l.is_empty() || l.chars().any(char::is_control) || l.split_whitespace().next().is_some_and(|w| known.contains(&w))
}

fn num_in(o: &Opts, key: &str, lo: f32, hi: f32) -> bool {
    o.get(key).is_none_or(|v| v.parse::<f32>().is_ok_and(|n| n.is_finite() && (lo..=hi).contains(&n)))
}

/// Why these can't be saved as they are (None: fine).
pub fn problem(t: &Tactics) -> Option<String> {
    if t.plans.len() > MAX_PLANS {
        return Some(Msg::new("tools.tactics.tooManyPlans", "A map can have up to {{max}} plans.").arg("max", MAX_PLANS).en());
    }
    if t.lines.iter().any(|l| bad_line(l)) {
        return Some(Msg::new("tools.tactics.partCantSave", "Part of the tactics file can't be saved.").en());
    }
    for (i, p) in t.plans.iter().enumerate() {
        if plain(&p.name).is_empty() {
            return Some(Msg::new("tools.tactics.planNeedsName", "Every plan needs a name.").en());
        }
        let n = &p.name;
        if bad_name(n) {
            return Some(Msg::new("tools.tactics.badPlanName", "\"{{plan}}\" is too long for a plan's name, or has a character it can't use.").arg("plan", n).en());
        }
        if !word(&p.side) || bad_opts(&p.opts) || p.lines.iter().any(|l| bad_line(l)) {
            return Some(Msg::new("tools.tactics.badPlan", "\"{{plan}}\" has a setting that can't be saved.").arg("plan", n).en());
        }
        if t.plans[..i].iter().any(|q| q.side == p.side && plain(&q.name) == plain(n)) {
            return Some(Msg::new("tools.tactics.twoPlans", "There are two plans called \"{{plan}}\".").arg("plan", n).en());
        }
        if p.groups.is_empty() || p.groups.len() > MAX_GROUPS {
            return Some(Msg::new("tools.tactics.groupCount", "\"{{plan}}\" needs 1 to {{max}} groups.").arg("plan", n).arg("max", MAX_GROUPS).en());
        }
        if p.finish.len() > MAX_FINISH {
            return Some(Msg::new("tools.tactics.finishCount", "\"{{plan}}\" can have up to {{max}} ways to finish.").arg("plan", n).arg("max", MAX_FINISH).en());
        }
        if p.finish.iter().chain([&p.otherwise]).any(|f| bad_name(f)) {
            return Some(Msg::new("tools.tactics.badPlan", "\"{{plan}}\" has a setting that can't be saved.").arg("plan", n).en());
        }
        if !num_in(&p.opts, "min", 0.0, 32.0) || !num_in(&p.opts, "size", 1.0, 32.0) || !num_in(&p.opts, "deadline", 0.0, 600.0) || !num_in(&p.opts, "limit", 0.0, 99.0) || !num_in(&p.opts, "climb", 0.0, 100.0) {
            return Some(Msg::new("tools.tactics.outOfRange", "\"{{plan}}\" has a number that's out of range.").arg("plan", n).en());
        }
        for g in &p.groups {
            if !(1..=16).contains(&g.count) {
                return Some(Msg::new("tools.tactics.groupSize", "A group in \"{{plan}}\" needs 1 to 16 players.").arg("plan", n).en());
            }
            if g.stops.is_empty() || g.stops.len() > MAX_STOPS || g.post.len() > MAX_STOPS {
                return Some(Msg::new("tools.tactics.stopCount", "A group in \"{{plan}}\" needs 1 to {{max}} stops.").arg("plan", n).arg("max", MAX_STOPS).en());
            }
            if bad_name(&g.name) || bad_name(&g.who) || bad_opts(&g.opts) || g.lines.iter().any(|l| bad_line(l)) || !num_in(&g.opts, "pri", 1.0, 9.0) {
                return Some(Msg::new("tools.tactics.badGroup", "A group in \"{{plan}}\" has a setting that can't be saved.").arg("plan", n).en());
            }
            for s in g.stops.iter().chain(&g.post) {
                if s.at.iter().any(|c| !c.is_finite() || c.abs() >= MAX_COORD) {
                    return Some(Msg::new("tools.tactics.stopOutside", "A stop in \"{{plan}}\" is outside the map.").arg("plan", n).en());
                }
                if bad_opts(&s.opts) || !num_in(&s.opts, "yaw", -720.0, 720.0) || !num_in(&s.opts, "for", 0.0, 600.0) || !num_in(&s.opts, "until", 0.0, 600.0) {
                    return Some(Msg::new("tools.tactics.badStop", "A stop in \"{{plan}}\" has a setting that can't be saved.").arg("plan", n).en());
                }
            }
        }
    }
    for b in &t.books {
        if !word(&b.side) || b.lines.len() > MAX_BOOK || b.lines.iter().any(|l| !SLOTS.contains(&l.slot.as_str()) || bad_name(&l.plan)) {
            return Some(Msg::new("tools.tactics.badBook", "The playbook has a line that can't be saved.").en());
        }
    }
    fn tid(x: &Throw) -> &str {
        x.opts.get("id").map(String::as_str).unwrap_or("")
    }
    if t.throws.len() > MAX_THROWS
        || t.throws.iter().enumerate().any(|(i, x)| plain(&x.name).is_empty() || bad_name(&x.name) || bad_opts(&x.opts) || tid(x).is_empty() || t.throws[..i].iter().any(|y| tid(y) == tid(x)))
    {
        return Some(Msg::new("tools.tactics.badThrow", "A saved throw can't be saved.").en());
    }
    None
}

fn opts_text(o: &Opts) -> String {
    o.iter().map(|(k, v)| format!(" {k}={v}")).collect()
}

fn named(name: &str) -> String {
    if name.is_empty() {
        String::new()
    } else {
        format!(" name={name}")
    }
}

/// The file's text (checked first: `problem`).
pub fn write(t: &Tactics) -> String {
    let mut o = format!("lsp {VERSION}\n// Loner-Strike tactics (the app's Tactics page; /savethrow in a game)\n");
    let mut put = |l: String| {
        o.push_str(&l);
        o.push('\n');
    };
    t.lines.iter().for_each(|l| put(l.clone()));
    for x in &t.throws {
        // (id first: the game finds a throw's line by it)
        let mut rest = x.opts.clone();
        let id = rest.remove("id").unwrap_or_default();
        put(format!("throw id={id}{} name={}", opts_text(&rest), x.name));
    }
    for b in &t.books {
        put(format!("book {} {}", b.side, if b.order { "order" } else { "mix" }));
        b.lines.iter().for_each(|l| put(format!("book {} {}{}", b.side, l.slot, named(&l.plan))));
    }
    for p in &t.plans {
        put(format!("plan {}{} name={}", p.side, opts_text(&p.opts), p.name));
        p.finish.iter().for_each(|f| put(format!("finish name={f}")));
        if !p.otherwise.is_empty() {
            put(format!("else name={}", p.otherwise));
        }
        p.lines.iter().for_each(|l| put(l.clone()));
        for g in &p.groups {
            put(format!("group {}{}{}", g.count, opts_text(&g.opts), named(&g.name)));
            if !g.who.is_empty() {
                put(format!("who name={}", g.who));
            }
            for (kind, list) in [("stop", &g.stops), ("post", &g.post)] {
                list.iter().for_each(|s| put(format!("{kind} {} {} {}{}", num(s.at[0]), num(s.at[1]), num(s.at[2]), opts_text(&s.opts))));
            }
            g.lines.iter().for_each(|l| put(l.clone()));
        }
    }
    o
}

/// The tactics in a file's text, and what was skipped. A file that isn't one is an error.
pub fn parse(text: &str) -> Result<(Tactics, Vec<String>), String> {
    let mut t = Tactics::default();
    let mut skipped = vec![];
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//"));
    if lines.next().and_then(|h| h.split_whitespace().next()) != Some("lsp") {
        return Err(Msg::new("tools.tactics.notTactics", "That isn't a Loner-Strike tactics file.").en());
    }
    // (lines under a plan or group that couldn't be read aren't put under the one before it)
    let (mut in_plan, mut in_group) = (false, false);
    for line in lines {
        let (body, name) = match line.find(" name=") {
            Some(i) => (&line[..i], line[i + 6..].trim().to_string()),
            None => (line, String::new()),
        };
        let mut plainw: Vec<&str> = vec![];
        let mut opts = Opts::new();
        for w in body.split_whitespace() {
            match w.split_once('=') {
                Some((k, v)) => {
                    opts.insert(k.to_string(), v.to_string());
                }
                None => plainw.push(w),
            }
        }
        let kind = plainw.first().copied().unwrap_or("");
        let arg = plainw.get(1).copied().unwrap_or("");
        let group = match t.plans.last_mut() {
            Some(p) if in_plan && in_group => p.groups.last_mut(),
            _ => None,
        };
        let ok = match kind {
            "plan" => {
                in_group = false;
                // (a name with a quote or the like never gets as far as a console)
                in_plan = !arg.is_empty() && !name.is_empty() && !bad_name(&name);
                if in_plan {
                    t.plans.push(Plan { name, side: arg.to_string(), opts, ..Default::default() });
                }
                in_plan
            }
            "group" => {
                let count = arg.parse::<u32>().unwrap_or(0);
                in_group = in_plan && (1..=16).contains(&count);
                if let (true, Some(p)) = (in_group, t.plans.last_mut()) {
                    p.groups.push(Group { name, count, opts, ..Default::default() });
                }
                in_group
            }
            "stop" | "post" => {
                let at: Vec<f32> = plainw[1..].iter().filter_map(|w| w.parse().ok()).collect();
                match (group, &at[..]) {
                    (Some(g), [x, y, z]) if plainw.len() == 4 => {
                        let s = Stop { at: [*x, *y, *z], opts };
                        if kind == "stop" {
                            g.stops.push(s)
                        } else {
                            g.post.push(s)
                        }
                        true
                    }
                    _ => false,
                }
            }
            "who" => group.map(|g| g.who = name).is_some(),
            "finish" | "else" => match t.plans.last_mut() {
                Some(p) if in_plan && !name.is_empty() => {
                    if kind == "finish" {
                        p.finish.push(name)
                    } else {
                        p.otherwise = name
                    }
                    true
                }
                _ => false,
            },
            "book" if !arg.is_empty() => {
                let what = plainw.get(2).copied().unwrap_or("");
                let i = t.books.iter().position(|b| b.side == arg).unwrap_or_else(|| {
                    t.books.push(Book { side: arg.to_string(), ..Default::default() });
                    t.books.len() - 1
                });
                if what == "order" || what == "mix" {
                    t.books[i].order = what == "order";
                    true
                } else if SLOTS.contains(&what) {
                    t.books[i].lines.push(BookLine { slot: what.to_string(), plan: name });
                    true
                } else {
                    // (a newer app's slot)
                    t.lines.push(line.to_string());
                    continue;
                }
            }
            "throw" => {
                // (a line at the end of the file, after a plan's: still the file's own)
                let ok = !name.is_empty() && opts.contains_key("id");
                if ok {
                    t.throws.push(Throw { name, opts });
                }
                ok
            }
            "lsp" | "book" => false,
            // (the file's own, wherever it stands: the brain reads the last one in the file)
            "replace" => {
                t.lines.push(line.to_string());
                true
            }
            _ => {
                // what this app doesn't know: kept where it was
                let keep = line.to_string();
                match t.plans.last_mut() {
                    Some(p) if in_plan => match p.groups.last_mut() {
                        Some(g) if in_group => g.lines.push(keep),
                        _ => p.lines.push(keep),
                    },
                    _ => t.lines.push(keep),
                }
                true
            }
        };
        if !ok {
            skipped.push(format!("Couldn't read \"{}\".", line.chars().take(60).collect::<String>()));
        }
    }
    // two throws with one id (a file edited by hand, or two games saving at once): the brain uses the
    // first, so plans' #id stay with it; a later one keeps its line under a new id, never lost
    let id = |x: &Throw| x.opts.get("id").cloned().unwrap_or_default();
    let mut next = t.throws.iter().filter_map(|x| id(x).parse::<u32>().ok()).max().unwrap_or(0);
    for i in 1..t.throws.len() {
        if t.throws[..i].iter().any(|y| id(y) == id(&t.throws[i])) {
            next = next.saturating_add(1);
            t.throws[i].opts.insert("id".into(), next.to_string());
        }
    }
    Ok((t, skipped))
}

/// The version a file's first line says (`lsp 2`: made by a newer app); 0 when it says none.
pub fn version_of(text: &str) -> u32 {
    let head = text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with("//")).unwrap_or("");
    let mut w = head.split_whitespace();
    match (w.next(), w.next()) {
        (Some("lsp"), Some(v)) => v.parse().unwrap_or(0),
        _ => 0,
    }
}

/// The file's text, written by the newest of this app and the file it came from: a newer app's
/// lines are kept (`lines`), and so is the version that says how to read them.
pub fn write_as(t: &Tactics, version: u32) -> String {
    let text = write(t);
    if version > VERSION {
        text.replacen(&format!("lsp {VERSION}\n"), &format!("lsp {version}\n"), 1)
    } else {
        text
    }
}

/// What a map's own plans replace of the built-in playbook (its era or mode book): "sides" (the default: no line in
/// the file) only on the sides they're for, each side's own or the book's, never mixed; "both" on both sides, so a
/// side with none of one's own plays plain bots (before 2.0 every file did). The file's `replace both` line; the
/// last `replace` line says (the brain's cs_bot_ls_plans.cpp PlanSides). Kept in the file's own `lines`, so an
/// older app keeps it and an older brain leaves it alone.
pub const REPLACE: [&str; 2] = ["sides", "both"];

fn replace_word(l: &str) -> Option<&str> {
    let mut w = l.split_whitespace();
    (w.next() == Some("replace")).then(|| w.next().unwrap_or(""))
}

pub fn replace_of(t: &Tactics) -> &'static str {
    match t.lines.iter().filter_map(|l| replace_word(l)).last() {
        Some("both") => "both",
        _ => "sides",
    }
}

/// Sets it ("sides" or "both"; anything else: false, nothing changed): the file's `replace` lines go, and "both"
/// puts one back.
pub fn set_replace(t: &mut Tactics, v: &str) -> bool {
    if !REPLACE.contains(&v) {
        return false;
    }
    t.lines.retain(|l| replace_word(l).is_none());
    if v == "both" {
        t.lines.insert(0, "replace both".into());
    }
    true
}

/// The sides a file's text has plans or a playbook for (a plan or book line of the side; a mode's own name for a
/// side counts as the side it plays: hiders T, seekers CT...), as the brain reads it (PlanSides, by the raw text,
/// a line it can't read too), and whether it says `replace both`.
pub fn plan_sides(text: &str) -> (bool, bool, bool) {
    let (mut t, mut ct, mut both) = (false, false, false);
    for l in text.lines() {
        let mut w = l.split_whitespace();
        match (w.next(), w.next()) {
            (Some("plan" | "book"), Some(side)) => match side_team(side) {
                Some("t") => t = true,
                Some("ct") => ct = true,
                _ => {}
            },
            (Some("replace"), arg) => both = arg == Some("both"),
            _ => {}
        }
    }
    (t, ct, both)
}

/// The side a plan's side word plays (the brain's TeamWord; case doesn't matter): "t", "ct", or none
pub fn side_team(w: &str) -> Option<&'static str> {
    match w.to_ascii_lowercase().as_str() {
        "t" | "hiders" | "prisoners" => Some("t"),
        "ct" | "defenders" | "guards" | "seekers" | "builders" | "humans" => Some("ct"),
        _ => None,
    }
}

/// Saved throws deleted and renamed, by id. Plans name a throw by its id, so they keep using a renamed
/// one. An id that isn't there any more (deleted in the game meanwhile) is passed over.
pub fn edit_throws(t: &mut Tactics, delete: &[String], rename: &BTreeMap<String, String>) -> Result<(), String> {
    let id = |x: &Throw| x.opts.get("id").cloned().unwrap_or_default();
    t.throws.retain(|x| !delete.contains(&id(x)));
    for x in &mut t.throws {
        if let Some(name) = rename.get(&id(x)) {
            let name = name.trim();
            if plain(name).is_empty() {
                return Err(Msg::new("tools.tactics.throwNeedsName", "Every saved throw needs a name.").en());
            }
            if bad_name(name) {
                return Err(Msg::new("tools.tactics.badThrowName", "\"{{name}}\" is too long for a throw's name, or has a character it can't use.").arg("name", name).en());
            }
            x.name = name.to_string();
        }
    }
    // (only one that was just renamed can be in the way)
    for (i, x) in t.throws.iter().enumerate().filter(|(_, x)| rename.contains_key(&id(x))) {
        if t.throws.iter().enumerate().any(|(j, y)| j != i && plain(&y.name) == plain(&x.name)) {
            return Err(Msg::new("tools.tactics.sameThrow", "There's already a throw called \"{{name}}\".").arg("name", &x.name).en());
        }
    }
    Ok(())
}

/// A tactics file's bytes (one that came in a download or a backup).
pub fn is_tactics(bytes: &[u8]) -> bool {
    bytes.len() <= MAX_FILE && std::str::from_utf8(bytes).is_ok_and(|s| !s.contains('\0') && parse(s).is_ok_and(|(t, _)| !t.plans.is_empty() || !t.throws.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "lsp 1\nweather rain name=x y\nthrow id=3 how=jump kind=smoke name=Mid doors\nbook t order\nbook t pistol name=Tunnel rush\nbook t gun\nplan t often=often when=any name=Long split\nfinish name=A hit\nelse name=B hit\nif awp=long name=Cat\ngroup 3 for=entry name=Long\nwho name=Sable\nstop -760 -640.5 128\nstop 1430 1500 0 do=wait throw=flash,#3 zap=1\npost 1 2 3 yaw=90\ndance 1\nplan zombies name=Swarm\ngroup 1\nstop 1 2 3\n";

    #[test]
    fn tactics_round_trip() {
        let (t, skipped) = parse(FILE).unwrap();
        assert!(skipped.is_empty(), "{skipped:?}");
        assert!(problem(&t).is_none(), "{:?}", problem(&t));
        assert_eq!(t.plans.len(), 2);
        let g = &t.plans[0].groups[0];
        assert_eq!((g.count, g.name.as_str(), g.who.as_str()), (3, "Long", "Sable"));
        assert_eq!(g.stops[1].opts["zap"], "1");
        assert_eq!(g.lines, ["dance 1"]);
        assert_eq!(t.plans[0].lines, ["if awp=long name=Cat"]);
        assert_eq!(t.lines, ["weather rain name=x y"]);
        assert_eq!(t.plans[1].side, "zombies");
        assert!(t.books[0].order && t.books[0].lines[1].plan.is_empty());
        let text = write(&t);
        assert!(text.contains("\nthrow id=3 how=jump kind=smoke name=Mid doors\n"), "{text}");
        assert!(text.contains("\nstop -760 -640.5 128\n"), "{text}");
        assert_eq!(parse(&text).unwrap().0, t);
    }

    #[test]
    fn tactics_bad_lines_dont_move_stops() {
        let (t, skipped) = parse("lsp 1\nplan t name=A\ngroup 2\nstop 1 2 3\ngroup 99\nstop 4 5 6\nplan t\ngroup 1\nstop 7 8 9\nstop 1 2\n").unwrap();
        assert_eq!(t.plans.len(), 1);
        assert_eq!(t.plans[0].groups[0].stops.len(), 1);
        assert_eq!(skipped.len(), 6, "{skipped:?}");
        assert!(parse("lsh 1\n").is_err());
        let (t, skipped) = parse("lsp 1\nplan t name=x\"; quit; \"\ngroup 1\nstop 1 2 3\nplan t name=Fine\ngroup 1\nstop 1 2 3\n").unwrap();
        assert_eq!((t.plans.len(), t.plans[0].name.as_str(), skipped.len()), (1, "Fine", 3));
        assert!(!is_tactics(b"lsp 1\n"));
        assert!(is_tactics(b"lsp 1\nplan t name=A\ngroup 1\nstop 1 2 3\n"));
    }

    #[test]
    fn tactics_throws_renamed() {
        let text = "lsp 1\nthrow id=1 kind=smoke name=Mid doors\nthrow id=2 kind=flash name=Long\nplan t name=A\ngroup 1\nstop 1 2 3 throw=#1\n";
        let (good, _) = parse(text).unwrap();
        let map = |l: &[(&str, &str)]| l.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<BTreeMap<_, _>>();
        let mut t = good.clone();
        edit_throws(&mut t, &[], &map(&[("1", " Xbox "), ("9", "Gone")])).unwrap();
        assert_eq!((t.throws[0].name.as_str(), &t.throws[0].opts["id"][..]), ("Xbox", "1"));
        assert_eq!(t.plans, good.plans);
        assert!(problem(&t).is_none());
        // two names swapped is fine; the same one twice, an empty one or a bad one isn't
        let mut t = good.clone();
        edit_throws(&mut t, &[], &map(&[("1", "Long"), ("2", "Mid doors")])).unwrap();
        for bad in ["long!", "", "  ", "a\"b", "a\nplan t name=x"] {
            assert!(edit_throws(&mut good.clone(), &[], &map(&[("1", bad)])).is_err(), "{bad}");
        }
        // a name freed by a delete in the same save
        let mut t = good;
        edit_throws(&mut t, &["2".into()], &map(&[("1", "Long")])).unwrap();
        assert_eq!(t.throws.len(), 1);
    }

    #[test]
    fn tactics_newer_files_keep_their_version() {
        let text = "// made elsewhere\nlsp 3\nplan t name=A\ngroup 1\nstop 1 2 3 dance=yes\nweather rain\n";
        assert_eq!(version_of(text), 3);
        assert_eq!(version_of("lsp\n"), 0);
        assert_eq!(version_of(FILE), 1);
        let (t, skipped) = parse(text).unwrap();
        assert!(skipped.is_empty());
        let out = write_as(&t, version_of(text));
        assert!(out.starts_with("lsp 3\n"), "{out}");
        assert!(out.contains("dance=yes") && out.contains("\nweather rain\n"), "{out}");
        assert_eq!(parse(&out).unwrap().0, t);
        // an older one is written as this app's
        assert!(write_as(&t, 0).starts_with(&format!("lsp {VERSION}\n")));
    }

    #[test]
    fn tactics_throws_with_one_id_are_kept_apart() {
        let text = "lsp 1\nthrow id=2 kind=smoke name=Mid\nthrow id=2 kind=flash name=Long\nthrow id=1 kind=he name=Pit\nplan t name=A\ngroup 1\nstop 1 2 3 throw=#2\n";
        let (t, skipped) = parse(text).unwrap();
        assert!(skipped.is_empty());
        // the first keeps the id the plan names (as the brain reads it), the other is kept under a new one
        let ids: Vec<(&str, &str)> = t.throws.iter().map(|x| (x.name.as_str(), x.opts["id"].as_str())).collect();
        assert_eq!(ids, [("Mid", "2"), ("Long", "3"), ("Pit", "1")]);
        assert!(problem(&t).is_none());
        assert_eq!(parse(&write(&t)).unwrap().0, t);
        // a save can't make two
        let mut bad = t.clone();
        bad.throws[1].opts.insert("id".into(), "2".into());
        assert!(problem(&bad).is_some());
        // deleting by id takes exactly one
        let mut one = t;
        edit_throws(&mut one, &["2".into()], &BTreeMap::new()).unwrap();
        assert_eq!(one.throws.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["Long", "Pit"]);
    }

    /// "Your plans replace": no line is just their sides; `replace both` is read, written back, kept by a save that
    /// doesn't say, and set and cleared without touching the file's other lines; the sides are read as the brain does
    #[test]
    fn tactics_replace_line_reads_and_writes() {
        let (t, skipped) = parse(FILE).unwrap();
        assert!(skipped.is_empty());
        assert_eq!(replace_of(&t), "sides");
        let mut both = t.clone();
        assert!(set_replace(&mut both, "both"));
        assert_eq!(both.lines, ["replace both", "weather rain name=x y"]);
        assert!(problem(&both).is_none());
        let text = write(&both);
        assert!(text.contains("\nreplace both\n"), "{text}");
        let (back, skipped) = parse(&text).unwrap();
        assert!(skipped.is_empty());
        assert_eq!((replace_of(&back), &back), ("both", &both));
        // set again: still one line; back to sides: none, the rest as it was
        assert!(set_replace(&mut both, "both"));
        assert_eq!(both.lines.iter().filter(|l| l.starts_with("replace")).count(), 1);
        assert!(set_replace(&mut both, "sides"));
        assert_eq!((replace_of(&both), &both.lines[..]), ("sides", &["weather rain name=x y".to_string()][..]));
        assert_eq!(write(&both), write(&t));
        assert!(!set_replace(&mut both, "ct") && replace_of(&both) == "sides");
        // a hand-edited file: the last replace line says, as in the brain; set_replace leaves one
        let (mut h, _) = parse("lsp 1\nreplace both\nplan t name=A\ngroup 1\nstop 1 2 3\nreplace sides\n").unwrap();
        assert_eq!(replace_of(&h), "sides");
        assert!(set_replace(&mut h, "both"));
        assert_eq!(h.lines, ["replace both"]);
        // the sides, by the raw text
        assert_eq!(plan_sides(FILE), (true, false, false));
        assert_eq!(plan_sides("lsp 1\nbook ct pistol\nreplace both\n"), (false, true, true));
        assert_eq!(plan_sides("lsp 1\nplan Seekers name=Sweep\nplan hiders name=Hide\n// plan ct name=X\n"), (true, true, false));
        assert_eq!(plan_sides("lsp 1\nthrow id=1 kind=smoke name=Mid\nplan zombies name=Swarm\n"), (false, false, false));
    }

    #[test]
    fn tactics_problems() {
        let (good, _) = parse(FILE).unwrap();
        let mut t = good.clone();
        t.plans[0].name = "a \"b\"".into();
        assert!(problem(&t).is_some());
        let mut t = good.clone();
        t.plans[1].side = "t".into();
        t.plans[1].name = "LONG split!".into();
        assert!(problem(&t).is_some(), "same name");
        let mut t = good.clone();
        t.plans[0].groups[0].stops[0].opts.insert("do".into(), "go\nplan".into());
        assert!(problem(&t).is_some());
        let mut t = good.clone();
        t.plans[0].lines.push("plan t name=Sneaky".into());
        assert!(problem(&t).is_some());
        let mut t = good;
        t.plans[0].groups[0].stops[0].at[0] = f32::NAN;
        assert!(problem(&t).is_some());
    }
}
