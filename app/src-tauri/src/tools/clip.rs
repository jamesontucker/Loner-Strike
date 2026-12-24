//! Demo to clip (Tools > Demos): a stretch of a demo (the last 30 seconds, or a range up
//! to a minute) as a video or GIF small enough for Discord.
//!
//! Nothing here draws the game itself: the game does. The app writes a copy of the demo
//! (`<game folder>/lsclip.dem`) with three console commands put into its Playback part
//! (demo frames of type 3, which the game runs as it reaches them):
//! - at its start, `exec lsclip_ff.cfg`: sound off and `host_framerate` up, so the part before
//!   the clip goes by fast;
//! - at the clip's start, `exec lsclip_rec.cfg`: normal speed and sound, and `startmovie`, the
//!   engine's own recorder (a picture a frame plus a WAV, at a fixed rate);
//! - at its end, `exec lsclip_end.cfg`: `endmovie` and `quit`.
//!
//! The game is started with that demo in a 960x540 window; when it has quit, ffmpeg turns the
//! pictures and the sound into an MP4 (H.264, sized to stay under Discord's 10 MB) or a GIF,
//! saved in `<Videos>/Loner-Strike clips`. The game's config.cfg and video.txt are put back as
//! they were (the window size and the volume would otherwise stick), and the pictures, the
//! copy and the cfgs go.
//!
//! - `GET  /api/tools/demos/clip`          the clip in progress (or the last), and whether ffmpeg is downloaded yet
//! - `POST /api/tools/demos/clip`          `{at, name, from, to, format}` (seconds into the demo; "mp4" or "gif")
//! - `POST /api/tools/demos/clip/cancel`   closes the game and tidies up
//! - `POST /api/tools/demos/clip/reveal`   shows the last clip in the file manager

use super::demos::{self, Header, Place};
use crate::server::Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The longest clip, and the one picked by default (the demo's end).
pub const MAX_CLIP: f32 = 60.0;
pub const DEFAULT_CLIP: f32 = 30.0;
/// The engine's recording: pictures a second and the window's size.
const FPS: u32 = 30;
const WIDTH: u32 = 960;
const HEIGHT: u32 = 540;
/// host_framerate while the part before the clip goes by (a fifth of a second a frame).
const FAST: f32 = 0.2;
/// Discord's upload limit without Nitro, and what a clip aims under.
pub const DISCORD: u64 = 10 * 1000 * 1000;
const AIM: u64 = 9 * 1000 * 1000;
/// The names the game is given (in its game folder).
const STEM: &str = "lsclip";
const FRAMES: &str = "lsclip_f";
/// How long the game gets to come up, and to finish once it's up.
const START_WAIT: Duration = Duration::from_secs(150);

// ---- the demo copy with commands ------------------------------------------------------------

/// One frame's bytes after its 9-byte head, by type (as demos::scan walks them). None: a type
/// we don't know, or a length that can't be right.
fn frame_rest<R: Read>(r: &mut R, kind: u8, out: &mut Vec<u8>) -> Option<()> {
    out.clear();
    let take = |r: &mut R, n: usize, out: &mut Vec<u8>| -> Option<()> {
        let at = out.len();
        out.resize(at + n, 0);
        r.read_exact(&mut out[at..]).ok()
    };
    match kind {
        2 | 5 => Some(()),
        3 => take(r, 64, out),
        4 => take(r, 32, out),
        6 => take(r, 84, out),
        7 => take(r, 8, out),
        8 => {
            take(r, 8, out)?;
            let n = i32::from_le_bytes(out[4..8].try_into().ok()?);
            (0..=4096).contains(&n).then_some(())?;
            take(r, n as usize + 16, out)
        }
        9 => {
            take(r, 4, out)?;
            let n = i32::from_le_bytes(out[0..4].try_into().ok()?);
            (0..=demos::MAX_MSG as i32).contains(&n).then_some(())?;
            take(r, n as usize, out)
        }
        0 | 1 => {
            take(r, demos::NET_STATE + 4, out)?;
            let n = i32::from_le_bytes(out[demos::NET_STATE..demos::NET_STATE + 4].try_into().ok()?);
            (0..=demos::MAX_MSG as i32).contains(&n).then_some(())?;
            take(r, n as usize, out)
        }
        _ => None,
    }
}

fn playback_index(h: &Header) -> Option<usize> {
    h.segments.iter().position(|s| s.title.eq_ignore_ascii_case("playback")).or_else(|| (h.segments.len() == 2).then_some(1))
}

/// The Playback part's first and last frame times.
pub fn playback_times<R: Read + Seek>(r: &mut R, h: &Header) -> Option<(f32, f32)> {
    let seg = &h.segments[playback_index(h)?];
    r.seek(SeekFrom::Start(seg.offset as u64)).ok()?;
    let mut br = std::io::BufReader::with_capacity(1 << 16, r.take(seg.length as u64));
    let (mut first, mut last) = (None, 0.0f32);
    let mut buf = Vec::new();
    loop {
        let mut head = [0u8; 9];
        if br.read_exact(&mut head).is_err() {
            break;
        }
        let t = f32::from_le_bytes(head[1..5].try_into().ok()?);
        if t.is_finite() {
            first.get_or_insert(t);
            last = last.max(t);
        }
        if head[0] == 5 || frame_rest(&mut br, head[0], &mut buf).is_none() {
            break;
        }
    }
    Some((first?, last))
}

/// Writes a copy of the demo with console commands in its Playback part: each `(t, text)` goes
/// just before the first frame at `t` seconds or later (t from the part's first frame), or
/// before its end. The directory and the header's pointer to it are rewritten to match.
pub fn with_commands<R: Read + Seek, W: Write + Seek>(r: &mut R, h: &Header, out: &mut W, cmds: &[(f32, String)]) -> Result<(), String> {
    let bad = || crate::i18n::Msg::new("tools.clip.demoDamagedClipCant", "This demo is damaged, so a clip can't be made from it.").en();
    let io = |e: std::io::Error| e.to_string();
    let pi = playback_index(h).ok_or_else(bad)?;
    // (parts one after another, never the same bytes twice: the copy can't outgrow the demo)
    let mut spans: Vec<(u64, u64)> = h.segments.iter().filter(|s| s.length > 0).map(|s| (s.offset as u64, s.offset as u64 + s.length as u64)).collect();
    spans.sort();
    if spans.windows(2).any(|w| w[1].0 < w[0].1) {
        return Err(bad());
    }
    for (_, c) in cmds {
        if c.len() >= 64 {
            return Err(bad());
        }
    }
    let mut head = [0u8; demos::HEADER_SIZE];
    r.seek(SeekFrom::Start(0)).map_err(io)?;
    r.read_exact(&mut head).map_err(io)?;
    out.write_all(&head).map_err(io)?;
    let mut entries = Vec::new();
    let mut buf = Vec::new();
    for (i, seg) in h.segments.iter().enumerate() {
        let at = out.stream_position().map_err(io)?;
        r.seek(SeekFrom::Start(seg.offset as u64)).map_err(io)?;
        let mut added = 0;
        if i != pi {
            let n = std::io::copy(&mut (&mut *r).take(seg.length as u64), out).map_err(io)?;
            if n != seg.length as u64 {
                return Err(bad());
            }
        } else {
            let mut br = std::io::BufReader::with_capacity(1 << 16, (&mut *r).take(seg.length as u64));
            let mut next = 0;
            let mut t0: Option<f32> = None;
            let put = |out: &mut W, t: f32, n: i32, text: &str| -> Result<(), String> {
                let mut f = vec![3u8];
                f.extend(t.to_le_bytes());
                f.extend(n.to_le_bytes());
                let mut c = [0u8; 64];
                c[..text.len()].copy_from_slice(text.as_bytes());
                f.extend(c);
                out.write_all(&f).map_err(|e| e.to_string())
            };
            loop {
                let mut fh = [0u8; 9];
                if br.read_exact(&mut fh).is_err() {
                    break;
                }
                let t = f32::from_le_bytes(fh[1..5].try_into().unwrap());
                let n = i32::from_le_bytes(fh[5..9].try_into().unwrap());
                let base = *t0.get_or_insert(t);
                while next < cmds.len() && (fh[0] == 5 || (t.is_finite() && t - base >= cmds[next].0)) {
                    put(out, t, n, &cmds[next].1)?;
                    next += 1;
                    added += 1;
                }
                frame_rest(&mut br, fh[0], &mut buf).ok_or_else(bad)?;
                out.write_all(&fh).map_err(io)?;
                out.write_all(&buf).map_err(io)?;
                if fh[0] == 5 {
                    break;
                }
            }
            // (a part without its end frame: the rest at its end)
            while next < cmds.len() {
                put(out, 0.0, 0, &cmds[next].1)?;
                next += 1;
                added += 1;
            }
        }
        let len = out.stream_position().map_err(io)? - at;
        entries.push((seg, at as u32, len as u32, seg.frames + added));
    }
    let dir = out.stream_position().map_err(io)?;
    out.write_all(&(entries.len() as i32).to_le_bytes()).map_err(io)?;
    for (seg, at, len, frames) in entries {
        let mut e = Vec::with_capacity(92);
        e.extend(seg.kind.to_le_bytes());
        let mut title = [0u8; 64];
        let tb = seg.title.as_bytes();
        title[..tb.len().min(63)].copy_from_slice(&tb[..tb.len().min(63)]);
        e.extend(title);
        e.extend(0i32.to_le_bytes());
        e.extend((-1i32).to_le_bytes());
        e.extend(seg.seconds.to_le_bytes());
        e.extend(frames.to_le_bytes());
        e.extend(at.to_le_bytes());
        e.extend(len.to_le_bytes());
        out.write_all(&e).map_err(io)?;
    }
    out.seek(SeekFrom::Start(540)).map_err(io)?;
    out.write_all(&(dir as i32).to_le_bytes()).map_err(io)?;
    out.seek(SeekFrom::End(0)).map_err(io)?;
    Ok(())
}

// ---- ffmpeg ---------------------------------------------------------------------------------

/// The H.264 encoder to use, best first, and its rate options for `kbps`.
fn h264_args(encoders: &str, kbps: u32) -> Vec<String> {
    let rate = |v: &mut Vec<String>| v.extend(["-b:v".into(), format!("{kbps}k"), "-maxrate".into(), format!("{}k", kbps * 5 / 4), "-bufsize".into(), format!("{}k", kbps * 2)]);
    let has = |name: &str| encoders.lines().any(|l| l.split_whitespace().nth(1) == Some(name));
    let mut v: Vec<String> = Vec::new();
    if has("libx264") {
        v.extend(["-c:v".into(), "libx264".into(), "-preset".into(), "veryfast".into()]);
    } else if has("h264_videotoolbox") {
        v.extend(["-c:v".into(), "h264_videotoolbox".into()]);
    } else if has("h264_mf") {
        v.extend(["-c:v".into(), "h264_mf".into()]);
    } else if has("libopenh264") {
        v.extend(["-c:v".into(), "libopenh264".into()]);
    } else {
        v.extend(["-c:v".into(), "mpeg4".into()]);
    }
    rate(&mut v);
    v
}

/// Video kbit/s for a clip of `secs` to land under AIM with 96k sound (`scale` < 1 on a retry).
pub fn video_kbps(secs: f32, scale: f32) -> u32 {
    let total = AIM as f32 * 8.0 / 1000.0 / secs.max(1.0);
    ((total - 96.0) * scale).clamp(300.0, 6000.0) as u32
}

fn run_ffmpeg(exe: &Path, args: &[String], cwd: &Path) -> Result<(), String> {
    let mut c = crate::sys::command(exe);
    c.args(args).current_dir(cwd);
    let (ok, _, err) = crate::sys::run_output(c, Duration::from_secs(900)).ok_or_else(|| crate::i18n::Msg::new("tools.clip.ffmpegDidntRun", "ffmpeg didn't run.").en())?;
    if !ok {
        crate::diagnostics::log_error("demo clip: ffmpeg", &err.chars().rev().take(3000).collect::<String>().chars().rev().collect::<String>());
        let line = err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
        return Err(format!("ffmpeg: {line}"));
    }
    Ok(())
}

/// The numbered pictures' pattern ffmpeg reads, by the engine's picture kind (R-057: ffmpeg picks
/// the decoder by the extension, so TGA frames keep theirs).
fn frames_pattern(ext: &str) -> String {
    format!("%06d.{}", if ext.eq_ignore_ascii_case("tga") { "tga" } else { "bmp" })
}

/// Encodes `<dir>/%06d.<ext>` (bmp or tga, and `wav`) into `out`: an MP4 under AIM, or a GIF
/// made smaller until it's under DISCORD (or as small as it goes).
fn encode(exe: &Path, dir: &Path, ext: &str, wav: Option<&Path>, frames: usize, gif: bool, out: &Path) -> Result<(), String> {
    let secs = frames as f32 / FPS as f32;
    let input: Vec<String> = ["-hide_banner", "-loglevel", "error", "-y", "-framerate", &FPS.to_string(), "-i", &frames_pattern(ext)].iter().map(|s| s.to_string()).collect();
    if gif {
        for (fps, width) in [(15, 480), (12, 400), (10, 320)] {
            let mut a = input.clone();
            a.extend(["-vf".into(), format!("fps={fps},scale={width}:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5"), "-loop".into(), "0".into()]);
            a.push(out.to_string_lossy().to_string());
            run_ffmpeg(exe, &a, dir)?;
            if std::fs::metadata(out).map(|m| m.len() <= DISCORD).unwrap_or(false) {
                break;
            }
        }
        return Ok(());
    }
    let mut c = crate::sys::command(exe);
    c.args(["-hide_banner", "-encoders"]);
    let encoders = crate::sys::run_output(c, Duration::from_secs(20)).map(|(_, o, _)| o).unwrap_or_default();
    for scale in [1.0, 0.7] {
        let mut a = input.clone();
        if let Some(w) = wav {
            a.extend(["-i".into(), w.to_string_lossy().to_string()]);
        }
        a.extend(h264_args(&encoders, video_kbps(secs, scale)));
        a.extend(["-pix_fmt".into(), "yuv420p".into(), "-vf".into(), "scale=trunc(iw/2)*2:trunc(ih/2)*2".into()]);
        if wav.is_some() {
            a.extend(["-c:a".into(), "aac".into(), "-b:a".into(), "96k".into(), "-shortest".into()]);
        }
        a.extend(["-movflags".into(), "+faststart".into(), out.to_string_lossy().to_string()]);
        run_ffmpeg(exe, &a, dir)?;
        if std::fs::metadata(out).map(|m| m.len() <= DISCORD).unwrap_or(false) {
            break;
        }
    }
    Ok(())
}

// ---- the job --------------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Clip {
    demo: String,
    format: String,
    /// "preparing", "downloading" (ffmpeg, the first time), "starting" (the game), "seeking" (the part before the clip), "recording",
    /// "encoding"; then "done", "failed" or "stopped"
    phase: &'static str,
    /// pictures recorded so far, of how many
    frames: usize,
    /// "downloading" (ffmpeg, the first time): bytes so far, of how many
    got: u64,
    total: u64,
    expected: usize,
    error: Option<String>,
    /// the clip's file name and size, when done
    file: Option<String>,
    size: u64,
    #[serde(skip)]
    path: Option<PathBuf>,
}

impl Clip {
    fn active(&self) -> bool {
        matches!(self.phase, "preparing" | "downloading" | "starting" | "seeking" | "recording" | "encoding")
    }
}

static CLIP: Mutex<Option<Clip>> = Mutex::new(None);
static STOP: AtomicBool = AtomicBool::new(false);
/// Which ffmpeg the last clip used ("installed" or "downloaded"), for the clip box.
static USED: Mutex<Option<&'static str>> = Mutex::new(None);

/// What the clip box says about ffmpeg, without running anything: the last clip's, else
/// "downloaded" when the app's copy is here, else None (the first clip may download it).
fn used_ffmpeg() -> Option<&'static str> {
    let used = *USED.lock().unwrap_or_else(|e| e.into_inner());
    used.or_else(|| super::ffmpeg::ready().map(|_| "downloaded"))
}

fn update(f: impl FnOnce(&mut Clip)) {
    if let Some(c) = CLIP.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        f(c);
    }
}

/// Where clips go: the system's Videos folder (else the home folder), in "Loner-Strike clips".
fn clips_dir() -> PathBuf {
    dirs::video_dir().or_else(dirs::home_dir).unwrap_or_else(std::env::temp_dir).join("Loner-Strike clips")
}

/// A file name in `dir` nothing has yet: `<stem>.<ext>`, else `<stem>-2.<ext>`...
fn free_name(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let first = dir.join(format!("{stem}.{ext}"));
    if !first.exists() {
        return first;
    }
    (2..1000).map(|n| dir.join(format!("{stem}-{n}.{ext}"))).find(|p| !p.exists()).unwrap_or(first)
}

/// The engine's recorded pictures in `dir` (`lsclip_fNNNN.bmp` / `.tga`), in order.
fn recorded(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<(u64, PathBuf)> = std::fs::read_dir(dir)
        .map(|d| {
            d.flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().to_lowercase();
                    let rest = name.strip_prefix(FRAMES)?;
                    let num = rest.strip_suffix(".bmp").or_else(|| rest.strip_suffix(".tga"))?;
                    Some((num.parse().ok()?, e.path()))
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v.into_iter().map(|(_, p)| p).collect()
}

/// The engine's recorded sound (`lsclip_f*.wav`), if it wrote one worth having.
fn sound(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_lowercase();
            n.starts_with(FRAMES) && n.ends_with(".wav")
        })
        .map(|e| e.path())
        .find(|p| std::fs::metadata(p).map(|m| m.len() > 1024).unwrap_or(false))
}

/// The volume the player set (config.cfg), for the clip's sound.
fn volume(cfg: &str) -> String {
    cfg.lines()
        .find_map(|l| {
            let mut it = l.split_whitespace();
            (it.next()? == "volume").then(|| it.next().unwrap_or("").trim_matches('"').to_string())
        })
        .filter(|v| v.parse::<f32>().is_ok_and(|x| (0.0..=1.0).contains(&x)))
        .unwrap_or_else(|| "0.8".into())
}

struct Plan {
    hl: PathBuf,
    game: String,
    /// the game folder the copy and the pictures go in
    dir: PathBuf,
    demo: PathBuf,
    header: Header,
    from: f32,
    to: f32,
    gif: bool,
    out: PathBuf,
}

/// The files the game rewrites that the clip's launch would change, kept to put back.
fn kept_files(p: &Plan) -> Vec<PathBuf> {
    vec![p.dir.join("config.cfg"), p.dir.join("video.txt"), p.hl.join("video.txt")]
}

/// Takes away what making a clip leaves in the game: the pictures, the sound, the copy, the cfgs.
fn tidy(hl: &Path, dir: &Path) {
    for f in recorded(dir).into_iter().chain(recorded(hl)) {
        let _ = std::fs::remove_file(f);
    }
    while let Some(w) = sound(dir).or_else(|| sound(hl)) {
        if std::fs::remove_file(&w).is_err() {
            break;
        }
    }
    for f in [format!("{FRAMES}.wav"), format!("{STEM}.dem"), format!("{STEM}.cfg"), format!("{STEM}_ff.cfg"), format!("{STEM}_rec.cfg"), format!("{STEM}_end.cfg")] {
        let _ = std::fs::remove_file(dir.join(&f));
        let _ = std::fs::remove_file(hl.join(&f));
    }
    let _ = std::fs::remove_dir_all(dir.join(format!("{STEM}_frames")));
}

// ---- a clip that was cut off --------------------------------------------------------------

/// A clip being made, noted in the app's folder (clip-in-progress/, with copies of the game's own
/// files) until it's done: the app can be quit or the power cut half way, and the next start then
/// puts the game's settings back and takes the pictures away.
#[derive(Serialize, Deserialize)]
struct Left {
    id: String,
    hl: PathBuf,
    dir: PathBuf,
    /// the game's file, and its copy's name in the note's folder (None: the game had no such file)
    kept: Vec<(PathBuf, Option<String>)>,
}

const LEFT_FILE: &str = "clip.json";

/// One at a time: a clip noting itself, and one that was cut off being tidied up.
static TIDYING: Mutex<()> = Mutex::new(());

fn left_dir() -> PathBuf {
    crate::sys::app_dir().join("clip-in-progress")
}

fn read_left(root: &Path) -> Option<Left> {
    serde_json::from_str(&std::fs::read_to_string(root.join(LEFT_FILE)).ok()?).ok()
}

fn note_left(root: &Path, hl: &Path, dir: &Path, kept: &[(PathBuf, Option<Vec<u8>>)]) -> std::io::Result<()> {
    let _one = TIDYING.lock().unwrap_or_else(|e| e.into_inner());
    std::fs::create_dir_all(root)?;
    let mut list = Vec::new();
    for (i, (path, bytes)) in kept.iter().enumerate() {
        let name = bytes.as_ref().map(|_| format!("{i}.copy"));
        if let (Some(n), Some(b)) = (&name, bytes) {
            crate::sys::write_atomic(&root.join(n), b)?;
        }
        list.push((path.clone(), name));
    }
    let left = Left { id: format!("{}-{:08x}", crate::sys::stamp(), rand::random::<u32>()), hl: hl.into(), dir: dir.into(), kept: list };
    crate::sys::write_atomic(&root.join(LEFT_FILE), &serde_json::to_vec_pretty(&left)?)
}

/// What a game file should be after a clip that was cut off: `had` is how it was before the clip,
/// `now` how it is. None: as it is. The person may have played since, so only what the clip itself
/// changed goes back: the volume it turned off while it looked for its start, and its window's size.
fn undo_clip(name: &str, had: Option<&[u8]>, now: Option<&[u8]>) -> Option<Option<Vec<u8>>> {
    let empty = now.is_none_or(|b| b.is_empty());
    if empty {
        return had.filter(|b| !b.is_empty()).map(|b| Some(b.to_vec()));
    }
    let now = now?;
    if name.eq_ignore_ascii_case("video.txt") {
        let text = crate::rcon::latin1(now);
        let clips = [WIDTH, HEIGHT].iter().all(|n| text.split(|c: char| !c.is_ascii_digit()).any(|w| w == n.to_string()));
        return (clips && had != Some(now)).then(|| had.map(<[u8]>::to_vec));
    }
    let level = |b: &[u8]| {
        crate::rcon::latin1(b).lines().find_map(|l| {
            let mut it = l.split_whitespace();
            (it.next()? == "volume").then(|| it.next().unwrap_or("").trim_matches('"').parse::<f32>().ok())?
        })
    };
    let before = had.and_then(level).filter(|v| *v > 0.0)?;
    if level(now)? > 0.0 {
        return None;
    }
    let mut out = Vec::with_capacity(now.len() + 8);
    for line in now.split_inclusive(|b| *b == b'\n') {
        if line.split(|b| b.is_ascii_whitespace()).find(|w| !w.is_empty()) == Some(b"volume".as_slice()) {
            out.extend(format!("volume \"{before}\"").bytes());
            out.extend(line.iter().rev().take_while(|b| matches!(b, b'\r' | b'\n')).collect::<Vec<_>>().into_iter().rev());
        } else {
            out.extend_from_slice(line);
        }
    }
    Some(Some(out))
}

/// Tidies up after a clip that was cut off (only the one called `id`, when given): the game's files
/// as they were, the pictures gone. A file that can't be written leaves the note for next time.
fn tidy_left(root: &Path, id: Option<&str>) {
    let _one = TIDYING.lock().unwrap_or_else(|e| e.into_inner());
    let Some(left) = read_left(root).filter(|l| id.is_none_or(|id| l.id == id)) else { return };
    let mut done = true;
    for (path, copy) in &left.kept {
        // (a copy that can't be read: nothing to put back)
        let had = match copy {
            Some(n) => match std::fs::read(root.join(n)) {
                Ok(b) => Some(b),
                Err(_) => continue,
            },
            None => None,
        };
        let now = std::fs::read(path).ok();
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        done &= match undo_clip(&name, had.as_deref(), now.as_deref()) {
            Some(Some(b)) => crate::sys::write_atomic(path, &b).is_ok(),
            Some(None) => std::fs::remove_file(path).is_ok(),
            None => true,
        };
    }
    tidy(&left.hl, &left.dir);
    if done {
        let _ = std::fs::remove_dir_all(root);
    }
}

/// At the app's start: a clip the app was quit in the middle of. The game may still be playing
/// its demo (it quits at the clip's end, and writes its settings as it does): after that.
pub fn tidy_at_start() {
    let Some(left) = read_left(&left_dir()) else { return };
    std::thread::spawn(move || {
        while crate::sys::game_running() {
            std::thread::sleep(Duration::from_secs(5));
        }
        std::thread::sleep(Duration::from_secs(1));
        tidy_left(&left_dir(), Some(&left.id));
    });
}

fn job(p: &Plan) -> Result<(), String> {
    // ffmpeg first (the first clip downloads it), so a failed download costs no game start
    // (an installed one is looked for, and run, only here: making a clip)
    let installed = super::ffmpeg::installed();
    *USED.lock().unwrap_or_else(|e| e.into_inner()) = Some(if installed.is_some() { "installed" } else { "downloaded" });
    let ffmpeg = match installed.or_else(super::ffmpeg::ready) {
        Some(f) => f,
        None => {
            update(|c| c.phase = "downloading");
            super::ffmpeg::ensure(&|got, total| update(|c| {
                c.got = got;
                c.total = total;
            }))?
        }
    };
    if STOP.load(Ordering::SeqCst) {
        return Err("stopped".into());
    }
    // what the game rewrites as it quits, as it is now (noted first, in case this is cut off)
    let kept: Vec<(PathBuf, Option<Vec<u8>>)> = kept_files(p).into_iter().map(|f| (f.clone(), std::fs::read(&f).ok())).collect();
    note_left(&left_dir(), &p.hl, &p.dir, &kept).map_err(|e| e.to_string())?;
    // the copy with its commands
    let mut src = std::fs::File::open(&p.demo).map_err(|_| demos::GONE.to_string())?;
    let mut cmds = Vec::new();
    if p.from > 2.0 {
        cmds.push((0.0, format!("exec {STEM}_ff.cfg")));
    }
    cmds.push((p.from, format!("exec {STEM}_rec.cfg")));
    cmds.push((p.to, format!("exec {STEM}_end.cfg")));
    let copy = p.dir.join(format!("{STEM}.dem"));
    let mut out = std::fs::File::create(&copy).map_err(|e| e.to_string())?;
    with_commands(&mut src, &p.header, &mut out, &cmds)?;
    drop(out);
    let cfg = crate::sys::read_latin1(&p.dir.join("config.cfg")).unwrap_or_default();
    let w = |name: &str, text: String| crate::sys::write_atomic(&p.dir.join(name), text.as_bytes()).map_err(|e| e.to_string());
    w(&format!("{STEM}.cfg"), format!("// Written by Loner-Strike to make a clip\r\nplaydemo {STEM}\r\n"))?;
    w(&format!("{STEM}_ff.cfg"), format!("volume 0\r\nhost_framerate {FAST}\r\n"))?;
    w(&format!("{STEM}_rec.cfg"), format!("host_framerate 0\r\nvolume \"{}\"\r\nstartmovie {FRAMES} {FPS}\r\n", volume(&cfg)))?;
    w(&format!("{STEM}_end.cfg"), "endmovie\r\nhost_framerate 0\r\ndisconnect\r\nquit\r\n".to_string())?;
    let put_back = || {
        for (f, b) in &kept {
            match b {
                Some(b) => {
                    let _ = crate::sys::write_atomic(f, b);
                }
                None => {
                    let _ = std::fs::remove_file(f);
                }
            }
        }
    };

    update(|c| c.phase = "starting");
    let appid = if p.game == "czero" { "80" } else { "10" };
    let args: Vec<String> = ["-novid", "-window", "-w", &WIDTH.to_string(), "-h", &HEIGHT.to_string(), "+exec", &format!("{STEM}.cfg")].iter().map(|s| s.to_string()).collect();
    crate::steam::launch(&p.hl, appid, &args)?;
    let started = Instant::now();
    let length = (p.to - p.from).max(1.0);
    // the fast part goes at about 20x, the clip at whatever the computer manages (give it 8x)
    let limit = START_WAIT + Duration::from_secs_f32(p.from / 15.0 + length * 8.0 + 60.0);
    let mut up = false;
    let ended: Result<(), String> = loop {
        std::thread::sleep(Duration::from_millis(700));
        if STOP.load(Ordering::SeqCst) {
            let _ = crate::sys::close_game();
            break Err("stopped".into());
        }
        let running = crate::sys::game_running();
        let n = recorded(&p.dir).len().max(recorded(&p.hl).len());
        if running && !up {
            up = true;
            update(|c| c.phase = if p.from > 2.0 { "seeking" } else { "recording" });
        }
        if n > 0 {
            update(|c| {
                c.phase = "recording";
                c.frames = n;
            });
        }
        if up && !running {
            break Ok(());
        }
        if !up && started.elapsed() > START_WAIT {
            break Err(crate::i18n::Msg::new("tools.clip.gameDidntStart", "The game didn't start. Start it once from Steam (it may want an update), then try again.").en());
        }
        if started.elapsed() > limit {
            let _ = crate::sys::close_game();
            break Err(crate::i18n::Msg::new("tools.clip.tookTooLong", "The game took too long to play the demo, so it was closed.").en());
        }
    };
    // (the game's gone, or never came: its files as they were)
    std::thread::sleep(Duration::from_secs(1));
    put_back();
    ended?;

    let (dir, frames) = if !recorded(&p.dir).is_empty() { (p.dir.clone(), recorded(&p.dir)) } else { (p.hl.clone(), recorded(&p.hl)) };
    if frames.len() < FPS as usize / 2 {
        return Err(crate::i18n::Msg::new("tools.clip.nothingRecorded", "The game closed without recording the clip. Watch the demo once to check it plays, then try again.").en());
    }
    update(|c| {
        c.phase = "encoding";
        c.frames = frames.len();
    });
    // the pictures numbered from 1 in a folder of their own, as ffmpeg reads them
    let seq = p.dir.join(format!("{STEM}_frames"));
    let _ = std::fs::remove_dir_all(&seq);
    std::fs::create_dir_all(&seq).map_err(|e| e.to_string())?;
    // (one kind for the lot, as the engine writes them: the first picture's)
    let tga = frames.first().and_then(|f| f.extension()).is_some_and(|e| e.eq_ignore_ascii_case("tga"));
    let ext = if tga { "tga" } else { "bmp" };
    for (i, f) in frames.iter().enumerate() {
        let to = seq.join(format!("{:06}.{ext}", i + 1));
        if std::fs::rename(f, &to).is_err() {
            std::fs::copy(f, &to).map_err(|e| e.to_string())?;
        }
    }
    let wav = sound(&dir);
    std::fs::create_dir_all(p.out.parent().unwrap_or(Path::new("."))).map_err(|e| e.to_string())?;
    encode(&ffmpeg, &seq, ext, wav.as_deref(), frames.len(), p.gif, &p.out)?;
    Ok(())
}

#[derive(Deserialize)]
struct StartReq {
    #[serde(default)]
    at: String,
    #[serde(default)]
    name: String,
    /// seconds into the demo; None: the last DEFAULT_CLIP seconds
    #[serde(default)]
    from: Option<f32>,
    #[serde(default)]
    to: Option<f32>,
    #[serde(default)]
    format: String,
}

fn start(st: &Shared, places: &[Place], req: StartReq) -> Result<Value, String> {
    if CLIP.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(Clip::active) {
        return Err(crate::i18n::Msg::new("tools.clip.oneAtATime", "A clip is being made already. Wait for it, or stop it.").en());
    }
    let game = st.local_game().ok_or(demos::NO_GAME)?;
    if crate::sys::game_running() {
        return Err(crate::i18n::Msg::new("tools.clip.closeTheGame", "Close the game first: the clip is recorded by the game playing the demo.").en());
    }
    let (place, path) = demos::find(places, &req.at, &req.name).ok_or(demos::GONE)?;
    let header = demos::header_of(&path)?;
    if header.cut_short() {
        return Err(crate::i18n::Msg::new("tools.clip.cutShort", "{{text}} The game can't play it.").arg("text", demos::CUT_SHORT).en());
    }
    if !header.map.is_empty() && crate::maps::safe_arg(&header.map) && super::mapinfo::locate(&game, &header.map).is_none() {
        return Err(crate::i18n::Msg::new("tools.demos.demoRecordedIsntGame", "This demo was recorded on {{map}}, which isn't in your game. Get that map first (Maps or Get more), then watch it.").arg("map", &header.map).en());
    }
    let mut f = std::fs::File::open(&path).map_err(|_| demos::GONE.to_string())?;
    let (t0, t1) = playback_times(&mut f, &header).ok_or_else(|| crate::i18n::Msg::new("tools.clip.demoDamagedClipCant", "This demo is damaged, so a clip can't be made from it.").en())?;
    let length = (t1 - t0).max(0.0);
    let to = req.to.unwrap_or(length).clamp(0.0, length);
    let from = req.from.unwrap_or(to - DEFAULT_CLIP).clamp(0.0, to);
    if to - from < 1.0 || to - from > MAX_CLIP + 0.5 {
        return Err(crate::i18n::Msg::new("tools.clip.badRange", "Pick a part between 1 second and a minute long.").en());
    }
    let dir = game.hl.join(&place.game);
    // the pictures before they're encoded: 960x540 at 3 bytes a pixel, 30 a second
    let need = ((to - from) * FPS as f32) as u64 * (WIDTH * HEIGHT * 3) as u64 + (500 << 20);
    if crate::backup::free_space(&dir).is_some_and(|free| free < need) {
        return Err(crate::i18n::Msg::new("tools.clip.noRoom", "There isn't room for the clip's pictures on the game's drive (it needs about {{gb}} GB free for a while).").arg("gb", &format!("{:.1}", need as f64 / 1e9)).en());
    }
    let gif = req.format.eq_ignore_ascii_case("gif");
    let stem = demos::file_part(req.name.trim_end_matches(".dem").trim_end_matches(".DEM"), true, "demo");
    let out = free_name(&clips_dir(), &format!("{stem}-{}s", from.round() as u32), if gif { "gif" } else { "mp4" });
    // (one that was cut off before: its leftovers go, and the settings kept below are the player's)
    tidy_left(&left_dir(), None);
    let plan = Plan { hl: game.hl.clone(), game: place.game.clone(), dir, demo: path, header, from, to, gif, out };
    *CLIP.lock().unwrap_or_else(|e| e.into_inner()) = Some(Clip {
        demo: req.name.clone(),
        format: if gif { "gif" } else { "mp4" }.into(),
        phase: "preparing",
        expected: ((to - from) * FPS as f32).round() as usize,
        ..Default::default()
    });
    STOP.store(false, Ordering::SeqCst);
    std::thread::spawn(move || {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(&plan))).unwrap_or_else(|_| Err(crate::i18n::Msg::new("tools.clip.lonerStrikeHitInternal", "Loner-Strike hit an internal error making the clip.").en().into()));
        tidy(&plan.hl, &plan.dir);
        tidy_left(&left_dir(), None);
        update(|c| match r {
            Ok(()) => {
                c.phase = "done";
                c.size = std::fs::metadata(&plan.out).map(|m| m.len()).unwrap_or(0);
                c.file = plan.out.file_name().map(|n| n.to_string_lossy().to_string());
                c.path = Some(plan.out.clone());
            }
            Err(e) if e == "stopped" => c.phase = "stopped",
            Err(e) => {
                c.phase = "failed";
                c.error = Some(e);
            }
        });
    });
    Ok(json!({"ok": true}))
}

fn status() -> Value {
    let c = CLIP.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let active = c.as_ref().is_some_and(Clip::active);
    json!({"clip": c, "active": active, "ffmpeg": used_ffmpeg(), "maxSeconds": MAX_CLIP, "seconds": DEFAULT_CLIP, "limit": DISCORD})
}

fn reveal() -> Result<Value, String> {
    let path = CLIP.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|c| c.path.clone()).filter(|p| p.is_file()).ok_or_else(|| crate::i18n::Msg::new("tools.clip.gone", "That clip isn't there any more.").en())?;
    #[cfg(target_os = "macos")]
    let r = crate::sys::host_command("open").arg("-R").arg(&path).spawn().map(crate::sys::reap);
    #[cfg(windows)]
    let r = crate::sys::host_command("explorer").arg(format!("/select,{}", path.display())).spawn().map(crate::sys::reap);
    #[cfg(not(any(target_os = "macos", windows)))]
    let r = crate::sys::host_command("xdg-open").arg(path.parent().unwrap_or(&path)).spawn().map(crate::sys::reap);
    r.map(|_| json!({"ok": true})).map_err(|e| crate::i18n::Msg::new("tools.demos.couldntShowTheFolder", "Couldn't show the folder ({{reason}}).").arg("reason", &e).en())
}

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))).into_response()
}

async fn api_status() -> Response {
    Json(tokio::task::spawn_blocking(status).await.unwrap_or_else(|_| json!({"clip": null}))).into_response()
}

async fn api_start(axum::extract::State(st): axum::extract::State<Shared>, h: HeaderMap, Json(req): Json<StartReq>) -> Response {
    demos::act(st, h, move |st, places| start(st, places, req)).await
}

async fn api_cancel(h: HeaderMap) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    STOP.store(true, Ordering::SeqCst);
    Json(json!({"ok": true})).into_response()
}

async fn api_reveal(h: HeaderMap) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(reveal).await.unwrap_or_else(|_| Err("internal error".into()));
    Json(r.unwrap_or_else(|e| json!({"error": e}))).into_response()
}

/// The app window's listener only (merged into tools::local_routes).
pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/demos/clip", get(api_status).post(api_start))
        .route("/api/tools/demos/clip/cancel", post(api_cancel))
        .route("/api/tools/demos/clip/reveal", post(api_reveal))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn commands_go_into_the_playback_part() {
        let b = demos::fixture::build();
        let h = demos::read_header(&mut Cursor::new(&b), b.len() as u64).unwrap();
        let mut src = Cursor::new(b.clone());
        assert_eq!(playback_times(&mut src, &h), Some((0.0, 2.0)));
        let mut out = Cursor::new(Vec::new());
        let cmds = vec![(0.0, "exec lsclip_ff.cfg".to_string()), (1.0, "exec lsclip_rec.cfg".to_string()), (9.0, "exec lsclip_end.cfg".to_string())];
        with_commands(&mut src, &h, &mut out, &cmds).unwrap();
        let nb = out.into_inner();
        assert_eq!(nb.len(), b.len() + 3 * (9 + 64));
        // the new copy reads back: same parts, 3 more commands, its frames walk the same
        let mut c = Cursor::new(&nb);
        let nh = demos::read_header(&mut c, nb.len() as u64).unwrap();
        assert_eq!(nh.segments.len(), 2);
        assert_eq!(nh.segments[0], h.segments[0]);
        assert_eq!(nh.segments[1].frames, h.segments[1].frames + 3);
        assert_eq!(nh.segments[1].length, h.segments[1].length + 3 * 73);
        let d = demos::scan(&mut c, &nh);
        assert_eq!(d.problem, None);
        assert_eq!(d.commands, 4);
        let text = String::from_utf8_lossy(&nb);
        let (a, r, e) = (text.find("exec lsclip_ff.cfg").unwrap(), text.find("exec lsclip_rec.cfg").unwrap(), text.find("exec lsclip_end.cfg").unwrap());
        assert!(a < r && r < e);
        // the one at 1.0 s comes after the frame at 0.95 and before 1.0's, the last before the end frame
        let before_end = nb.len() - 4 - 2 * 92 - 9;
        assert_eq!(&nb[before_end - 64..before_end - 64 + 19], b"exec lsclip_end.cfg");
    }

    #[test]
    fn parts_that_overlap_are_refused() {
        let b = demos::fixture::build();
        let h = demos::read_header(&mut Cursor::new(&b), b.len() as u64).unwrap();
        let cmds = vec![(0.0, "exec x.cfg".to_string())];
        let refused = |h: &Header| {
            let mut out = Cursor::new(Vec::new());
            let r = with_commands(&mut Cursor::new(b.clone()), h, &mut out, &cmds);
            assert!(out.into_inner().is_empty() || r.is_ok(), "nothing copied first");
            r.is_err()
        };
        assert!(!refused(&h));
        // the same part many times, one inside another, one a byte into the next; in any order
        let mut many = h.clone();
        for _ in 0..50 {
            many.segments.push(demos::Segment { title: "more".into(), ..h.segments[0].clone() });
        }
        assert!(refused(&many));
        let mut byte = h.clone();
        byte.segments[0].length += 1;
        assert!(refused(&byte));
        byte.segments.reverse();
        assert!(refused(&byte));
        let mut empty = h.clone();
        empty.segments.push(demos::Segment { title: "empty".into(), length: 0, ..h.segments[0].clone() });
        assert!(!refused(&empty), "an empty part is nothing twice");
    }

    /// On a computer with ffmpeg (1.1.1): LS_CLIP_FFMPEG (its path) or LS_CLIP_DOWNLOAD=1, LS_CLIP_DEMO (a real demo, put
    /// through with_commands and read back) and LS_CLIP_OUT (a folder for the test clips). Makes
    /// 3 s of test pictures and a tone the way the engine writes them, then an MP4 and a GIF.
    /// `cargo test real_clip -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn real_clip() {
        // (LS_CLIP_DOWNLOAD=1: the first-use download into LS_APP_DIR's data folder instead)
        let ff = if std::env::var_os("LS_CLIP_DOWNLOAD").is_some() {
            let t = Instant::now();
            let p = super::super::ffmpeg::ensure(&|_, _| {}).unwrap();
            println!("ffmpeg ready at {} in {:?}", p.display(), t.elapsed());
            p
        } else {
            let Some(f) = std::env::var_os("LS_CLIP_FFMPEG").map(PathBuf::from) else { return };
            f
        };
        let out = PathBuf::from(std::env::var("LS_CLIP_OUT").unwrap());
        std::fs::create_dir_all(&out).unwrap();
        if let Ok(demo) = std::env::var("LS_CLIP_DEMO") {
            let mut f = std::fs::File::open(&demo).unwrap();
            let len = f.metadata().unwrap().len();
            let h = demos::read_header(&mut f, len).unwrap();
            let (t0, t1) = playback_times(&mut f, &h).unwrap();
            println!("demo {} s by its parts, frames {t0}..{t1}", h.seconds());
            let copy = out.join("lsclip.dem");
            let mut o = std::fs::File::create(&copy).unwrap();
            let cmds = vec![(0.0, "exec lsclip_ff.cfg".to_string()), ((t1 - t0 - 10.0).max(0.0), "exec lsclip_rec.cfg".to_string()), (t1 - t0, "exec lsclip_end.cfg".to_string())];
            with_commands(&mut f, &h, &mut o, &cmds).unwrap();
            drop(o);
            let mut c = std::fs::File::open(&copy).unwrap();
            let l2 = c.metadata().unwrap().len();
            let h2 = demos::read_header(&mut c, l2).unwrap();
            let d = demos::scan(&mut c, &h2);
            println!("copy: {} bytes (+{}), problem {:?}, commands {}", l2, l2 - len, d.problem, d.commands);
            assert_eq!(l2, len + 3 * 73);
            assert!(d.problem.is_none());
        }
        let seq = out.join("seq");
        let _ = std::fs::remove_dir_all(&seq);
        std::fs::create_dir_all(&seq).unwrap();
        let run = |args: &[&str]| {
            let mut c = crate::sys::command(&ff);
            c.args(args).current_dir(&seq);
            let (ok, _, e) = crate::sys::run_output(c, Duration::from_secs(120)).unwrap();
            assert!(ok, "{e}");
        };
        run(&["-hide_banner", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=size=960x540:rate=30", "-frames:v", "90", "-pix_fmt", "bgr24", "%06d.bmp"]);
        // (R-057: the engine records TGA frames too, read by their own extension)
        run(&["-hide_banner", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=size=960x540:rate=30", "-frames:v", "90", "-pix_fmt", "bgr24", "%06d.tga"]);
        run(&["-hide_banner", "-loglevel", "error", "-f", "lavfi", "-i", "sine=frequency=440:duration=3", "-ar", "22050", "tone.wav"]);
        for (ext, gif) in [("bmp", false), ("bmp", true), ("tga", false), ("tga", true)] {
            let file = out.join(format!("test-{ext}.{}", if gif { "gif" } else { "mp4" }));
            let _ = std::fs::remove_file(&file);
            let t = Instant::now();
            encode(&ff, &seq, ext, (!gif).then(|| seq.join("tone.wav")).as_deref(), 90, gif, &file).unwrap();
            let n = std::fs::metadata(&file).unwrap().len();
            println!("{}: {} bytes in {:?}", file.display(), n, t.elapsed());
            assert!(n > 1000 && n < DISCORD);
        }
    }

    /// R-057: TGA frames are read as TGA (ffmpeg decodes by the extension), anything else as BMP.
    #[test]
    fn frames_keep_their_picture_kind() {
        assert_eq!(frames_pattern("tga"), "%06d.tga");
        assert_eq!(frames_pattern("TGA"), "%06d.tga");
        assert_eq!(frames_pattern("bmp"), "%06d.bmp");
    }

    /// The app quit in the middle of a clip: the next start puts the game back as it was.
    #[test]
    fn a_clip_cut_off_is_tidied_up() {
        let tmp = crate::sys::make_temp_dir(&std::env::temp_dir(), "lsclip-left").unwrap();
        let (root, hl) = (tmp.join("note"), tmp.join("hl"));
        let dir = hl.join("cstrike");
        std::fs::create_dir_all(dir.join("lsclip_frames")).unwrap();
        let put = |p: &Path, t: &str| std::fs::write(p, t).unwrap();
        let (cfg, video, hl_video) = (dir.join("config.cfg"), dir.join("video.txt"), hl.join("video.txt"));
        put(&cfg, "bind w +forward\r\nvolume \"0.35\"\r\nsensitivity 3\r\n");
        put(&video, "width 1920\nheight 1080\n");
        let kept: Vec<_> = [&cfg, &video, &hl_video].into_iter().map(|f| (f.clone(), std::fs::read(f).ok())).collect();
        note_left(&root, &hl, &dir, &kept).unwrap();
        // the clip's game, and then the person changed a key
        put(&cfg, "bind w +back\r\nvolume \"0\"\r\nsensitivity 3\r\n");
        put(&video, "width 960\nheight 540\n");
        put(&hl_video, "width 960\nheight 540\n");
        for n in ["lsclip_f0001.bmp", "lsclip_f.wav", "lsclip.dem", "lsclip_ff.cfg", "lsclip_frames/000001.bmp", "mine.dem"] {
            std::fs::write(dir.join(n), vec![0; 2000]).unwrap();
        }
        // another clip's note isn't this one's
        tidy_left(&root, Some("other"));
        assert!(dir.join("lsclip.dem").exists());
        tidy_left(&root, None);
        assert_eq!(std::fs::read_to_string(&cfg).unwrap(), "bind w +back\r\nvolume \"0.35\"\r\nsensitivity 3\r\n");
        assert_eq!(std::fs::read_to_string(&video).unwrap(), "width 1920\nheight 1080\n");
        assert!(!hl_video.exists(), "there was none before the clip");
        for n in ["lsclip_f0001.bmp", "lsclip_f.wav", "lsclip.dem", "lsclip_ff.cfg", "lsclip_frames"] {
            assert!(!dir.join(n).exists(), "{n}");
        }
        assert!(dir.join("mine.dem").exists());
        assert!(!root.exists(), "once");
        // nothing noted: nothing done
        tidy_left(&root, None);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn a_clip_only_undoes_what_it_changed() {
        // played since, with settings of their own: theirs stay
        assert_eq!(undo_clip("config.cfg", Some(b"volume 0.3\n"), Some(b"volume 0.9\n")), None);
        assert_eq!(undo_clip("video.txt", Some(b"w 1920 h 1080"), Some(b"w 1280 h 720")), None);
        // silent before the clip too
        assert_eq!(undo_clip("config.cfg", Some(b"volume 0\n"), Some(b"volume 0\n")), None);
        // cut off as it was written
        assert_eq!(undo_clip("config.cfg", Some(b"volume 0.3\n"), Some(b"")), Some(Some(b"volume 0.3\n".to_vec())));
        assert_eq!(undo_clip("video.txt", None, None), None);
    }

    #[test]
    fn small_parts() {
        assert_eq!(volume("bind w +forward\nvolume \"0.35\"\n"), "0.35");
        assert_eq!(volume("volume \"loud\"\n"), "0.8");
        assert_eq!(volume(""), "0.8");
        assert_eq!(video_kbps(30.0, 1.0), 2304);
        assert_eq!(video_kbps(2.0, 1.0), 6000);
        let enc = " V....D libx264              libx264 H.264\n V....D h264_mf  H264 via MediaFoundation\n";
        assert_eq!(h264_args(enc, 2000)[1], "libx264");
        assert_eq!(h264_args(" V....D h264_mf  x\n", 2000)[1], "h264_mf");
        assert_eq!(h264_args("", 2000)[1], "mpeg4");
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir(), "lsclip-test").unwrap();
        for n in ["lsclip_f0002.bmp", "lsclip_f0001.bmp", "lsclip_f0010.bmp", "lsclip_f.wav", "other0001.bmp"] {
            std::fs::write(dir.join(n), b"x").unwrap();
        }
        let r: Vec<String> = recorded(&dir).iter().map(|p| p.file_name().unwrap().to_string_lossy().to_string()).collect();
        assert_eq!(r, vec!["lsclip_f0001.bmp", "lsclip_f0002.bmp", "lsclip_f0010.bmp"]);
        assert_eq!(free_name(&dir, "lsclip_f", "wav").file_name().unwrap(), "lsclip_f-2.wav");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
