//! The map simulator with a map's plans (docs/notes/Tactics.md): bots play a plan (or the playbook, or
//! none) on each side for so many rounds. The bot brain runs it (`ls_plan sim`) and prints a line a
//! round (`LS_PLANSIM {...}`), read here for the report. Outside a simulation the same line is
//! `LS_PLANROUND`, in a server's logs: a plan's record.

use crate::goldsrc::nav::Nav;
use crate::tools::tactics::format::{plain, Tactics};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const ROUNDS: (u32, u32) = (3, 60);

/// What's tested: a plan's name, "book" or "none" for each side.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Test {
    pub t: String,
    pub ct: String,
    pub rounds: u32,
}

impl Test {
    /// None: neither side was asked for. `file`: the map's plans.
    pub fn asked(t: Option<&str>, ct: Option<&str>, rounds: Option<u32>, file: &Tactics) -> Result<Option<Test>, String> {
        let (t, ct) = (t.unwrap_or("").trim(), ct.unwrap_or("").trim());
        if t.is_empty() && ct.is_empty() {
            return Ok(None);
        }
        let find = |side: &str, want: &str| -> Result<String, String> {
            if want.is_empty() || want == "none" || want == "book" {
                return Ok(if want.is_empty() { "none" } else { want }.to_string());
            }
            // (the server's console takes the name byte for byte)
            if !want.is_ascii() {
                return Err(format!("\"{want}\" can't be tested by that name: give it one in plain letters and numbers (A to Z)."));
            }
            file.plans
                .iter()
                .find(|p| p.side == side && plain(&p.name) == plain(want))
                .map(|p| p.name.clone())
                .ok_or_else(|| format!("This map has no {} plan called \"{want}\". Save it in Tactics first.", side.to_uppercase()))
        };
        Ok(Some(Test { t: find("t", t)?, ct: find("ct", ct)?, rounds: rounds.unwrap_or(10).clamp(ROUNDS.0, ROUNDS.1) }))
    }

    /// About how long it takes, for the progress bar.
    pub fn minutes(&self) -> u32 {
        self.rounds * 3 / 2 + 1
    }

    /// The longest it may take, in seconds.
    pub fn longest(&self) -> u64 {
        self.rounds as u64 * 200 + 120
    }

    /// (a plan's name has no quotes: format.rs bad_name)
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
    let Some(at) = text.rfind("LS_PLANSIM_START") else { return Seen::No };
    let text = &text[at..];
    if text.contains("LS_PLANSIM_END") {
        return Seen::Done;
    }
    Seen::Going(rounds(text, "LS_PLANSIM").len() as u32)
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
fn rounds(text: &str, word: &str) -> BTreeMap<u32, RoundLine> {
    lines(text, word).map(|r| (r.round, r)).collect()
}

/// Every round line in a log's text, whatever is before and after it.
pub fn lines<'a>(text: &'a str, word: &str) -> impl Iterator<Item = RoundLine> + 'a {
    let word = format!("{word} {{");
    text.lines().filter_map(move |l| {
        let json = &l[l.find(&word)? + word.len() - 1..];
        serde_json::Deserializer::from_str(json).into_iter::<RoundLine>().next()?.ok()
    })
}

pub fn read(console: &str, test: &Test, nav: Option<&Nav>) -> PlanReport {
    let mut rounds: Vec<RoundLine> = rounds(console, "LS_PLANSIM").into_values().collect();
    for s in rounds.iter_mut().flat_map(|r| [r.t.as_mut(), r.ct.as_mut()]).flatten() {
        s.place = s.drop_spot.map(|p| super::place_at(nav, p)).unwrap_or_default();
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
        let first = LOG.lines().take(3).collect::<Vec<_>>().join("\n");
        let r = read(&first, &Test { t: "Split".into(), ct: "none".into(), rounds: 2 }, None);
        assert_eq!((r.rounds.len(), r.asked), (1, 2));
        let t = r.rounds[0].t.as_ref().unwrap();
        assert_eq!((t.plan.as_str(), t.sync.len(), t.missed, t.drop.as_deref(), t.drop_spot), ("Split", 1, 1, Some("half down"), Some([1.0, 2.0, 3.0])));
        assert!(r.rounds[0].ct.is_none());
        assert_eq!(read(LOG, &Test::default(), None).rounds.len(), 1);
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
