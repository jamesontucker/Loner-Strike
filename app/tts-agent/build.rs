//! Builds qwentts.cpp (MIT, ggml port of Qwen3-TTS) into ls-tts.
//!
//! The source is fetched by git at pinned commits (qwentts.cpp and its ggml fork, which carries the
//! codec's two extra ops), so the commit hash checks what's built. QWENTTS_DIR names a local checkout
//! instead (its ggml/ inside), for working offline. One change is made to it: a custom_voice model may
//! take a speaker fingerprint in place of a named speaker (`patch_custom_voice_fingerprint`), which is
//! how every Loner-Strike voice speaks; that change is small enough to be checked text for text here.
//!
//! Features: `vulkan` (GGML_VULKAN: needs the Vulkan SDK's glslc and the loader's library) and `metal`
//! (GGML_METAL, the shaders built into the program). Without either it's the processor build.
//! GGML_NATIVE (env) is OFF unless set: a fixed baseline (AVX2 on x86), not the build machine's CPU.

use std::path::{Path, PathBuf};
use std::process::Command;

const QWENTTS_REPO: &str = "https://github.com/ServeurpersoCom/qwentts.cpp";
const QWENTTS_COMMIT: &str = "2edb35f87b709a070b2d5379f77e5c52a1daa585";
const GGML_REPO: &str = "https://github.com/ServeurpersoCom/ggml";
const GGML_COMMIT: &str = "ef4555b7aede4467a5de803b103615e0a5f30dd8";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=QWENTTS_DIR");
    println!("cargo:rerun-if-env-changed=GGML_NATIVE");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let src = match std::env::var_os("QWENTTS_DIR") {
        Some(d) => PathBuf::from(d),
        None => {
            let d = out.join("qwentts");
            fetch(QWENTTS_REPO, QWENTTS_COMMIT, &d);
            fetch(GGML_REPO, GGML_COMMIT, &d.join("ggml"));
            d
        }
    };
    patch_custom_voice_fingerprint(&src.join("src").join("qwen.cpp"));

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let vulkan = std::env::var_os("CARGO_FEATURE_VULKAN").is_some();
    let metal = std::env::var_os("CARGO_FEATURE_METAL").is_some();
    let on = |b: bool| if b { "ON" } else { "OFF" };
    let native = std::env::var("GGML_NATIVE").map(|v| v == "ON" || v == "1").unwrap_or(false);

    let mut c = cmake::Config::new(&src);
    c.profile("Release")
        .build_target("qwen-core")
        .define("BUILD_SHARED_LIBS", "OFF")
        .define("GGML_NATIVE", on(native))
        .define("GGML_OPENMP", "OFF")
        .define("GGML_BLAS", "OFF")
        .define("GGML_CCACHE", "OFF")
        .define("GGML_VULKAN", on(vulkan))
        .define("GGML_METAL", on(metal))
        .define("GGML_METAL_EMBED_LIBRARY", on(metal))
        .define("GGML_CUDA", "OFF");
    if msvc {
        // (the cmake crate fills CMAKE_<LANG>_FLAGS_RELEASE without /O2 for MSVC: ggml would be built
        // unoptimised; and the C runtime is linked in, like ls-intent's, so no Visual C++ redistributable)
        let crt = if std::env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default().contains("crt-static") { "MultiThreaded" } else { "MultiThreadedDLL" };
        c.define("CMAKE_MSVC_RUNTIME_LIBRARY", crt)
            .define("CMAKE_POLICY_DEFAULT_CMP0091", "NEW")
            .define("CMAKE_C_FLAGS_RELEASE", "/O2 /Ob2 /DNDEBUG")
            .define("CMAKE_CXX_FLAGS_RELEASE", "/O2 /Ob2 /DNDEBUG");
    }
    if target_os == "macos" {
        // (each half of the universal build for its own processor: ggml picks its CPU code by this, not
        // by the machine building it)
        let arch = if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("aarch64") { "arm64" } else { "x86_64" };
        c.define("CMAKE_OSX_ARCHITECTURES", arch);
    }
    if target_os == "linux" {
        // (the link with Rust's code is position independent)
        c.define("CMAKE_POSITION_INDEPENDENT_CODE", "ON");
    }
    let dst = c.build();

    // the static libraries it made, wherever the generator put them
    let build = dst.join("build");
    let mut libs = Vec::new();
    find_libs(&build, &mut libs);
    let mut dirs: Vec<PathBuf> = libs.iter().filter_map(|(_, p)| p.parent().map(Path::to_path_buf)).collect();
    dirs.sort();
    dirs.dedup();
    for d in dirs {
        println!("cargo:rustc-link-search=native={}", d.display());
    }
    // (in the order a one-pass linker needs: users before what they use)
    for name in ["qwen-core", "ggml", "ggml-cpu", "ggml-vulkan", "ggml-metal", "ggml-base"] {
        if libs.iter().any(|(n, _)| n == name) {
            println!("cargo:rustc-link-lib=static={name}");
        } else if name != "ggml-vulkan" && name != "ggml-metal" {
            panic!("qwentts.cpp's build made no {name} library (looked in {})", build.display());
        }
    }
    if vulkan && !libs.iter().any(|(n, _)| n == "ggml-vulkan") {
        panic!("the vulkan feature is on but ggml-vulkan wasn't built");
    }
    if metal && !libs.iter().any(|(n, _)| n == "ggml-metal") {
        panic!("the metal feature is on but ggml-metal wasn't built");
    }
    match target_os.as_str() {
        "macos" => {
            println!("cargo:rustc-link-lib=dylib=c++");
            println!("cargo:rustc-link-lib=framework=Foundation");
            println!("cargo:rustc-link-lib=framework=Accelerate");
            if metal {
                println!("cargo:rustc-link-lib=framework=Metal");
                println!("cargo:rustc-link-lib=framework=MetalKit");
            }
        }
        "linux" => {
            // (the C++ runtime linked in where the toolchain has its static library: the program then
            // runs on any desktop new enough for the AppImage, whatever libstdc++ it carries)
            let a = Command::new("c++").arg("-print-file-name=libstdc++.a").output().ok().map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()));
            match a.filter(|p| p.is_absolute() && p.is_file()) {
                Some(p) => {
                    println!("cargo:rustc-link-search=native={}", p.parent().unwrap().display());
                    println!("cargo:rustc-link-lib=static=stdc++");
                }
                None => println!("cargo:rustc-link-lib=dylib=stdc++"),
            }
            println!("cargo:rustc-link-lib=dylib=pthread");
            println!("cargo:rustc-link-lib=dylib=dl");
            println!("cargo:rustc-link-lib=dylib=m");
            if vulkan {
                println!("cargo:rustc-link-lib=dylib=vulkan");
            }
        }
        "windows" => {
            if vulkan {
                // (the loader's import library from the SDK; vulkan-1.dll comes with the card's driver)
                if let Some(sdk) = std::env::var_os("VULKAN_SDK") {
                    println!("cargo:rustc-link-search=native={}", PathBuf::from(sdk).join("Lib").display());
                }
                println!("cargo:rustc-link-lib=dylib=vulkan-1");
            }
            println!("cargo:rustc-link-lib=dylib=advapi32");
        }
        _ => {}
    }
}

/// `dir` holding `commit` of `repo` (fetched shallow, by its hash; an existing clone at it is kept).
fn fetch(repo: &str, commit: &str, dir: &Path) {
    let at = |d: &Path| {
        Command::new("git").arg("-C").arg(d).args(["rev-parse", "HEAD"]).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    if dir.join(".git").exists() && at(dir).as_deref() == Some(commit) {
        return;
    }
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    let git = |args: &[&str]| {
        let ok = Command::new("git").arg("-C").arg(dir).args(args).status().map(|s| s.success()).unwrap_or(false);
        assert!(ok, "git {} failed in {} (is git installed and the network up? QWENTTS_DIR names a local checkout instead)", args.join(" "), dir.display());
    };
    git(&["init", "-q"]);
    git(&["fetch", "-q", "--depth", "1", repo, commit]);
    git(&["-c", "advice.detachedHead=false", "checkout", "-q", "FETCH_HEAD"]);
    assert_eq!(at(dir).as_deref(), Some(commit), "{repo} isn't at {commit}");
}

/// qt_synthesize lets a custom_voice model take a speaker fingerprint (ref_spk_emb, no reference
/// audio, codes or transcript) in place of a named speaker: the fingerprint fills the speaker slot the
/// way a named speaker's codec row does (the prompt builder already handles it; only the mode checks
/// refused it). That's the Python reference's generate(voice_clone_prompt=x-vector) on CustomVoice.
fn patch_custom_voice_fingerprint(path: &Path) {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let marker = "const bool cv_spk_emb";
    if text.contains(marker) {
        return;
    }
    let edits = [
        (
            "    if (mt == \"custom_voice\" && !params->speaker) {\n        qt_set_error(\"custom_voice models require --speaker\");",
            "    const bool has_lat_spk   = params->ref_spk_emb && params->ref_spk_dim > 0;\n    const bool has_lat_codes = params->ref_codes && params->ref_T > 0;\n    // (Loner-Strike: custom_voice with a speaker fingerprint in place of a named speaker)\n    const bool cv_spk_emb    = mt == \"custom_voice\" && has_lat_spk && !has_lat_codes && !params->ref_audio_24k && !params->ref_text;\n    if (mt == \"custom_voice\" && !params->speaker && !cv_spk_emb) {\n        qt_set_error(\"custom_voice models require --speaker (or --ref-spk)\");",
        ),
        (
            "    const bool has_lat_spk   = params->ref_spk_emb && params->ref_spk_dim > 0;\n    const bool has_lat_codes = params->ref_codes && params->ref_T > 0;\n\n    if ((params->ref_audio_24k || has_lat_spk) && mt != \"base\") {",
            "    if ((params->ref_audio_24k || has_lat_spk) && mt != \"base\" && !cv_spk_emb) {",
        ),
    ];
    let mut t = text.replace("\r\n", "\n");
    for (old, new) in edits {
        assert_eq!(t.matches(old).count(), 1, "qwentts.cpp's qwen.cpp changed: the custom_voice fingerprint change no longer fits ({})", path.display());
        t = t.replacen(old, new, 1);
    }
    std::fs::write(path, t).unwrap();
}

/// (name, path) of every static library under `dir` ("ggml-base.lib", "libggml-base.a" -> "ggml-base")
fn find_libs(dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            find_libs(&p, out);
            continue;
        }
        let f = e.file_name().to_string_lossy().to_string();
        let name = f.strip_suffix(".lib").or_else(|| f.strip_prefix("lib").and_then(|x| x.strip_suffix(".a")));
        if let Some(n) = name {
            if !out.iter().any(|(m, _)| m == n) {
                out.push((n.to_string(), p));
            }
        }
    }
}
