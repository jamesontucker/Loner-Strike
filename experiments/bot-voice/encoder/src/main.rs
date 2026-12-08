//! lsv-encode <in.wav> <out.lsv> <voice id> [revoice]: a clip (24 kHz, mono, 16-bit WAV) to the
//! voice packets the game takes, in the layout ls-voice's steam.rs reads; then read back with
//! steam.rs itself, and compared with the clip.
//!
//! The .lsv file: "LSV1", u16 packets, u16 ms per packet; then each packet: u16 length, bytes.
//!
//! The SteamID in the packets: an account number far above any in use, one per voice. "revoice":
//! the one fixed ID the ReVoice module put in all its packets, which players' games took.

#[path = "../../../../app/voice-agent/src/steam.rs"]
#[allow(dead_code)]
mod steam;

const RATE: usize = 24000;
const FRAME: usize = RATE / 50; // 20 ms
const FRAMES: usize = 3; // per packet: 60 ms
const MAX_PACKET: usize = 400; // the engine's message buffer is 512 bytes, and overflowing it ends the server

fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

fn wav(path: &str) -> Vec<i16> {
    let b = std::fs::read(path).expect("the clip");
    assert!(b.len() > 44 && &b[0..4] == b"RIFF" && &b[8..12] == b"WAVE", "not a WAV");
    let (mut i, mut ok) = (12, false);
    while i + 8 <= b.len() {
        let len = u32::from_le_bytes(b[i + 4..i + 8].try_into().unwrap()) as usize;
        let body = &b[i + 8..(i + 8 + len).min(b.len())];
        match &b[i..i + 4] {
            b"fmt " => {
                let u = |o: usize| u16::from_le_bytes([body[o], body[o + 1]]);
                let rate = u32::from_le_bytes(body[4..8].try_into().unwrap());
                assert!(u(0) == 1 && u(2) == 1 && rate as usize == RATE && u(14) == 16, "wants 24 kHz mono 16-bit");
                ok = true;
            }
            b"data" => {
                assert!(ok, "no format before the sound");
                return body.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
            }
            _ => {}
        }
        i += 8 + len + (len & 1);
    }
    panic!("no sound in it")
}

/// How alike two sounds are (1 = the same), at the best delay up to 20 ms.
fn alike(a: &[i16], b: &[i16]) -> (f64, usize) {
    (0..FRAME)
        .map(|d| {
            let (mut ab, mut aa, mut bb) = (0f64, 0f64, 0f64);
            for (x, y) in a.iter().zip(&b[d..]) {
                let (x, y) = (*x as f64, *y as f64);
                ab += x * y;
                aa += x * x;
                bb += y * y;
            }
            (ab / (aa * bb).sqrt().max(1.0), d)
        })
        .fold((-1.0, 0), |m, x| if x.0 > m.0 { x } else { m })
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    assert!(a.len() >= 4, "lsv-encode <in.wav> <out.lsv> <voice id> [revoice]");
    let id: u32 = a[3].parse().expect("a voice id, 1 to 200");
    assert!((1..=200).contains(&id));
    let account: u32 = if a.get(4).is_some_and(|x| x == "revoice") { 0x11 } else { 0xF000_0000 + id };
    let steamid: u64 = (0x0110_0001u64 << 32) | account as u64;

    let pcm = wav(&a[1]);
    let mut padded = pcm.clone();
    padded.resize(pcm.len().div_ceil(FRAME * FRAMES) * FRAME * FRAMES, 0);
    let mut enc = opus::Encoder::new(RATE as u32, opus::Channels::Mono, opus::Application::Voip).unwrap();
    enc.set_bitrate(opus::Bitrate::Bits(24000)).unwrap();
    let (mut seq, mut packets) = (0u16, Vec::new());
    let total = padded.len() / (FRAME * FRAMES);
    for (n, block) in padded.chunks_exact(FRAME * FRAMES).enumerate() {
        let mut chunks = Vec::new();
        for f in block.chunks_exact(FRAME) {
            let o = enc.encode_vec(f, 110).unwrap();
            chunks.extend((o.len() as u16).to_le_bytes());
            chunks.extend(seq.to_le_bytes());
            chunks.extend(o);
            seq += 1;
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
        assert!(p.len() <= MAX_PACKET, "a packet of {} bytes", p.len());
        packets.push(p);
    }

    // read it back the way ls-voice reads players' voice
    let back = steam::decode(&packets);
    assert_eq!(back.len(), padded.len(), "steam.rs read a different length");
    let (like, delay) = alike(&padded[..padded.len() - FRAME], &back);
    assert!(like > 0.9, "steam.rs read a different sound ({like:.3})");
    // and it notices a damaged packet (so the check above means something)
    let mut bad = packets.clone();
    bad[0][20] ^= 1;
    assert_eq!(steam::decode(&bad).len(), padded.len() - FRAME * FRAMES, "a damaged packet got through");

    let mut out = b"LSV1".to_vec();
    out.extend((packets.len() as u16).to_le_bytes());
    out.extend(((FRAMES * 20) as u16).to_le_bytes());
    for p in &packets {
        out.extend((p.len() as u16).to_le_bytes());
        out.extend(p);
    }
    std::fs::write(&a[2], &out).unwrap();
    let max = packets.iter().map(Vec::len).max().unwrap();
    println!("{}: {:.2} s, {} packets, largest {max} bytes, {:.1} KB/s; read back by steam.rs: {like:.3} alike, {delay} samples late",
        a[2], padded.len() as f32 / RATE as f32, packets.len(), packets.iter().map(Vec::len).sum::<usize>() as f32 / (padded.len() as f32 / RATE as f32) / 1000.0);
}
