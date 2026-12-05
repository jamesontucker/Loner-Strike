//! The map simulator's performance report: what the bot brain's `ls_perf 10` wrote to the
//! hidden server's console during the run (creature.cpp LsPerfReport), read back into frame
//! spikes and the most expensive named sections. Three lines a window (every 10 s):
//!
//! - `ls_perf: 10s fps avg 299.8 min 297 (worst frame 9.1 ms) | ... | bots 0.412 ms/frame avg 3.10 max | ...`
//! - `ls_perf frames: 2998 | frame ms p50 3.3 p99 4.1 p99.9 7.9 max 9.1, over 4/8/16/33 ms: 40 2 0 0 | bots ms ...`
//! - `ls_perf sections (ms/frame, calls/frame): bots think (all) 0.38/1.0 max 2.9; BotThink 0.31/12.0 max 0.5; ...`
//!
//! and up to 12 a window of `ls_perf spike: frame 41.2 ms, bots 6.0 ms: BotThink 5.20; ComputePath 3.10; ...`
//! (a frame whose bot think was over `ls_perf_spike` ms, or the whole frame over 3x that).
//!
//! The console reaches us from more than one file (the server's stdout and its qconsole.log),
//! so a line seen twice (the same time stamp and text) counts once.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::sync::OnceLock;

/// Seconds between the brain's lines (the cvar the hidden server gets).
pub const WINDOW: u32 = 10;
/// Sections kept in the report.
const TOP: usize = 10;
/// A frame over this many ms is a spike a player can feel (a 30 fps hitch).
pub const SPIKE_MS: f32 = 33.0;

/// One 10-second window.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Window {
    pub fps: f32,
    pub p50: f32,
    pub p99: f32,
    pub max: f32,
    pub frames: u32,
    /// frames over 16 and 33 ms
    pub over16: u32,
    pub over33: u32,
    /// the bots' think time a frame, ms (avg)
    pub bots: f32,
}

/// A named piece of the brain (LS_PROF), over the whole run.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Section {
    pub name: String,
    /// ms a frame, averaged over the run's frames
    pub ms: f32,
    /// calls a frame
    pub calls: f32,
    /// the longest single call, ms
    pub max: f32,
    /// spike frames it was the biggest part of
    pub spikes: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Perf {
    pub windows: Vec<Window>,
    pub frames: u64,
    pub fps: f32,
    /// the worst window's
    pub p99: f32,
    /// the middle window's p99 (what most of the run felt like)
    pub p99_typical: f32,
    pub max: f32,
    pub over16: u64,
    pub over33: u64,
    /// the bots' think time a frame, ms (avg over the run, worst frame)
    pub bots_ms: f32,
    pub bots_max: f32,
    pub sections: Vec<Section>,
    /// spike frames the brain logged (it logs at most 12 a window)
    pub spikes: u32,
}

fn re(cell: &'static OnceLock<regex::Regex>, pat: &str) -> &'static regex::Regex {
    cell.get_or_init(|| regex::Regex::new(pat).unwrap())
}

fn num(s: &str) -> f32 {
    s.parse::<f32>().ok().filter(|v| v.is_finite()).unwrap_or(0.0)
}

/// The text after `ls_perf...` with the log stamp, for telling repeated lines apart.
fn stamped(line: &str) -> Option<(&str, &str)> {
    let i = line.find("ls_perf")?;
    Some((line[..i].trim(), &line[i..]))
}

/// Reads the brain's perf lines out of a console's text. None when there are none (a brain
/// without ls_perf, or a run too short for one window).
pub fn read(console: &str) -> Option<Perf> {
    static HEAD: OnceLock<regex::Regex> = OnceLock::new();
    static FRAMES: OnceLock<regex::Regex> = OnceLock::new();
    static SECTION: OnceLock<regex::Regex> = OnceLock::new();
    static SPIKE: OnceLock<regex::Regex> = OnceLock::new();
    let head = re(&HEAD, r"^ls_perf: \d+s fps avg ([\d.]+) .*\| bots ([\d.]+) ms/frame avg ([\d.]+) max");
    let frames = re(&FRAMES, r"^ls_perf frames: (\d+) \| frame ms p50 ([\d.]+) p99 ([\d.]+) p99\.9 [\d.]+ max ([\d.]+), over 4/8/16/33 ms: \d+ \d+ (\d+) (\d+)");
    let section = re(&SECTION, r"^\s*(.+?) ([\d.]+)/([\d.]+) max ([\d.]+)$");
    let spike = re(&SPIKE, r"^ls_perf spike: frame [\d.]+ ms, bots [\d.]+ ms:(.*)$");

    let mut seen: HashSet<(String, String)> = HashSet::new();
    let mut p = Perf::default();
    // per window: its fps/bots line comes first, then frames, then sections
    let mut pending: Option<(f32, f32, f32)> = None;
    let mut win_frames = 0u32;
    // name -> (ms*frames, calls*frames, max, spikes)
    let mut sums: BTreeMap<String, (f64, f64, f32, u32)> = BTreeMap::new();
    let mut bots_sum = 0.0f64;
    let mut skip_first = console.matches("ls_perf frames:").count() >= 6;
    for line in console.lines() {
        let Some((stamp, text)) = stamped(line) else { continue };
        let text = text.trim_end();
        // (a stamp-less line can't be told apart from its copy: keep it)
        if !stamp.is_empty() && !seen.insert((stamp.to_string(), text.to_string())) {
            continue;
        }
        if let Some(c) = head.captures(text) {
            pending = Some((num(&c[1]), num(&c[2]), num(&c[3])));
        } else if let Some(c) = frames.captures(text) {
            let (fps, bots, bots_max) = pending.take().unwrap_or_default();
            // (the first window holds the map's loading: a hitch nobody plays through)
            if skip_first {
                skip_first = false;
                win_frames = 0;
                continue;
            }
            let w = Window { fps, bots, frames: c[1].parse().unwrap_or(0), p50: num(&c[2]), p99: num(&c[3]), max: num(&c[4]), over16: c[5].parse().unwrap_or(0), over33: c[6].parse().unwrap_or(0) };
            win_frames = w.frames;
            p.frames += w.frames as u64;
            p.over16 += w.over16 as u64;
            p.over33 += w.over33 as u64;
            p.max = p.max.max(w.max);
            p.p99 = p.p99.max(w.p99);
            p.bots_max = p.bots_max.max(bots_max);
            bots_sum += bots as f64 * w.frames as f64;
            p.windows.push(w);
        } else if let Some(rest) = text.strip_prefix("ls_perf sections (ms/frame, calls/frame):") {
            if win_frames == 0 {
                continue;
            }
            let n = win_frames as f64;
            for part in rest.split(';') {
                let Some(c) = section.captures(part.trim_end()) else { continue };
                let e = sums.entry(c[1].trim().to_string()).or_default();
                e.0 += num(&c[2]) as f64 * n;
                e.1 += num(&c[3]) as f64 * n;
                e.2 = e.2.max(num(&c[4]));
            }
            win_frames = 0;
        } else if let Some(c) = spike.captures(text) {
            p.spikes += 1;
            // its biggest section: the first named (they're biggest first); nested ones overlap,
            // so the "(all)" sums are passed over for what's inside them
            let top = c[1].split(';').map(str::trim).filter(|s| !s.is_empty()).filter_map(|s| s.rsplit_once(' ').map(|(n, _)| n.trim().to_string())).find(|n| !n.ends_with("(all)"));
            if let Some(n) = top {
                sums.entry(n).or_default().3 += 1;
            }
        }
    }
    if p.windows.is_empty() {
        return None;
    }
    let total = p.frames.max(1) as f64;
    let secs: f32 = p.windows.len() as f32 * WINDOW as f32;
    p.fps = (p.frames as f32 / secs * 10.0).round() / 10.0;
    p.bots_ms = (bots_sum / total) as f32;
    let mut p99s: Vec<f32> = p.windows.iter().map(|w| w.p99).collect();
    p99s.sort_by(|a, b| a.total_cmp(b));
    p.p99_typical = p99s[p99s.len() / 2];
    let mut list: Vec<Section> = sums
        .into_iter()
        .map(|(name, (ms, calls, max, spikes))| Section { name, ms: (ms / total) as f32, calls: (calls / total) as f32, max, spikes })
        .collect();
    list.sort_by(|a, b| b.ms.total_cmp(&a.ms).then(b.spikes.cmp(&a.spikes)));
    list.truncate(TOP);
    p.sections = list;
    Some(p)
}

/// How it went, for the report's findings: "bad" when frames over 33 ms came often (a player
/// would feel hitches), "warn" for a few or a p99 over 16 ms, else "good".
pub fn level(p: &Perf) -> &'static str {
    let share = p.over33 as f64 / p.frames.max(1) as f64;
    if share > 0.001 || p.p99_typical > SPIKE_MS {
        "bad"
    } else if p.over33 > 0 || p.p99 > 16.0 {
        "warn"
    } else {
        "good"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\
L 12/05/2026 - 10:00:10: ls_perf: 10s fps avg 299.8 min 297 (worst frame 9.1 ms) | cap now 64 | monsters alive 0, thinks 0.0/frame (max 0), think 0.000 ms/frame avg 0.00 max | bots 0.412 ms/frame avg 3.10 max | edicts 300 of 1365 | view ents avg 60 max 90 over 12 players, 0 at 256+
L 12/05/2026 - 10:00:10: ls_perf frames: 2998 | frame ms p50 3.3 p99 4.1 p99.9 7.9 max 9.1, over 4/8/16/33 ms: 40 2 0 0 | bots ms p50 0.30 p99 1.2 p99.9 2.0 max 3.1, over 2/4/8/16 ms: 3 0 0 0
L 12/05/2026 - 10:00:10: ls_perf sections (ms/frame, calls/frame): bots think (all) 0.38/1.0 max 2.9; BotThink 0.31/12.0 max 0.5; ComputePath 0.05/0.2 max 2.1;
L 12/05/2026 - 10:00:14: ls_perf spike: frame 41.2 ms, bots 6.0 ms: bots think (all) 6.00; ComputePath 5.20; BotThink 0.50;
L 12/05/2026 - 10:00:20: ls_perf: 10s fps avg 280.0 min 250 (worst frame 41.2 ms) | cap now 64 | monsters alive 0, thinks 0.0/frame (max 0), think 0.000 ms/frame avg 0.00 max | bots 0.600 ms/frame avg 6.00 max | edicts 300 of 1365 | view ents avg 60 max 90 over 12 players, 0 at 256+
L 12/05/2026 - 10:00:20: ls_perf frames: 2800 | frame ms p50 3.4 p99 12.0 p99.9 30.0 max 41.2, over 4/8/16/33 ms: 90 20 3 1 | bots ms p50 0.40 p99 2.2 p99.9 5.0 max 6.0, over 2/4/8/16 ms: 9 2 0 0
L 12/05/2026 - 10:00:20: ls_perf sections (ms/frame, calls/frame): bots think (all) 0.58/1.0 max 6.0; BotThink 0.40/12.0 max 0.6; ComputePath 0.15/0.3 max 5.2;
";

    #[test]
    fn reads_windows_sections_and_spikes() {
        // the same lines twice (stdout and qconsole.log) count once
        let p = read(&format!("{LOG}\n{LOG}")).unwrap();
        assert_eq!(p.windows.len(), 2);
        assert_eq!(p.frames, 5798);
        assert_eq!(p.p99, 12.0);
        assert_eq!(p.max, 41.2);
        assert_eq!((p.over16, p.over33), (3, 1));
        assert_eq!(p.spikes, 1);
        assert_eq!(p.bots_max, 6.0);
        assert!((p.fps - 289.9).abs() < 0.2, "{}", p.fps);
        assert_eq!(p.sections[0].name, "bots think (all)");
        let cp = p.sections.iter().find(|s| s.name == "ComputePath").unwrap();
        assert_eq!(cp.spikes, 1);
        assert_eq!(cp.max, 5.2);
        assert!((cp.ms - (0.05 * 2998.0 + 0.15 * 2800.0) / 5798.0).abs() < 1e-4);
        assert_eq!(level(&p), "warn");
    }

    #[test]
    fn nothing_without_the_lines() {
        assert!(read("L 12/05/2026 - 10:00:00: Started map \"de_dust2\"\n").is_none());
    }
}
