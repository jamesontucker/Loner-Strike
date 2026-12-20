//! The game's voice packets (what the current Half-Life client sends), to sound.
//!
//! A packet: the speaker's SteamID (8 bytes), then records, then a CRC32 of everything before it:
//!   0x0B  u16 sample rate
//!   0x06  u16 length, then Opus chunks: u16 chunk length (0xFFFF: decoder reset, nothing more),
//!         u16 sequence number, the Opus frame (20 ms)
//!   0x00  u16 samples of silence
//! All numbers little-endian.

const MAX_FRAME: usize = 5760; // 120 ms at 48 kHz: the most one Opus frame can hold

fn u16le(b: &[u8], i: usize) -> Option<usize> {
    Some(u16::from_le_bytes([*b.get(i)?, *b.get(i + 1)?]) as usize)
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

/// The sample rate the packets say, 24000 when none does (what the client uses).
pub fn rate(packets: &[Vec<u8>]) -> u32 {
    for p in packets {
        if p.len() >= 12 && p[8] == 0x0B {
            if let Some(r) = u16le(p, 9) {
                if matches!(r, 8000 | 12000 | 16000 | 24000 | 48000) {
                    return r as u32;
                }
            }
        }
    }
    24000
}

/// One Opus frame of the game's voice: 20 ms (Steam's encoder, and lsv.rs's)
const FRAME_MS: usize = 20;
/// The most sound one packet gives, whatever its records claim (SC-1, 2.0 review): a real client's
/// packet holds a few 20 ms frames (the game's own are 3, 60 ms; a frame-rate hitch packs a few more).
/// Each Opus frame counts 20 ms, and the packet stops there after 12 (240 ms).
const PACKET_FRAMES: usize = 12;
/// Silence records in one packet: two frames' worth (40 ms). (One 4 KB packet of them claimed
/// 1360 s: 1360 records of 65535 samples, each one taken as a second.)
const PACKET_SILENCE_MS: usize = 2 * FRAME_MS;
/// A whole line: the longest one there is (main.rs LONGEST, 12 s) and 2 s over
pub const LINE_MS: usize = 14_000;
/// Silence records in a whole line: 3 s
const LINE_SILENCE_MS: usize = 3_000;

/// A line's packets as sound, and what they claimed
pub struct Decoded {
    /// mono 16-bit at `rate`
    pub pcm: Vec<i16>,
    pub rate: u32,
    /// the samples the records claimed, before the caps (more than `pcm` holds: some were cut)
    pub claimed: u64,
}

impl Decoded {
    /// Its records claimed more sound than real packets carry (all of it but a frame's worth of rounding)
    pub fn cut(&self) -> bool {
        self.claimed > self.pcm.len() as u64 + (self.rate as u64 * FRAME_MS as u64 / 1000)
    }
}

/// One talk's packets as mono 16-bit sound at `rate(packets)`, never more than real packets carry:
/// 20 ms an Opus frame, 240 ms a packet, 40 ms of silence records a packet, 3 s of them a line and
/// 14 s in all (decoding stops there). Packets that fail their checksum or don't parse are skipped.
pub fn decode(packets: &[Vec<u8>]) -> Decoded {
    let sample_rate = rate(packets);
    let ms = |m: usize| sample_rate as usize * m / 1000;
    let (frame_max, packet_max, packet_quiet, line_max, line_quiet) = (ms(FRAME_MS), ms(FRAME_MS * PACKET_FRAMES), ms(PACKET_SILENCE_MS), ms(LINE_MS), ms(LINE_SILENCE_MS));
    let mut d = Decoded { pcm: Vec::new(), rate: sample_rate, claimed: 0 };
    let mut dec = match opus::Decoder::new(sample_rate, opus::Channels::Mono) {
        Ok(d) => d,
        Err(_) => return d,
    };
    let out = &mut d.pcm;
    let mut quiet_line = 0usize;
    let mut frame = vec![0i16; MAX_FRAME];
    for p in packets {
        if out.len() >= line_max {
            // (the rest isn't decoded: what it claims still counts)
            d.claimed += claims(p, sample_rate);
            continue;
        }
        if p.len() < 12 {
            continue;
        }
        let end = p.len() - 4;
        let want = u32::from_le_bytes([p[end], p[end + 1], p[end + 2], p[end + 3]]);
        if crc32(&p[..end]) != want {
            continue;
        }
        let b = &p[..end];
        // (this packet's share: the line's room left, its own cap, its silence)
        let packet_end = (out.len() + packet_max).min(line_max);
        let mut quiet_packet = 0usize;
        let mut i = 8;
        while i < b.len() {
            let kind = b[i];
            i += 1;
            match kind {
                0x0B => i += 2,
                0x00 => {
                    let Some(n) = u16le(b, i) else { break };
                    i += 2;
                    d.claimed += n as u64;
                    let n = n.min(packet_quiet - quiet_packet).min(line_quiet - quiet_line).min(packet_end.saturating_sub(out.len()));
                    quiet_packet += n;
                    quiet_line += n;
                    out.extend(std::iter::repeat(0i16).take(n));
                }
                0x06 => {
                    let Some(len) = u16le(b, i) else { break };
                    i += 2;
                    let stop = (i + len).min(b.len());
                    while i + 2 <= stop {
                        let Some(cl) = u16le(b, i) else { break };
                        i += 2;
                        if cl == 0xFFFF {
                            let _ = dec.reset_state();
                            continue;
                        }
                        i += 2; // (the sequence number)
                        if i + cl > stop {
                            break;
                        }
                        if out.len() < packet_end {
                            if let Ok(n) = dec.decode(&b[i..i + cl], &mut frame, false) {
                                d.claimed += n as u64;
                                let keep = n.min(frame_max).min(packet_end - out.len());
                                out.extend_from_slice(&frame[..keep]);
                            }
                        } else {
                            // (past the packet's cap: a frame's worth claimed, not decoded)
                            d.claimed += frame_max as u64;
                        }
                        i += cl;
                    }
                    i = stop;
                }
                _ => break,
            }
        }
    }
    d
}

/// What a packet's silence records and Opus frames claim, without decoding it (a frame counted as 20 ms):
/// for the log, once a line is full
fn claims(p: &[u8], rate: u32) -> u64 {
    if p.len() < 12 {
        return 0;
    }
    let b = &p[..p.len() - 4];
    let r = rate as u64;
    let (mut i, mut n) = (8, 0u64);
    while i < b.len() {
        let kind = b[i];
        i += 1;
        match kind {
            0x0B => i += 2,
            0x00 => {
                let Some(s) = u16le(b, i) else { break };
                n += s as u64;
                i += 2;
            }
            0x06 => {
                let Some(len) = u16le(b, i) else { break };
                i += 2;
                let stop = (i + len).min(b.len());
                while i + 2 <= stop {
                    let Some(cl) = u16le(b, i) else { break };
                    i += 2;
                    if cl != 0xFFFF {
                        n += r * FRAME_MS as u64 / 1000;
                        i += 2 + cl;
                    }
                }
                i = stop;
            }
            _ => break,
        }
    }
    n
}

/// How quiet a 20 ms frame is for it to count as silence: under -60 dBFS (a frame of silence
/// records is all zeros; a real voice, even a quiet one through Steam's own gain, is far above it)
const QUIET_RMS: f64 = 33.0;
/// A stretch of silence longer than this is cut to it before Whisper (it makes words up in long
/// silence: "You you you ...")
const KEEP_QUIET_MS: usize = 300;
/// Less sound than this in a line (240 ms, as Play voice's own segmenter wants) and it isn't heard
const FEWEST_SOUND_MS: usize = 240;

/// What of a line goes to Whisper: its sound, with every stretch of silence over 300 ms cut to 300 ms.
/// None when it's mostly silence: under 240 ms of sound, or under a quarter of what would be sent
/// (SC-1: a line of nothing but silence records never reaches Whisper).
pub fn sound_only(pcm: &[i16], rate: u32) -> Option<Vec<i16>> {
    let f = (rate as usize * FRAME_MS / 1000).max(1);
    let keep_quiet = KEEP_QUIET_MS / FRAME_MS;
    let (mut out, mut sound, mut quiet_run) = (Vec::with_capacity(pcm.len()), 0usize, 0usize);
    for fr in pcm.chunks(f) {
        let ms = fr.iter().map(|&s| s as f64 * s as f64).sum::<f64>() / fr.len() as f64;
        if ms >= QUIET_RMS * QUIET_RMS {
            quiet_run = 0;
            sound += fr.len();
        } else {
            quiet_run += 1;
            if quiet_run > keep_quiet {
                continue;
            }
        }
        out.extend_from_slice(fr);
    }
    (sound >= rate as usize * FEWEST_SOUND_MS / 1000 && sound * 4 >= out.len()).then_some(out)
}

/// The packet ends the talk: the encoder's decoder reset (chunk length 0xFFFF) as its last chunk, after
/// sound. Steam's Opus voice encoder writes it when the key is let go; with it the line can be heard at
/// once instead of after the pause that otherwise says a talk is over. A packet that fails its checksum
/// or doesn't parse never ends one.
pub fn ends_talk(p: &[u8]) -> bool {
    if p.len() < 12 {
        return false;
    }
    let end = p.len() - 4;
    let want = u32::from_le_bytes([p[end], p[end + 1], p[end + 2], p[end + 3]]);
    if crc32(&p[..end]) != want {
        return false;
    }
    let b = &p[..end];
    let (mut i, mut last_reset, mut sound) = (8, false, false);
    while i < b.len() {
        let kind = b[i];
        i += 1;
        match kind {
            0x0B => i += 2,
            0x00 => i += 2,
            0x06 => {
                let Some(len) = u16le(b, i) else { return false };
                i += 2;
                let stop = i + len;
                if stop > b.len() {
                    return false;
                }
                while i + 2 <= stop {
                    let Some(cl) = u16le(b, i) else { return false };
                    i += 2;
                    if cl == 0xFFFF {
                        last_reset = sound;
                        continue;
                    }
                    i += 2 + cl;
                    if i > stop {
                        return false;
                    }
                    sound = true;
                    last_reset = false;
                }
                i = stop;
            }
            _ => return false,
        }
    }
    last_reset
}

/// Sound at `from` Hz to 16 kHz floats in -1..1, what Whisper takes: a little smoothing first
/// when going down (so the higher sounds don't fold back in), then straight-line in between.
pub fn to_16k(pcm: &[i16], from: u32) -> Vec<f32> {
    let x: Vec<f32> = pcm.iter().map(|&s| s as f32 / 32768.0).collect();
    if from == 16000 || x.is_empty() {
        return x;
    }
    let smooth: Vec<f32> = if from > 16000 {
        (0..x.len())
            .map(|i| {
                let a = x[i.saturating_sub(1)];
                let c = x[(i + 1).min(x.len() - 1)];
                0.25 * a + 0.5 * x[i] + 0.25 * c
            })
            .collect()
    } else {
        x
    };
    let ratio = from as f64 / 16000.0;
    let n = (smooth.len() as f64 / ratio) as usize;
    (0..n)
        .map(|k| {
            let pos = k as f64 * ratio;
            let i = pos as usize;
            let f = (pos - i as f64) as f32;
            let a = smooth[i.min(smooth.len() - 1)];
            let b = smooth[(i + 1).min(smooth.len() - 1)];
            a + (b - a) * f
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_zlib() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    /// A packet as the game's encoder (and lsv-encode) writes it: SteamID, rate, Opus chunks
    fn packet(chunks: &[Option<&[u8]>]) -> Vec<u8> {
        let mut c = Vec::new();
        for (n, ch) in chunks.iter().enumerate() {
            match ch {
                Some(f) => {
                    c.extend((f.len() as u16).to_le_bytes());
                    c.extend((n as u16).to_le_bytes());
                    c.extend(*f);
                }
                None => c.extend(0xFFFFu16.to_le_bytes()),
            }
        }
        let mut p = 0x0110_0001_0000_0001u64.to_le_bytes().to_vec();
        p.push(0x0B);
        p.extend(24000u16.to_le_bytes());
        p.push(0x06);
        p.extend((c.len() as u16).to_le_bytes());
        p.extend(c);
        let crc = crc32(&p);
        p.extend(crc.to_le_bytes());
        p
    }

    #[test]
    fn the_key_let_go_ends_a_talk() {
        let f: &[u8] = &[1, 2, 3, 4, 5];
        assert!(ends_talk(&packet(&[Some(f), Some(f), Some(f), None])));
        // sound after a reset, a reset with no sound before it, no reset: the talk goes on
        assert!(!ends_talk(&packet(&[Some(f), None, Some(f)])));
        assert!(!ends_talk(&packet(&[None, Some(f)])));
        assert!(!ends_talk(&packet(&[None])));
        assert!(!ends_talk(&packet(&[Some(f), Some(f), Some(f)])));
        // a damaged packet never ends one
        let mut bad = packet(&[Some(f), None]);
        let n = bad.len();
        bad[n - 1] ^= 0x55;
        assert!(!ends_talk(&bad));
        assert!(!ends_talk(&[0u8; 6]));
    }

    /// A Steam voice packet from its records, checksummed
    fn sealed(rate: u16, body: &[u8]) -> Vec<u8> {
        let mut p = 0x0110_0001_0000_0001u64.to_le_bytes().to_vec();
        p.push(0x0B);
        p.extend(rate.to_le_bytes());
        p.extend(body);
        let crc = crc32(&p);
        p.extend(crc.to_le_bytes());
        p
    }

    /// Silence records of `n` samples each, as many as fit in `bytes` (the probe's bomb: 4095 bytes)
    fn silence_packet(rate: u16, n: u16, bytes: usize) -> Vec<u8> {
        let mut body = Vec::new();
        while 8 + 3 + body.len() + 3 + 4 <= bytes {
            body.push(0x00);
            body.extend(n.to_le_bytes());
        }
        sealed(rate, &body)
    }

    /// Real Opus voice at 24 kHz: a tone, `frames` 20 ms frames in each packet, `secs` long
    fn voice_packets(secs: f32, frames: usize) -> Vec<Vec<u8>> {
        let mut enc = opus::Encoder::new(24000, opus::Channels::Mono, opus::Application::Voip).unwrap();
        let pcm: Vec<i16> = (0..(24000.0 * secs) as usize).map(|k| ((k as f32 * 0.05).sin() * 8000.0) as i16).collect();
        let mut out = Vec::new();
        for block in pcm.chunks(480 * frames) {
            let mut c = Vec::new();
            for (n, f) in block.chunks(480).enumerate() {
                let mut f = f.to_vec();
                f.resize(480, 0);
                let o = enc.encode_vec(&f, 400).unwrap();
                c.extend((o.len() as u16).to_le_bytes());
                c.extend((n as u16).to_le_bytes());
                c.extend(o);
            }
            let mut body = vec![0x06];
            body.extend((c.len() as u16).to_le_bytes());
            body.extend(c);
            out.push(sealed(24000, &body));
        }
        out
    }

    /// SC-1: one 4 KB packet of silence records claimed 1360 s (65.3 M samples, about 1 GB once
    /// resampled); a packet now gives at most 40 ms of silence, and the line says it was cut
    #[test]
    fn a_packet_never_gives_more_than_real_packets_carry() {
        let bomb = silence_packet(48000, 65535, 4095);
        assert_eq!(bomb.len(), 4095);
        let mut line = vec![bomb];
        line.extend((0..3).map(|_| silence_packet(48000, 1, 18)));
        let d = decode(&line);
        assert_eq!(d.rate, 48000);
        assert!(d.pcm.len() <= 4 * 48000 * 40 / 1000, "{} samples from 4 packets", d.pcm.len());
        assert!(d.claimed >= 1360 * 65535 && d.cut());
        // (a long run of bombs: the line's own 3 s of silence at most)
        let d = decode(&vec![silence_packet(48000, 65535, 4095); 500]);
        assert!(d.pcm.len() <= 48000 * 3, "{}", d.pcm.len());
    }

    /// Opus frames count 20 ms each, 12 a packet, 14 s a line however many come
    #[test]
    fn frames_and_lines_are_capped_too() {
        // (30 frames in one packet: 240 ms of it)
        let one = voice_packets(0.6, 30);
        assert_eq!(one.len(), 1);
        let d = decode(&one);
        assert_eq!(d.pcm.len(), 24000 * 240 / 1000);
        assert!(d.cut());
        // (a minute of real voice in 60 ms packets: 14 s)
        let d = decode(&voice_packets(60.0, 3));
        assert_eq!(d.pcm.len(), 24000 * LINE_MS / 1000);
        assert!(d.cut());
    }

    /// The game's own packets (60 ms each) lose nothing
    #[test]
    fn real_voice_is_kept_whole() {
        let d = decode(&voice_packets(2.0, 3));
        assert_eq!(d.pcm.len(), 48000);
        assert!(!d.cut());
        assert!(sound_only(&d.pcm, 24000).is_some_and(|s| s.len() == d.pcm.len()));
    }

    /// A line of silence never goes to Whisper; long silence inside talk is cut short
    #[test]
    fn mostly_silence_is_never_heard() {
        let r = 24000;
        let tone = |secs: f32| (0..(r as f32 * secs) as usize).map(|k| ((k as f32 * 0.05).sin() * 3000.0) as i16).collect::<Vec<_>>();
        let quiet = |secs: f32| vec![0i16; (r as f32 * secs) as usize];
        assert!(sound_only(&quiet(14.0), r).is_none());
        // (a click of sound in it isn't talk)
        assert!(sound_only(&[quiet(1.0), tone(0.1), quiet(1.0)].concat(), r).is_none());
        // a pause before and after a short word: heard, the pauses cut to 0.3 s
        let s = sound_only(&[quiet(1.0), tone(0.4), quiet(5.0), tone(0.4)].concat(), r).expect("heard");
        assert_eq!(s.len(), r as usize * 14 / 10);
        // (a faint voice is still a voice: -50 dBFS)
        let faint: Vec<i16> = tone(1.0).iter().map(|x| x / 30).collect();
        assert!(sound_only(&faint, r).is_some());
    }

    #[test]
    fn resample_length() {
        let pcm = vec![0i16; 24000];
        assert_eq!(to_16k(&pcm, 24000).len(), 16000);
    }
}
