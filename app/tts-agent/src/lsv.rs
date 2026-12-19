//! A clip -> the game's voice packets in an .lsv file (the layout gm_botvoice plays and
//! experiments/bot-voice/encoder writes): "LSV1", u16 packets, u16 ms per packet, then each packet as
//! u16 length + bytes. Each packet is a Steam voice packet (what ls-voice's steam.rs reads): the
//! voice's own SteamID (an account number far above any in use, one per voice), Opus at 24 kHz.

pub const RATE: usize = 24000;
const FRAME: usize = RATE / 50; // 20 ms
const FRAMES: usize = 3; // per packet: 60 ms
const MAX_PACKET: usize = 400; // the engine's message buffer is 512 bytes, and overflowing it ends the server
const KBPS: i32 = 32;
/// gm_botvoice plays at most this many packets of a clip (60 s)
pub const MAX_PACKETS: usize = 1000;

pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

/// The .lsv for a clip (mono 24 kHz, -1..1) in voice `id` (1-9999)
pub fn encode(clip: &[f32], id: u32) -> Result<Vec<u8>, String> {
    encode_as(clip, id, false)
}

/// The same, tuned for music and other sounds (`audio`: a soundboard clip, the app's mic spam) rather
/// than speech: Opus's general audio mode, the same packets and limits
pub fn encode_as(clip: &[f32], id: u32, audio: bool) -> Result<Vec<u8>, String> {
    let account: u32 = 0xF000_0000 + id.clamp(1, 9999);
    let steamid: u64 = (0x0110_0001u64 << 32) | account as u64;
    let mut pcm: Vec<i16> = clip.iter().map(|x| (x.clamp(-1.0, 1.0) * 32767.0).round() as i16).collect();
    pcm.resize(pcm.len().div_ceil(FRAME * FRAMES).max(1) * FRAME * FRAMES, 0);
    let app = if audio { opus::Application::Audio } else { opus::Application::Voip };
    let mut enc = opus::Encoder::new(RATE as u32, opus::Channels::Mono, app).map_err(|e| e.to_string())?;
    enc.set_bitrate(opus::Bitrate::Bits(KBPS * 1000)).map_err(|e| e.to_string())?;
    enc.set_signal(if audio { opus::Signal::Music } else { opus::Signal::Voice }).map_err(|e| e.to_string())?;
    enc.set_complexity(10).map_err(|e| e.to_string())?;
    enc.set_max_bandwidth(opus::Bandwidth::Superwideband).map_err(|e| e.to_string())?;
    let (mut seq, mut packets) = (0u16, Vec::new());
    let total = pcm.len() / (FRAME * FRAMES);
    for (n, block) in pcm.chunks_exact(FRAME * FRAMES).enumerate() {
        let mut chunks = Vec::new();
        for f in block.chunks_exact(FRAME) {
            let o = enc.encode_vec(f, 110).map_err(|e| e.to_string())?;
            chunks.extend((o.len() as u16).to_le_bytes());
            chunks.extend(seq.to_le_bytes());
            chunks.extend(o);
            seq = seq.wrapping_add(1);
        }
        if n + 1 == total {
            chunks.extend(0xFFFFu16.to_le_bytes()); // the talk is over: reset the decoder
        }
        let mut p = steamid.to_le_bytes().to_vec();
        p.push(0x0B);
        p.extend((RATE as u16).to_le_bytes());
        p.push(0x06);
        p.extend((chunks.len() as u16).to_le_bytes());
        p.extend(chunks);
        let c = crc32(&p);
        p.extend(c.to_le_bytes());
        if p.len() > MAX_PACKET {
            return Err(format!("a packet of {} bytes", p.len()));
        }
        packets.push(p);
    }
    if packets.len() > MAX_PACKETS {
        return Err("too long for one line".into());
    }
    let mut out = b"LSV1".to_vec();
    out.extend((packets.len() as u16).to_le_bytes());
    out.extend(((FRAMES * 20) as u16).to_le_bytes());
    for p in &packets {
        out.extend((p.len() as u16).to_le_bytes());
        out.extend(p);
    }
    Ok(out)
}

/// Standard base64 with padding (what gm_botvoice decodes)
pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_the_standard() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64(&[0xFF, 0xEE, 0x00]), "/+4A");
    }

    #[test]
    fn a_clip_becomes_packets_the_game_reads_back() {
        // a second of a falling tone
        let clip: Vec<f32> = (0..RATE).map(|i| (i as f32 * (0.05 - i as f32 * 1e-6)).sin() * 0.3).collect();
        let lsv = encode(&clip, 42).unwrap();
        assert_eq!(&lsv[0..4], b"LSV1");
        let count = u16::from_le_bytes([lsv[4], lsv[5]]) as usize;
        assert_eq!(count, RATE.div_ceil(FRAME * FRAMES));
        assert_eq!(u16::from_le_bytes([lsv[6], lsv[7]]), 60);
        // each packet: SteamID, the 24 kHz rate, Opus frames, the checksum; decoded it's the clip
        let mut dec = opus::Decoder::new(RATE as u32, opus::Channels::Mono).unwrap();
        let (mut i, mut n, mut got) = (8, 0, Vec::new());
        while i < lsv.len() {
            let len = u16::from_le_bytes([lsv[i], lsv[i + 1]]) as usize;
            let p = &lsv[i + 2..i + 2 + len];
            assert!(len <= MAX_PACKET);
            assert_eq!(u64::from_le_bytes(p[0..8].try_into().unwrap()) & 0xFFFF_FFFF, 0xF000_0000 + 42);
            assert_eq!(crc32(&p[..len - 4]), u32::from_le_bytes(p[len - 4..].try_into().unwrap()));
            assert_eq!(p[8], 0x0B);
            let mut j = 14;
            while j + 2 <= len - 4 {
                let fl = u16::from_le_bytes([p[j], p[j + 1]]);
                if fl == 0xFFFF {
                    break;
                }
                let frame = &p[j + 4..j + 4 + fl as usize];
                let mut out = vec![0i16; FRAME];
                assert_eq!(dec.decode(frame, &mut out, false).unwrap(), FRAME);
                got.extend(out);
                j += 4 + fl as usize;
            }
            i += 2 + len;
            n += 1;
        }
        assert_eq!(n, count);
        assert_eq!(got.len(), count * FRAME * FRAMES);
        // (Opus keeps the sound, not the exact wave: it's loud where the clip is)
        let energy = |s: &[i16]| s.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / s.len() as f64;
        assert!(energy(&got[FRAME..RATE - FRAME]) > 1e6);
    }

    #[test]
    fn silence_is_still_one_packet() {
        let lsv = encode(&[], 1).unwrap();
        assert_eq!(u16::from_le_bytes([lsv[4], lsv[5]]), 1);
    }
}
