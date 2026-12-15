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

/// One talk's packets as mono 16-bit sound at `rate(packets)`. Packets that fail their checksum
/// or don't parse are skipped.
pub fn decode(packets: &[Vec<u8>]) -> Vec<i16> {
    let sample_rate = rate(packets);
    let mut dec = match opus::Decoder::new(sample_rate, opus::Channels::Mono) {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    let mut frame = vec![0i16; MAX_FRAME];
    for p in packets {
        if p.len() < 12 {
            continue;
        }
        let end = p.len() - 4;
        let want = u32::from_le_bytes([p[end], p[end + 1], p[end + 2], p[end + 3]]);
        if crc32(&p[..end]) != want {
            continue;
        }
        let b = &p[..end];
        let mut i = 8;
        while i < b.len() {
            let kind = b[i];
            i += 1;
            match kind {
                0x0B => i += 2,
                0x00 => {
                    let Some(n) = u16le(b, i) else { break };
                    i += 2;
                    out.extend(std::iter::repeat(0i16).take(n.min(sample_rate as usize)));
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
                        if let Ok(n) = dec.decode(&b[i..i + cl], &mut frame, false) {
                            out.extend_from_slice(&frame[..n]);
                        }
                        i += cl;
                    }
                    i = stop;
                }
                _ => break,
            }
        }
    }
    out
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

    #[test]
    fn resample_length() {
        let pcm = vec![0i16; 24000];
        assert_eq!(to_16k(&pcm, 24000).len(), 16000);
    }
}
