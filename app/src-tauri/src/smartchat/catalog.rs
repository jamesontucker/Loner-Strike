//! What AI Conversation can download: the models (pinned to one Hugging Face revision and
//! checked by sha256) and llama.cpp's llama-server (pinned to one GitHub release).
//! Edit here to add, swap or update a model; nothing else needs to change.

/// How a model is asked for a reply. (Only Loner-Strike's own model is offered since 1.1.1; the
/// other ways stay for trying outside models, as Try it and reply.rs support them.)
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PromptMode {
    /// A base model continues a fake chat log that ends in "<bot>:" (/completion).
    Continue,
    /// A chat model gets a short system prompt and a few example turns (/v1/chat/completions).
    Chat,
    /// Loner-Strike's own model, trained on the game's prompt: the plugin builds the prompt
    /// and asks llama-server itself (gm_ai_model), with one slot per bot (gm_ai_model_slots).
    Trained,
}

impl PromptMode {
    pub fn key(self) -> &'static str {
        match self {
            PromptMode::Continue => "continue",
            PromptMode::Chat => "chat",
            PromptMode::Trained => "trained",
        }
    }
}

/// Which of the two AI Conversation models a model is: the user picks one per computer (your own
/// game) and per server, and the app recommends one from this computer's cores and memory.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tier {
    /// Fast, works on most PCs (Qwen3.5 0.8B)
    Light,
    /// Better stories and conversation, needs a strong PC (Qwen3.5 2B)
    Full,
}

impl Tier {
    pub const ALL: [Tier; 2] = [Tier::Light, Tier::Full];

    pub fn key(self) -> &'static str {
        match self {
            Tier::Light => "light",
            Tier::Full => "full",
        }
    }

    pub fn from_key(k: &str) -> Option<Tier> {
        Tier::ALL.into_iter().find(|t| t.key() == k)
    }
}

pub struct Model {
    pub id: &'static str,
    pub name: &'static str,
    /// Bytes on disk (the GGUF file)
    pub size: u64,
    /// "Fast", "Medium" or "Slower", measured on an M3 Max and guessed for a 4-core PC
    pub speed: &'static str,
    pub good_at: &'static str,
    pub credit: &'static str,
    /// The model's page, for the credit link
    pub page: &'static str,
    /// .../resolve/<commit sha>/<file>.gguf, or Loner-Strike's mirror (dl.lonerstrike.com/models/) for its own
    pub url: &'static str,
    pub sha256: &'static str,
    pub mode: PromptMode,
    /// Light or Full (what the user picks; the newest offered model of the tier is used)
    pub tier: Tier,
    /// The prompt layout it was trained on (gm_ai_model_fmt)
    pub fmt: u32,
    /// The confidence an order it writes needs (gm_ai_model_order_p)
    pub order_p: f32,
    /// The languages it writes well enough to answer in (gm_ai_model_langs, app language codes);
    /// bots speaking any other language keep their written lines
    pub langs: &'static [&'static str],
    /// For test builds: an environment variable naming a local .gguf (or a folder holding one)
    /// used instead of the download, so a model can be tried before it's uploaded
    pub local_env: Option<&'static str>,
}

/// Not uploaded yet: a model with this URL is only offered when its local_env points at a file.
pub const NOT_UPLOADED: &str = "";

pub const MODELS: &[Model] = &[
    // AI Conversation v5 (2026-12-13, banter/train build5.py, warm start from v4; Light SFT only, Full SFT + DPO): bots have never heard of CS2,
    // Discord and the like, answer sad news in their own way without mocking it, stay silent less (v4 57 of 422,
    // v5 Full 23, Light 24), write no order tags without [can], and use small talk's new [memory] line (chat5-120's
    // gm_botchat). On the mirror (2026-12-13, banter/train/upload5.sh; downloaded back: bytes and sha256 match). The older
    // models (run 8, run 11 Light/Full, run 12b Full) are gone from the catalog and the mirror: see RETIRED.
    Model {
        id: "loner-chatty-light-v5",
        name: "AI Conversation Light",
        size: 547_308_512,
        speed: "Fast",
        good_at: "Fast, works on most PCs.",
        credit: "Loner-Strike's fine-tune (AI Conversation v5) of Qwen3.5 0.8B by Alibaba Cloud, Apache 2.0.",
        page: "https://huggingface.co/Qwen/Qwen3.5-0.8B",
        url: "https://dl.lonerstrike.com/models/loner-chatty-light-v5-Q4_K_M.gguf",
        sha256: "d64c126eb2185924156c15e802c6aaec0fc2f11bbd0574b44e6ddb7949fec026",
        mode: PromptMode::Trained,
        tier: Tier::Light,
        fmt: 9,
        order_p: 0.8,
        langs: &["en"],
        local_env: Some("LONER_STRIKE_AI_LIGHT_DIR"),
    },
    Model {
        id: "loner-chatty-full-v6",
        name: "AI Conversation Full",
        size: 1_322_976_224,
        speed: "Medium",
        good_at: "Better stories and conversation, needs a strong PC.",
        credit: "Loner-Strike's fine-tune (AI Conversation v6) of Qwen3.5 2B by Alibaba Cloud, Apache 2.0.",
        page: "https://huggingface.co/Qwen/Qwen3.5-2B",
        url: "https://dl.lonerstrike.com/models/loner-chatty-full-v6-Q4_K_M.gguf",
        sha256: "fad5dfa754e1ec64cdbb5b8d7eb9d89bff440a6cc41aca1466833044d4481d84",
        mode: PromptMode::Trained,
        tier: Tier::Full,
        fmt: 10,
        order_p: 0.8,
        langs: &["en", "zh-CN", "de", "es", "pt-BR", "uk", "pl", "ru"],
        local_env: Some("LONER_STRIKE_AI_FULL_DIR"),
    },
    // AI Conversation Full v7 (2026-12-24, ~/loner-strike-sim/chatty/v7, the "v7b" run): v6's own weights plus 0.8 x a new
    // LoRA for the eight languages v6 didn't write (fr it ja ko lv tr pt-PT zh-TW), trained on ~11,000 native-written items in
    // the game's full and small-talk shapes and the app's, with English and v6's languages replayed (v6's own English replay). Not on the mirror yet: offered only
    // when LONER_STRIKE_AI_FULL_DIR points at the file (then it's the Full pick, being the newer one).
    Model {
        id: "loner-chatty-full-v7",
        name: "AI Conversation Full",
        size: 1_322_976_224,
        speed: "Medium",
        good_at: "Better stories and conversation, needs a strong PC.",
        credit: "Loner-Strike's fine-tune (AI Conversation v7) of Qwen3.5 2B by Alibaba Cloud, Apache 2.0.",
        page: "https://huggingface.co/Qwen/Qwen3.5-2B",
        url: NOT_UPLOADED,
        sha256: "0c5202c532fa876f32f7e3f67bb4a6d15a30e638685b43a4dcb083429e966f83",
        mode: PromptMode::Trained,
        tier: Tier::Full,
        fmt: 10,
        order_p: 0.8,
        // (all 16 goal languages, the owner's call 2026-12-24; the weaker ones answer seldom: strict bars in reply.rs sure())
        langs: &["en", "zh-CN", "de", "es", "pt-BR", "uk", "pl", "ru", "fr", "it", "ja", "ko", "lv", "tr", "pt-PT", "zh-TW"],
        local_env: Some("LONER_STRIKE_AI_FULL_DIR"),
    },
    // AI Conversation Full v8 (2026-12-25, ~/loner-strike-sim/chatty/v8): v7b's own weights plus a new LoRA for Romanian,
    // Bulgarian, Czech, Serbian, Croatian, Lithuanian, Kazakh and Uzbek (~11,800 native-written items) and top-ups for Korean,
    // Latvian and Turkish (1,200 each, aimed at what failed v7b's app-path test), with English and the older languages replayed.
    Model {
        id: "loner-chatty-full-v8",
        name: "AI Conversation Full",
        size: 1_322_976_224,
        speed: "Medium",
        good_at: "Better stories and conversation, needs a strong PC.",
        credit: "Loner-Strike's fine-tune (AI Conversation v8) of Qwen3.5 2B by Alibaba Cloud, Apache 2.0.",
        page: "https://huggingface.co/Qwen/Qwen3.5-2B",
        url: "https://dl.lonerstrike.com/models/loner-chatty-full-v8-Q4_K_M.gguf",
        // (the v8b run, 2026-12-26: full8\lora.pt continued 1 epoch on mix8b, merged onto v7b at 1.0, Q4_K_M)
        sha256: "526e23b9a0985fc0c11662b23701483bea0485d327d7f14c7a53f742e5ea3981",
        mode: PromptMode::Trained,
        tier: Tier::Full,
        fmt: 10,
        order_p: 0.8,
        // (all 24 languages, the owner's call 2026-12-24: the weaker ones answer seldom, strict bars in reply.rs sure(); Hungarian
        // and Thai added 2026-12-25, the owner's call: Thai only in the app's own talks, the game can't draw it)
        langs: &["en", "zh-CN", "de", "es", "pt-BR", "uk", "pl", "ru", "fr", "it", "ja", "ko", "lv", "tr", "pt-PT", "zh-TW", "ro", "bg", "cs", "sr", "hr", "lt", "kk", "uz", "hu", "th"],
        local_env: Some("LONER_STRIKE_AI_FULL_DIR"),
    },
];

pub fn model(id: &str) -> Option<&'static Model> {
    MODELS.iter().find(|m| m.id == id)
}

/// Models taken out of the catalog when a newer one came (the run 8 to 12b ones also off the mirror; Full v5 stays on it,
/// 2026-12-17): a pick saved as one of their ids means that tier, so it moves to the current model of the same tier (Full
/// stays Full), never just to Light
pub const RETIRED: &[(&str, Tier)] = &[
    ("loner-chatty-8", Tier::Light),
    ("loner-chatty-light-11", Tier::Light),
    ("loner-chatty-full-11", Tier::Full),
    ("loner-chatty-full-12b", Tier::Full),
    ("loner-chatty-full-v5", Tier::Full),
];

pub fn retired_tier(id: &str) -> Option<Tier> {
    RETIRED.iter().find(|(r, _)| *r == id).map(|(_, t)| *t)
}

impl Model {
    /// A test build's local file for it (local_env), when that names one: a .gguf, or a folder
    /// with <id>.gguf, models/<id>.gguf, or a single .gguf (at the top or in models/).
    pub fn local_file(&self) -> Option<std::path::PathBuf> {
        let p = std::path::PathBuf::from(std::env::var_os(self.local_env?)?);
        local_gguf(&p, self.id)
    }

    /// Whether it can be had: it's on the mirror, or a test build points at a local file.
    pub fn offered(&self) -> bool {
        self.url != NOT_UPLOADED || self.local_file().is_some()
    }

    /// On the mirror (what a Linux server downloads: it can't use this computer's test file).
    pub fn uploaded(&self) -> bool {
        self.url != NOT_UPLOADED
    }
}

fn local_gguf(p: &std::path::Path, id: &str) -> Option<std::path::PathBuf> {
    let is_gguf = |p: &std::path::Path| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("gguf"));
    if is_gguf(p) {
        return Some(p.to_path_buf());
    }
    if !p.is_dir() {
        return None;
    }
    for c in [p.join(format!("{id}.gguf")), p.join("models").join(format!("{id}.gguf"))] {
        if is_gguf(&c) {
            return Some(c);
        }
    }
    for d in [p.to_path_buf(), p.join("models")] {
        let found: Vec<_> = std::fs::read_dir(&d).into_iter().flatten().flatten().map(|e| e.path()).filter(|x| is_gguf(x)).collect();
        if found.len() == 1 {
            return found.into_iter().next();
        }
    }
    None
}

/// The model a tier means now: its newest offered model (`uploaded`: only ones on the mirror,
/// for a Linux server). Light always has one.
pub fn for_tier(t: Tier, uploaded: bool) -> Option<&'static Model> {
    MODELS.iter().rev().find(|m| m.mode == PromptMode::Trained && m.tier == t && if uploaded { m.uploaded() } else { m.offered() })
}

/// The tiers there is a model for (both once Full is uploaded, or pointed at by a test build).
pub fn tiers(uploaded: bool) -> Vec<Tier> {
    Tier::ALL.into_iter().filter(|t| for_tier(*t, uploaded).is_some()).collect()
}

/// Loner-Strike's own model by default: Light's.
pub fn trained() -> &'static Model {
    for_tier(Tier::Light, false).or_else(|| MODELS.iter().find(|m| m.mode == PromptMode::Trained)).expect("a trained model in the catalog")
}

/// The tier a saved pick means: "light"/"full", or an older saved model id (its tier); None
/// for nothing saved or something unknown.
pub fn tier_of(saved: Option<&str>) -> Option<Tier> {
    let s = saved?;
    Tier::from_key(s).or_else(|| model(s).map(|m| m.tier)).or_else(|| retired_tier(s))
}

/// The model a saved pick means now (`fallback`: the tier when nothing is saved): the tier's
/// newest offered model, else Light's.
pub fn picked_or(saved: Option<&str>, fallback: Tier) -> &'static Model {
    let t = tier_of(saved).unwrap_or(fallback);
    for_tier(t, false).unwrap_or_else(trained)
}

/// What runs for `newest` (the model a tier means now: for_tier, picked_or), `here` saying which models are
/// downloaded: itself once it's here, else the newest older model of its tier that is (a 2.0.0 player's Full v6
/// until 2.0.1's v8 is downloaded; each model keeps its own fmt, order_p and langs), else None.
pub fn runnable(newest: &'static Model, here: &dyn Fn(&Model) -> bool) -> Option<&'static Model> {
    if here(newest) {
        return Some(newest);
    }
    let i = MODELS.iter().position(|x| x.id == newest.id)?;
    MODELS[..i].iter().rev().find(|x| x.mode == PromptMode::Trained && x.tier == newest.tier && here(*x))
}

/// A newer model of `m`'s tier is here (`here`): nothing runs `m` any more (every pick means its tier's newest,
/// runnable then gives that one), so its download can go.
pub fn superseded(m: &Model, here: &dyn Fn(&Model) -> bool) -> bool {
    MODELS.iter().skip_while(|x| x.id != m.id).skip(1).any(|x| x.mode == PromptMode::Trained && x.tier == m.tier && here(x))
}

/// The model a saved pick means now, Light when nothing is saved.
#[cfg(test)]
pub fn picked(saved: Option<&str>) -> &'static Model {
    picked_or(saved, Tier::Light)
}

/// The machine a model runs on, for the recommendation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Machine {
    /// logical cores (threads)
    pub cores: usize,
    /// total memory in bytes (0: unknown)
    pub ram: u64,
}

/// "16 GB" as a machine reports it: a little under 16 GiB (the firmware and graphics keep some).
fn ram_at_least(ram: u64, gb: u64) -> bool {
    ram == 0 || ram >= gb * 1024 * 1024 * 1024 * 15 / 16
}

impl Machine {
    /// Full on 16+ logical cores and 16+ GB of memory (Full's -t 4 -tb 8 gets cores of its own,
    /// train-run10.md section 5), otherwise Light.
    pub fn recommended(&self) -> Tier {
        if self.cores >= 16 && ram_at_least(self.ram, 16) {
            Tier::Full
        } else {
            Tier::Light
        }
    }

    /// Below what the tier needs (Full: 6 cores / 12 threads and 16 GB): it still works, but
    /// replies may be slow.
    pub fn slow_for(&self, t: Tier) -> bool {
        match t {
            Tier::Full => self.cores < 12 || !ram_at_least(self.ram, 16),
            Tier::Light => self.cores < 4 || !ram_at_least(self.ram, 8),
        }
    }
}

/// llama.cpp's server, one build per platform, all from the same release.
/// (b12858: Qwen3.5's tensor names as the trained model was converted with, -ctxcp, post_sampling_probs)
pub const LLAMA_CPP_TAG: &str = "b12858";

pub struct Runtime {
    pub os: &'static str,
    pub arch: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
    pub size: u64,
    /// llama.cpp's Vulkan build: the model on a graphics card (it has the processor's code too, for a
    /// card that can't take it). Windows and Linux; a Mac's one build has Metal.
    pub card: bool,
}

/// The Linux processor build: the Linux app's, and the one a Linux server downloads (linux.rs), so the
/// two pins can't drift apart. It links the system's OpenMP (libgomp.so.1), which the app puts next to
/// it (runtime::BESIDE), and the system's OpenSSL 3 (libssl.so.3), which every system the app runs on has.
pub const LINUX_X64_CPU: Runtime = Runtime {
    os: "linux",
    arch: "x86_64",
    url: "https://github.com/ggml-org/llama.cpp/releases/download/b12858/llama-b12858-bin-ubuntu-x64.tar.gz",
    sha256: "ad3157ecc1cc5be078d3b3928b425bd57dfea1b180e5788cc11bf3571aa9ece6",
    size: 23_598_475,
    card: false,
};

pub const RUNTIMES: &[Runtime] = &[
    Runtime {
        os: "macos",
        arch: "aarch64",
        url: "https://github.com/ggml-org/llama.cpp/releases/download/b12858/llama-b12858-bin-macos-arm64.tar.gz",
        sha256: "dcbce69c616b9638b6bd0b2eb256567cce633d926497f96a790d6505e515f99c",
        size: 16_968_191,
        card: false,
    },
    Runtime {
        os: "macos",
        arch: "x86_64",
        url: "https://github.com/ggml-org/llama.cpp/releases/download/b12858/llama-b12858-bin-macos-x64.tar.gz",
        sha256: "06adcb26fd8addd4de9f1e107019edd00b1f75c3801a0ed4fc5418e1aa81e88e",
        size: 12_700_231,
        card: false,
    },
    Runtime {
        os: "windows",
        arch: "x86_64",
        url: "https://github.com/ggml-org/llama.cpp/releases/download/b12858/llama-b12858-bin-win-cpu-x64.zip",
        sha256: "6be1a0b1e55219299935126468fe50f5b9b74656bbb940492627574dc1c77f31",
        size: 25_421_298,
        card: false,
    },
    Runtime {
        os: "windows",
        arch: "x86_64",
        url: "https://github.com/ggml-org/llama.cpp/releases/download/b12858/llama-b12858-bin-win-vulkan-x64.zip",
        sha256: "377280d58527a80449248cdacbdd556f4f92e735e3b0de375dc60adf7380f0ed",
        size: 39_435_042,
        card: true,
    },
    LINUX_X64_CPU,
    // (the card's build loads libvulkan.so.1, the graphics driver's loader: card_build_wanted checks it's there)
    Runtime {
        os: "linux",
        arch: "x86_64",
        url: "https://github.com/ggml-org/llama.cpp/releases/download/b12858/llama-b12858-bin-ubuntu-vulkan-x64.tar.gz",
        sha256: "b7ff62e5e1a005d7cd1fdd6dd3046d1f17a7dad7df65b6bb70b0a5b256cf0539",
        size: 37_436_641,
        card: true,
    },
];

/// The build for this computer, if there is one: the graphics card's where one can take the model
/// (card_build_wanted), else the processor's.
pub fn runtime() -> Option<&'static Runtime> {
    runtime_for(std::env::consts::OS, std::env::consts::ARCH, card_build_wanted())
}

pub fn runtime_for(os: &str, arch: &str, card: bool) -> Option<&'static Runtime> {
    let here = || RUNTIMES.iter().filter(move |r| r.os == os && r.arch == arch);
    here().find(|r| r.card == card).or_else(|| here().find(|r| !r.card))
}

/// The processor's build for this computer (what an older version downloaded)
pub fn cpu_runtime() -> Option<&'static Runtime> {
    runtime_for(std::env::consts::OS, std::env::consts::ARCH, false)
}

/// The Vulkan build is worth having here: Windows or Linux with Vulkan's loader (the card's driver puts
/// vulkan-1.dll or libvulkan.so.1 there) and a card with memory of its own for a model (2 GB or more, as
/// features::gpu: nvidia-smi, AMD's mem_info_vram_total, or for an AMD APU like the Steam Deck its share
/// of the system memory, features::amd_usable; a processor's graphics with a little borrowed memory isn't
/// faster). LONER_STRIKE_AI_CPU_BUILD=1 keeps the processor's build (measuring).
pub fn card_build_wanted() -> bool {
    (cfg!(windows) || cfg!(target_os = "linux"))
        && std::env::var_os("LONER_STRIKE_AI_CPU_BUILD").is_none()
        && crate::botvoice::live::card_here()
        && crate::features::gpu().is_some_and(|g| !g.apple && g.vram >= 2 * 1024 * 1024 * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_hex(s: &str, n: usize) -> bool {
        s.len() == n && s.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    }

    #[test]
    fn models_are_pinned() {
        let mut ids = std::collections::HashSet::new();
        for m in MODELS {
            assert!(ids.insert(m.id), "duplicate id {}", m.id);
            assert!(m.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'), "{}", m.id);
            assert!(is_hex(m.sha256, 64), "{} sha256", m.id);
            assert!(m.size > 100_000_000 && m.size < 4_000_000_000, "{} size", m.id);
            if m.mode == PromptMode::Trained {
                // our own models live on our mirror, one file name per version (never overwritten);
                // one not uploaded yet has no URL, and only a test build's local file offers it
                assert!(m.url != NOT_UPLOADED || m.local_env.is_some(), "{} has no URL and no local file", m.id);
                assert!([8, 9, 10].contains(&m.fmt) && m.order_p > 0.5 && m.order_p < 1.0, "{}", m.id);
                // English always; the others the plugin knows (ls_botlang.inc's codes as the app writes them)
                assert!(m.langs.first() == Some(&"en"), "{}", m.id);
                for l in m.langs {
                    assert!(["en", "de", "es", "lv", "pl", "pt-BR", "ru", "tr", "uk", "zh-CN", "fr", "it", "pt-PT", "zh-TW", "ja", "ko", "ro", "bg", "cs", "sr", "hr", "lt", "kk", "uz", "hu", "th"].contains(l), "{} {l}", m.id);
                }
                assert!(m.page.starts_with("https://huggingface.co/"), "{}", m.page);
                assert!(["Fast", "Medium", "Slower"].contains(&m.speed));
                for s in [m.name, m.good_at, m.credit] {
                    assert!(!s.is_empty() && !s.contains('!') && !s.contains('\u{2014}'), "{s}");
                }
                if m.url != NOT_UPLOADED {
                    let file = m.url.strip_prefix("https://dl.lonerstrike.com/models/").expect("mirror URL");
                    assert!(file.ends_with(".gguf") && !file.contains('/'), "{}", m.url);
                }
                continue;
            }
            // a revision, never a branch, so the file can't change under the checksum
            let rest = m.url.strip_prefix("https://huggingface.co/").expect("Hugging Face URL");
            let parts: Vec<&str> = rest.split('/').collect();
            assert_eq!(parts.len(), 5, "{}", m.url);
            assert_eq!(parts[2], "resolve", "{}", m.url);
            assert!(is_hex(parts[3], 40), "{} isn't pinned to a commit", m.url);
            assert!(parts[4].ends_with(".gguf"), "{}", m.url);
            assert!(m.page.starts_with(&format!("https://huggingface.co/{}/{}", parts[0], parts[1])));
            for s in [m.name, m.good_at, m.credit, m.speed] {
                assert!(!s.is_empty() && !s.contains('!') && !s.contains('\u{2014}'), "{s}");
            }
            assert!(["Fast", "Medium", "Slower"].contains(&m.speed));
        }
        assert!(model("llama32-1b").is_none(), "the outside test models are gone (1.1.1)");
        // Light v5, Full v6, Full v7 (never uploaded: a test build's local file only) and Full v8 (2.0.1): the older models are retired
        assert_eq!(MODELS.iter().map(|m| m.id).collect::<Vec<_>>(), vec!["loner-chatty-light-v5", "loner-chatty-full-v6", "loner-chatty-full-v7", "loner-chatty-full-v8"]);
        for (id, _) in RETIRED {
            assert!(model(id).is_none(), "{id}");
        }
        assert!(MODELS.iter().all(|m| m.mode == PromptMode::Trained && (m.uploaded() || m.id == "loner-chatty-full-v7")));
    }

    #[test]
    fn tiers_and_picks() {
        // Light always has a model (v5, on the mirror)
        let light = for_tier(Tier::Light, true).expect("an uploaded Light");
        assert!(light.uploaded() && light.tier == Tier::Light);
        assert_eq!(trained().id, "loner-chatty-light-v5");
        assert_eq!(for_tier(Tier::Full, true).map(|m| m.id), Some("loner-chatty-full-v8"));
        for m in MODELS.iter().filter(|m| m.tier == Tier::Full) {
            assert!(m.size > 1_000_000_000 && [9, 10].contains(&m.fmt), "{}", m.id);
        }
        // saved picks: a tier key, an older model id (its tier), or nothing (the fallback)
        assert_eq!(tier_of(Some("full")), Some(Tier::Full));
        assert_eq!(tier_of(Some("loner-chatty-light-v5")), Some(Tier::Light));
        // a pick saved as a retired model keeps its tier: Full -> Full v5, Light -> Light v5
        assert_eq!(tier_of(Some("loner-chatty-8")), Some(Tier::Light));
        assert_eq!(tier_of(Some("loner-chatty-light-11")), Some(Tier::Light));
        assert_eq!(tier_of(Some("loner-chatty-full-11")), Some(Tier::Full));
        assert_eq!(tier_of(Some("loner-chatty-full-12b")), Some(Tier::Full));
        assert_eq!(picked(Some("loner-chatty-full-12b")).id, "loner-chatty-full-v8");
        assert_eq!(picked(Some("loner-chatty-full-11")).id, "loner-chatty-full-v8");
        assert_eq!(tier_of(Some("loner-chatty-full-v5")), Some(Tier::Full));
        assert_eq!(picked(Some("loner-chatty-full-v5")).id, "loner-chatty-full-v8");
        assert_eq!(picked(Some("loner-chatty-8")).id, "loner-chatty-light-v5");
        assert_eq!(picked(Some("loner-chatty-light-11")).id, "loner-chatty-light-v5");
        assert_eq!(tier_of(Some("llama32-1b")), None);
        assert_eq!(tier_of(None), None);
        assert_eq!(picked(Some("light")).tier, Tier::Light);
        // Full not offered: its pick falls back to Light's model
        if for_tier(Tier::Full, false).is_none() {
            assert_eq!(picked(Some("full")).tier, Tier::Light);
            assert_eq!(tiers(false), vec![Tier::Light]);
        }
    }

    /// A 2.0.0 player with Full v6 downloaded: v6 runs until v8 is here, then v8, and v6 is superseded; Light,
    /// with one model, is never affected
    #[test]
    fn the_newest_downloaded_model_of_the_tier_runs() {
        let id = |m: Option<&'static Model>| m.map(|m| m.id);
        let full = model("loner-chatty-full-v8").unwrap();
        let light = model("loner-chatty-light-v5").unwrap();
        let v6 = model("loner-chatty-full-v6").unwrap();
        let only = |ids: &'static [&'static str]| move |m: &Model| ids.contains(&m.id);
        // a pick of Full means v8 (saved as "full", as v6's id, or as a retired Full)
        for saved in ["full", "loner-chatty-full-v6", "loner-chatty-full-v5"] {
            assert_eq!(picked(Some(saved)).id, full.id, "{saved}");
        }
        // only v6 here: v6 runs (its own layout, gate and languages)
        let r = runnable(full, &only(&["loner-chatty-full-v6"])).unwrap();
        assert_eq!(r.id, v6.id);
        assert_eq!((r.fmt, r.order_p, r.langs.len()), (10, 0.8, 8));
        assert!(!superseded(v6, &only(&["loner-chatty-full-v6"])));
        // v8 here too: v8 runs, v6 is superseded (its file can go), v8 isn't
        assert_eq!(id(runnable(full, &only(&["loner-chatty-full-v6", "loner-chatty-full-v8"]))), Some(full.id));
        assert!(superseded(v6, &only(&["loner-chatty-full-v6", "loner-chatty-full-v8"])));
        assert!(!superseded(full, &only(&["loner-chatty-full-v6", "loner-chatty-full-v8"])));
        // only v8: v8
        assert_eq!(id(runnable(full, &only(&["loner-chatty-full-v8"]))), Some(full.id));
        // nothing of Full here: nothing runs Full (Light being here doesn't stand in for it)
        assert_eq!(id(runnable(full, &only(&["loner-chatty-light-v5"]))), None);
        assert_eq!(id(runnable(full, &only(&[]))), None);
        // Light: itself or nothing, whatever Full has
        assert_eq!(id(runnable(light, &only(&["loner-chatty-light-v5", "loner-chatty-full-v6"]))), Some(light.id));
        assert_eq!(id(runnable(light, &only(&["loner-chatty-full-v6", "loner-chatty-full-v8"]))), None);
        assert!(!superseded(light, &only(&["loner-chatty-light-v5", "loner-chatty-full-v6", "loner-chatty-full-v8"])));
        // an older model never stands in for a newer one's tier the other way round
        assert_eq!(id(runnable(v6, &only(&["loner-chatty-full-v8"]))), None);
    }

    #[test]
    fn recommendation_by_hardware() {
        const GB: u64 = 1024 * 1024 * 1024;
        let m = |cores, gb: u64| Machine { cores, ram: gb * GB };
        assert_eq!(m(16, 16).recommended(), Tier::Full);
        assert_eq!(m(32, 64).recommended(), Tier::Full);
        assert_eq!(Machine { cores: 16, ram: 16 * GB - 300 * 1024 * 1024 }.recommended(), Tier::Full, "16 GB as reported");
        assert_eq!(m(12, 32).recommended(), Tier::Light);
        assert_eq!(m(16, 8).recommended(), Tier::Light);
        assert_eq!(m(8, 16).recommended(), Tier::Light);
        // Full below its minimum: still allowed, with the slow note
        assert!(!m(12, 16).slow_for(Tier::Full));
        assert!(m(8, 32).slow_for(Tier::Full));
        assert!(m(16, 8).slow_for(Tier::Full));
        assert!(!m(4, 8).slow_for(Tier::Light));
        // memory unknown: cores decide
        assert_eq!(Machine { cores: 16, ram: 0 }.recommended(), Tier::Full);
    }

    #[test]
    fn local_test_files() {
        let d = std::env::temp_dir().join(format!("ls-ai-local-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("models")).unwrap();
        assert!(local_gguf(&d, "x").is_none());
        // a single .gguf in models/ (a copy of the app's own folder)
        std::fs::write(d.join("models").join("loner-chatty-8.gguf"), b"x").unwrap();
        assert_eq!(local_gguf(&d, "x"), Some(d.join("models").join("loner-chatty-8.gguf")));
        // its own name wins over others
        std::fs::write(d.join("models").join("other.gguf"), b"x").unwrap();
        assert!(local_gguf(&d, "x").is_none(), "two files and neither named: none");
        std::fs::write(d.join("x.gguf"), b"x").unwrap();
        assert_eq!(local_gguf(&d, "x"), Some(d.join("x.gguf")));
        // a file named straight
        assert_eq!(local_gguf(&d.join("models").join("other.gguf"), "x"), Some(d.join("models").join("other.gguf")));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn runtimes_are_pinned() {
        for r in RUNTIMES {
            assert!(is_hex(r.sha256, 64));
            assert!(r.url.starts_with(&format!("https://github.com/ggml-org/llama.cpp/releases/download/{LLAMA_CPP_TAG}/llama-{LLAMA_CPP_TAG}-bin-")), "{}", r.url);
        }
        for (os, arch) in [("macos", "aarch64"), ("macos", "x86_64"), ("windows", "x86_64"), ("linux", "x86_64")] {
            assert!(RUNTIMES.iter().any(|r| r.os == os && r.arch == arch && !r.card), "{os} {arch}");
        }
        // one build per place: (os, arch, card) never twice
        let mut seen = std::collections::HashSet::new();
        for r in RUNTIMES {
            assert!(seen.insert((r.os, r.arch, r.card)), "{} {} {}", r.os, r.arch, r.card);
            assert!(r.size > 5_000_000 && r.size < 100_000_000, "{}", r.url);
        }
        // a card's build on Windows and Linux (a Mac's has Metal); asked for elsewhere, the processor's
        assert!(runtime_for("windows", "x86_64", true).unwrap().url.ends_with("-bin-win-vulkan-x64.zip"));
        assert!(runtime_for("windows", "x86_64", false).unwrap().url.ends_with("-bin-win-cpu-x64.zip"));
        assert!(!runtime_for("macos", "aarch64", true).unwrap().card);
        assert!(RUNTIMES.iter().filter(|r| r.card).all(|r| r.os == "windows" || r.os == "linux"));
        // Linux: the Ubuntu builds (a .tar.gz the app untars), Vulkan for a card, else the processor's
        let vk = runtime_for("linux", "x86_64", true).unwrap();
        assert!(vk.card && vk.url.ends_with("-bin-ubuntu-vulkan-x64.tar.gz") && vk.size == 37_436_641);
        assert_eq!(vk.sha256, "b7ff62e5e1a005d7cd1fdd6dd3046d1f17a7dad7df65b6bb70b0a5b256cf0539");
        let cpu = runtime_for("linux", "x86_64", false).unwrap();
        assert!(!cpu.card && cpu.url.ends_with("-bin-ubuntu-x64.tar.gz") && cpu.size == 23_598_475);
        assert_eq!(cpu.sha256, "ad3157ecc1cc5be078d3b3928b425bd57dfea1b180e5788cc11bf3571aa9ece6");
        // (the same file a Linux server downloads: one pin for both)
        assert_eq!(cpu.url, LINUX_X64_CPU.url);
        // no Linux build for an ARM computer yet (the app isn't built for one either)
        assert!(runtime_for("linux", "aarch64", false).is_none() && runtime_for("linux", "aarch64", true).is_none());
    }

    /// The build this computer gets: a Linux or Windows computer without a usable card (no Vulkan loader,
    /// or no card with 2 GB of its own, like the test VMs and the Steam Deck) the processor's
    #[test]
    fn this_computers_build() {
        let here = runtime();
        if cfg!(any(windows, target_os = "macos")) || cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            let r = here.expect("a build for this computer");
            assert_eq!(r.os, std::env::consts::OS);
            assert_eq!(r.card, card_build_wanted() && cfg!(any(windows, target_os = "linux")));
        }
        assert!(cpu_runtime().map_or(true, |r| !r.card));
        // (forced to the processor's, for measuring)
        if std::env::var_os("LONER_STRIKE_AI_CPU_BUILD").is_some() {
            assert!(!card_build_wanted());
        }
        #[cfg(target_os = "linux")]
        {
            let card = crate::features::gpu().is_some_and(|g| g.vram >= 2 * 1024 * 1024 * 1024);
            if !card {
                assert!(!card_build_wanted() && !here.unwrap().card, "no card with memory of its own: the processor's build");
            }
        }
    }
}
