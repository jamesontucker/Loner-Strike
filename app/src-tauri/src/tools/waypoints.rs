//! Waypoint files from other CS bots turned into map hints (hints.rs), never into a nav: the
//! nav still says where bots walk, and waypoint paths and links are left out (the nav routes).
//! Only the marks a person put on the map carry over:
//!
//! | waypoint flag                                   | hint                    |
//! |-------------------------------------------------|-------------------------|
//! | camp (camp direction kept)                      | camp                    |
//! | sniper (+ camp)                                 | sniper                  |
//! | terrorist / CT only                             | that hint's team        |
//! | use button                                      | use                     |
//! | a link marked jump                              | jump (facing the link)  |
//! | crouch                                          | duck                    |
//! | E-Bot / SyPB zombie-mode human camp             | hold                    |
//! | E-Bot avoid, fall risk                          | avoid                   |
//!
//! Lifts, ladders, goals, rescue, crossings, narrow and no-hostage marks are left out: the nav
//! and the map's own entities already say those. The brain only uses jump and duck hints
//! where the nav doesn't already say so.
//!
//! Formats (little-endian, natural C alignment):
//!  - YaPB .graph: a 24-byte header (magic "BPAY" or "UBOT", version, options, nodes,
//!    compressed, uncompressed), the nodes ULZ-compressed (220 bytes each), then an optional
//!    author block.
//!  - PODBot .pwf (v5, v6, v7; SyPB and old YaPB use v7): an 80-byte header ("PODWAY!"), then
//!    68, 92 or 204-byte nodes.
//!  - E-Bot .ewp: the same header ("EBOTWP!"), v125/v126 56-byte nodes, v127 the same LZSS-
//!    compressed; other versions are PODBot's 204-byte nodes.

use super::hints::{Hint, MAX_HINTS};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Imported {
    /// "YaPB graph", "PODBot / SyPB waypoints", "E-Bot waypoints"
    pub format: String,
    pub version: i32,
    pub nodes: usize,
    pub author: String,
    pub map: String,
    pub hints: Vec<Hint>,
    /// per hint kind, how many
    pub counts: Vec<(String, usize)>,
    /// what was left out and why, for the page
    pub skipped: Vec<String>,
    /// the links marked jump, as (from, to) floor points: the import route test-flies them as jump links
    #[serde(skip)]
    pub jump_pairs: Vec<([f32; 3], [f32; 3])>,
}

/// Jump-marked links kept for test-flying, at most
pub const MAX_JUMP_PAIRS: usize = 400;

/// The links marked jump, as (from, to) floor points (each pair once)
fn jump_pairs(nodes: &[Node], flavor: Flavor) -> Vec<([f32; 3], [f32; 3])> {
    let f = flag_set(flavor);
    let mut out: Vec<([f32; 3], [f32; 3])> = vec![];
    for n in nodes {
        for &(to, lf) in &n.links {
            if lf & 1 == 0 || to < 0 {
                continue;
            }
            let Some(t) = nodes.get(to as usize) else { continue };
            let pair = (floor_of(n, &f), floor_of(t, &f));
            if !out.contains(&pair) && out.len() < MAX_JUMP_PAIRS {
                out.push(pair);
            }
        }
    }
    out
}

/// One waypoint as the formats share it.
#[derive(Debug, Clone, Default)]
struct Node {
    origin: [f32; 3],
    flags: u32,
    radius: f32,
    /// the camp's look direction, as yaw degrees (None: not in the file)
    camp_yaw: Option<f32>,
    /// (target node, link flags)
    links: Vec<(i32, u16)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Flavor {
    Yapb,
    Podbot,
    Ebot,
}

const MAX_NODES: usize = 8192;

fn i32_at(b: &[u8], o: usize) -> Option<i32> {
    b.get(o..o + 4).map(|s| i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    i32_at(b, o).map(|v| v as u32)
}
fn f32_at(b: &[u8], o: usize) -> Option<f32> {
    b.get(o..o + 4).map(|s| f32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn i16_at(b: &[u8], o: usize) -> Option<i16> {
    b.get(o..o + 2).map(|s| i16::from_le_bytes([s[0], s[1]]))
}
fn u16_at(b: &[u8], o: usize) -> Option<u16> {
    i16_at(b, o).map(|v| v as u16)
}
fn vec3(b: &[u8], o: usize) -> Option<[f32; 3]> {
    Some([f32_at(b, o)?, f32_at(b, o + 4)?, f32_at(b, o + 8)?])
}
fn cstr(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    b[..end].iter().map(|&c| if (32..127).contains(&c) { c as char } else { '?' }).collect::<String>().trim().to_string()
}

/// YaPB's ULZ (ystl/ulz.h `uncompress`): exactly `want` bytes, all the input used.
pub fn ulz_decode(inp: &[u8], want: usize) -> Result<Vec<u8>, String> {
    let bad = || crate::i18n::Msg::new("tools.waypoints.damaged", "The waypoint file is damaged (it doesn't unpack).").en();
    let mut out: Vec<u8> = Vec::with_capacity(want);
    let mut ip = 0usize;
    let varint = |ip: &mut usize| -> Option<usize> {
        let mut val = 0usize;
        for shift in (0..=28).step_by(7) {
            let c = *inp.get(*ip)? as usize;
            *ip += 1;
            val += c << shift;
            if c < 128 {
                break;
            }
        }
        Some(val)
    };
    while ip < inp.len() {
        let tok = inp[ip];
        ip += 1;
        let mut run = (tok >> 5) as usize;
        if run > 0 {
            if run == 7 {
                run += varint(&mut ip).ok_or_else(bad)?;
            }
            let lit = inp.get(ip..ip + run).ok_or_else(bad)?;
            if out.len() + run > want {
                return Err(bad());
            }
            out.extend_from_slice(lit);
            ip += run;
            if ip >= inp.len() {
                break;
            }
        }
        let mut len = (tok & 15) as usize + 4;
        if len == 19 {
            len += varint(&mut ip).ok_or_else(bad)?;
        }
        let dist = (((tok & 0x10) as usize) << 12) + u16_at(inp, ip).ok_or_else(bad)? as usize;
        ip += 2;
        if dist == 0 || dist > out.len() || out.len() + len > want {
            return Err(bad());
        }
        let from = out.len() - dist;
        for k in 0..len {
            let c = out[from + k];
            out.push(c);
        }
    }
    if out.len() != want {
        return Err(bad());
    }
    Ok(out)
}

/// E-Bot's LZSS (Okumura: a 4096-byte window of spaces, matches 3-18 long).
pub fn lzss_decode(inp: &[u8], limit: usize) -> Vec<u8> {
    const N: usize = 4096;
    const F: usize = 18;
    let mut win = [b' '; N];
    let mut r = N - F;
    let mut out = Vec::new();
    let mut ip = 0;
    let mut flags: u32 = 0;
    loop {
        flags >>= 1;
        if flags & 0x100 == 0 {
            let Some(&c) = inp.get(ip) else { break };
            ip += 1;
            flags = c as u32 | 0xff00;
        }
        if flags & 1 != 0 {
            let Some(&c) = inp.get(ip) else { break };
            ip += 1;
            out.push(c);
            win[r] = c;
            r = (r + 1) & (N - 1);
        } else {
            let (Some(&i), Some(&j)) = (inp.get(ip), inp.get(ip + 1)) else { break };
            ip += 2;
            let pos = i as usize | ((j as usize & 0xf0) << 4);
            let len = (j as usize & 0x0f) + 3;
            for k in 0..len {
                let c = win[(pos + k) & (N - 1)];
                out.push(c);
                win[r] = c;
                r = (r + 1) & (N - 1);
            }
        }
        if out.len() >= limit {
            break;
        }
    }
    out
}

// ---- reading each format --------------------------------------------------------------

fn yaw_of(dx: f32, dy: f32) -> f32 {
    dy.atan2(dx).to_degrees().rem_euclid(360.0)
}

/// Halfway along the shorter turn from a to b (degrees).
fn mid_yaw(a: f32, b: f32) -> f32 {
    let d = (b - a + 540.0).rem_euclid(360.0) - 180.0;
    (a + d / 2.0).rem_euclid(360.0)
}

/// A camp's look direction from its two stored values pairs: angles (pitch, yaw) when they
/// look like angles, else points it looks at (SyPB and old PODBot keep points).
fn camp_yaw(origin: [f32; 3], start: [f32; 2], end: [f32; 2], angles_known: Option<bool>) -> Option<f32> {
    if start.iter().chain(end.iter()).any(|v| !v.is_finite()) || (start == [0.0, 0.0] && end == [0.0, 0.0]) {
        return None;
    }
    let angles = angles_known.unwrap_or_else(|| start[0].abs() <= 90.0 && start[1].abs() <= 360.0 && end[0].abs() <= 90.0 && end[1].abs() <= 360.0);
    if angles {
        Some(mid_yaw(start[1], end[1]))
    } else {
        let a = yaw_of(start[0] - origin[0], start[1] - origin[1]);
        let b = yaw_of(end[0] - origin[0], end[1] - origin[1]);
        Some(mid_yaw(a, b))
    }
}

fn read_graph(b: &[u8]) -> Result<(Vec<Node>, i32, String), String> {
    let n = i32_at(b, 12).unwrap_or(0);
    let ver = i32_at(b, 4).unwrap_or(0);
    let opts = i32_at(b, 8).unwrap_or(0);
    let comp = i32_at(b, 16).unwrap_or(-1);
    let full = i32_at(b, 20).unwrap_or(-1);
    if opts & 8 == 0 {
        return Err(crate::i18n::Msg::new("tools.waypoints.thatYapbFileIsntA", "That YaPB file isn't a graph (it may be a practice or vis file).").en().into());
    }
    if !(1..=MAX_NODES as i32).contains(&n) || comp <= 0 || full != n * 220 || 24 + comp as usize > b.len() {
        return Err(crate::i18n::Msg::new("tools.waypoints.theYapbGraphIsDamaged", "The YaPB graph is damaged or from a version this doesn't read.").en().into());
    }
    let body = ulz_decode(&b[24..24 + comp as usize], full as usize)?;
    let author = if opts & 64 != 0 { b.get(24 + comp as usize..).map(|t| cstr(&t[..t.len().min(32)])).unwrap_or_default() } else { String::new() };
    let mut nodes = Vec::with_capacity(n as usize);
    for k in 0..n as usize {
        let o = k * 220;
        let origin = vec3(&body, o + 8).unwrap_or_default();
        let start = [f32_at(&body, o + 20).unwrap_or(0.0), f32_at(&body, o + 24).unwrap_or(0.0)];
        let end = [f32_at(&body, o + 32).unwrap_or(0.0), f32_at(&body, o + 36).unwrap_or(0.0)];
        let links = (0..8).map(|l| (i16_at(&body, o + 56 + l * 20 + 18).unwrap_or(-1) as i32, u16_at(&body, o + 56 + l * 20 + 16).unwrap_or(0))).collect();
        nodes.push(Node { origin, flags: u32_at(&body, o + 4).unwrap_or(0), radius: f32_at(&body, o + 44).unwrap_or(0.0), camp_yaw: camp_yaw(origin, start, end, Some(true)), links });
    }
    Ok((nodes, ver, author))
}

/// PODBot's nodes (v7 204 bytes, v6 92, v5 68).
fn read_pod_nodes(body: &[u8], n: usize, ver: i32) -> Result<Vec<Node>, String> {
    let (size, links) = match ver {
        5 => (68, 4),
        6 => (92, 8),
        _ => (204, 8),
    };
    if body.len() < n * size {
        return Err(crate::i18n::Msg::new("tools.waypoints.theWaypointFileIsCut", "The waypoint file is cut short.").en().into());
    }
    let mut nodes = Vec::with_capacity(n);
    for k in 0..n {
        let o = k * size;
        let origin = vec3(body, o + 8).unwrap_or_default();
        let start = [f32_at(body, o + 24).unwrap_or(0.0), f32_at(body, o + 28).unwrap_or(0.0)];
        let end = [f32_at(body, o + 32).unwrap_or(0.0), f32_at(body, o + 36).unwrap_or(0.0)];
        let link = (0..links).map(|l| (i16_at(body, o + 40 + l * 2).unwrap_or(-1) as i32, if ver >= 7 { u16_at(body, o + 56 + l * 2).unwrap_or(0) } else { 0 })).collect();
        nodes.push(Node { origin, flags: u32_at(body, o + 4).unwrap_or(0), radius: f32_at(body, o + 20).unwrap_or(0.0), camp_yaw: camp_yaw(origin, start, end, None), links: link });
    }
    Ok(nodes)
}

fn read_ebot_nodes(body: &[u8], n: usize, ver: i32) -> Result<Vec<Node>, String> {
    if body.len() < n * 56 {
        return Err(crate::i18n::Msg::new("tools.waypoints.theEBotWaypointFile", "The E-Bot waypoint file is cut short or damaged.").en().into());
    }
    let mut nodes = Vec::with_capacity(n);
    for k in 0..n {
        let o = k * 56;
        let (radius, idx_at, fl_at) = if ver == 125 { (i16_at(body, o + 16).unwrap_or(0) as f32, 20, 36) } else { (body[o + 16] as f32, 18, 34) };
        let links = (0..8).map(|l| (i16_at(body, o + idx_at + l * 2).unwrap_or(-1) as i32, u16_at(body, o + fl_at + l * 2).unwrap_or(0))).collect();
        nodes.push(Node { origin: vec3(body, o).unwrap_or_default(), flags: u32_at(body, o + 12).unwrap_or(0), radius, camp_yaw: None, links });
    }
    Ok(nodes)
}

// ---- turning them into hints ----------------------------------------------------------

struct FlagSet {
    button: u32,
    crouch: u32,
    camp: u32,
    sniper: u32,
    t_only: u32,
    ct_only: u32,
    hold: u32,
    avoid: u32,
    /// a jump node flag (E-Bot), besides jump links
    jump: u32,
    double_jump: u32,
    ladder: u32,
    lift: u32,
}

fn flag_set(f: Flavor) -> FlagSet {
    match f {
        // (YaPB, PODBot and SyPB share these; SyPB's zombie-mode human camp is bit 10, which
        // is YaPB's "narrow" - only E-Bot and SyPB files get it as a hold)
        Flavor::Yapb => FlagSet { button: 1, crouch: 1 << 2, camp: 1 << 7, sniper: 1 << 28, t_only: 1 << 29, ct_only: 1 << 30, hold: 0, avoid: 0, jump: 0, double_jump: 1 << 9, ladder: 1 << 5, lift: 1 << 1 },
        Flavor::Podbot => FlagSet { button: 1, crouch: 1 << 2, camp: 1 << 7, sniper: 1 << 28, t_only: 1 << 29, ct_only: 1 << 30, hold: 1 << 10, avoid: 0, jump: 0, double_jump: 1 << 9, ladder: 1 << 5, lift: 1 << 1 },
        Flavor::Ebot => FlagSet { button: 1 << 12, crouch: 1 << 2, camp: 1 << 7, sniper: 1 << 28, t_only: 1 << 29, ct_only: 1 << 30, hold: (1 << 10) | (1 << 13), avoid: (1 << 11) | (1 << 17), jump: 1 << 27, double_jump: 1 << 9, ladder: 1 << 5, lift: 1 << 1 },
    }
}

fn hint(kind: &str, p: [f32; 3]) -> Hint {
    Hint { kind: kind.into(), pts: vec![p], r: None, yaw: None, team: None, w: None, l: None, ent: None, note: None }
}

fn round1(v: f32) -> f32 {
    (v * 10.0).round() / 10.0
}

/// Waypoints are at standing eye height (YaPB/PODBot: origin 36 above the floor, 18 crouched);
/// hints sit on the floor.
fn floor_of(n: &Node, f: &FlagSet) -> [f32; 3] {
    let up = if n.flags & f.crouch != 0 { 18.0 } else { 36.0 };
    [round1(n.origin[0]), round1(n.origin[1]), round1(n.origin[2] - up)]
}

fn to_hints(nodes: &[Node], flavor: Flavor) -> (Vec<Hint>, Vec<String>) {
    let f = flag_set(flavor);
    let mut out: Vec<Hint> = vec![];
    let mut left = std::collections::BTreeMap::<&str, usize>::new();
    // (two of a kind closer than this are one hint)
    let near = |out: &[Hint], kind: &str, p: [f32; 3], d: f32| out.iter().any(|h| h.kind == kind && (h.pts[0][0] - p[0]).hypot(h.pts[0][1] - p[1]) < d && (h.pts[0][2] - p[2]).abs() < 48.0);
    for n in nodes {
        if n.origin.iter().any(|v| !v.is_finite() || v.abs() > 16000.0) {
            *left.entry("damaged").or_default() += 1;
            continue;
        }
        let p = floor_of(n, &f);
        let team = if n.flags & f.t_only != 0 && n.flags & f.ct_only == 0 {
            Some("t".to_string())
        } else if n.flags & f.ct_only != 0 && n.flags & f.t_only == 0 {
            Some("ct".to_string())
        } else {
            None
        };
        let spot = if n.flags & f.sniper != 0 {
            Some("sniper")
        } else if n.flags & f.camp != 0 {
            Some("camp")
        } else {
            None
        };
        if let Some(kind) = spot {
            if !near(&out, kind, p, 32.0) {
                let mut h = hint(kind, p);
                h.yaw = n.camp_yaw.map(round1);
                h.team = team.clone();
                out.push(h);
            }
        }
        if f.hold != 0 && n.flags & f.hold != 0 && !near(&out, "hold", p, 96.0) {
            let mut h = hint("hold", p);
            h.r = Some(n.radius.clamp(128.0, 400.0));
            out.push(h);
        }
        if n.flags & f.button != 0 && !near(&out, "use", p, 48.0) {
            out.push(hint("use", p));
        }
        if n.flags & f.crouch != 0 && !near(&out, "duck", p, 48.0) {
            let mut h = hint("duck", p);
            h.r = Some(n.radius.clamp(24.0, 64.0));
            out.push(h);
        }
        if f.avoid != 0 && n.flags & f.avoid != 0 && !near(&out, "avoid", p, 64.0) {
            let mut h = hint("avoid", p);
            h.r = Some(n.radius.clamp(64.0, 256.0));
            out.push(h);
        }
        // jumps: a link marked jump (facing the node it leads to), or E-Bot's jump node
        let mut jumped = false;
        for &(to, lf) in &n.links {
            if lf & 1 == 0 || to < 0 {
                continue;
            }
            let Some(t) = nodes.get(to as usize) else { continue };
            if !jumped && !near(&out, "jump", p, 32.0) {
                let mut h = hint("jump", p);
                h.yaw = Some(round1(yaw_of(t.origin[0] - n.origin[0], t.origin[1] - n.origin[1])));
                out.push(h);
            }
            jumped = true;
        }
        if !jumped && f.jump != 0 && n.flags & f.jump != 0 && !near(&out, "jump", p, 32.0) {
            out.push(hint("jump", p));
        }
        if n.flags & f.double_jump != 0 {
            *left.entry("double jump (needs a teammate to boost)").or_default() += 1;
        }
        if n.flags & f.ladder != 0 {
            *left.entry("ladder (the nav has the ladders)").or_default() += 1;
        }
        if n.flags & f.lift != 0 {
            *left.entry("lift (the map's own entities say it)").or_default() += 1;
        }
    }
    let mut skipped = vec![crate::i18n::Msg::plural("tools.waypoints.pathsSkipped", "{{count}} waypoint and its paths: the nav still decides where bots walk.", "{{count}} waypoints and their paths: the nav still decides where bots walk.").count(nodes.len()).en()];
    for (what, k) in left {
        skipped.push(format!("{k} × {what}"));
    }
    if out.len() > MAX_HINTS {
        skipped.push(crate::i18n::Msg::new("tools.waypoints.hintsCapped", "Only the first {{max}} hints are kept.").arg("max", MAX_HINTS).en());
        out.truncate(MAX_HINTS);
    }
    (out, skipped)
}

/// Reads a waypoint file (by its bytes; the name's extension is only a tie-breaker).
pub fn import(name: &str, b: &[u8]) -> Result<Imported, String> {
    if b.len() < 24 {
        return Err(crate::i18n::Msg::new("tools.waypoints.thatFileIsTooSmall", "That file is too small to be a waypoint file.").en().into());
    }
    let magic = &b[..8.min(b.len())];
    let (flavor, format, ver, author, map, nodes) = if &b[..4] == b"BPAY" || &b[..4] == b"UBOT" {
        let (nodes, ver, author) = read_graph(b)?;
        (Flavor::Yapb, "YaPB graph", ver, author, String::new(), nodes)
    } else if magic.starts_with(b"PODWAY!") || magic.starts_with(b"EBOTWP!") || name.to_ascii_lowercase().ends_with(".pwf") || name.to_ascii_lowercase().ends_with(".ewp") {
        if b.len() < 80 {
            return Err(crate::i18n::Msg::new("tools.waypoints.thatWaypointFileIsCut", "That waypoint file is cut short.").en().into());
        }
        let ver = i32_at(b, 8).unwrap_or(0);
        let n = i32_at(b, 12).unwrap_or(0);
        if !(1..=MAX_NODES as i32).contains(&n) {
            return Err(crate::i18n::Msg::new("tools.waypoints.thatWaypointFileHasNo", "That waypoint file has no waypoints, or is damaged.").en().into());
        }
        let n = n as usize;
        let map = cstr(&b[16..48]);
        let author = cstr(&b[48..80]);
        let body = &b[80..];
        let ebot = magic.starts_with(b"EBOTWP!") || (125..=127).contains(&ver);
        if ebot && (125..=127).contains(&ver) {
            let raw = if ver == 127 { lzss_decode(body, n * 56) } else { body.to_vec() };
            (Flavor::Ebot, "E-Bot waypoints", ver, author, map, read_ebot_nodes(&raw, n, ver)?)
        } else if (5..=7).contains(&ver) {
            (if ebot { Flavor::Ebot } else { Flavor::Podbot }, if ebot { "E-Bot waypoints" } else { "PODBot / SyPB waypoints" }, ver, author, map, read_pod_nodes(body, n, ver)?)
        } else {
            return Err(crate::i18n::Msg::new("tools.waypoints.thatWaypointFileIsVersion", "That waypoint file is version {{version}}, which this doesn't read (PODBot/SyPB 5-7, E-Bot 125-127).").arg("version", &ver).en());
        }
    } else {
        return Err(crate::i18n::Msg::new("tools.waypoints.thatIsntAWaypointFile", "That isn't a waypoint file this reads (YaPB .graph, PODBot / SyPB .pwf, E-Bot .ewp).").en().into());
    };
    let (hints, skipped) = to_hints(&nodes, flavor);
    let mut counts: Vec<(String, usize)> = vec![];
    for k in super::hints::KINDS {
        let c = hints.iter().filter(|h| h.kind == k).count();
        if c > 0 {
            counts.push((k.to_string(), c));
        }
    }
    let jump_pairs = jump_pairs(&nodes, flavor);
    Ok(Imported { format: format.into(), version: ver, nodes: nodes.len(), author, map, hints, counts, skipped, jump_pairs })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pod_node(origin: [f32; 3], flags: u32, camp: [f32; 4], links: &[(i16, u16)]) -> Vec<u8> {
        let mut b = vec![0u8; 204];
        b[4..8].copy_from_slice(&flags.to_le_bytes());
        for k in 0..3 {
            b[8 + k * 4..12 + k * 4].copy_from_slice(&origin[k].to_le_bytes());
        }
        b[20..24].copy_from_slice(&40f32.to_le_bytes());
        for k in 0..4 {
            b[24 + k * 4..28 + k * 4].copy_from_slice(&camp[k].to_le_bytes());
        }
        for l in 0..8 {
            let (i, f) = links.get(l).copied().unwrap_or((-1, 0));
            b[40 + l * 2..42 + l * 2].copy_from_slice(&i.to_le_bytes());
            b[56 + l * 2..58 + l * 2].copy_from_slice(&f.to_le_bytes());
        }
        b
    }

    fn pod_file(magic: &[u8], ver: i32, nodes: &[Vec<u8>]) -> Vec<u8> {
        let mut b = vec![0u8; 80];
        b[..magic.len()].copy_from_slice(magic);
        b[8..12].copy_from_slice(&ver.to_le_bytes());
        b[12..16].copy_from_slice(&(nodes.len() as i32).to_le_bytes());
        b[16..24].copy_from_slice(b"de_test\0");
        b[48..52].copy_from_slice(b"me\0\0");
        for n in nodes {
            b.extend_from_slice(n);
        }
        b
    }

    #[test]
    fn waypoints_pwf_flags_to_hints() {
        // a camp looking at a point (SyPB keeps points), a sniper with angles, a CT-only camp,
        // a button, a crouch, a jump link, a ladder (left out)
        let nodes = vec![
            pod_node([0.0, 0.0, 36.0], 1 << 7, [100.0, 0.0, 100.0, 100.0], &[(1, 0)]),
            pod_node([500.0, 0.0, 36.0], (1 << 7) | (1 << 28), [-5.0, 90.0, -5.0, 180.0], &[(2, 1)]),
            pod_node([500.0, 300.0, 36.0], (1 << 7) | (1 << 30), [0.0, 0.0, 0.0, 0.0], &[]),
            pod_node([900.0, 0.0, 36.0], 1, [0.0; 4], &[]),
            pod_node([900.0, 400.0, 18.0], 1 << 2, [0.0; 4], &[]),
            pod_node([900.0, 800.0, 36.0], 1 << 5, [0.0; 4], &[]),
        ];
        let got = import("de_test.pwf", &pod_file(b"PODWAY!\0", 7, &nodes)).unwrap();
        assert_eq!(got.format, "PODBot / SyPB waypoints");
        assert_eq!(got.nodes, 6);
        assert_eq!(got.map, "de_test");
        let of = |k: &str| got.hints.iter().filter(|h| h.kind == k).collect::<Vec<_>>();
        let camps = of("camp");
        assert_eq!(camps.len(), 2);
        // (points ahead: east and north-east, so halfway is 22.5 degrees)
        assert_eq!(camps[0].yaw, Some(22.5));
        assert_eq!(camps[0].pts[0], [0.0, 0.0, 0.0]);
        assert_eq!(camps[1].team.as_deref(), Some("ct"));
        assert_eq!(camps[1].yaw, None);
        let snipers = of("sniper");
        assert_eq!(snipers.len(), 1);
        assert_eq!(snipers[0].yaw, Some(135.0));
        assert_eq!(of("use").len(), 1);
        assert_eq!(of("duck")[0].pts[0], [900.0, 400.0, 0.0]);
        let jumps = of("jump");
        assert_eq!(jumps.len(), 1);
        // (the sniper node's jump link goes to node 2, straight north)
        assert_eq!(jumps[0].yaw, Some(90.0));
        // (and it's kept as a pair of floor points, to be test-flown as a jump link)
        assert_eq!(got.jump_pairs.len(), 1);
        assert_eq!(got.jump_pairs[0].0[0], jumps[0].pts[0][0]);
        assert!(got.jump_pairs[0].1[1] > got.jump_pairs[0].0[1], "north");
        assert!(got.skipped.iter().any(|s| s.contains("ladder")));
        assert!(got.skipped[0].contains("nav still decides"));
        for h in &got.hints {
            assert!(super::super::hints::problem(h).is_none(), "{h:?}");
        }
    }

    #[test]
    fn waypoints_ebot_v126() {
        let mut node = vec![0u8; 56];
        for (k, v) in [100f32, 200.0, 36.0].iter().enumerate() {
            node[k * 4..k * 4 + 4].copy_from_slice(&v.to_le_bytes());
        }
        node[12..16].copy_from_slice(&((1u32 << 11) | (1 << 12) | (1 << 10)).to_le_bytes());
        node[16] = 80;
        for l in 0..8 {
            node[18 + l * 2..20 + l * 2].copy_from_slice(&(-1i16).to_le_bytes());
        }
        let got = import("x.ewp", &pod_file(b"EBOTWP!\0", 126, &[node])).unwrap();
        assert_eq!(got.format, "E-Bot waypoints");
        let kinds: Vec<&str> = got.hints.iter().map(|h| h.kind.as_str()).collect();
        assert_eq!(kinds, vec!["hold", "use", "avoid"]);
        assert_eq!(got.hints[2].r, Some(80.0));
    }

    #[test]
    fn waypoints_lzss_and_ulz() {
        // LZSS: a flag byte of literals then a match back into them ("abcabcabc")
        let lz = [0b0000_0111u8, b'a', b'b', b'c', 0xee, 0xf3];
        // (window position 4078 = 0xfee: i = 0xee, j's top nibble 0xf, length 3 + 3 = 6)
        assert_eq!(lzss_decode(&lz, 100), b"abcabcabc");
        // ULZ: three literals, then a match of 4 at distance 3, then the end
        let ulz = [(3u8 << 5), b'x', b'y', b'z', 3, 0];
        assert_eq!(ulz_decode(&ulz, 7).unwrap(), b"xyzxyzx");
        assert!(ulz_decode(&[0x00, 9, 0], 4).is_err());
    }

    #[test]
    fn waypoints_reject_junk() {
        assert!(import("a.txt", b"hello there, not a waypoint file at all").is_err());
        assert!(import("a.pwf", &pod_file(b"PODWAY!\0", 3, &[])).is_err());
        let mut g = vec![0u8; 40];
        g[..4].copy_from_slice(b"BPAY");
        g[8..12].copy_from_slice(&8i32.to_le_bytes());
        g[12..16].copy_from_slice(&5i32.to_le_bytes());
        assert!(import("a.graph", &g).is_err());
    }

    /// The real files (LS_WAYPOINT_DIR: a folder with de_dust2.graph, de_dust2.pwf,
    /// de_dust2.ewp ...): each reads, and its hints are ones the app can save.
    #[test]
    #[ignore]
    fn waypoints_real_files() {
        let Ok(dir) = std::env::var("LS_WAYPOINT_DIR") else { return };
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            let got = import(&name, &std::fs::read(e.path()).unwrap()).unwrap_or_else(|why| panic!("{name}: {why}"));
            println!("{name}: {} {} nodes {} by {:?}: {:?} | {:?}", got.format, got.version, got.nodes, got.author, got.counts, got.skipped);
            assert!(!got.hints.is_empty());
            for h in &got.hints {
                assert!(super::super::hints::problem(h).is_none(), "{name}: {h:?}");
            }
        }
    }
}
