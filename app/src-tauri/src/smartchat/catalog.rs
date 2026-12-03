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
}

pub const MODELS: &[Model] = &[
    Model {
        id: "loner-chatty-8",
        name: "Loner-Strike Conversation",
        size: 547_308_064,
        speed: "Fast",
        good_at: "Made for this game: knows each bot's facts and takes odd-worded orders.",
        credit: "Loner-Strike's fine-tune (run 8) of Qwen3.5 0.8B by Alibaba Cloud, Apache 2.0.",
        page: "https://huggingface.co/Qwen/Qwen3.5-0.8B",
        url: "https://dl.lonerstrike.com/models/loner-chatty-run8-dpo-Q4_K_M.gguf",
        sha256: "08d7a643d1499bfa5856c92cdd0ab3098b024d0ca0becae6c2664708c6a47f61",
        mode: PromptMode::Trained,
    },
];

pub fn model(id: &str) -> Option<&'static Model> {
    MODELS.iter().find(|m| m.id == id)
}

/// Loner-Strike's own model: the one used when the saved pick isn't in the list any more
/// (the outside test models, removed in 1.1.1).
pub fn trained() -> &'static Model {
    MODELS.iter().find(|m| m.mode == PromptMode::Trained).expect("a trained model in the catalog")
}

/// The model a saved pick means now: that one if it's still listed, else our own.
pub fn picked(id: Option<&str>) -> &'static Model {
    id.and_then(model).unwrap_or_else(trained)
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
}

pub const RUNTIMES: &[Runtime] = &[
    Runtime {
        os: "macos",
        arch: "aarch64",
        url: "https://github.com/ggml-org/llama.cpp/releases/download/b12858/llama-b12858-bin-macos-arm64.tar.gz",
        sha256: "dcbce69c616b9638b6bd0b2eb256567cce633d926497f96a790d6505e515f99c",
        size: 16_968_191,
    },
    Runtime {
        os: "macos",
        arch: "x86_64",
        url: "https://github.com/ggml-org/llama.cpp/releases/download/b12858/llama-b12858-bin-macos-x64.tar.gz",
        sha256: "06adcb26fd8addd4de9f1e107019edd00b1f75c3801a0ed4fc5418e1aa81e88e",
        size: 12_700_231,
    },
    Runtime {
        os: "windows",
        arch: "x86_64",
        url: "https://github.com/ggml-org/llama.cpp/releases/download/b12858/llama-b12858-bin-win-cpu-x64.zip",
        sha256: "6be1a0b1e55219299935126468fe50f5b9b74656bbb940492627574dc1c77f31",
        size: 25_421_298,
    },
];

/// The build for this computer, if there is one.
pub fn runtime() -> Option<&'static Runtime> {
    RUNTIMES.iter().find(|r| r.os == std::env::consts::OS && r.arch == std::env::consts::ARCH)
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
                // our own models live on our mirror, one file name per version (never overwritten)
                let file = m.url.strip_prefix("https://dl.lonerstrike.com/models/").expect("mirror URL");
                assert!(file.ends_with(".gguf") && !file.contains('/'), "{}", m.url);
                assert!(m.page.starts_with("https://huggingface.co/"), "{}", m.page);
                assert!(["Fast", "Medium", "Slower"].contains(&m.speed));
                for s in [m.name, m.good_at, m.credit] {
                    assert!(!s.is_empty() && !s.contains('!') && !s.contains('\u{2014}'), "{s}");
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
        assert!(model("loner-chatty-8").is_some_and(|m| m.mode == PromptMode::Trained));
    }

    #[test]
    fn runtimes_are_pinned() {
        for r in RUNTIMES {
            assert!(is_hex(r.sha256, 64));
            assert!(r.url.starts_with(&format!("https://github.com/ggml-org/llama.cpp/releases/download/{LLAMA_CPP_TAG}/llama-{LLAMA_CPP_TAG}-bin-")), "{}", r.url);
        }
        for (os, arch) in [("macos", "aarch64"), ("macos", "x86_64"), ("windows", "x86_64")] {
            assert!(RUNTIMES.iter().any(|r| r.os == os && r.arch == arch), "{os} {arch}");
        }
    }
}
