//! Play voice's listening (mic.rs): the host's microphone as 16 kHz mono, cut into lines.
//!
//! Two ways to cut, both on 20 ms frames:
//! - Always on (voice activity): a line starts when a few frames in a row are clearly louder
//!   than the room (a noise floor that follows it), with a little of what came before, and
//!   ends after a pause. Silence, key clicks and breathing never reach Whisper.
//! - Push to talk: a line is what's said while the key is held, with a little before the press
//!   and after the release (the key's signal comes through the game, so it can lag a frame or
//!   two, and people start talking as they press). A held key with nothing said is dropped, but
//!   only that: holding the key says "this is talk", so a quiet microphone, or the game's own
//!   sound coming out of speakers into it, doesn't count against the line.
//!
//! Nothing here touches a device or a file: mic.rs feeds it, and the tests feed it made-up sound.

use std::collections::VecDeque;

/// 20 ms at 16 kHz
pub const FRAME: usize = 320;
const FRAMES_PER_SEC: usize = 16000 / FRAME;
/// kept from before a line starts (a word's first sound is quiet)
const PRE_ROLL: usize = 15; // 300 ms
/// Always on: quiet this long and a line is over (the same pause as server voice)
const PAUSE: usize = 30; // 600 ms
/// Push to talk: kept after the key comes up
const TAIL: usize = 15; // 300 ms
/// A line this long is sent on even mid-talk
pub const LONGEST: usize = 12 * FRAMES_PER_SEC;
/// Always on: this many loud frames in the last START_WINDOW start a line (a click is one or two)
const START_FRAMES: usize = 4;
const START_WINDOW: usize = 6;
/// Fewer frames of talk than this in a line is a cough or a tap, not words
const FEWEST_VOICED: usize = 12; // 240 ms
/// Talk is this much louder than the room (dB), and never quieter than SPEECH_MIN
const OVER_FLOOR: f32 = 12.0;
const SPEECH_MIN: f32 = -50.0;
/// The same for push to talk, where the key already says it's talk: any sound over the room's
const PTT_OVER_FLOOR: f32 = 3.0;
const PTT_SPEECH_MIN: f32 = -65.0;
/// A line whose loudest sample is under this is made louder before Whisper hears it (at most
/// QUIET_GAIN times): Whisper hears nothing in very quiet talk
const QUIET_PEAK: f32 = 0.25;
const QUIET_GAIN: f32 = 20.0;
/// The quietest a room is taken to be (a muted or perfectly clean mic reads -inf)
const FLOOR_MIN: f32 = -75.0;
/// The room's loudness is the quietest tenth of the last 5 s: talk has gaps, so it stays the
/// room's while someone talks, and a fan that comes on is the room again after a few seconds
const FLOOR_WINDOW: usize = 5 * FRAMES_PER_SEC;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Always,
    PushToTalk,
}

/// A frame's loudness in dB below full scale (-100 for silence).
pub fn frame_db(frame: &[f32]) -> f32 {
    if frame.is_empty() {
        return -100.0;
    }
    let ms = frame.iter().map(|s| s * s).sum::<f32>() / frame.len() as f32;
    if ms <= 1e-10 {
        -100.0
    } else {
        10.0 * ms.log10()
    }
}

/// Quiet talk made louder (its loudest sample up to QUIET_PEAK), the rest left as it is.
pub fn louder(audio: &mut [f32]) {
    let peak = audio.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if peak > 0.0 && peak < QUIET_PEAK {
        let gain = (QUIET_PEAK / peak).min(QUIET_GAIN);
        audio.iter_mut().for_each(|s| *s *= gain);
    }
}

/// Loudness for the settings' meter, 0..1 (-60 dB and below is 0).
pub fn meter(db: f32) -> f32 {
    ((db + 60.0) / 60.0).clamp(0.0, 1.0)
}

pub struct Segmenter {
    mode: Mode,
    /// the room's loudness (FLOOR_WINDOW), and the frames it's worked out from
    floor: f32,
    history: VecDeque<f32>,
    /// the last frames before a line, and whether each was loud
    pre: VecDeque<(Vec<f32>, bool)>,
    /// the line being heard
    cur: Option<Line>,
    /// Always on: the last START_WINDOW frames' loudness verdicts
    recent: VecDeque<bool>,
    /// Push to talk: the key was down on the last frame
    held: bool,
    /// Push to talk: a key held, but nothing heard in it (seconds), until asked (take_dropped)
    dropped: Option<f32>,
}

struct Line {
    audio: Vec<f32>,
    frames: usize,
    voiced: usize,
    /// frames since the last loud one (Always on) or since the key came up (Push to talk)
    since: usize,
    /// Push to talk: the key is up and the tail is running
    released: bool,
}

impl Segmenter {
    pub fn new(mode: Mode) -> Segmenter {
        Segmenter { mode, floor: -60.0, history: VecDeque::new(), pre: VecDeque::new(), cur: None, recent: VecDeque::new(), held: false, dropped: None }
    }

    /// A line is being heard (for the "hearing you" light).
    pub fn talking(&self) -> bool {
        self.cur.is_some()
    }

    /// Push to talk: how long a key was held with nothing heard, once each time it happens.
    pub fn take_dropped(&mut self) -> Option<f32> {
        self.dropped.take()
    }

    fn loud(&self, db: f32) -> bool {
        match self.mode {
            Mode::Always => db > (self.floor + OVER_FLOOR).max(SPEECH_MIN),
            Mode::PushToTalk => db > (self.floor + PTT_OVER_FLOOR).max(PTT_SPEECH_MIN),
        }
    }

    fn track_floor(&mut self, db: f32) {
        self.history.push_back(db.max(FLOOR_MIN));
        while self.history.len() > FLOOR_WINDOW {
            self.history.pop_front();
        }
        // (half a second heard before it's trusted)
        if self.history.len() >= FRAMES_PER_SEC / 2 {
            let mut v: Vec<f32> = self.history.iter().copied().collect();
            v.sort_by(|a, b| a.total_cmp(b));
            self.floor = v[v.len() / 10];
        }
    }

    fn open(&mut self) {
        let mut l = Line { audio: Vec::with_capacity(FRAME * FRAMES_PER_SEC * 3), frames: 0, voiced: 0, since: 0, released: false };
        for (f, loud) in self.pre.drain(..) {
            l.audio.extend_from_slice(&f);
            l.frames += 1;
            l.voiced += loud as usize;
        }
        self.cur = Some(l);
    }

    /// The line, if there was talk in it (trailing quiet beyond a little trimmed off).
    fn close(&mut self) -> Option<Vec<f32>> {
        let mut l = self.cur.take()?;
        if l.voiced < FEWEST_VOICED {
            if self.mode == Mode::PushToTalk {
                self.dropped = Some(l.frames as f32 / FRAMES_PER_SEC as f32);
            }
            return None;
        }
        if self.mode == Mode::Always {
            // the pause that ended it, less 200 ms
            let extra = l.since.saturating_sub(10) * FRAME;
            let keep = l.audio.len().saturating_sub(extra);
            l.audio.truncate(keep);
        }
        if self.mode == Mode::PushToTalk {
            louder(&mut l.audio);
        }
        Some(l.audio)
    }

    /// One 20 ms frame (FRAME samples), and whether the push-to-talk key is down (ignored when
    /// Always on). A finished line comes back.
    pub fn push(&mut self, frame: &[f32], key: bool) -> Option<Vec<f32>> {
        let db = frame_db(frame);
        let loud = self.loud(db);
        self.track_floor(db);
        match self.mode {
            Mode::Always => self.push_always(frame, loud),
            Mode::PushToTalk => self.push_ptt(frame, loud, key),
        }
    }

    fn keep_pre(&mut self, frame: &[f32], loud: bool) {
        self.pre.push_back((frame.to_vec(), loud));
        while self.pre.len() > PRE_ROLL {
            self.pre.pop_front();
        }
    }

    fn push_always(&mut self, frame: &[f32], loud: bool) -> Option<Vec<f32>> {
        self.recent.push_back(loud);
        while self.recent.len() > START_WINDOW {
            self.recent.pop_front();
        }
        if self.cur.is_none() {
            self.keep_pre(frame, loud);
            if self.recent.iter().filter(|x| **x).count() >= START_FRAMES {
                self.open();
            }
            return None;
        }
        let l = self.cur.as_mut().unwrap();
        l.audio.extend_from_slice(frame);
        l.frames += 1;
        if loud {
            l.voiced += 1;
            l.since = 0;
        } else {
            l.since += 1;
        }
        if l.since >= PAUSE || l.frames >= LONGEST {
            self.recent.clear();
            return self.close();
        }
        None
    }

    fn push_ptt(&mut self, frame: &[f32], loud: bool, key: bool) -> Option<Vec<f32>> {
        let pressed = key && !self.held;
        self.held = key;
        if self.cur.is_none() {
            self.keep_pre(frame, loud);
            if pressed {
                self.open();
            }
            return None;
        }
        let l = self.cur.as_mut().unwrap();
        l.audio.extend_from_slice(frame);
        l.frames += 1;
        l.voiced += loud as usize;
        if key {
            l.released = false;
            l.since = 0;
        } else {
            l.released = true;
            l.since += 1;
        }
        if l.frames >= LONGEST {
            let out = self.close();
            // still held: what follows is the next line (no pre-roll: it was just sent)
            if key {
                self.cur = Some(Line { audio: Vec::new(), frames: 0, voiced: 0, since: 0, released: false });
            }
            return out;
        }
        if l.released && l.since >= TAIL {
            return self.close();
        }
        None
    }
}

/// The device's sound (any rate) to 16 kHz, a piece at a time: an average over the samples
/// each output stands for (so higher sounds don't fold back in), then straight-line in between.
pub struct Resampler {
    ratio: f64,
    taps: usize,
    pos: f64,
    buf: Vec<f32>,
}

impl Resampler {
    pub fn new(from: u32) -> Resampler {
        let ratio = from.max(1) as f64 / 16000.0;
        let taps = if ratio > 1.0 { ratio.round() as usize } else { 1 };
        Resampler { ratio, taps, pos: 0.0, buf: Vec::new() }
    }

    fn avg(&self, i: usize) -> f32 {
        let half = self.taps / 2;
        let a = i.saturating_sub(half);
        let b = (i + half).min(self.buf.len() - 1);
        let s: f32 = self.buf[a..=b].iter().sum();
        s / (b - a + 1) as f32
    }

    pub fn push(&mut self, input: &[f32], out: &mut Vec<f32>) {
        self.buf.extend_from_slice(input);
        let need = self.taps / 2 + 2;
        while (self.pos as usize) + need <= self.buf.len() {
            let i = self.pos as usize;
            let f = (self.pos - i as f64) as f32;
            let a = self.avg(i);
            let b = self.avg(i + 1);
            out.push(a + (b - a) * f);
            self.pos += self.ratio;
        }
        // (what's used up goes, keeping what the next average looks back at)
        let drop = (self.pos as usize).saturating_sub(self.taps);
        if drop > 0 {
            self.buf.drain(..drop);
            self.pos -= drop as f64;
        }
    }
}

/// Interleaved channels to one (their average).
pub fn mono(data: &[f32], channels: usize) -> Vec<f32> {
    if channels <= 1 {
        return data.to_vec();
    }
    data.chunks(channels).map(|c| c.iter().sum::<f32>() / c.len() as f32).collect()
}

/// A WAV file's sound as mono floats and its rate (16-bit PCM or 32-bit float, any channels):
/// the test hook's input (ls-voice --mic --wav), in place of a microphone.
pub fn read_wav(bytes: &[u8]) -> Option<(Vec<f32>, u32)> {
    if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let (mut fmt, mut channels, mut rate, mut bits) = (0u16, 0usize, 0u32, 0u16);
    let mut i = 12;
    while i + 8 <= bytes.len() {
        let id = &bytes[i..i + 4];
        let len = u32::from_le_bytes(bytes[i + 4..i + 8].try_into().ok()?) as usize;
        let body = &bytes[i + 8..(i + 8 + len).min(bytes.len())];
        if id == b"fmt " && body.len() >= 16 {
            fmt = u16::from_le_bytes([body[0], body[1]]);
            channels = u16::from_le_bytes([body[2], body[3]]) as usize;
            rate = u32::from_le_bytes(body[4..8].try_into().ok()?);
            bits = u16::from_le_bytes([body[14], body[15]]);
            // WAVE_FORMAT_EXTENSIBLE: the real format is in its sub-format
            if fmt == 0xFFFE && body.len() >= 26 {
                fmt = u16::from_le_bytes([body[24], body[25]]);
            }
        } else if id == b"data" && channels > 0 {
            let samples: Vec<f32> = match (fmt, bits) {
                (1, 16) => body.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect(),
                (3, 32) => body.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect(),
                _ => return None,
            };
            return Some((mono(&samples, channels), rate));
        }
        i += 8 + len + (len & 1);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame of a tone at `db` dB (full scale sine is -3 dB), or quiet noise when None.
    fn frame(db: Option<f32>, n: usize) -> Vec<f32> {
        match db {
            Some(db) => {
                let amp = 10f32.powf((db + 3.0) / 20.0);
                (0..FRAME).map(|k| amp * ((n * FRAME + k) as f32 * 2.0 * std::f32::consts::PI * 220.0 / 16000.0).sin()).collect()
            }
            // about -66 dB of hiss, not silence: a real room
            None => (0..FRAME).map(|k| (((n * FRAME + k) * 7919 % 1000) as f32 / 1000.0 - 0.5) * 0.002).collect(),
        }
    }

    /// Feeds `plan` (frames of: loudness or None, key down) and returns the lines' lengths in frames.
    fn run(mode: Mode, plan: &[(usize, Option<f32>, bool)]) -> Vec<usize> {
        let mut s = Segmenter::new(mode);
        let mut out = Vec::new();
        let mut n = 0;
        for &(count, db, key) in plan {
            for _ in 0..count {
                if let Some(l) = s.push(&frame(db, n), key) {
                    assert_eq!(l.len() % FRAME, 0);
                    out.push(l.len() / FRAME);
                }
                n += 1;
            }
        }
        out
    }

    #[test]
    fn loudness() {
        assert_eq!(frame_db(&[0.0; FRAME]), -100.0);
        let full = frame(Some(-3.0), 0);
        assert!((frame_db(&full) + 3.0).abs() < 0.5, "{}", frame_db(&full));
        assert!((frame_db(&frame(Some(-30.0), 0)) + 30.0).abs() < 0.5);
        assert_eq!(meter(-100.0), 0.0);
        assert_eq!(meter(0.0), 1.0);
        assert!((meter(-30.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn always_on_hears_talk_and_skips_silence() {
        // 3 s of room, 1.5 s of talk, 2 s of room: one line, the talk with a little either side
        let lines = run(Mode::Always, &[(150, None, false), (75, Some(-25.0), false), (100, None, false)]);
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0] >= 75 && lines[0] <= 75 + PRE_ROLL + 10, "{lines:?}");
        // only room: nothing at all
        assert!(run(Mode::Always, &[(500, None, false)]).is_empty());
    }

    #[test]
    fn always_on_ignores_clicks_and_short_noises() {
        // a click (2 loud frames) now and then, and a 160 ms cough: nothing
        let mut plan = vec![(100, None, false)];
        for _ in 0..5 {
            plan.push((2, Some(-20.0), false));
            plan.push((60, None, false));
        }
        plan.push((8, Some(-20.0), false));
        plan.push((60, None, false));
        assert!(run(Mode::Always, &plan).is_empty());
    }

    #[test]
    fn always_on_splits_at_a_pause_and_keeps_short_gaps() {
        // talk, a 300 ms gap (a breath: same line), talk, a 1 s pause, talk: two lines
        let lines = run(Mode::Always, &[(100, None, false), (40, Some(-25.0), false), (15, None, false), (40, Some(-25.0), false), (50, None, false), (40, Some(-25.0), false), (50, None, false)]);
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(lines[0] >= 95, "{lines:?}");
    }

    /// Talk as people talk: words with short gaps (`secs` of it).
    fn talk(secs: usize) -> Vec<(usize, Option<f32>, bool)> {
        (0..secs * 2).flat_map(|_| [(20, Some(-25.0), false), (5, None, false)]).collect()
    }

    #[test]
    fn always_on_cuts_a_very_long_line() {
        let mut plan = vec![(100, None, false)];
        plan.extend(talk(20));
        plan.push((60, None, false));
        let lines = run(Mode::Always, &plan);
        assert!(lines.len() >= 2, "{lines:?}");
        assert!(lines.iter().all(|l| *l <= LONGEST), "{lines:?}");
        assert!(lines.iter().sum::<usize>() >= 20 * 50 - 40, "{lines:?}");
    }

    #[test]
    fn always_on_follows_a_noisy_room() {
        // a fan comes on at -40 dB: after a few seconds it's the room, not talk; talk 15 dB
        // over it is still heard
        let lines = run(Mode::Always, &[(50, None, false), (1000, Some(-40.0), false), (60, Some(-22.0), false), (500, Some(-40.0), false)]);
        assert!(!lines.is_empty() && lines.len() <= 2, "{lines:?}");
        let last = *lines.last().unwrap();
        assert!((60..=60 + PRE_ROLL + 12).contains(&last), "{lines:?}");
    }

    #[test]
    fn push_to_talk_is_what_the_key_holds() {
        // talk without the key: nothing; key held 1 s with talk, let go: one line with pre-roll and tail
        let lines = run(Mode::PushToTalk, &[(100, None, false), (50, Some(-25.0), false), (50, None, false), (50, Some(-25.0), true), (40, None, false)]);
        // (the frame the key went down on is the pre-roll's last)
        assert_eq!(lines, vec![PRE_ROLL + 49 + TAIL], "{lines:?}");
    }

    #[test]
    fn push_to_talk_keeps_words_said_just_before_and_after_the_key() {
        // talking starts 200 ms before the press and goes 200 ms past the release
        let lines = run(Mode::PushToTalk, &[(100, None, false), (10, Some(-25.0), false), (30, Some(-25.0), true), (10, Some(-25.0), false), (40, None, false)]);
        assert_eq!(lines.len(), 1);
        assert!(lines[0] >= 50, "{lines:?}");
    }

    #[test]
    fn push_to_talk_drops_a_held_key_with_nothing_said() {
        assert!(run(Mode::PushToTalk, &[(100, None, false), (100, None, true), (40, None, false)]).is_empty());
        // a tap with a short noise
        assert!(run(Mode::PushToTalk, &[(100, None, false), (5, Some(-20.0), true), (40, None, false)]).is_empty());
    }

    #[test]
    fn push_to_talk_hears_over_speakers_and_on_a_quiet_microphone() {
        // the game's sound from speakers at -34 dB, talk 6 dB over it (dropped before: 12 dB was
        // wanted): the key is held, so it's a line
        let lines = run(Mode::PushToTalk, &[(300, Some(-34.0), false), (60, Some(-28.0), true), (60, Some(-34.0), false)]);
        assert_eq!(lines.len(), 1, "{lines:?}");
        // a quiet microphone: talk at -56 dB
        assert_eq!(run(Mode::PushToTalk, &[(100, None, false), (60, Some(-56.0), true), (40, None, false)]).len(), 1);
        // only the speakers: still nothing, and it's said
        let mut s = Segmenter::new(Mode::PushToTalk);
        for n in 0..400 {
            assert!(s.push(&frame(Some(-34.0), n), (300..350).contains(&n)).is_none());
        }
        assert!(s.take_dropped().is_some_and(|t| t > 0.9));
        assert!(s.take_dropped().is_none());
        let mut a = vec![0.01, -0.02];
        louder(&mut a);
        assert!((a[1] + 0.25).abs() < 1e-4);
        let mut a = vec![0.5, -0.9];
        louder(&mut a);
        assert_eq!(a, vec![0.5, -0.9]);
    }

    #[test]
    fn push_to_talk_regrab_in_the_tail_is_one_line() {
        // let go for 100 ms (inside the tail) and press again: still one line
        let lines = run(Mode::PushToTalk, &[(100, None, false), (30, Some(-25.0), true), (5, None, false), (30, Some(-25.0), true), (40, None, false)]);
        assert_eq!(lines.len(), 1, "{lines:?}");
    }

    #[test]
    fn push_to_talk_holding_on_and_on_sends_in_pieces() {
        let mut plan = vec![(50, None, false)];
        plan.extend(talk(25).into_iter().map(|(n, db, _)| (n, db, true)));
        plan.push((40, None, false));
        let lines = run(Mode::PushToTalk, &plan);
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert!(lines.iter().all(|l| *l <= LONGEST));
    }

    #[test]
    fn push_to_talk_key_ignored_when_always_on() {
        // (the key does nothing in Always on: only loudness counts)
        assert!(run(Mode::Always, &[(100, None, true)]).is_empty());
    }

    #[test]
    fn resampling_keeps_length_and_pitch() {
        for rate in [48000u32, 44100, 32000, 16000, 8000] {
            let secs = 2.0;
            let n = (rate as f32 * secs) as usize;
            let tone: Vec<f32> = (0..n).map(|k| (k as f32 * 2.0 * std::f32::consts::PI * 440.0 / rate as f32).sin() * 0.5).collect();
            let mut r = Resampler::new(rate);
            let mut out = Vec::new();
            // in odd-sized pieces, as a device hands them over
            for piece in tone.chunks(441) {
                r.push(piece, &mut out);
            }
            let want = 32000usize;
            assert!(out.len().abs_diff(want) < 40, "{rate}: {}", out.len());
            // the tone is still 440 Hz: count rising zero crossings over the middle second
            let mid = &out[8000..24000];
            let ups = mid.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
            assert!((ups as i32 - 440).abs() <= 3, "{rate}: {ups}");
            // and about as loud
            assert!((frame_db(mid) - frame_db(&tone)).abs() < 1.5, "{rate}");
        }
    }

    #[test]
    fn channels_to_one() {
        assert_eq!(mono(&[1.0, 0.0, 0.5, 0.5], 2), vec![0.5, 0.5]);
        assert_eq!(mono(&[0.25, 0.5], 1), vec![0.25, 0.5]);
    }

    #[test]
    fn wav_files() {
        let wav = |fmt: u16, ch: u16, rate: u32, bits: u16, data: &[u8]| {
            let mut b = b"RIFF\0\0\0\0WAVE".to_vec();
            b.extend(b"LIST\x04\0\0\0abcd");
            b.extend(b"fmt \x10\0\0\0");
            b.extend(fmt.to_le_bytes());
            b.extend(ch.to_le_bytes());
            b.extend(rate.to_le_bytes());
            b.extend((rate * ch as u32 * bits as u32 / 8).to_le_bytes());
            b.extend((ch * bits / 8).to_le_bytes());
            b.extend(bits.to_le_bytes());
            b.extend(b"data");
            b.extend((data.len() as u32).to_le_bytes());
            b.extend(data);
            b
        };
        let pcm: Vec<u8> = [16384i16, -16384, 0, 32767].iter().flat_map(|s| s.to_le_bytes()).collect();
        let (s, r) = read_wav(&wav(1, 2, 48000, 16, &pcm)).unwrap();
        assert_eq!(r, 48000);
        assert_eq!(s.len(), 2);
        assert!(s[0].abs() < 1e-6 && (s[1] - 0.5).abs() < 0.01);
        let f: Vec<u8> = [0.25f32, -0.5].iter().flat_map(|s| s.to_le_bytes()).collect();
        assert_eq!(read_wav(&wav(3, 1, 16000, 32, &f)).unwrap(), (vec![0.25, -0.5], 16000));
        assert!(read_wav(&wav(1, 1, 16000, 8, &[1, 2])).is_none());
        assert!(read_wav(b"not a wav").is_none());
    }
}
