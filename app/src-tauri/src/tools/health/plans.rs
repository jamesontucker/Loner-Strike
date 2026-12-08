//! The map simulator with a map's plans (docs/notes/Tactics.md): bots play a plan (or the playbook, or
//! none) on each side for so many rounds. The bot brain runs it (`ls_plan sim`) and prints a line a
//! round (`LS_PLANSIM {...}`), read here for the report. Outside a simulation the same line is
//! `LS_PLANROUND`, in a server's logs: a plan's record.

use crate::goldsrc::nav::Nav;
use crate::tools::tactics::format::{bad_name, plain, Tactics};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const ROUNDS: (u32, u32) = (3, 60);

/// What's tested: a plan's name, "book" or "none" for each side.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Test {
    pub t: String,
    pub ct: String,
    pub rounds: u32,
    /// the map's plans, (side, name): a result that says another isn't one of ours
    pub known: Vec<(String, String)>,
}

/// The plans of a map that a result can be about.
pub fn known(file: &Tactics) -> Vec<(String, String)> {
    file.plans.iter().filter(|p| !bad_name(&p.name) && matches!(p.side.as_str(), "t" | "ct")).map(|p| (p.side.clone(), p.name.clone())).collect()
}

/// The name in the map's file that a result's is, if it's there.
pub fn name_of<'a>(known: &'a [(String, String)], side: &str, name: &str) -> Option<&'a str> {
    known.iter().find(|(s, n)| s == side && plain(n) == plain(name)).map(|(_, n)| n.as_str())
}

impl Test {
    /// None: neither side was asked for. `file`: the map's plans.
    pub fn asked(t: Option<&str>, ct: Option<&str>, rounds: Option<u32>, file: &Tactics) -> Result<Option<Test>, String> {
        let (t, ct) = (t.unwrap_or("").trim(), ct.unwrap_or("").trim());
        if t.is_empty() && ct.is_empty() {
            return Ok(None);
        }
        let list = known(file);
        let find = |side: &str, want: &str| -> Result<String, String> {
            if want.is_empty() || want == "none" || want == "book" {
                let word = if want.is_empty() { "none" } else { want };
                return Ok(word.to_string());
            }
            // (the server's console takes the name byte for byte)
            if !want.is_ascii() {
                return Err(format!("\"{want}\" can't be tested by that name: give it one in plain letters and numbers (A to Z)."));
            }
            // (the file's own name, checked again: it goes into a console command)
            name_of(&list, side, want)
                .filter(|n| !bad_name(n))
                .map(str::to_string)
                .ok_or_else(|| format!("This map has no {} plan called \"{want}\". Save it in Tactics first.", side.to_uppercase()))
        };
        let (t, ct) = (find("t", t)?, find("ct", ct)?);
        Ok(Some(Test { t, ct, rounds: rounds.unwrap_or(10).clamp(ROUNDS.0, ROUNDS.1), known: list }))
    }

    /// About how long it takes, for the progress bar.
    pub fn minutes(&self) -> u32 {
        self.rounds * 3 / 2 + 1
    }

    /// The longest it may take, in seconds.
    pub fn longest(&self) -> u64 {
        self.rounds as u64 * 200 + 120
    }

    /// (the names have no quotes: `asked`)
    pub fn command(&self) -> String {
        format!("ls_plan sim {} \"{}\" \"{}\"", self.rounds, self.t, self.ct)
    }
}

/// How far a simulation is, by a console's text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Seen {
    No,
    /// rounds finished
    Going(u32),
    Done,
}

pub fn seen(text: &str) -> Seen {
    let (mut at, mut done) = (None, false);
    let mut pos = 0;
    for l in text.split_inclusive('\n') {
        if said(l, "LS_PLANSIM_START", false).is_some() {
            (at, done) = (Some(pos), false);
        }
        done |= said(l, "LS_PLANSIM_END", false).is_some();
        pos += l.len();
    }
    match at {
        None => Seen::No,
        Some(_) if done => Seen::Done,
        Some(at) => Seen::Going(rounds(&text[at..], "LS_PLANSIM", false).len() as u32),
    }
}

/// How a side's plan went in a round (the brain's words).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SideRound {
    pub plan: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finish: Option<String>,
    /// seconds into the round of every meeting they made
    pub sync: Vec<f32>,
    pub throws: u32,
    pub missed: u32,
    pub deaths: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_death: Option<[f32; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_death_at: Option<f32>,
    /// why it was given up, if it was
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop_at: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop_spot: Option<[f32; 3]>,
    /// where that was, by the nav's names ("" none; worked out here)
    pub place: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RoundLine {
    pub round: u32,
    /// (only to tell maps apart: the report has its own)
    #[serde(skip_serializing)]
    pub map: String,
    /// "t" or "ct"
    pub winner: String,
    pub secs: f32,
    pub t: Option<SideRound>,
    pub ct: Option<SideRound>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlanReport {
    pub t: String,
    pub ct: String,
    /// rounds asked for
    pub asked: u32,
    pub rounds: Vec<RoundLine>,
}

/// The rounds in a log's text, each once (the console is written to more than one file).
fn rounds(text: &str, word: &str, stamped: bool) -> BTreeMap<u32, RoundLine> {
    lines(text, word, stamped).map(|r| (r.round, r)).collect()
}

/// The JSON after a marker the brain itself printed: the line starts with it, or with the engine's
/// own "L 12/07/2026 - 10:00:00: " and then it (`stamped`: only so). Anywhere else in a line it's
/// what someone said, or a name.
fn said<'a>(line: &'a str, word: &str, stamped: bool) -> Option<&'a str> {
    let is_stamp = |b: &[u8]| b.iter().zip(b"L 00/00/0000 - 00:00:00: ").all(|(c, w)| if *w == b'0' { c.is_ascii_digit() } else { c == w });
    let line = match line.as_bytes().get(..25) {
        Some(b) if is_stamp(b) => line.get(25..)?,
        _ if stamped => return None,
        _ => line,
    };
    line.strip_prefix(word)?.strip_prefix(' ').filter(|j| j.starts_with('{'))
}

/// Every round line in a log's text.
pub fn lines<'a>(text: &'a str, word: &'a str, stamped: bool) -> impl Iterator<Item = RoundLine> + 'a {
    text.lines().filter_map(move |l| serde_json::Deserializer::from_str(said(l, word, stamped)?).into_iter::<RoundLine>().next()?.ok())
}

/// Why a plan is given up, in the brain's words.
const DROPS: [&str; 9] = ["half down", "planted", "bomb dropped", "time short", "deadline", "told to", "another was called", "turned off", "after the plant: on to it"];

pub fn read(console: &str, test: &Test, nav: Option<&Nav>) -> PlanReport {
    let mut rounds: Vec<RoundLine> = rounds(console, "LS_PLANSIM", false).into_values().filter(|r| r.winner == "t" || r.winner == "ct").collect();
    // (only the map's own plans, by their names in its file, and the brain's own words)
    let check = |side: &str, s: Option<SideRound>| -> Option<SideRound> {
        let mut s = s?;
        s.plan = name_of(&test.known, side, &s.plan)?.to_string();
        s.finish = s.finish.and_then(|f| name_of(&test.known, side, &f).map(str::to_string));
        s.drop = s.drop.map(|d| DROPS.iter().find(|x| **x == d).map_or("something else", |x| *x).to_string());
        s.place = s.drop_spot.map(|p| super::place_at(nav, p)).unwrap_or_default();
        Some(s)
    };
    for r in &mut rounds {
        r.t = check("t", r.t.take());
        r.ct = check("ct", r.ct.take());
    }
    PlanReport { t: test.t.clone(), ct: test.ct.clone(), asked: test.rounds, rounds }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "junk\nL 12/07/2026 - 10:00:00: LS_PLANSIM_START {\"rounds\":2,\"map\":\"de_x\",\"t\":\"Split\",\"ct\":\"none\"}\nL 12/07/2026 - 10:01:00: LS_PLANSIM {\"round\":1,\"map\":\"de_x\",\"winner\":\"t\",\"secs\":51.5,\"planted\":0,\"t\":{\"plan\":\"Split\",\"why\":\"forced\",\"sync\":[17.2],\"throws\":2,\"missed\":1,\"deaths\":1,\"drop\":\"half down\",\"drop_at\":40.0,\"drop_spot\":[1,2,3]},\"ct\":null}\r\nLS_PLANSIM {\"round\":1,\"map\":\"de_x\",\"winner\":\"t\",\"secs\":51.5,\"planted\":0,\"t\":null,\"ct\":null}\n";

    #[test]
    fn plan_rounds_are_read_once() {
        assert_eq!(seen("nothing"), Seen::No);
        assert_eq!(seen(LOG), Seen::Going(1));
        assert_eq!(seen(&format!("{LOG}LS_PLANSIM {{\"round\":2,\"winner\":\"ct\"}} x\nLS_PLANSIM {{\"round\":broken\nLS_PLANSIM_END {{\"rounds\":2}}\n")), Seen::Done);
        assert!(Seen::No < Seen::Going(0) && Seen::Going(9) < Seen::Done);
        let test = Test { t: "Split".into(), ct: "none".into(), rounds: 2, known: vec![("t".into(), "Split".into())] };
        let first = LOG.lines().take(3).collect::<Vec<_>>().join("\n");
        let r = read(&first, &test, None);
        assert_eq!((r.rounds.len(), r.asked), (1, 2));
        let t = r.rounds[0].t.as_ref().unwrap();
        assert_eq!((t.plan.as_str(), t.sync.len(), t.missed, t.drop.as_deref(), t.drop_spot), ("Split", 1, 1, Some("half down"), Some([1.0, 2.0, 3.0])));
        assert!(r.rounds[0].ct.is_none());
        assert_eq!(read(LOG, &test, None).rounds.len(), 1);
    }

    #[test]
    fn what_people_say_is_no_result() {
        let json = "{\"round\":5,\"map\":\"de_x\",\"winner\":\"t\",\"t\":{\"plan\":\"Split\"},\"ct\":null}";
        for fake in [
            format!("L 12/07/2026 - 10:00:00: \"Bob<1><STEAM_0:0:1><CT>\" say \"LS_PLANROUND {json}\""),
            format!("Bob : LS_PLANROUND {json}"),
            format!(" LS_PLANROUND {json}"),
            format!("L 12/07/2026 - 10:00:00: Bob LS_PLANROUND {json}"),
            format!("LS_PLANROUNDS {json}"),
        ] {
            assert_eq!(lines(&fake, "LS_PLANROUND", false).count(), 0, "{fake}");
        }
        assert_eq!(lines(&format!("LS_PLANROUND {json}"), "LS_PLANROUND", true).count(), 0, "only in a log");
        assert_eq!(lines(&format!("L 12/07/2026 - 10:00:00: LS_PLANROUND {json}\r"), "LS_PLANROUND", true).count(), 1);
        assert_eq!(seen("Bob : LS_PLANSIM_START {}\nBob : LS_PLANSIM_END {}\n"), Seen::No);
        // a plan the map doesn't have, a winner there isn't, words that aren't the brain's
        let test = Test { known: vec![("t".into(), "Split".into())], ..Default::default() };
        let got = read("LS_PLANSIM {\"round\":1,\"winner\":\"t\",\"t\":{\"plan\":\"Evil\"},\"ct\":{\"plan\":\"Split\"}}\nLS_PLANSIM {\"round\":2,\"winner\":\"me\"}\nLS_PLANSIM {\"round\":3,\"winner\":\"ct\",\"t\":{\"plan\":\"SPLIT\",\"finish\":\"Evil\",\"drop\":\"run this\"}}\n", &test, None).rounds;
        assert_eq!(got.len(), 2);
        assert!(got[0].t.is_none() && got[0].ct.is_none());
        let t = got[1].t.as_ref().unwrap();
        assert_eq!((t.plan.as_str(), t.finish.as_deref(), t.drop.as_deref()), ("Split", None, Some("something else")));
    }

    #[test]
    fn a_plans_name_cant_break_out_of_the_command() {
        use crate::tools::tactics::format::Plan;
        for bad in ["x\"; quit; \"", "a;b", "a\nquit", "a\\b", "a%s"] {
            let file = Tactics { plans: vec![Plan { name: bad.into(), side: "t".into(), ..Default::default() }], ..Default::default() };
            assert!(Test::asked(Some(bad), None, None, &file).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_plan_test_needs_the_maps_plans() {
        let (file, _) = crate::tools::tactics::format::parse("lsp 1\nplan t name=Long split\ngroup 1\nstop 1 2 3\n").unwrap();
        assert_eq!(Test::asked(None, Some(""), Some(9), &file), Ok(None));
        let t = Test::asked(Some("LONG split!"), None, Some(999), &file).unwrap().unwrap();
        assert_eq!(t.command(), "ls_plan sim 60 \"Long split\" \"none\"");
        assert!(Test::asked(None, Some("Long split"), None, &file).is_err(), "a T plan for the CTs");
        assert!(Test::asked(Some("Длинный"), None, None, &file).is_err());
        assert!(Test::asked(Some("book"), Some("book"), None, &file).unwrap().is_some());
    }
}
