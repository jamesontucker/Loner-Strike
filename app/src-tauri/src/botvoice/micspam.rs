//! Mic spammers' soundboard: the songs and sound clips bots play over the voice chat, the way
//! 1.6 pub players did with HLDJ, HLSS or "Stereo Mix" (gm_botvoice: who's a mic spammer, when they
//! play, stopping when told; the game settings gm_micspam, gm_micspam_music, gm_micspam_sounds).
//!
//! One soundboard for the app (Bots > AI & voice > Mic spammers): your own files (MP3, WAV, Ogg,
//! FLAC: a file picker or dropped on the page), tracks from the Sounds page (round-end music packs,
//! your own round-end tracks, the Quake sounds) and a few clips made by Loner-Strike itself
//! (generated here, no recordings: see `made`). Each clip is music (played 20 s to a minute) or a
//! sound (a short clip, spammed). Nothing copyrighted comes with the app: songs come only from
//! the person's own files or packs they installed.
//!
//! A clip is converted once, when it's added: decoded (Symphonia, tools/soundconv.rs), mixed to
//! mono, resampled to 24 kHz, silence at the ends trimmed, cut to MUSIC_SECS (with a short fade
//! when the song goes on), its loudness evened out (TARGET_DB, gated like LUFS) with a peak limiter
//! and a loudness cap, then encoded as the game's voice packets (Opus) by the same writer as the
//! bot voices' live lines (app/tts-agent/src/lsv.rs). The app keeps them in its own folder
//! (`<app data>/micspam`: board.json and `<id>.lsv`) and puts the ones that are on into every
//! game hosted here (your own game, Career nights, the dedicated servers on this computer) and the
//! servers on Linux machines: `addons/amxmodx/data/gm_micspam/` with `clips.ini`
//! (`id<TAB>kind<TAB>seconds<TAB>name`). The game reads them at each map, or at once with
//! gm_micspam_reload.

use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[allow(dead_code)]
#[path = "../../../tts-agent/src/lsv.rs"]
mod lsv;

/// In each game folder
pub const GAME_DIR: &str = "addons/amxmodx/data/gm_micspam";
/// The most clips on the soundboard: room for a whole HLSS pack (often 50 to 150 clips) and songs. Players
/// download none of it (it's voice, streamed); a Linux server is sent each clip once (sound clips are tens of KB,
/// a song about 300 KB)
pub const MAX_CLIPS: usize = 200;
/// A song is kept up to this long (gm_botvoice plays a clip of 1000 packets at most: 60 s)
pub const MUSIC_SECS: f64 = 57.0;
/// A sound clip plays this long at most (a longer one is music)
pub const SOUND_SECS: f64 = 12.0;
/// The biggest file taken
const MAX_FILE: usize = 48 << 20;
/// The biggest pack taken (an archive of clips, as GameBanana's HLDJ / HLSS packs come)
const MAX_PACK: usize = 160 << 20;
/// What a pack may unpack to
const PACK_UNPACKED: u64 = 1 << 30;
/// An upload's body (a pack in base64, and a little more)
const MAX_BODY: usize = MAX_PACK / 3 * 4 + (1 << 20);
/// The voice packets' SteamID (lsv.rs: an account far above any real one); bot voices use 1-9999 of
/// the pack's, this one is the soundboard's own
pub const VOICE_ID: u32 = 9990;
/// How loud a clip is made: its gated loudness (dB of full scale, about LUFS without the ear's
/// weighting). Loud-ish, like an HLDJ user's music on a 1.6 pub: about 7 dB above the bots' voices
/// (the voice pack's lines measure about -27 dB this way), never ear-splitting
pub const TARGET_DB: f32 = -20.0;
/// Never louder than this after the limiter (the cap: a clip mastered loud and dense is brought down)
pub const CAP_DB: f32 = -18.0;
/// A quiet file is raised at most this much
const MAX_GAIN_DB: f32 = 18.0;
/// The peak limiter's ceiling (-2 dB of full scale): Opus's own overshoot stays under clipping
const CEILING: f32 = 0.79;
const RATE: u32 = lsv::RATE as u32;

pub const KINDS: [&str; 2] = ["music", "sound"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Clip {
    /// `u<10 hex>` (a file of yours or from Sounds) or `m_<name>` (made by Loner-Strike)
    pub id: String,
    pub name: String,
    /// "music" or "sound"
    pub kind: String,
    /// its length after conversion
    pub secs: f32,
    /// bots use it
    pub on: bool,
    /// "yours", "sounds" (from the Sounds page) or "made" (made by Loner-Strike)
    pub source: String,
    /// the file it came from (a Sounds track's path in the game, for "sounds")
    #[serde(default)]
    pub from: String,
    /// the file's loudness before (dB), and the gain it was given
    #[serde(default)]
    pub level_db: f32,
    #[serde(default)]
    pub gain_db: f32,
    #[serde(default)]
    pub added: i64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Board {
    pub clips: Vec<Clip>,
    /// the made clips were put on it once (removed ones stay removed)
    #[serde(default)]
    pub made: bool,
}

static LOCK: Mutex<()> = Mutex::new(());

/// <app folder>/micspam
pub fn dir() -> PathBuf {
    crate::localdata::dir("micspam")
}

fn board_path(d: &Path) -> PathBuf {
    d.join("board.json")
}

pub fn load_at(d: &Path) -> Board {
    std::fs::read(board_path(d)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn save_at(d: &Path, b: &Board) -> Result<(), String> {
    std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&board_path(d), serde_json::to_string_pretty(b).unwrap_or_default().as_bytes()).map_err(|e| e.to_string())
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 24 && id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

/// A clip's name as people and the game see it: no tabs or control characters, at most 40 letters
pub fn clean_name(s: &str) -> String {
    let n: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
    n.chars().take(40).collect::<String>().trim().to_string()
}

/// A file's name without folders and extension, cleaned ("my_song-01" stays; "_" becomes a space)
fn name_of_file(file: &str) -> String {
    let f = file.rsplit(['/', '\\']).next().unwrap_or(file);
    let stem = f.rsplit_once('.').map(|(s, _)| s).unwrap_or(f);
    let n = clean_name(&stem.replace('_', " "));
    if n.is_empty() {
        "Clip".into()
    } else {
        n
    }
}

// ---- conversion ------------------------------------------------------------------------------

/// What a file became
#[derive(Debug)]
pub struct Converted {
    pub lsv: Vec<u8>,
    pub secs: f32,
    /// the song went on past MUSIC_SECS (its start is kept, faded out)
    #[allow(dead_code)]
    pub cut: bool,
    pub level_db: f32,
    pub gain_db: f32,
    /// the loudness after conversion (dB)
    pub out_db: f32,
}

fn undb(d: f32) -> f32 {
    10f32.powf(d / 20.0)
}

/// Gated loudness in dB of full scale: the mean power of 400 ms blocks (75% overlap) above -60 dB
/// and within 10 dB of the loud ones (as LUFS gates, without the ear's weighting). None for silence.
pub fn loudness(x: &[f32], rate: u32) -> Option<f32> {
    let block = (rate as usize * 2 / 5).max(1);
    let hop = (block / 4).max(1);
    let power = |s: &[f32]| s.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>() / s.len().max(1) as f64;
    let powers: Vec<f64> = if x.len() <= block { vec![power(x)] } else { (0..=x.len() - block).step_by(hop).map(|i| power(&x[i..i + block])).collect() };
    let abs: Vec<f64> = powers.into_iter().filter(|p| *p > 1e-6).collect();
    if abs.is_empty() {
        return None;
    }
    let mean = abs.iter().sum::<f64>() / abs.len() as f64;
    let rel: Vec<f64> = abs.iter().copied().filter(|p| *p >= mean * 0.1).collect();
    let m = rel.iter().sum::<f64>() / rel.len().max(1) as f64;
    Some(10.0 * m.max(1e-12).log10() as f32)
}

/// A look-ahead peak limiter: no sample over `ceiling`, the gain coming down over the 5 ms before a
/// peak and back up over ~80 ms, then a hard stop at the ceiling for what's left
pub fn limit(x: &mut [f32], rate: u32, ceiling: f32) {
    let ahead = (rate as usize / 200).max(1);
    let attack = (-1.0 / (0.0015 * rate as f32)).exp();
    let release = (-1.0 / (0.08 * rate as f32)).exp();
    let need: Vec<f32> = x.iter().map(|v| if v.abs() > ceiling { ceiling / v.abs() } else { 1.0 }).collect();
    // the lowest gain needed over the next `ahead` samples
    let mut want = vec![1.0f32; x.len()];
    let mut q: std::collections::VecDeque<usize> = std::collections::VecDeque::new();
    for i in (0..x.len()).rev() {
        while q.back().is_some_and(|&j| need[j] >= need[i]) {
            q.pop_back();
        }
        q.push_back(i);
        while q.front().is_some_and(|&j| j > i + ahead) {
            q.pop_front();
        }
        want[i] = need[*q.front().unwrap()];
    }
    let mut g = 1.0f32;
    for (v, w) in x.iter_mut().zip(want) {
        g = w + (g - w) * if w < g { attack } else { release };
        *v = (*v * g).clamp(-ceiling, ceiling);
    }
}

/// Mono 24 kHz samples ready for the game: silence at the ends trimmed, cut to `max` seconds (faded
/// when cut), loudness evened out and capped, peaks limited. Err when there's nothing to hear.
pub fn prepare(mut x: Vec<f32>, max: f64) -> Result<(Vec<f32>, bool, f32, f32, f32), String> {
    let loud = |v: &f32| v.abs() > 0.003;
    let Some(first) = x.iter().position(loud) else { return Err("silent".into()) };
    let last = x.iter().rposition(loud).unwrap_or(x.len() - 1);
    let pad = (RATE / 50) as usize;
    let (a, b) = (first.saturating_sub(pad), (last + pad + 1).min(x.len()));
    x = x[a..b].to_vec();
    let keep = (max * RATE as f64) as usize;
    let cut = x.len() > keep;
    if cut {
        x.truncate(keep);
        let fade = (RATE as usize * 3 / 2).min(x.len());
        let n = x.len();
        for (k, v) in x[n - fade..].iter_mut().enumerate() {
            *v *= 1.0 - k as f32 / fade as f32;
        }
    }
    let level = loudness(&x, RATE).ok_or("silent")?;
    let gain = (TARGET_DB - level).clamp(-30.0, MAX_GAIN_DB);
    let g = undb(gain);
    for v in x.iter_mut() {
        *v *= g;
    }
    limit(&mut x, RATE, CEILING);
    // (the cap: limiting a dense master can still leave it louder than wanted)
    let mut out = loudness(&x, RATE).unwrap_or(level + gain);
    if out > CAP_DB {
        let g = undb(CAP_DB - out);
        for v in x.iter_mut() {
            *v *= g;
        }
        out = CAP_DB;
    }
    // (short fades at the very ends: no click)
    let edge = (RATE as usize / 200).min(x.len() / 2);
    let n = x.len();
    for k in 0..edge {
        let f = k as f32 / edge as f32;
        x[k] *= f;
        x[n - 1 - k] *= f;
    }
    Ok((x, cut, level, gain, out))
}

/// A file (its name says what it is: .mp3 .wav .ogg .flac) as a clip for the game
pub fn convert(file: &str, bytes: &[u8]) -> Result<Converted, String> {
    use crate::i18n::Msg;
    let shown = file.rsplit(['/', '\\']).next().unwrap_or(file).to_string();
    let Some((ext, label)) = crate::tools::soundconv::sound_input(file) else {
        return Err(Msg::new("micspam.unsupported", "{{file}} isn't a sound file the soundboard takes. Use MP3, WAV, Ogg or FLAC.").arg("file", &shown).en());
    };
    if bytes.is_empty() {
        return Err(Msg::new("micspam.empty", "{{file}} is empty.").arg("file", &shown).en());
    }
    if bytes.len() > MAX_FILE {
        return Err(Msg::new("micspam.tooBig", "{{file}} is bigger than {{mb}} MB. Use a smaller file.").arg("file", &shown).arg("mb", &(MAX_FILE >> 20)).en());
    }
    // (a little more than a song's length is decoded: silence at its start is trimmed)
    let (mono, rate, longer) = crate::tools::soundconv::decode_head(bytes, ext, MUSIC_SECS + 20.0)
        .map_err(|why| Msg::new("micspam.unreadable", "{{file}} couldn't be read as {{kind}} ({{reason}}). It may be damaged, or not really {{kind}}.").arg("file", &shown).arg("kind", label).arg("reason", &why).en())?;
    if mono.is_empty() || rate == 0 {
        return Err(Msg::new("micspam.noSound", "{{file}} has no sound in it.").arg("file", &shown).en());
    }
    let x = crate::tools::soundconv::resample(&mono, rate, RATE);
    let (x, cut, level, gain, out) = prepare(x, MUSIC_SECS).map_err(|_| Msg::new("micspam.silent", "{{file}} is silent (or too quiet to hear).").arg("file", &shown).en())?;
    let lsv = lsv::encode_as(&x, VOICE_ID, true).map_err(|e| Msg::new("micspam.encodeFailed", "{{file}} couldn't be made into voice chat sound ({{reason}}).").arg("file", &shown).arg("reason", &e).en())?;
    Ok(Converted { secs: x.len() as f32 / RATE as f32, cut: cut || longer, lsv, level_db: level, gain_db: gain, out_db: out })
}

/// A clip's sound as players hear it: its voice packets decoded (mono 24 kHz, 16-bit)
pub fn decode_lsv(lsv: &[u8]) -> Result<Vec<f32>, String> {
    if lsv.len() < 8 || &lsv[..4] != b"LSV1" {
        return Err("not a clip".into());
    }
    let count = u16::from_le_bytes([lsv[4], lsv[5]]) as usize;
    let mut dec = opus::Decoder::new(RATE, opus::Channels::Mono).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    let (mut i, mut n) = (8usize, 0usize);
    let frame = RATE as usize / 50;
    while i + 2 <= lsv.len() && n < count {
        let len = u16::from_le_bytes([lsv[i], lsv[i + 1]]) as usize;
        let Some(p) = lsv.get(i + 2..i + 2 + len) else { break };
        // SteamID (8), 0x0B + rate (3), 0x06 + length (3), then (length, sequence, Opus) chunks, a CRC (4)
        let mut j = 14;
        while len >= 4 && j + 4 <= len - 4 {
            let fl = u16::from_le_bytes([p[j], p[j + 1]]);
            if fl == 0xFFFF {
                break;
            }
            let Some(f) = p.get(j + 4..j + 4 + fl as usize) else { break };
            let mut pcm = vec![0i16; frame];
            let got = dec.decode(f, &mut pcm, false).map_err(|e| e.to_string())?;
            out.extend(pcm[..got].iter().map(|s| *s as f32 / 32768.0));
            j += 4 + fl as usize;
        }
        i += 2 + len;
        n += 1;
    }
    Ok(out)
}

// ---- clips made by Loner-Strike (generated here: no recordings, nothing anyone else made) -----------

/// (id, name, kind): an air horn (three blasts), a siren, a "ba dum tss" drum sting, and two short
/// chiptune songs written for Loner-Strike. Made from simple waves in code below; credited in
/// CREDITS.md as Loner-Strike's own (CC0).
pub const MADE: [(&str, &str, &str); 5] = [
    ("m_airhorn", "Air horn", "sound"),
    ("m_siren", "Siren", "sound"),
    ("m_badumtss", "Ba dum tss", "sound"),
    ("m_loner_loop", "Loner Loop (chiptune)", "music"),
    ("m_site_boogie", "Bomb Site Boogie (chiptune)", "music"),
];

fn noise(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed as f32 / u32::MAX as f32) * 2.0 - 1.0
}

fn note_hz(semis: i32) -> f32 {
    // semitones from A4
    440.0 * 2f32.powf(semis as f32 / 12.0)
}

fn square(phase: f32, duty: f32) -> f32 {
    if phase.fract() < duty {
        1.0
    } else {
        -1.0
    }
}

fn triangle(phase: f32) -> f32 {
    let p = phase.fract();
    4.0 * (p - 0.5).abs() - 1.0
}

/// A made clip's samples (24 kHz mono)
pub fn made_samples(id: &str) -> Vec<f32> {
    let r = RATE as f32;
    let secs = |s: f32| (s * r) as usize;
    match id {
        "m_airhorn" => {
            // three blasts, short short long: a sawtooth chord with a little wobble, pushed into saturation
            let mut x = vec![0.0f32; secs(2.1)];
            for (start, len) in [(0.05, 0.22), (0.36, 0.22), (0.67, 1.25)] {
                let (s0, n) = (secs(start), secs(len));
                for k in 0..n {
                    let t = k as f32 / r;
                    let env = (t / 0.012).min(1.0) * ((len - t) / 0.04).clamp(0.0, 1.0);
                    let wob = 1.0 + 0.004 * (t * 2.0 * std::f32::consts::PI * 7.0).sin();
                    let mut v = 0.0;
                    for (f, a) in [(466.16, 1.0), (587.33, 0.7), (698.46, 0.6), (932.33, 0.35)] {
                        let ph = t * f * wob;
                        v += a * (2.0 * ph.fract() - 1.0);
                    }
                    x[s0 + k] += (v * 1.4).tanh() * env * 0.8;
                }
            }
            x
        }
        "m_siren" => {
            // up and down, twice and a half
            let n = secs(3.2);
            let mut ph = 0.0f32;
            (0..n)
                .map(|k| {
                    let t = k as f32 / r;
                    let sweep = triangle(t * 0.8);
                    let f = 900.0 + 350.0 * sweep;
                    ph += f / r;
                    let env = (t / 0.05).min(1.0) * ((3.2 - t) / 0.2).clamp(0.0, 1.0);
                    ((ph * 2.0 * std::f32::consts::PI).sin() * 2.2).tanh() * 0.7 * env
                })
                .collect()
        }
        "m_badumtss" => {
            // two toms (a falling sine and a thump) and a crash (noise, ringing out)
            let mut x = vec![0.0f32; secs(1.9)];
            let mut seed = 0x1234_5678u32;
            for (start, f0) in [(0.0, 190.0), (0.22, 140.0)] {
                let s0 = secs(start);
                let mut ph = 0.0f32;
                for k in 0..secs(0.35) {
                    let t = k as f32 / r;
                    let f = f0 * (1.0 + 1.5 * (-t * 30.0).exp());
                    ph += f / r;
                    x[s0 + k] += (ph * 2.0 * std::f32::consts::PI).sin() * (-t * 9.0).exp() * 0.9;
                }
            }
            let s0 = secs(0.5);
            let (mut lp, mut hp_in, mut hp) = (0.0f32, 0.0f32, 0.0f32);
            for k in 0..secs(1.35) {
                let t = k as f32 / r;
                let n = noise(&mut seed);
                // (a crude high-pass: the hiss of a cymbal)
                hp = 0.92 * (hp + n - hp_in);
                hp_in = n;
                lp += 0.6 * (hp - lp);
                x[s0 + k] += lp * (-t * 3.2).exp() * 0.55;
            }
            x
        }
        "m_loner_loop" | "m_site_boogie" => chiptune(id == "m_site_boogie"),
        _ => Vec::new(),
    }
}

/// A short tune of square waves, a triangle bass and noise drums (original, written for Loner-Strike)
fn chiptune(boogie: bool) -> Vec<f32> {
    let r = RATE as f32;
    let bpm: f32 = if boogie { 152.0 } else { 136.0 };
    let step = 60.0 / bpm / 2.0; // eighth notes
    // melody in eighths (semitones from A4; 99 a rest), four bars a phrase
    let lead: &[i32] = if boogie {
        &[3, 99, 3, 5, 7, 99, 10, 7, 5, 99, 3, 5, 7, 5, 3, 0, 3, 99, 3, 5, 7, 99, 10, 12, 14, 12, 10, 7, 10, 99, 99, 99, 15, 14, 12, 10, 12, 10, 7, 5, 7, 99, 5, 3, 5, 7, 99, 99, 3, 5, 7, 10, 12, 10, 7, 5, 3, 99, 0, 99, 3, 99, 99, 99]
    } else {
        &[0, 99, 3, 7, 12, 99, 10, 7, 8, 99, 7, 5, 3, 99, 5, 99, 0, 99, 3, 7, 12, 99, 15, 14, 12, 99, 10, 99, 12, 99, 99, 99, 15, 99, 14, 12, 10, 99, 12, 10, 8, 99, 7, 5, 7, 99, 3, 99, 5, 7, 8, 10, 12, 10, 8, 7, 5, 99, 3, 2, 0, 99, 99, 99]
    };
    // bass roots by bar (semitones from A2 = -24)
    let roots: &[i32] = if boogie { &[3, 3, 8, 10, 3, 3, 8, 10] } else { &[0, 0, 8, 7, 0, 5, 8, 7] };
    let bars = 16usize;
    let total = (bars as f32 * 8.0 * step * r) as usize + (r * 0.6) as usize;
    let mut x = vec![0.0f32; total];
    let mut seed = 0x9e37_79b9u32;
    let at = |i: usize| (i as f32 * step * r) as usize;
    for i in 0..bars * 8 {
        let s0 = at(i);
        let len = at(i + 1) - s0;
        let bar = i / 8;
        // the lead: the phrase twice, an octave up the second time round in the last four bars
        let n = lead[i % lead.len()];
        if n != 99 {
            let f = note_hz(n + if bar >= 12 { 12 } else { 0 });
            for k in 0..len {
                let t = k as f32 / r;
                let env = (t / 0.004).min(1.0) * (1.0 - t / (step * 1.05)).max(0.0);
                x[s0 + k] += square(t * f, 0.25) * env * 0.16;
            }
        }
        // the bass: root and octave in eighths
        let root = roots[bar % roots.len()] - 24 + if i % 2 == 1 { 12 } else { 0 };
        let f = note_hz(root);
        for k in 0..len {
            let t = k as f32 / r;
            let env = (1.0 - t / (step * 1.1)).max(0.0);
            x[s0 + k] += triangle(t * f) * env * 0.3;
        }
        // drums: a kick on the beat, a snare on two and four, hats on the eighths (from bar 2)
        if bar >= 1 {
            let beat = i % 8;
            if beat % 4 == 0 {
                let mut ph = 0.0f32;
                for k in 0..len.min((0.18 * r) as usize) {
                    let t = k as f32 / r;
                    ph += (55.0 + 120.0 * (-t * 40.0).exp()) / r;
                    x[s0 + k] += (ph * 2.0 * std::f32::consts::PI).sin() * (-t * 18.0).exp() * 0.5;
                }
            }
            let snare = beat == 2 || beat == 6;
            let dur = if snare { 0.14 } else { 0.03 };
            for k in 0..len.min((dur * r) as usize) {
                let t = k as f32 / r;
                x[s0 + k] += noise(&mut seed) * (-t * if snare { 22.0 } else { 120.0 }).exp() * if snare { 0.32 } else { 0.12 };
            }
        }
    }
    x
}

fn made_clip(id: &str, name: &str, kind: &str) -> Result<(Clip, Vec<u8>), String> {
    let (x, _, level, gain, _) = prepare(made_samples(id), MUSIC_SECS)?;
    let lsv = lsv::encode_as(&x, VOICE_ID, true)?;
    Ok((
        Clip { id: id.into(), name: name.into(), kind: kind.into(), secs: x.len() as f32 / RATE as f32, on: true, source: "made".into(), from: String::new(), level_db: level, gain_db: gain, added: 0 },
        lsv,
    ))
}

/// The made clips on a new soundboard (once: one removed stays removed)
fn seed(d: &Path, b: &mut Board) -> Result<bool, String> {
    if b.made {
        return Ok(false);
    }
    for (id, name, kind) in MADE {
        if b.clips.iter().any(|c| c.id == id) {
            continue;
        }
        let (c, lsv) = made_clip(id, name, kind)?;
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        crate::sys::write_atomic(&d.join(format!("{id}.lsv")), &lsv).map_err(|e| e.to_string())?;
        b.clips.push(c);
    }
    b.made = true;
    Ok(true)
}

/// The soundboard (the made clips put on it the first time)
pub fn board() -> Board {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let d = dir();
    let mut b = load_at(&d);
    if !b.made && seed(&d, &mut b).unwrap_or(false) {
        let _ = save_at(&d, &b);
    }
    b
}

// ---- changes -------------------------------------------------------------------------------------

fn new_id(bytes: &[u8], name: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(bytes);
    h.update(name.as_bytes());
    h.update(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0).to_le_bytes());
    format!("u{}", h.finalize().iter().take(5).map(|b| format!("{b:02x}")).collect::<String>())
}

/// Adds a file: `kind` "music" / "sound", or "" to go by its length
pub fn add_at(d: &Path, file: &str, bytes: &[u8], name: &str, kind: &str, source: &str, from: &str) -> Result<Clip, String> {
    use crate::i18n::Msg;
    {
        let b = load_at(d);
        if b.clips.len() >= MAX_CLIPS {
            return Err(Msg::new("micspam.full", "The soundboard has {{max}} clips already. Remove one first.").arg("max", &MAX_CLIPS).en());
        }
        if !from.is_empty() && b.clips.iter().any(|c| c.from == from) {
            return Err(Msg::new("micspam.already", "That one is on the soundboard already.").en());
        }
    }
    // (converted outside the lock: a long song takes a moment)
    let c = convert(file, bytes)?;
    let name = if clean_name(name).is_empty() { name_of_file(file) } else { clean_name(name) };
    let kind = match kind {
        "music" | "sound" => kind.to_string(),
        _ => if c.secs as f64 > SOUND_SECS { "music" } else { "sound" }.to_string(),
    };
    let id = new_id(&c.lsv, &name);
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut b = load_at(d);
    if b.clips.len() >= MAX_CLIPS {
        return Err(Msg::new("micspam.full", "The soundboard has {{max}} clips already. Remove one first.").arg("max", &MAX_CLIPS).en());
    }
    std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&d.join(format!("{id}.lsv")), &c.lsv).map_err(|e| e.to_string())?;
    let clip = Clip { id, name, kind, secs: (c.secs * 10.0).round() / 10.0, on: true, source: source.into(), from: from.into(), level_db: c.level_db, gain_db: c.gain_db, added: crate::sys::now() as i64 };
    b.clips.push(clip.clone());
    save_at(d, &b)?;
    Ok(clip)
}

pub fn set_at(d: &Path, id: &str, name: Option<&str>, kind: Option<&str>, on: Option<bool>) -> Result<Clip, String> {
    use crate::i18n::Msg;
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut b = load_at(d);
    let Some(c) = b.clips.iter_mut().find(|c| c.id == id) else { return Err(Msg::new("micspam.notThere", "That clip isn't on the soundboard.").en()) };
    if let Some(n) = name {
        let n = clean_name(n);
        if n.is_empty() {
            return Err(Msg::new("micspam.nameEmpty", "Type a name for the clip.").en());
        }
        c.name = n;
    }
    if let Some(k) = kind {
        if !KINDS.contains(&k) {
            return Err(Msg::new("micspam.badKind", "A clip is music or a sound.").en());
        }
        c.kind = k.into();
    }
    if let Some(o) = on {
        c.on = o;
    }
    let out = c.clone();
    save_at(d, &b)?;
    Ok(out)
}

pub fn remove_at(d: &Path, id: &str) -> Result<(), String> {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut b = load_at(d);
    let before = b.clips.len();
    b.clips.retain(|c| c.id != id);
    if b.clips.len() == before {
        return Err(crate::i18n::Msg::new("micspam.notThere", "That clip isn't on the soundboard.").en());
    }
    save_at(d, &b)?;
    if valid_id(id) {
        let _ = std::fs::remove_file(d.join(format!("{id}.lsv")));
    }
    Ok(())
}

// ---- packs: an archive or a folder of clips ---------------------------------------------------------

/// What adding several files did
#[derive(Debug, Default)]
pub struct Added {
    pub clips: Vec<Clip>,
    /// files that weren't taken, and why (plain words)
    pub problems: Vec<String>,
    /// sound files left out because the soundboard was full
    pub left_out: usize,
    /// files in it that weren't sounds at all (a readme, a picture)
    pub not_sounds: usize,
}

impl Added {
    fn add(&mut self, d: &Path, name: &str, bytes: &[u8], kind: &str, source: &str) {
        if self.left_out > 0 || load_at(d).clips.len() >= MAX_CLIPS {
            self.left_out += 1;
            return;
        }
        match add_at(d, name, bytes, "", kind, source, "") {
            Ok(c) => self.clips.push(c),
            Err(e) => self.problems.push(e),
        }
    }

    pub fn json(&self) -> Value {
        let music = self.clips.iter().filter(|c| c.kind == "music").count();
        json!({
            "added": self.clips.iter().map(clip_json).collect::<Vec<_>>(),
            "musicAdded": music,
            "soundsAdded": self.clips.len() - music,
            "problems": self.problems,
            "leftOut": self.left_out,
            "notSounds": self.not_sounds,
        })
    }
}

/// Every sound file in a folder (and its folders), in order: (its path from the folder, the file)
fn sound_files(root: &Path) -> (Vec<(String, PathBuf)>, usize) {
    let mut out = Vec::new();
    let mut other = 0;
    for f in crate::archive::walk(root).into_iter().take(5000) {
        let rel = f.strip_prefix(root).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
        // (macOS's zip leftovers aren't sounds)
        if rel.split('/').any(|p| p == "__MACOSX" || p.starts_with("._")) {
            continue;
        }
        if crate::tools::soundconv::sound_input(&rel).is_some() {
            out.push((rel, f));
        } else {
            other += 1;
        }
    }
    (out, other)
}

/// A folder of clips onto the soundboard: each sound file in it (music or a sound by its length)
pub fn add_folder_at(d: &Path, root: &Path, source: &str) -> Added {
    let (files, other) = sound_files(root);
    let mut a = Added { not_sounds: other, ..Default::default() };
    for (rel, f) in files {
        match crate::caps::read_file(&f, "sound", MAX_FILE as u64 + 1) {
            Ok(bytes) => a.add(d, &rel, &bytes, "", source),
            Err(e) => a.problems.push(format!("{rel}: {e}")),
        }
    }
    a
}

/// A pack (zip, rar or 7z, as GameBanana's come) onto the soundboard: unpacked to a folder of its own, then
/// each sound file in it
pub fn add_pack_at(d: &Path, name: &str, bytes: &[u8]) -> Result<Added, String> {
    use crate::i18n::Msg;
    let shown = name.rsplit(['/', '\\']).next().unwrap_or(name).to_string();
    if bytes.len() > MAX_PACK {
        return Err(Msg::new("micspam.packTooBig", "{{file}} is bigger than {{mb}} MB. Unpack it and add the folder instead.").arg("file", &shown).arg("mb", &(MAX_PACK >> 20)).en());
    }
    std::fs::create_dir_all(d.join("tmp")).map_err(|e| e.to_string())?;
    let tmp = crate::sys::make_temp_dir(&d.join("tmp"), "pack-").map_err(|e| e.to_string())?;
    let r = (|| {
        let ext = crate::archive::ext_of(&shown).to_ascii_lowercase();
        let file = tmp.join(format!("pack{ext}"));
        std::fs::write(&file, bytes).map_err(|e| e.to_string())?;
        let out = tmp.join("in");
        std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        crate::archive::extract(&file, &out, PACK_UNPACKED).map_err(|why| Msg::new("micspam.packUnreadable", "{{file}} couldn't be unpacked ({{reason}}).").arg("file", &shown).arg("reason", &why).en())?;
        crate::archive::strip_links(&out);
        let a = add_folder_at(d, &out, "yours");
        if a.clips.is_empty() && a.problems.is_empty() && a.left_out == 0 {
            return Err(Msg::new("micspam.packEmpty", "{{file}} has no sound files in it (MP3, WAV, Ogg or FLAC).").arg("file", &shown).en());
        }
        Ok(a)
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    r
}

/// A file a person added: a pack (an archive) or one clip
pub fn add_any_at(d: &Path, name: &str, bytes: &[u8], kind: &str) -> Result<Added, String> {
    if crate::archive::is_archive(name) {
        return add_pack_at(d, name, bytes);
    }
    let mut a = Added::default();
    if load_at(d).clips.len() >= MAX_CLIPS {
        return Err(crate::i18n::Msg::new("micspam.full", "The soundboard has {{max}} clips already. Remove one first.").arg("max", &MAX_CLIPS).en());
    }
    a.clips.push(add_at(d, name, bytes, "", kind, "yours", "")?);
    Ok(a)
}

// ---- tracks on the Sounds page ------------------------------------------------------------------

/// The Quake sounds' files (miscstats), when the game has them
const QUAKE: [&str; 15] = ["headshot", "ultrakill", "monsterkill", "godlike", "multikill", "killingspree", "rampage", "unstoppable", "dominating", "firstblood", "doublekill", "triplekill", "holyshit", "wickedsick", "humiliation"];

/// Sounds-page files a game has that could go on the soundboard: (path in the game, name, group).
/// Round-end tracks turned off there aren't offered (nor added with "add them all"): off means
/// players don't hear it, from the bots' mics either.
pub fn sounds_tracks(game: &Path) -> Vec<(String, String, &'static str)> {
    let mut out = Vec::new();
    for (pool, _, _) in crate::sounds::POOLS {
        let Some(d) = crate::sounds::pool_dir(game, pool, false) else { continue };
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        let mut names: Vec<String> = rd.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.to_ascii_lowercase().ends_with(".mp3") || n.to_ascii_lowercase().ends_with(".wav")).collect();
        names.sort();
        for n in names {
            let rel = d.join(&n).strip_prefix(game).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
            if !rel.is_empty() {
                out.push((rel, name_of_file(&n), "music"));
            }
        }
    }
    for q in QUAKE {
        let rel = format!("sound/misc/{q}.wav");
        if game.join(&rel).is_file() {
            out.push((rel, name_of_file(q), "quake"));
        }
    }
    out
}

/// One of `sounds_tracks`' paths, read
fn sounds_file(game: &Path, rel: &str) -> Result<Vec<u8>, String> {
    if !sounds_tracks(game).iter().any(|t| t.0 == rel) {
        return Err(crate::i18n::Msg::new("micspam.noTrack", "That track isn't on the Sounds page any more.").en());
    }
    crate::caps::read_file(&game.join(rel), "sound", MAX_FILE as u64)
}

// ---- into the games ------------------------------------------------------------------------------

/// clips.ini for the clips that are on
pub fn ini_text(b: &Board) -> String {
    let mut t = String::from("; the bots' soundboard (Loner-Strike's Bots page writes this): id, music or sound, seconds, name\n");
    for c in b.clips.iter().filter(|c| c.on && valid_id(&c.id)) {
        t.push_str(&format!("{}\t{}\t{:.1}\t{}\n", c.id, c.kind, c.secs, clean_name(&c.name)));
    }
    t
}

/// What a game should have: clips.ini's text, the clips' files (id, size), and a mark for both
fn wanted(d: &Path, b: &Board) -> (String, Vec<(String, u64)>, String) {
    let ini = ini_text(b);
    let files: Vec<(String, u64)> = b.clips.iter().filter(|c| c.on && valid_id(&c.id)).map(|c| (c.id.clone(), std::fs::metadata(d.join(format!("{}.lsv", c.id))).map(|m| m.len()).unwrap_or(0))).filter(|f| f.1 > 0).collect();
    let mark = {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(ini.as_bytes());
        for (id, n) in &files {
            h.update(format!("{id}:{n};").as_bytes());
        }
        h.finalize().iter().take(8).map(|b| format!("{b:02x}")).collect::<String>()
    };
    (ini, files, mark)
}

/// Puts the soundboard into a game folder (only the clips that are on; others' files go). True when
/// something changed.
pub fn install_into(d: &Path, b: &Board, game: &Path) -> Result<bool, String> {
    // (Loner-Strike's in this game: a full uninstall takes it out with the record; setup/record.rs OWNED)
    crate::setup::record::note_owned(game, GAME_DIR);
    let (ini, files, mark) = wanted(d, b);
    let dest = game.join(GAME_DIR);
    if std::fs::read_to_string(dest.join("board.txt")).is_ok_and(|m| m.trim() == mark) {
        return Ok(false);
    }
    std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    for (id, size) in &files {
        let to = dest.join(format!("{id}.lsv"));
        if std::fs::metadata(&to).is_ok_and(|m| m.len() == *size) {
            continue;
        }
        let bytes = std::fs::read(d.join(format!("{id}.lsv"))).map_err(|e| e.to_string())?;
        crate::sys::write_atomic(&to, &bytes).map_err(|e| e.to_string())?;
    }
    if let Ok(rd) = std::fs::read_dir(&dest) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if let Some(id) = n.strip_suffix(".lsv") {
                if !files.iter().any(|f| f.0 == id) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
    }
    crate::sys::write_atomic(&dest.join("clips.ini"), ini.as_bytes()).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&dest.join("board.txt"), mark.as_bytes()).map_err(|e| e.to_string())?;
    Ok(true)
}

fn has_botvoice(dir: &Path) -> bool {
    dir.join("addons/amxmodx/plugins/gm_botvoice.amxx").is_file()
}

/// Whether mic spam is on in a game (gm_micspam, a setting for every mode): as its last status
/// said (status.json, which a server on a Linux machine sends back with each status), else its
/// saved settings (global.cfg). Read here, never over SSH.
fn micspam_on(dir: &Path) -> bool {
    let data = dir.join("addons/amxmodx/data/gamemodes");
    if let Ok(bytes) = std::fs::read(data.join("status.json")) {
        let said = crate::rcon::latin1(&bytes).lines().find_map(|l| {
            let v: Value = serde_json::from_str(l).ok()?;
            (v["t"] == "setting" && v["cvar"] == "gm_micspam").then(|| v["value"].as_str().map(str::trim).unwrap_or("") != "0")
        });
        if let Some(on) = said {
            return on;
        }
    }
    crate::app_api::cfg_values(&data.join("global.cfg")).into_iter().any(|(k, v)| k.eq_ignore_ascii_case("gm_micspam") && !v.trim().is_empty() && v.trim() != "0")
}

/// Whether a server on a Linux machine is sent the soundboard (STAB L4): it has gm_botvoice (in the
/// copy here, which setup keeps as the machine's) and mic spam is on there
fn wants_board(game_dir: &Path) -> bool {
    has_botvoice(game_dir) && micspam_on(game_dir)
}

/// How long after its `n`th failure in a row a server is tried again: 5 minutes, doubling, 6 hours
/// at most (a machine that's gone isn't asked over SSH every 5 minutes for good)
fn retry_after(n: u32) -> Duration {
    Duration::from_secs((300u64 << n.saturating_sub(1).min(7)).min(6 * 3600))
}

/// A server's files were made again or put back (setup again, a backup restored): what it was sent
/// may be gone there, so the soundboard goes again at the next look
pub fn forget_sent(id: &str) {
    let _ = std::fs::remove_file(remote_mark_path(id));
    sync_state().failed.remove(id);
}

/// Into one game: put in, and the game told to read it again when it's running
fn into_game(b: &Board, g: &crate::game::Game) {
    if g.remote.is_some() || !has_botvoice(&g.dir) {
        return;
    }
    match install_into(&dir(), b, &g.dir) {
        Ok(true) => {
            if crate::hostwatch::answering(g) {
                let _ = g.rcon.send("gm_micspam_reload");
            }
        }
        Ok(false) => {}
        Err(e) => eprintln!("mic spam: the soundboard didn't go into {}: {e}", g.dir.display()),
    }
}

struct Sync {
    at: Option<Instant>,
    /// remote servers being sent the soundboard now, and when one last failed
    sending: std::collections::HashSet<String>,
    /// when one last failed, and how many times in a row (retry_after)
    failed: std::collections::HashMap<String, (Instant, u32)>,
}

static SYNC_STATE: std::sync::OnceLock<Mutex<Sync>> = std::sync::OnceLock::new();

fn sync_state() -> std::sync::MutexGuard<'static, Sync> {
    SYNC_STATE.get_or_init(|| Mutex::new(Sync { at: None, sending: Default::default(), failed: Default::default() })).lock().unwrap_or_else(|e| e.into_inner())
}

/// The soundboard into every game here and every Linux server, now (after a change), else every 15 s
/// while a game is hosted and every minute when not (a look at one small file per game)
pub fn sync(st: &Shared, now: bool) {
    if !now {
        let since = sync_state().at.map(|t| t.elapsed());
        if since.is_some_and(|t| t < Duration::from_secs(15)) {
            return;
        }
        if since.is_some_and(|t| t < Duration::from_secs(60)) && crate::smartchat::hosted(st).is_empty() {
            return;
        }
    }
    sync_state().at = Some(Instant::now());
    let b = board();
    if let Some(g) = st.local_game() {
        into_game(&b, &g);
    }
    for e in crate::servers::load().into_iter().filter(|e| e.ready) {
        if e.remote.is_some() {
            if wants_board(&e.dir.join(&e.game)) {
                send_remote(&e, &b, now);
            }
        } else if let Some(g) = crate::servers::game_for(&e.id, || None) {
            into_game(&b, &g);
        }
    }
}

fn remote_mark_path(id: &str) -> PathBuf {
    dir().join("sent").join(format!("{id}.txt"))
}

/// A Linux server: the clips it doesn't have yet sent over SSH (in the background), what it shouldn't
/// have removed; remembered by a mark here, so nothing goes over again until the soundboard changes
fn send_remote(e: &crate::servers::Entry, b: &Board, now: bool) {
    let d = dir();
    let (ini, files, mark) = wanted(&d, b);
    if std::fs::read_to_string(remote_mark_path(&e.id)).is_ok_and(|m| m.trim() == mark) {
        return;
    }
    {
        let mut s = sync_state();
        // (one that failed is tried again later each time it fails again, or after a change)
        if s.sending.contains(&e.id) || (!now && s.failed.get(&e.id).is_some_and(|(t, n)| t.elapsed() < retry_after(*n))) {
            return;
        }
        s.sending.insert(e.id.clone());
    }
    let e = e.clone();
    std::thread::spawn(move || {
        let r = (|| -> Result<(), String> {
            let rem = e.remote.as_ref().ok_or("not remote")?;
            let to = format!("{}/{}/{GAME_DIR}", crate::remote::server_dir(&e.id), e.game);
            let there = crate::remote::list_files(rem, &to).unwrap_or_default();
            for (id, _) in &files {
                let name = format!("{id}.lsv");
                if there.contains(&name) {
                    continue;
                }
                let bytes = std::fs::read(d.join(&name)).map_err(|e| e.to_string())?;
                crate::remote::write_in(rem, &format!("{to}/{name}"), &bytes)?;
            }
            let stale: Vec<String> = there.iter().filter(|n| n.strip_suffix(".lsv").is_some_and(|id| !files.iter().any(|f| f.0 == id))).map(|n| format!("{to}/{n}")).collect();
            crate::remote::remove_in(rem, &stale)?;
            crate::remote::write_in(rem, &format!("{to}/clips.ini"), ini.as_bytes())?;
            if let Some(g) = crate::servers::game_for(&e.id, || None) {
                let _ = g.rcon.send("gm_micspam_reload");
            }
            Ok(())
        })();
        let mut s = sync_state();
        s.sending.remove(&e.id);
        match r {
            Ok(()) => {
                s.failed.remove(&e.id);
                let p = remote_mark_path(&e.id);
                let _ = std::fs::create_dir_all(p.parent().unwrap_or(Path::new(".")));
                let _ = crate::sys::write_atomic(&p, mark.as_bytes());
            }
            Err(why) => {
                eprintln!("mic spam: the soundboard didn't go to {}: {why}", e.id);
                let n = s.failed.get(&e.id).map_or(0, |f| f.1);
                s.failed.insert(e.id.clone(), (Instant::now(), n.saturating_add(1)));
            }
        }
    });
}

// ---- routes --------------------------------------------------------------------------------------

type Answer = (StatusCode, Json<Value>);
type Computer = Option<axum::Extension<crate::server::OnComputer>>;
type Phone = Option<axum::Extension<crate::server::OnPhone>>;

fn refused(headers: &HeaderMap, on: &Computer, phone: &Phone) -> Option<Answer> {
    (!from_panel(headers) || !crate::server::owner(on, phone)).then(|| (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))))
}

fn internal() -> String {
    crate::i18n::Msg::new("browser.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again.").en()
}

fn listing(st: &Shared) -> Value {
    let b = board();
    let mut games: Vec<std::sync::Arc<crate::game::Game>> = st.game().into_iter().collect();
    if let Some(l) = st.local_game() {
        if !games.iter().any(|g| g.dir == l.dir) {
            games.push(l);
        }
    }
    let mut avail: Vec<Value> = Vec::new();
    for g in games.iter().filter(|g| g.remote.is_none()) {
        for (rel, name, group) in sounds_tracks(&g.dir) {
            if b.clips.iter().any(|c| c.from == rel) || avail.iter().any(|a| a["path"] == rel) {
                continue;
            }
            avail.push(json!({"path": rel, "name": name, "group": group}));
        }
    }
    json!({
        "clips": b.clips.iter().map(|c| json!({"id": c.id, "name": c.name, "kind": c.kind, "secs": c.secs, "on": c.on, "source": c.source, "from": c.from, "gainDb": (c.gain_db * 10.0).round() / 10.0})).collect::<Vec<_>>(),
        "sounds": avail,
        "max": MAX_CLIPS,
        "musicSecs": MUSIC_SECS,
        "soundSecs": SOUND_SECS,
        "maxMb": MAX_FILE >> 20,
        "targetDb": TARGET_DB,
    })
}

async fn api_list(State(st): State<Shared>) -> Json<Value> {
    Json(tokio::task::spawn_blocking(move || listing(&st)).await.unwrap_or_else(|_| json!({"clips": [], "error": internal()})))
}

/// Runs a change, puts the soundboard into the games, answers with the listing (and `clip`)
async fn change(st: Shared, f: impl FnOnce(&Shared) -> Result<Value, String> + Send + 'static) -> Answer {
    let r = tokio::task::spawn_blocking(move || {
        let r = f(&st);
        if r.is_ok() {
            sync(&st, true);
        }
        r.map(|extra| {
            let mut v = listing(&st);
            if let (Some(o), Some(e)) = (v.as_object_mut(), extra.as_object()) {
                o.extend(e.clone());
            }
            v
        })
    })
    .await
    .unwrap_or_else(|_| Err(internal()));
    (StatusCode::OK, Json(r.unwrap_or_else(|e| json!({"error": e}))))
}

fn clip_json(c: &Clip) -> Value {
    json!({"id": c.id, "name": c.name, "kind": c.kind, "secs": c.secs})
}

#[derive(Deserialize)]
struct AddReq {
    /// the file's own name (its extension says what it is)
    name: String,
    /// the file, base64 (a data URL is fine)
    data: String,
    #[serde(default)]
    kind: String,
}

async fn api_add(State(st): State<Shared>, headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<AddReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    change(st, move |_| {
        use base64::Engine;
        let raw = req.data.split_once(";base64,").map(|x| x.1).unwrap_or(&req.data);
        let bytes = base64::engine::general_purpose::STANDARD.decode(raw.trim()).map_err(|_| crate::i18n::Msg::new("micspam.badUpload", "The file didn't arrive whole. Try again.").en())?;
        Ok(add_any_at(&dir(), &req.name, &bytes, &req.kind)?.json())
    })
    .await
}

#[derive(Deserialize)]
struct SoundReq {
    /// a path from the listing's `sounds`
    path: String,
}

async fn api_add_sound(State(st): State<Shared>, headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<SoundReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    change(st, move |st| {
        let mut games: Vec<std::sync::Arc<crate::game::Game>> = st.game().into_iter().chain(st.local_game()).filter(|g| g.remote.is_none()).collect();
        games.dedup_by(|a, b| a.dir == b.dir);
        let g = games.into_iter().find(|g| sounds_tracks(&g.dir).iter().any(|t| t.0 == req.path)).ok_or_else(|| crate::i18n::Msg::new("micspam.noTrack", "That track isn't on the Sounds page any more.").en())?;
        let bytes = sounds_file(&g.dir, &req.path)?;
        let c = add_at(&dir(), &req.path, &bytes, "", "", "sounds", &req.path)?;
        Ok(json!({"clip": clip_json(&c)}))
    })
    .await
}

#[derive(Deserialize)]
struct SetReq {
    id: String,
    name: Option<String>,
    kind: Option<String>,
    on: Option<bool>,
}

async fn api_set(State(st): State<Shared>, headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<SetReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    change(st, move |_| set_at(&dir(), &req.id, req.name.as_deref(), req.kind.as_deref(), req.on).map(|c| json!({"clip": clip_json(&c)}))).await
}

#[derive(Deserialize)]
struct IdReq {
    id: String,
}

async fn api_remove(State(st): State<Shared>, headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<IdReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    change(st, move |_| remove_at(&dir(), &req.id).map(|_| json!({}))).await
}

/// A clip as players hear it (audio/wav, decoded from its voice packets)
async fn api_sample(axum::extract::Path(id): axum::extract::Path<String>) -> axum::response::Response {
    use axum::response::IntoResponse;
    let not_found = || (StatusCode::NOT_FOUND, "not found").into_response();
    if !valid_id(&id) {
        return not_found();
    }
    let wav = tokio::task::spawn_blocking(move || {
        let lsv = std::fs::read(dir().join(format!("{id}.lsv"))).ok()?;
        let pcm = decode_lsv(&lsv).ok()?;
        Some(crate::tools::soundconv::write_wav(&[pcm], RATE, 16, None))
    })
    .await
    .ok()
    .flatten();
    let Some(wav) = wav else { return not_found() };
    axum::response::Response::builder()
        .header(axum::http::header::CONTENT_TYPE, "audio/wav")
        .header(axum::http::header::CACHE_CONTROL, "no-cache")
        .header("X-Content-Type-Options", "nosniff")
        .body(axum::body::Body::from(wav))
        .unwrap_or_else(|_| not_found())
}

#[derive(Deserialize, Default)]
struct PickReq {
    #[serde(default)]
    kind: String,
}

/// The app window only: the system's file picker, then each picked file added
async fn api_pick(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<PickReq>) -> Answer {
    use tauri_plugin_dialog::DialogExt;
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(app) = st.app.get().cloned() else { return (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("sounds.noWindow", "No window.").en()}))) };
    let picked = tokio::task::spawn_blocking(move || {
        app.dialog().file().set_title("Add to the soundboard").add_filter("Sounds and sound packs (mp3, wav, ogg, flac, zip, rar, 7z)", &["mp3", "wav", "ogg", "oga", "flac", "zip", "rar", "7z", "MP3", "WAV", "OGG", "FLAC", "ZIP", "RAR", "7Z"]).blocking_pick_files()
    })
    .await
    .ok()
    .flatten();
    let Some(picked) = picked else { return (StatusCode::OK, Json(json!({"cancelled": true}))) };
    let files: Vec<PathBuf> = picked.into_iter().filter_map(|p| p.into_path().ok()).take(MAX_CLIPS).collect();
    change(st, move |_| {
        let d = dir();
        let mut all = Added::default();
        for f in files {
            let file = f.to_string_lossy().to_string();
            let max = if crate::archive::is_archive(&file) { MAX_PACK } else { MAX_FILE } as u64 + 1;
            match crate::caps::read_file(&f, "sound", max).and_then(|bytes| add_any_at(&d, &file, &bytes, &req.kind)) {
                Ok(a) => {
                    all.clips.extend(a.clips);
                    all.problems.extend(a.problems);
                    all.left_out += a.left_out;
                    all.not_sounds += a.not_sounds;
                }
                Err(e) => all.problems.push(e),
            }
        }
        Ok(all.json())
    })
    .await
}

/// The app window only: the system's folder picker, then every sound file in that folder (an unpacked pack)
async fn api_pick_folder(State(st): State<Shared>, headers: HeaderMap) -> Answer {
    use tauri_plugin_dialog::DialogExt;
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(app) = st.app.get().cloned() else { return (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("sounds.noWindow", "No window.").en()}))) };
    let picked = tokio::task::spawn_blocking(move || app.dialog().file().set_title("Add a folder of sounds to the soundboard").blocking_pick_folder()).await.ok().flatten();
    let Some(folder) = picked.and_then(|p| p.into_path().ok()) else { return (StatusCode::OK, Json(json!({"cancelled": true}))) };
    change(st, move |_| {
        let a = add_folder_at(&dir(), &folder, "yours");
        if a.clips.is_empty() && a.problems.is_empty() && a.left_out == 0 {
            return Err(crate::i18n::Msg::new("micspam.folderEmpty", "That folder has no sound files in it (MP3, WAV, Ogg or FLAC).").en());
        }
        Ok(a.json())
    })
    .await
}

/// Every Sounds page track not on the soundboard yet, at once (the packs installed there, your round-end music,
/// the Quake sounds)
async fn api_add_sounds(State(st): State<Shared>, headers: HeaderMap, on: Computer, phone: Phone) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    change(st, move |st| {
        let d = dir();
        let mut games: Vec<std::sync::Arc<crate::game::Game>> = st.game().into_iter().chain(st.local_game()).filter(|g| g.remote.is_none()).collect();
        games.dedup_by(|a, b| a.dir == b.dir);
        let mut a = Added::default();
        for g in games {
            for (rel, _, _) in sounds_tracks(&g.dir) {
                if load_at(&d).clips.iter().any(|c| c.from == rel) {
                    continue;
                }
                if load_at(&d).clips.len() >= MAX_CLIPS {
                    a.left_out += 1;
                    continue;
                }
                match sounds_file(&g.dir, &rel).and_then(|bytes| add_at(&d, &rel, &bytes, "", "", "sounds", &rel)) {
                    Ok(c) => a.clips.push(c),
                    Err(e) => a.problems.push(e),
                }
            }
        }
        Ok(a.json())
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/micspam", get(api_list))
        .route("/api/micspam/add", post(api_add).layer(DefaultBodyLimit::max(MAX_BODY)))
        .route("/api/micspam/add-sound", post(api_add_sound))
        .route("/api/micspam/add-sounds", post(api_add_sounds))
        .route("/api/micspam/set", post(api_set))
        .route("/api/micspam/remove", post(api_remove))
        .route("/api/micspam/sample/:id", get(api_sample))
}

pub fn local_routes() -> Router<Shared> {
    Router::new().route("/api/micspam/pick", post(api_pick)).route("/api/micspam/pick-folder", post(api_pick_folder))
}

#[cfg(test)]
mod stab_tests {
    use super::*;

    /// STAB L4: a Linux server gets the soundboard only with gm_botvoice and mic spam on (its last
    /// status, else its saved settings: never asked over SSH), a failing one is tried again less
    /// and less often, and a server made again or put back is sent it again
    #[test]
    fn the_soundboard_goes_only_where_it_plays() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "micspam-wants-").unwrap();
        let data = root.join("addons/amxmodx/data/gamemodes");
        std::fs::create_dir_all(&data).unwrap();
        assert!(!wants_board(&root), "no gm_botvoice");
        std::fs::create_dir_all(root.join("addons/amxmodx/plugins")).unwrap();
        std::fs::write(root.join("addons/amxmodx/plugins/gm_botvoice.amxx"), b"x").unwrap();
        assert!(!wants_board(&root), "mic spam off (its default)");
        std::fs::write(data.join("global.cfg"), "bot_quota \"4\"\ngm_micspam \"1\"\n").unwrap();
        assert!(wants_board(&root), "on in its saved settings");
        // its last status says otherwise (switched off in game): that wins
        std::fs::write(data.join("status.json"), "{\"t\":\"state\",\"map\":\"de_dust2\"}\n{\"t\":\"setting\",\"cvar\":\"gm_micspam\",\"value\":\"0\"}\n").unwrap();
        assert!(!wants_board(&root));
        std::fs::write(data.join("status.json"), "{\"t\":\"setting\",\"cvar\":\"gm_micspam\",\"value\":\"1\"}\n").unwrap();
        assert!(wants_board(&root));
        // backoff
        assert_eq!((retry_after(1).as_secs(), retry_after(2).as_secs(), retry_after(3).as_secs()), (300, 600, 1200));
        assert_eq!(retry_after(50).as_secs(), 6 * 3600);
        // made again: the mark that it has this board goes
        let mark = remote_mark_path("stab-l4");
        std::fs::create_dir_all(mark.parent().unwrap()).unwrap();
        std::fs::write(&mark, "board").unwrap();
        sync_state().failed.insert("stab-l4".into(), (Instant::now(), 3));
        forget_sent("stab-l4");
        assert!(!mark.exists() && !sync_state().failed.contains_key("stab-l4"));
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(secs: f32, amp: f32, hz: f32) -> Vec<f32> {
        tone_at(secs, amp, hz, RATE)
    }

    fn tone_at(secs: f32, amp: f32, hz: f32, rate: u32) -> Vec<f32> {
        (0..(secs * rate as f32) as usize).map(|i| (i as f32 * hz * 2.0 * std::f32::consts::PI / rate as f32).sin() * amp).collect()
    }

    fn temp(name: &str) -> PathBuf {
        crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), name).unwrap()
    }

    #[test]
    fn loudness_is_evened_out_and_capped() {
        // a quiet tone and a loud square wave come out at about the same level, never over the ceiling
        for (x, what) in [(tone(5.0, 0.02, 440.0), "quiet"), (tone(5.0, 1.0, 440.0).iter().map(|v| v.signum()).collect(), "loud square")] {
            let (y, cut, _, _, out) = prepare(x, MUSIC_SECS).unwrap();
            assert!(!cut);
            let peak = y.iter().fold(0f32, |m, v| m.max(v.abs()));
            assert!(peak <= CEILING + 1e-6, "{what}: peak {peak}");
            let l = loudness(&y, RATE).unwrap();
            assert!((l - out).abs() < 0.6, "{what}: said {out}, is {l}");
            assert!(l <= CAP_DB + 0.1 && l >= TARGET_DB - 3.0, "{what}: {l} dB");
        }
        // a very quiet one is raised MAX_GAIN_DB at most
        let (y, _, level, gain, _) = prepare(tone(3.0, 0.004, 300.0), MUSIC_SECS).unwrap();
        assert!(gain <= MAX_GAIN_DB + 1e-3 && level < -40.0);
        assert!(loudness(&y, RATE).unwrap() < TARGET_DB - 5.0);
        // silence is refused
        assert!(prepare(vec![0.0; RATE as usize], MUSIC_SECS).is_err());
    }

    #[test]
    fn a_song_is_cut_to_the_most_a_play_takes_and_fades() {
        let (y, cut, ..) = prepare(tone(70.0, 0.3, 220.0), MUSIC_SECS).unwrap();
        assert!(cut);
        assert_eq!(y.len(), (MUSIC_SECS * RATE as f64) as usize);
        assert!(y[y.len() - 10].abs() < 0.01, "faded at the end");
        // and the packets fit what gm_botvoice plays (1000 of 60 ms)
        let lsv = lsv::encode_as(&y, VOICE_ID, true).unwrap();
        let count = u16::from_le_bytes([lsv[4], lsv[5]]) as usize;
        assert!(count <= lsv::MAX_PACKETS, "{count}");
        // silence at the start is trimmed
        let mut x = vec![0.0; RATE as usize * 2];
        x.extend(tone(1.0, 0.3, 440.0));
        let (y, ..) = prepare(x, MUSIC_SECS).unwrap();
        assert!(y.len() < RATE as usize * 11 / 10);
    }

    #[test]
    fn a_wav_file_becomes_a_clip_players_hear_as_it_was() {
        let x = tone(4.0, 0.25, 330.0);
        let wav = crate::tools::soundconv::write_wav(&[x], RATE, 16, None);
        let c = convert("My Song.wav", &wav).unwrap();
        assert!((c.secs - 4.0).abs() < 0.1 && !c.cut, "{}", c.secs);
        assert_eq!(&c.lsv[..4], b"LSV1");
        let back = decode_lsv(&c.lsv).unwrap();
        // (what the game plays: as long, and at the level it was made)
        assert!((back.len() as f32 / RATE as f32 - 4.0).abs() < 0.15);
        let l = loudness(&back, RATE).unwrap();
        assert!((l - c.out_db).abs() < 2.0, "decoded {l} dB, made {} dB", c.out_db);
        let peak = back.iter().fold(0f32, |m, v| m.max(v.abs()));
        assert!(peak < 1.0, "{peak}");
        // the account in each packet is the soundboard's own
        let p = &c.lsv[10..];
        assert_eq!(u32::from_le_bytes(p[0..4].try_into().unwrap()), 0xF000_0000 + VOICE_ID);
    }

    #[test]
    fn bad_files_get_plain_answers() {
        assert!(convert("notes.txt", b"hello").unwrap_err().contains("isn't a sound file"));
        assert!(convert("song.mp3", b"").unwrap_err().contains("is empty"));
        assert!(convert("song.mp3", b"this is not an mp3 at all, just words that go on for a while").unwrap_err().contains("couldn't be read as MP3"));
        let silent = crate::tools::soundconv::write_wav(&[vec![0.0; RATE as usize]], RATE, 16, None);
        assert!(convert("quiet.wav", &silent).unwrap_err().contains("silent"));
        assert!(convert("huge.wav", &vec![0u8; MAX_FILE + 1]).unwrap_err().contains("bigger than"));
    }

    #[test]
    fn the_made_clips_are_there_and_sound() {
        for (id, _, kind) in MADE {
            let x = made_samples(id);
            let secs = x.len() as f32 / RATE as f32;
            assert!(secs > 1.0, "{id}");
            if kind == "sound" {
                assert!(secs as f64 <= SOUND_SECS, "{id}: {secs}");
            } else {
                assert!(secs > 20.0 && (secs as f64) < MUSIC_SECS, "{id}: {secs}");
            }
            let (c, lsv) = made_clip(id, "x", kind).unwrap();
            assert!(c.secs > 1.0 && lsv.len() > 100, "{id}");
        }
    }

    #[test]
    fn add_rename_switch_remove_and_into_a_game() {
        let d = temp("micspam-");
        let game = d.join("cstrike");
        let wav = crate::tools::soundconv::write_wav(&[tone_at(2.0, 0.3, 500.0, 44100)], 44100, 16, None);
        let c = add_at(&d, "C:\\music\\my_cool_song.wav", &wav, "", "", "yours", "").unwrap();
        assert_eq!((c.name.as_str(), c.kind.as_str(), c.on), ("my cool song", "sound", true));
        let long = crate::tools::soundconv::write_wav(&[tone_at(15.0, 0.3, 500.0, 22050)], 22050, 16, None);
        let m = add_at(&d, "tune.wav", &long, "", "", "yours", "").unwrap();
        assert_eq!(m.kind, "music", "longer than a sound: music");
        assert!(set_at(&d, &c.id, Some("  \t "), None, None).is_err());
        assert!(set_at(&d, &c.id, None, Some("noise"), None).is_err());
        let c2 = set_at(&d, &c.id, Some("Airhorn\tremix"), Some("music"), None).unwrap();
        assert_eq!((c2.name.as_str(), c2.kind.as_str()), ("Airhorn remix", "music"));
        let b = load_at(&d);
        assert!(install_into(&d, &b, &game).unwrap());
        assert!(!install_into(&d, &b, &game).unwrap(), "nothing new: left alone");
        let ini = std::fs::read_to_string(game.join(GAME_DIR).join("clips.ini")).unwrap();
        assert!(ini.contains(&format!("{}\tmusic\t2.0\tAirhorn remix\n", c.id)), "{ini}");
        assert!(game.join(GAME_DIR).join(format!("{}.lsv", m.id)).is_file());
        // off: out of the game
        set_at(&d, &m.id, None, None, Some(false)).unwrap();
        assert!(install_into(&d, &load_at(&d), &game).unwrap());
        assert!(!game.join(GAME_DIR).join(format!("{}.lsv", m.id)).exists());
        assert!(!std::fs::read_to_string(game.join(GAME_DIR).join("clips.ini")).unwrap().contains(&m.id));
        remove_at(&d, &c.id).unwrap();
        assert!(remove_at(&d, &c.id).is_err());
        assert!(!d.join(format!("{}.lsv", c.id)).exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn sounds_page_tracks_are_offered() {
        let d = temp("micspam-snd-");
        let game = d.join("cstrike");
        std::fs::create_dir_all(game.join("sound/roundsound/ct_win/off")).unwrap();
        std::fs::create_dir_all(game.join("sound/misc")).unwrap();
        std::fs::write(game.join("sound/roundsound/ct_win/rammstein_ctwin1.mp3"), b"x").unwrap();
        std::fs::write(game.join("sound/roundsound/ct_win/off/old.wav"), b"x").unwrap();
        std::fs::write(game.join("sound/misc/headshot.wav"), b"x").unwrap();
        std::fs::write(game.join("sound/misc/other.wav"), b"x").unwrap();
        let t = sounds_tracks(&game);
        let paths: Vec<&str> = t.iter().map(|x| x.0.as_str()).collect();
        assert_eq!(paths, ["sound/roundsound/ct_win/rammstein_ctwin1.mp3", "sound/misc/headshot.wav"], "a track turned off on the Sounds page isn't offered");
        assert!(sounds_file(&game, "sound/roundsound/ct_win/off/old.wav").is_err(), "nor read for the soundboard");
        assert!(sounds_file(&game, "sound/misc/other.wav").is_err());
        assert!(sounds_file(&game, "../../etc/passwd").is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The bench (scratchpad micspam-pc): a person's own files onto a soundboard of its own and into a game
    /// folder, the way the Bots page's Add files does. LS_MICSPAM_FILES (files, ";"), LS_MICSPAM_GAME (cstrike):
    /// cargo test -- --ignored bench_board
    #[test]
    #[ignore]
    fn bench_board() {
        let (Ok(files), Ok(game)) = (std::env::var("LS_MICSPAM_FILES"), std::env::var("LS_MICSPAM_GAME")) else { return };
        let d = PathBuf::from(&game).join("../micspam-board");
        let _ = std::fs::remove_dir_all(&d);
        let mut b = Board { made: false, clips: vec![] };
        seed(&d, &mut b).unwrap();
        save_at(&d, &b).unwrap();
        for f in files.split(';').filter(|f| !f.is_empty()) {
            let bytes = std::fs::read(f).unwrap();
            match add_at(&d, f, &bytes, "", "", "yours", "") {
                Ok(c) => println!("BENCH added {} '{}' {} {:.1} s, level {:.1} dB, gain {:+.1} dB", c.id, c.name, c.kind, c.secs, c.level_db, c.gain_db),
                Err(e) => println!("BENCH refused {f}: {e}"),
            }
        }
        let b = load_at(&d);
        install_into(&d, &b, Path::new(&game)).unwrap();
        for c in &b.clips {
            let back = decode_lsv(&std::fs::read(d.join(format!("{}.lsv", c.id))).unwrap()).unwrap();
            let peak = back.iter().fold(0f32, |m, v| m.max(v.abs()));
            println!("BENCH clip {} {} {:.1} s: as heard {:.1} dB, peak {:.2}", c.id, c.kind, back.len() as f32 / RATE as f32, loudness(&back, RATE).unwrap_or(-99.0), peak);
        }
        println!("BENCH clips.ini:\n{}", std::fs::read_to_string(Path::new(&game).join(GAME_DIR).join("clips.ini")).unwrap());
    }

    /// The level of a voice pack's clip, decoded as players hear it: LS_LSV_DIR (a voice folder of .lsv)
    #[test]
    #[ignore]
    fn bench_levels() {
        let Ok(dir) = std::env::var("LS_LSV_DIR") else { return };
        for e in std::fs::read_dir(dir).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "lsv")).take(40) {
            let Ok(back) = decode_lsv(&std::fs::read(e.path()).unwrap()) else { continue };
            let peak = back.iter().fold(0f32, |m, v| m.max(v.abs()));
            println!("BENCH level {} {:.1} s: {:.1} dB, peak {:.2}", e.file_name().to_string_lossy(), back.len() as f32 / RATE as f32, loudness(&back, RATE).unwrap_or(-99.0), peak);
        }
    }

    #[test]
    fn a_pack_becomes_clips_music_or_sound_by_length() {
        use std::io::Write;
        let d = temp("micspam-pack-");
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let opt = zip::write::SimpleFileOptions::default();
        for (name, secs) in [("HLSS pack/headshot.wav", 1.5f32), ("HLSS pack/songs/My Song.wav", 15.0)] {
            zip.start_file(name, opt).unwrap();
            zip.write_all(&crate::tools::soundconv::write_wav(&[tone_at(secs, 0.3, 440.0, 22050)], 22050, 16, None)).unwrap();
        }
        zip.start_file("HLSS pack/readme.txt", opt).unwrap();
        zip.write_all(b"binds: bind f9 ...").unwrap();
        zip.start_file("__MACOSX/HLSS pack/._headshot.wav", opt).unwrap();
        zip.write_all(b"junk").unwrap();
        let bytes = zip.finish().unwrap().into_inner();
        let a = add_any_at(&d, "C:\\Downloads\\hlss_pack.zip", &bytes, "").unwrap();
        let mut got: Vec<(String, String)> = a.clips.iter().map(|c| (c.name.clone(), c.kind.clone())).collect();
        got.sort();
        assert_eq!(got, [("My Song".to_string(), "music".to_string()), ("headshot".to_string(), "sound".to_string())]);
        assert_eq!((a.not_sounds, a.left_out, a.problems.len()), (1, 0, 0));
        assert_eq!(a.json()["musicAdded"], 1);
        assert!(!d.join("tmp").read_dir().map(|mut r| r.next().is_some()).unwrap_or(false), "unpacked files tidied away");
        // a pack with no sounds says so; a folder works the same
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        z.start_file("readme.txt", opt).unwrap();
        z.write_all(b"x").unwrap();
        assert!(add_any_at(&d, "empty.zip", &z.finish().unwrap().into_inner(), "").unwrap_err().contains("no sound files"));
        let folder = d.join("folder");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("boom.wav"), crate::tools::soundconv::write_wav(&[tone_at(1.0, 0.3, 300.0, 22050)], 22050, 16, None)).unwrap();
        assert_eq!(add_folder_at(&d, &folder, "yours").clips.len(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_full_soundboard_leaves_the_rest_of_a_pack_out() {
        let d = temp("micspam-full-");
        let clip = |i: usize| Clip { id: format!("u{i:010x}"), name: format!("c{i}"), kind: "sound".into(), secs: 1.0, on: true, source: "yours".into(), from: String::new(), level_db: 0.0, gain_db: 0.0, added: 0 };
        save_at(&d, &Board { clips: (0..MAX_CLIPS - 1).map(clip).collect(), made: true }).unwrap();
        let wav = crate::tools::soundconv::write_wav(&[tone_at(1.0, 0.3, 300.0, 22050)], 22050, 16, None);
        let mut a = Added::default();
        for i in 0..3 {
            a.add(&d, &format!("s{i}.wav"), &wav, "", "yours");
        }
        assert_eq!((a.clips.len(), a.left_out), (1, 2));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn names_and_ids() {
        assert_eq!(clean_name("  a\tb\nc  "), "a b c");
        assert_eq!(clean_name(&"x".repeat(80)).len(), 40);
        assert_eq!(name_of_file("/x/y/Best_Song.mp3"), "Best Song");
        assert!(valid_id("u0a1b2c3d4e") && valid_id("m_airhorn") && !valid_id("../x") && !valid_id(""));
    }
}
