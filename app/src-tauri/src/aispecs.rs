//! What each AI feature needs (C13, 2.0.0): minimum and recommended computers, what happens on a
//! weaker one, and what this computer gets. Shown next to each feature's switch (the words are the
//! page's, downloads.json `specs`); the numbers here are for agents (GET /api/features `specs`) and
//! docs/AI-SPECS.md.
//!
//! Every number comes from a measurement (docs/AI-SPECS.md lists them with their sources): the PC is
//! a Ryzen 9 3950X (16 cores / 32 threads), 64 GB, RTX 2080 Ti 11 GB, Windows 10; the Mac an M3 Max
//! (16 cores, 64 GB). Where nothing was measured the note says so (`estimated`).
//!
//! - Order understanding runs on the graphics card when there's one it can use (Vulkan, Metal), else
//!   on two processor threads; the game waits 1.5 s and then uses its phrase matcher.
//! - AI Conversation runs on the graphics card on Windows and Linux where it has room beside the game,
//!   live lines and the order model (llama.cpp's Vulkan build, smartchat::runtime::fits_card), else on
//!   the processor; on the graphics of an Apple chip on a Mac. A reply not ready in time becomes a
//!   written line.
//! - Live voice lines need a graphics card (or an Apple chip): on a processor a line takes ~5 s, and
//!   one over 3 s isn't used (the voice pack's lines and typed chat instead).
//! - Speech-to-text runs on the graphics card where Vulkan's loader is there (ls-voice-vk), else on
//!   the processor (whisper.cpp, a quarter of the threads, 2 to 8); either needs AVX2 and FMA.
//! - The Career coach doesn't use AI (career/coach.rs: rules over what happened); the Locker room's
//!   typed answers are AI Conversation's.

use crate::features::Gpu;
use serde_json::{json, Value};

const GB: u64 = 1024 * 1024 * 1024;

/// A computer a feature needs: threads, memory, a graphics card's own memory (0: none needed)
pub struct Need {
    pub threads: u32,
    pub ram_gb: u32,
    pub vram_gb: u32,
    /// "no" (not used), "optional" (quicker with one), "needed"
    pub gpu: &'static str,
    /// the number wasn't measured as such (worked out from the ones that were)
    pub estimated: bool,
}

pub struct Spec {
    pub key: &'static str,
    pub feature: &'static str,
    pub model: &'static str,
    pub disk: u64,
    pub min: Need,
    pub rec: Need,
    /// what happens on a weaker computer
    pub weaker: &'static str,
    /// what was measured, where
    pub measured: &'static [&'static str],
}

/// The catalog's AI Conversation model of a tier (Light or Full): its download size, so the specs
/// never name an older model's.
const fn ai_size(light: bool) -> u64 {
    let m = crate::smartchat::catalog::MODELS;
    let mut i = 0;
    while i < m.len() {
        if matches!(m[i].tier, crate::smartchat::catalog::Tier::Light) == light {
            return m[i].size;
        }
        i += 1;
    }
    0
}

pub const SPECS: [Spec; 8] = [
    Spec {
        key: "orders_small",
        feature: "Order understanding (small)",
        model: "Qwen3 0.6B, trained for Loner-Strike's orders",
        disk: crate::orders::SMALL.bytes,
        min: Need { threads: 2, ram_gb: 4, vram_gb: 0, gpu: "optional", estimated: true },
        rec: Need { threads: 4, ram_gb: 8, vram_gb: 1, gpu: "optional", estimated: false },
        weaker: "An order not understood within 1.5 s goes to the game's phrase matcher (simple orders like \"hold B\" still work).",
        measured: &["RTX 2080 Ti: 35 ms (median), 73 ms (p95), 0.6 GB of the card's memory", "Ryzen 9 3950X, 2 threads: 0.3-0.5 s", "In a match: 333 ms median from your line to the bots acting; with everything on, 0.06 s an answer and 0.4 s from letting go of the voice key to the order understood"],
    },
    Spec {
        key: "orders_big",
        feature: "Order understanding (big)",
        model: "Qwen3 1.7B, trained for Loner-Strike's orders",
        disk: crate::orders::BIG.bytes,
        min: Need { threads: 4, ram_gb: 8, vram_gb: 2, gpu: "optional", estimated: true },
        rec: Need { threads: 8, ram_gb: 16, vram_gb: 2, gpu: "optional", estimated: false },
        weaker: "Picked only where it answers in about a second (worked out from the small one's time here); elsewhere the small one is used.",
        measured: &["RTX 2080 Ti: 40 ms (median), 80 ms (p95), 1.3 GB of the card's memory", "Ryzen 9 3950X, 2 threads: 0.6-1.3 s"],
    },
    Spec {
        key: "ai_light",
        feature: "AI Conversation (Light)",
        model: "Qwen3.5 0.8B, trained for bot chat",
        disk: ai_size(true),
        min: Need { threads: 4, ram_gb: 8, vram_gb: 0, gpu: "no", estimated: false },
        rec: Need { threads: 8, ram_gb: 8, vram_gb: 1, gpu: "optional", estimated: false },
        weaker: "A reply that isn't ready in time is a written line instead, so bots always answer; on a slower computer more of them are written lines.",
        measured: &["RTX 2080 Ti (Vulkan), everything on in a match: 0.2 s a reply, +0.9 GB of the card's memory", "Ryzen 9 3950X (2-4 threads), everything on in a match: 1.0 s a reply", "M3 Max (Metal): about 0.1 s", "Memory while it runs: about 1.6 GB"],
    },
    Spec {
        key: "ai_full",
        feature: "AI Conversation (Full)",
        model: "Qwen3.5 2B, trained for bot chat",
        disk: ai_size(false),
        min: Need { threads: 12, ram_gb: 16, vram_gb: 0, gpu: "no", estimated: true },
        rec: Need { threads: 16, ram_gb: 16, vram_gb: 2, gpu: "optional", estimated: false },
        weaker: "Below 12 threads or 16 GB it still works, but replies come slower and more of them become written lines: Light is the better pick there.",
        measured: &["RTX 2080 Ti (Vulkan), everything on in a match: 0.25 s a reply, +1.7 GB of the card's memory", "Ryzen 9 3950X (4-8 threads), everything on in a match: 1.5 s a reply; on 2 threads two in three asks timed out", "M3 Max (Metal): about 0.2 s", "Memory while it runs: about 2.7 GB"],
    },
    Spec {
        key: "voices_pack",
        feature: "Bot voices (the voice pack)",
        model: "Lines made ahead in each bot's voice",
        disk: crate::botvoice::pack::PACK.bytes,
        min: Need { threads: 1, ram_gb: 4, vram_gb: 0, gpu: "no", estimated: false },
        rec: Need { threads: 1, ram_gb: 4, vram_gb: 0, gpu: "no", estimated: false },
        weaker: "Nothing to run: the lines are played as they are, on any computer.",
        measured: &[],
    },
    Spec {
        key: "voices_live",
        feature: "Live voice lines",
        model: "Qwen3-TTS 1.7B CustomVoice",
        disk: crate::botvoice::live::TALKER.bytes + crate::botvoice::live::CODEC.bytes,
        min: Need { threads: 4, ram_gb: 8, vram_gb: 4, gpu: "needed", estimated: true },
        rec: Need { threads: 8, ram_gb: 16, vram_gb: 6, gpu: "needed", estimated: false },
        weaker: "On the processor a line takes about 5 s, too slow to say live: bots say what the voice pack has and type the rest. A line measured over 3 s here turns live lines back off by themselves.",
        measured: &["RTX 2080 Ti (Vulkan): 0.5 s a line, 0.75 s in a match with everything on", "M3 Max (Metal): about 0.5 s", "Ryzen 9 3950X, processor only: about 5 s", "Not measured yet: AMD and Intel graphics cards"],
    },
    Spec {
        key: "speech_base",
        feature: "Talk to the bots (Base)",
        model: "Whisper base",
        disk: 147_964_211,
        min: Need { threads: 4, ram_gb: 4, vram_gb: 0, gpu: "no", estimated: true },
        rec: Need { threads: 8, ram_gb: 8, vram_gb: 0, gpu: "optional", estimated: false },
        weaker: "It needs a processor with AVX2 (Intel from 2013, AMD from 2015). With fewer threads what you said takes longer to show up.",
        measured: &["Ryzen 9 3950X: 0.25 s (8 threads), 0.4 s (4), 0.7 s (2) for a short line", "RTX 2080 Ti (Vulkan): about 0.04 s a short line"],
    },
    Spec {
        key: "speech_small",
        feature: "Talk to the bots (Small)",
        model: "Whisper small",
        disk: 190_085_487,
        min: Need { threads: 16, ram_gb: 8, vram_gb: 0, gpu: "optional", estimated: false },
        rec: Need { threads: 24, ram_gb: 16, vram_gb: 1, gpu: "optional", estimated: false },
        weaker: "Below 16 threads (and no graphics card it can use) a line takes about 2 s to be heard: Base is the better pick there.",
        measured: &["RTX 2080 Ti (Vulkan): about 0.1 s a short line, +0.45 GB of the card's memory; 0.3 s in a match from letting go of the key to the bots having it", "Ryzen 9 3950X: 0.7 s (8 threads), 1.2 s (4), 2.1 s (2) for a short line; 1.5 s in a match from letting go of the key"],
    },
];

/// The `measured` lines (SPECS), the same English, as the panel shows them translated: json_for
/// sends each one's key in `measured_keys` (Settings, what an AI feature needs)
#[allow(dead_code)]
const MEASURED_TEXTS: [crate::i18n::Msg; 21] = [
    crate::i18n::Msg::new("aispecs.measured.ordersSmall1", "RTX 2080 Ti: 35 ms (median), 73 ms (p95), 0.6 GB of the card's memory"),
    crate::i18n::Msg::new("aispecs.measured.ordersSmall2", "Ryzen 9 3950X, 2 threads: 0.3-0.5 s"),
    crate::i18n::Msg::new("aispecs.measured.ordersSmall3", "In a match: 333 ms median from your line to the bots acting; with everything on, 0.06 s an answer and 0.4 s from letting go of the voice key to the order understood"),
    crate::i18n::Msg::new("aispecs.measured.ordersBig1", "RTX 2080 Ti: 40 ms (median), 80 ms (p95), 1.3 GB of the card's memory"),
    crate::i18n::Msg::new("aispecs.measured.ordersBig2", "Ryzen 9 3950X, 2 threads: 0.6-1.3 s"),
    crate::i18n::Msg::new("aispecs.measured.aiLight1", "RTX 2080 Ti (Vulkan), everything on in a match: 0.2 s a reply, +0.9 GB of the card's memory"),
    crate::i18n::Msg::new("aispecs.measured.aiLight2", "Ryzen 9 3950X (2-4 threads), everything on in a match: 1.0 s a reply"),
    crate::i18n::Msg::new("aispecs.measured.aiLight3", "M3 Max (Metal): about 0.1 s"),
    crate::i18n::Msg::new("aispecs.measured.aiLight4", "Memory while it runs: about 1.6 GB"),
    crate::i18n::Msg::new("aispecs.measured.aiFull1", "RTX 2080 Ti (Vulkan), everything on in a match: 0.25 s a reply, +1.7 GB of the card's memory"),
    crate::i18n::Msg::new("aispecs.measured.aiFull2", "Ryzen 9 3950X (4-8 threads), everything on in a match: 1.5 s a reply; on 2 threads two in three asks timed out"),
    crate::i18n::Msg::new("aispecs.measured.aiFull3", "M3 Max (Metal): about 0.2 s"),
    crate::i18n::Msg::new("aispecs.measured.aiFull4", "Memory while it runs: about 2.7 GB"),
    crate::i18n::Msg::new("aispecs.measured.voicesLive1", "RTX 2080 Ti (Vulkan): 0.5 s a line, 0.75 s in a match with everything on"),
    crate::i18n::Msg::new("aispecs.measured.voicesLive2", "M3 Max (Metal): about 0.5 s"),
    crate::i18n::Msg::new("aispecs.measured.voicesLive3", "Ryzen 9 3950X, processor only: about 5 s"),
    crate::i18n::Msg::new("aispecs.measured.voicesLive4", "Not measured yet: AMD and Intel graphics cards"),
    crate::i18n::Msg::new("aispecs.measured.speechBase1", "Ryzen 9 3950X: 0.25 s (8 threads), 0.4 s (4), 0.7 s (2) for a short line"),
    crate::i18n::Msg::new("aispecs.measured.speechBase2", "RTX 2080 Ti (Vulkan): about 0.04 s a short line"),
    crate::i18n::Msg::new("aispecs.measured.speechSmall1", "RTX 2080 Ti (Vulkan): about 0.1 s a short line, +0.45 GB of the card's memory; 0.3 s in a match from letting go of the key to the bots having it"),
    crate::i18n::Msg::new("aispecs.measured.speechSmall2", "Ryzen 9 3950X: 0.7 s (8 threads), 1.2 s (4), 2.1 s (2) for a short line; 1.5 s in a match from letting go of the key"),
];

/// What this computer is, for the verdicts
pub struct Facts {
    pub cores: usize,
    pub ram: u64,
    pub gpu: Option<Gpu>,
    /// a graphics card the models can use (Vulkan's loader, Metal)
    pub card: bool,
    pub avx2: bool,
    /// the order model's small one's time here, and where it ran ("gpu" / "cpu")
    pub orders_ms: Option<u32>,
    pub orders_place: &'static str,
    /// the big order model is offered, and fits here
    pub big_offered: bool,
    pub big_fits: bool,
    /// features.rs live_fit
    pub live: (&'static str, &'static str),
    /// AI Conversation goes on the graphics card here (llama.cpp's Vulkan build, room beside the game,
    /// live lines and the order model: smartchat::runtime::fits_card): Light, Full
    pub ai_card: (bool, bool),
    /// speech to text runs on the graphics card here (ls-voice-vk)
    pub speech_card: bool,
}

fn ram_at_least(ram: u64, gb: u64) -> bool {
    ram == 0 || ram >= gb * GB * 15 / 16
}

/// (feature, "rec" | "ok" | "slow" | "no", why) for this computer
pub fn verdicts(f: &Facts) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut out = vec![];
    // (ls-intent's processor code is made for AVX2, like ls-voice's: without it orders go to the phrase matcher)
    if !f.avx2 {
        out.push(("orders_small", "no", "no-avx2"));
        if f.big_offered {
            out.push(("orders_big", "no", "no-avx2"));
        }
    } else {
        out.push(match f.orders_ms {
            Some(ms) if ms <= 600 => ("orders_small", "rec", "measured"),
            Some(ms) if ms <= 1500 => ("orders_small", "ok", "measured"),
            Some(_) => ("orders_small", "slow", "measured"),
            // (Vulkan's loader with no card found, a VM or a server: the card build finds no device and the
            // processor's takes over, orders.rs card_here; so it's the processor's verdict, not "the graphics card")
            None if f.card && f.gpu.is_some() => ("orders_small", "rec", "card"),
            None if f.cores >= 4 => ("orders_small", "rec", "cpu"),
            None => ("orders_small", "ok", "few-threads"),
        });
        if f.big_offered {
            out.push(match (f.big_fits, f.orders_ms.is_some()) {
                (true, true) => ("orders_big", "rec", "measured"),
                (true, false) => ("orders_big", "rec", "apple"),
                (false, true) => ("orders_big", "slow", "measured"),
                (false, false) => ("orders_big", "ok", "not-measured"),
            });
        }
    }
    let enough = |t: usize, gb: u64| f.cores >= t && ram_at_least(f.ram, gb);
    // (on the card the processor's threads don't decide it; Full there is the pick)
    out.push(if f.ai_card.0 && f.ai_card.1 {
        ("ai_light", "ok", "full-fits")
    } else if f.ai_card.0 {
        ("ai_light", "rec", "card")
    } else if !enough(4, 8) {
        ("ai_light", "slow", "below-min")
    } else if enough(16, 16) {
        ("ai_light", "ok", "full-fits")
    } else {
        ("ai_light", "rec", "fits")
    });
    out.push(if f.ai_card.1 {
        ("ai_full", "rec", "card")
    } else if !enough(12, 16) {
        ("ai_full", "slow", "below-min")
    } else if enough(16, 16) {
        ("ai_full", "rec", "fits")
    } else {
        ("ai_full", "ok", "near-min")
    });
    out.push(("voices_pack", "rec", "any"));
    out.push(("voices_live", f.live.0, f.live.1));
    if !f.avx2 {
        out.push(("speech_base", "no", "no-avx2"));
        out.push(("speech_small", "no", "no-avx2"));
    } else if f.speech_card {
        // (on the card a short line is heard in about a tenth of a second, Small as quickly as Base)
        out.push(("speech_base", "rec", "card"));
        out.push(("speech_small", "rec", "card"));
    } else {
        out.push(if f.cores >= 8 { ("speech_base", "rec", "fits") } else { ("speech_base", "ok", "few-threads") });
        out.push(if f.cores >= 24 { ("speech_small", "rec", "fits") } else if f.cores >= 16 { ("speech_small", "ok", "near-min") } else { ("speech_small", "slow", "below-min") });
    }
    out
}

fn need(n: &Need) -> Value {
    json!({"threads": n.threads, "ramGb": n.ram_gb, "vramGb": n.vram_gb, "gpu": n.gpu, "estimated": n.estimated})
}

/// The specs and this computer's verdicts (GET /api/features `specs`)
pub fn json_for(f: &Facts) -> Value {
    let v = verdicts(f);
    let list: Vec<Value> = SPECS
        .iter()
        .map(|s| {
            let here = v.iter().find(|(k, _, _)| *k == s.key);
            json!({
                "key": s.key, "feature": s.feature, "model": s.model, "disk": s.disk,
                "min": need(&s.min), "rec": need(&s.rec), "weaker": s.weaker, "measured": s.measured,
                "measured_keys": s.measured.iter().map(|m| crate::i18n::key_of(m).map(|(k, _)| k)).collect::<Vec<_>>(),
                "here": here.map(|(_, verdict, why)| json!({"verdict": verdict, "why": why})),
            })
        })
        .collect();
    json!({
        "list": list,
        "gpu": f.gpu.as_ref().map(|g| g.name.clone()),
        "ordersMs": f.orders_ms, "ordersOn": f.orders_place,
        "coach": "The Career coach doesn't use AI: its notes come from rules over what happened in the night. The Locker room's typed answers use AI Conversation.",
    })
}

/// This computer's facts, read now
pub fn facts() -> Facts {
    let m = crate::smartchat::machine();
    let (orders_ms, orders_place, big, big_fits) = crate::orders::spec_facts();
    let g = crate::features::gpu();
    let card = crate::botvoice::live::card_here();
    let s = crate::app_api::load_settings();
    let place = if g.is_some() && card { "gpu" } else { "cpu" };
    let live = crate::features::live_fit(g.as_ref(), m.ram, card, s.bot_voices_ms.get(place).copied());
    let ai_card = |light: bool| {
        crate::smartchat::catalog::card_build_wanted()
            && crate::smartchat::runtime::fits_card(ai_size(light), g.as_ref().map(|g| g.vram).unwrap_or(0), crate::botvoice::live::live_wanted(), crate::orders::card_bytes(), crate::voice::speech_on_card())
    };
    let speech_card = crate::voice::hearing_program().is_some_and(|(_, c)| c);
    Facts { cores: m.cores, ram: m.ram, gpu: g.clone(), card, avx2: crate::voice::cpu_too_old().is_none(), orders_ms, orders_place, big_offered: big.is_some(), big_fits, live, ai_card: (ai_card(true), ai_card(false)), speech_card }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pc() -> Facts {
        // the PC the numbers were measured on
        Facts { cores: 32, ram: 64 * GB, gpu: Some(Gpu { name: "NVIDIA GeForce RTX 2080 Ti".into(), vram: 11 * GB, apple: false }), card: true, avx2: true, orders_ms: Some(35), orders_place: "gpu", big_offered: true, big_fits: true, live: ("rec", "measured"), ai_card: (true, true), speech_card: true }
    }

    fn get<'a>(v: &'a [(&str, &str, &str)], k: &str) -> (&'a str, &'a str) {
        v.iter().find(|x| x.0 == k).map(|x| (x.1, x.2)).unwrap()
    }

    #[test]
    fn the_measured_pc_gets_everything_and_a_small_laptop_the_fallbacks() {
        let v = verdicts(&pc());
        for k in ["orders_small", "orders_big", "ai_full", "voices_live", "speech_small", "speech_base"] {
            assert_eq!(get(&v, k).0, "rec", "{k}");
        }
        assert_eq!(get(&v, "ai_light").0, "ok");
        // 4 threads, 8 GB, no card, never run
        let small = Facts { cores: 4, ram: 8 * GB, gpu: None, card: false, avx2: true, orders_ms: None, orders_place: "cpu", big_offered: true, big_fits: false, live: crate::features::live_fit(None, 8 * GB, false, None), ai_card: (false, false), speech_card: false };
        let v = verdicts(&small);
        assert_eq!(get(&v, "orders_small"), ("rec", "cpu"));
        assert_eq!(get(&v, "orders_big"), ("ok", "not-measured"));
        assert_eq!(get(&v, "ai_light"), ("rec", "fits"));
        assert_eq!(get(&v, "ai_full"), ("slow", "below-min"));
        assert_eq!(get(&v, "voices_live").0, "slow");
        assert_eq!(get(&v, "speech_base"), ("ok", "few-threads"));
        assert_eq!(get(&v, "speech_small"), ("slow", "below-min"));
        // a slow measured order model
        let v = verdicts(&Facts { orders_ms: Some(2000), gpu: None, ..small });
        assert_eq!(get(&v, "orders_small"), ("slow", "measured"));
        // Vulkan's loader but no card found (a VM, the RC201 Arch bench): the processor, never "the graphics card
        // (no graphics card it can use)"; with a card found, the card
        assert_eq!(get(&verdicts(&Facts { card: true, gpu: None, ..small }), "orders_small"), ("rec", "cpu"));
        let card = Some(Gpu { name: "NVIDIA GeForce RTX 3060".into(), vram: 12 * GB, apple: false });
        assert_eq!(get(&verdicts(&Facts { card: true, gpu: card, ..small }), "orders_small"), ("rec", "card"));
        // an old processor (no AVX2): no speech and no order model (ls-intent and ls-voice are made for AVX2;
        // the game's phrase matcher reads orders), AI Conversation still runs (llama.cpp picks its build)
        let old = Facts { avx2: false, orders_ms: Some(2000), ..small };
        let v = verdicts(&old);
        assert_eq!(get(&v, "speech_base").0, "no");
        assert_eq!(get(&v, "orders_small"), ("no", "no-avx2"));
        assert_eq!(get(&v, "orders_big"), ("no", "no-avx2"));
        assert_eq!(get(&v, "ai_light"), ("rec", "fits"));
        // the big one isn't listed while it isn't offered
        assert!(verdicts(&Facts { big_offered: false, ..pc() }).iter().all(|x| x.0 != "orders_big"));
    }

    /// a common laptop: 8 threads, 16 GB, the processor's own graphics
    fn laptop() -> Facts {
        let gpu = Some(Gpu { name: "Intel(R) Iris(R) Xe Graphics".into(), vram: 128 * 1024 * 1024, apple: false });
        let live = crate::features::live_fit(gpu.as_ref(), 16 * GB, true, None);
        Facts { cores: 8, ram: 16 * GB, gpu, card: true, avx2: true, orders_ms: Some(410), orders_place: "cpu", big_offered: false, big_fits: false, live, ai_card: (false, false), speech_card: false }
    }

    /// The UI's fixtures (tests/fixtures/specs) are what the app answers for these two computers.
    /// LS_WRITE_FIXTURES=1 writes them again.
    #[test]
    fn the_ui_fixtures_are_what_the_app_answers() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/tests/fixtures/specs");
        for (name, f) in [("pc", pc()), ("laptop", laptop())] {
            let v = json_for(&f);
            let p = dir.join(format!("{name}.json"));
            if std::env::var_os("LS_WRITE_FIXTURES").is_some() {
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(&p, serde_json::to_string_pretty(&v).unwrap() + "\n").unwrap();
            }
            let fx: Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
            assert_eq!(fx, v, "{name}.json: run with LS_WRITE_FIXTURES=1 to write it again");
        }
        let v = verdicts(&laptop());
        assert_eq!(get(&v, "voices_live"), ("slow", "small-card"));
        assert_eq!(get(&v, "ai_full"), ("slow", "below-min"));
        assert_eq!(get(&v, "orders_small"), ("rec", "measured"));
    }

    #[test]
    fn the_specs_match_the_app_s_own_rules_and_files() {
        let s = |k: &str| SPECS.iter().find(|x| x.key == k).unwrap();
        // AI Conversation: catalog.rs slow_for (Full 12 threads / 16 GB, Light 4 / 8) and recommended (16 / 16)
        assert_eq!((s("ai_full").min.threads, s("ai_full").min.ram_gb, s("ai_full").rec.threads), (12, 16, 16));
        assert_eq!((s("ai_light").min.threads, s("ai_light").min.ram_gb), (4, 8));
        // speech: voice.rs recommended (small from 24 threads) and slow (below 16)
        assert_eq!((s("speech_small").min.threads, s("speech_small").rec.threads), (16, 24));
        // live lines: features.rs live_fit (4 GB works, 6 GB recommended)
        assert_eq!((s("voices_live").min.vram_gb, s("voices_live").rec.vram_gb), (4, 6));
        // the downloads' sizes
        assert_eq!(s("orders_small").disk, crate::orders::SMALL.bytes);
        assert_eq!(s("orders_big").disk, crate::orders::BIG.bytes);
        let tier = |t: crate::smartchat::catalog::Tier| crate::smartchat::catalog::MODELS.iter().find(|m| m.tier == t).unwrap().size;
        assert_eq!((s("ai_light").disk, s("ai_full").disk), (tier(crate::smartchat::catalog::Tier::Light), tier(crate::smartchat::catalog::Tier::Full)));
        assert!(s("ai_light").disk > 0 && s("ai_full").disk > 0);
        assert_eq!(s("voices_live").disk, crate::botvoice::live::TALKER.bytes + crate::botvoice::live::CODEC.bytes);
        assert_eq!(s("voices_pack").disk, crate::botvoice::pack::PACK.bytes);
        assert_eq!(s("speech_base").disk, 147_964_211);
        let j = json_for(&pc());
        assert_eq!(j["list"].as_array().unwrap().len(), SPECS.len());
        assert_eq!(j["list"][0]["here"]["verdict"], "rec");
        // every measured line is one of MEASURED_TEXTS, so the panel gets it translated
        let all: Vec<&str> = SPECS.iter().flat_map(|s| s.measured.iter().copied()).collect();
        assert_eq!(all.len(), MEASURED_TEXTS.len());
        for (m, t) in all.iter().zip(MEASURED_TEXTS.iter()) {
            assert_eq!(*m, t.en());
            assert!(crate::i18n::key_of(m).is_some(), "{m}");
        }
    }
}
