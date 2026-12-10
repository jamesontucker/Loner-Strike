//! lsv-encode --batch <list> (lines "in.wav out.lsv id"), or lsv-encode <in.wav> <out.lsv> <voice id> [revoice] [--kbps N] [--decoded out.wav]: a clip (24 kHz, mono, 16-bit WAV) to the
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
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn wav(path: &str) -> Vec<i16> {
    let b = std::fs::read(path).expect("the clip");
    assert!(
        b.len() > 44 && &b[0..4] == b"RIFF" && &b[8..12] == b"WAVE",
        "not a WAV"
    );
    let (mut i, mut ok) = (12, false);
    while i + 8 <= b.len() {
        let len = u32::from_le_bytes(b[i + 4..i + 8].try_into().unwrap()) as usize;
        let body = &b[i + 8..(i + 8 + len).min(b.len())];
        match &b[i..i + 4] {
            b"fmt " => {
                let u = |o: usize| u16::from_le_bytes([body[o], body[o + 1]]);
                let rate = u32::from_le_bytes(body[4..8].try_into().unwrap());
                assert!(
                    u(0) == 1 && u(2) == 1 && rate as usize == RATE && u(14) == 16,
                    "wants 24 kHz mono 16-bit"
                );
                ok = true;
            }
            b"data" => {
                assert!(ok, "no format before the sound");
                return body
                    .chunks_exact(2)
                    .map(|c| i16::from_le_bytes([c[0], c[1]]))
                    .collect();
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
    let mut a: Vec<String> = std::env::args().collect();
    // options: --kbps (Opus bitrate, 32 by default) and --decoded (also write what steam.rs reads
    // back: what the game will play)
    let mut opt = |name: &str| {
        a.iter().position(|x| x == name).map(|i| {
            let v = a[i + 1].clone();
            a.drain(i..i + 2);
            v
        })
    };
    let kbps: i32 = opt("--kbps")
        .map(|v| v.parse().expect("--kbps N"))
        .unwrap_or(32);
    let decoded = opt("--decoded");
    // lsv-encode <clip.lsv> --decoded out.wav: what the game plays from a clip already made
    if a.len() == 2 && a[1].ends_with(".lsv") {
        let b = std::fs::read(&a[1]).unwrap();
        let (mut packets, mut i) = (Vec::new(), 8);
        while i + 2 <= b.len() {
            let n = u16::from_le_bytes([b[i], b[i + 1]]) as usize;
            packets.push(b[i + 2..i + 2 + n].to_vec());
            i += 2 + n;
        }
        write_wav(
            &decoded.expect("--decoded out.wav"),
            &steam::decode(&packets),
        );
        return;
    }
    // lsv-encode --batch <list>: one "in.wav out.lsv id" per line (a whole voice pack in one run)
    if a.len() == 3 && a[1] == "--batch" {
        let list = std::fs::read_to_string(&a[2]).unwrap();
        for l in list.lines().filter(|l| !l.trim().is_empty()) {
            let f: Vec<&str> = l.split_whitespace().collect();
            assert!(f.len() == 3, "--batch lines: in.wav out.lsv id");
            // (one clip that fails its checks is reported and skipped, not the end of the pack)
            let (i, o, id) = (f[0].to_string(), f[1].to_string(), voice_id(f[2]));
            if std::panic::catch_unwind(|| encode(&i, &o, id, false, kbps, None)).is_err() {
                eprintln!("FAILED {i}");
            }
        }
        return;
    }
    assert!(
        a.len() >= 4,
        "lsv-encode <in.wav> <out.lsv> <voice id> [revoice]"
    );
    encode(&a[1], &a[2], voice_id(&a[3]), a.get(4).is_some_and(|x| x == "revoice"), kbps, decoded);
}

// one per voice (1 to 9999): it goes in the packets' SteamID
fn voice_id(s: &str) -> u32 {
    let id: u32 = s.parse().expect("a voice id, 1 to 9999");
    assert!((1..=9999).contains(&id));
    id
}

fn encode(inp: &str, outp: &str, id: u32, revoice: bool, kbps: i32, decoded: Option<String>) {
    let account: u32 = if revoice { 0x11 } else { 0xF000_0000 + id };
    let steamid: u64 = (0x0110_0001u64 << 32) | account as u64;

    let pcm = wav(inp);
    let mut padded = pcm.clone();
    padded.resize(pcm.len().div_ceil(FRAME * FRAMES) * FRAME * FRAMES, 0);
    let mut enc =
        opus::Encoder::new(RATE as u32, opus::Channels::Mono, opus::Application::Voip).unwrap();
    assert!(
        (12..=40).contains(&kbps),
        "--kbps 12 to 40 (a packet must stay under {MAX_PACKET} bytes)"
    );
    enc.set_bitrate(opus::Bitrate::Bits(kbps * 1000)).unwrap();
    enc.set_signal(opus::Signal::Voice).unwrap();
    enc.set_complexity(10).unwrap();
    enc.set_max_bandwidth(opus::Bandwidth::Superwideband)
        .unwrap();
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
    // (Opus keeps how it sounds, not the exact wave: breathy takes and laughs land at 0.65-0.9; a misread is ~0)
    assert!(like > 0.5, "steam.rs read a different sound ({like:.3})");
    // and it notices a damaged packet (so the check above means something)
    let mut bad = packets.clone();
    bad[0][20] ^= 1;
    assert_eq!(
        steam::decode(&bad).len(),
        padded.len() - FRAME * FRAMES,
        "a damaged packet got through"
    );

    let mut out = b"LSV1".to_vec();
    out.extend((packets.len() as u16).to_le_bytes());
    out.extend(((FRAMES * 20) as u16).to_le_bytes());
    for p in &packets {
        out.extend((p.len() as u16).to_le_bytes());
        out.extend(p);
    }
    std::fs::write(outp, &out).unwrap();
    if let Some(p) = decoded {
        write_wav(&p, &back);
    }
    let max = packets.iter().map(Vec::len).max().unwrap();
    println!("{}: {:.2} s, {} packets, largest {max} bytes, {:.1} KB/s; read back by steam.rs: {like:.3} alike, {delay} samples late",
        outp, padded.len() as f32 / RATE as f32, packets.len(), packets.iter().map(Vec::len).sum::<usize>() as f32 / (padded.len() as f32 / RATE as f32) / 1000.0);
}

fn write_wav(p: &str, back: &[i16]) {
    let n = (back.len() * 2) as u32;
    let mut w = b"RIFF".to_vec();
    w.extend((36 + n).to_le_bytes());
    w.extend(b"WAVEfmt ");
    for v in [
        16u32,
        0x0001_0001,
        RATE as u32,
        RATE as u32 * 2,
        0x0010_0002,
    ] {
        w.extend(v.to_le_bytes());
    }
    w.extend(b"data");
    w.extend(n.to_le_bytes());
    for s in back {
        w.extend(s.to_le_bytes());
    }
    std::fs::write(p, w).unwrap();
}
