//! The programs the Linux bundle carries for Linux servers, gzipped (build.rs includes this file).
//! The AppImage's packager (linuxdeploy) rewrites every ELF program it bundles, which would break
//! their checksums (voice::shipped, control::agent::shipped refuse them: B2 on the c12 Linux
//! build); a .gz isn't touched, and sys::read_shipped unpacks it. tauri.linux.conf.json ships
//! only the .gz and .sha256 of each.

use std::io::Write;
use std::path::Path;

/// (folder under app/src-tauri, program) for every program the Linux bundle carries gzipped
pub const GZIPPED: &[(&str, &str)] = &[
    ("resources/linux/ls-control", "ls-control"),
    ("resources/linux/ls-voice", "ls-voice"),
    ("resources/linux/ls-intent", "ls-intent"),
    // (bot voices' live lines for Linux servers: ls-tts and its graphics card build, in one folder)
    ("resources/linux/ls-tts", "ls-tts"),
    ("resources/linux/ls-tts", "ls-tts-vk"),
];

/// <dir>/<name>.gz from <dir>/<name> when that's newer; without the program (a checkout that
/// hasn't built it: scripts/build-server-agent.sh, build-voice-agent.sh, build-tts-agent.sh) an
/// empty .gz and .sha256, which the app reports as the program not being included, so the build
/// still works. Returns the program's path, for cargo:rerun-if-changed.
pub fn gzip_program(dir: &Path, name: &str) -> std::path::PathBuf {
    let src = dir.join(name);
    let gz = dir.join(format!("{name}.gz"));
    let sum = dir.join(format!("{name}.sha256"));
    let _ = std::fs::create_dir_all(dir);
    let stale = |a: &Path, b: &Path| match (a.metadata().and_then(|m| m.modified()), b.metadata().and_then(|m| m.modified())) {
        (Ok(a), Ok(b)) => a > b,
        (Ok(_), Err(_)) => true,
        _ => false,
    };
    if src.is_file() && !stale(&src, &gz) {
        return src;
    }
    if !src.is_file() && gz.is_file() {
        return src;
    }
    let data = std::fs::read(&src).unwrap_or_default();
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    e.write_all(&data).expect("gzip");
    std::fs::write(&gz, e.finish().expect("gzip")).expect("writing the .gz");
    if !sum.is_file() {
        std::fs::write(&sum, "").expect("writing the .sha256");
    }
    src
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// The bundle's resources on Linux: tauri.conf.json's with tauri.linux.conf.json merged in
    /// as Tauri merges it (a JSON merge patch: null takes an entry out)
    fn linux_resources(linux_conf: &str) -> Vec<(String, String)> {
        let base: Value = serde_json::from_str(&std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json")).unwrap()).unwrap();
        let linux: Value = serde_json::from_str(linux_conf).unwrap();
        let mut map = base["bundle"]["resources"].as_object().unwrap().clone();
        for (k, v) in linux["bundle"]["resources"].as_object().unwrap() {
            if v.is_null() {
                map.remove(k);
            } else {
                map.insert(k.clone(), v.clone());
            }
        }
        map.into_iter().map(|(k, v)| (k, v.as_str().unwrap().to_string())).collect()
    }

    fn copy_dir(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap().flatten() {
            if e.path().is_dir() {
                copy_dir(&e.path(), &to.join(e.file_name()));
            } else {
                std::fs::copy(e.path(), to.join(e.file_name())).unwrap();
            }
        }
    }

    fn sha(b: &[u8]) -> String {
        use sha2::Digest;
        sha2::Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
    }

    /// Builds the Linux bundle's resources from programs as the release builds them (each with
    /// its .sha256), gzips as build.rs does, rewrites every ELF in the bundle as the AppImage's
    /// packager does, and asks for each program as a Linux server setup does. Ok(()) when every
    /// one passes its checksum, else the first that doesn't.
    fn bundle_then_ship(root: &Path, linux_conf: &str) -> Result<(), String> {
        let _ = std::fs::remove_dir_all(root);
        let src = root.join("src");
        let programs = [
            "resources/linux/ls-control/ls-control",
            "resources/linux/ls-voice/ls-voice",
            "resources/linux/ls-intent/ls-intent",
            "resources/linux/ls-tts/ls-tts",
            "resources/linux/ls-tts/ls-tts-vk",
            "resources/linux/7zip/7zzs",
        ];
        for p in programs {
            let f = src.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            let body = [b"\x7fELF\x02\x01\x01".as_slice(), p.as_bytes(), &[0u8; 64]].concat();
            std::fs::write(&f, &body).unwrap();
            if !p.contains("7zip") {
                std::fs::write(f.with_file_name(format!("{}.sha256", f.file_name().unwrap().to_string_lossy())), format!("{}  {}\n", sha(&body), f.file_name().unwrap().to_string_lossy())).unwrap();
            }
        }
        for (dir, name) in GZIPPED {
            gzip_program(&src.join(dir), name);
        }
        // the bundle's resources folder
        let res = root.join("bundle");
        for (from, to) in linux_resources(linux_conf).iter().filter(|(f, _)| f.starts_with("resources/linux/")) {
            let f = src.join(from);
            if from.ends_with('/') {
                copy_dir(&f, &res.join(to));
            } else {
                std::fs::create_dir_all(res.join(to).parent().unwrap()).unwrap();
                std::fs::copy(&f, res.join(to)).unwrap();
            }
        }
        // linuxdeploy: every ELF it finds is rewritten (its RPATH set, stripped)
        fn rewrite(d: &Path) {
            for e in std::fs::read_dir(d).unwrap().flatten() {
                if e.path().is_dir() {
                    rewrite(&e.path());
                } else if std::fs::read(e.path()).unwrap().starts_with(b"\x7fELF") {
                    let mut b = std::fs::read(e.path()).unwrap();
                    b.extend_from_slice(b"\0rpath=$ORIGIN/../lib");
                    std::fs::write(e.path(), b).unwrap();
                }
            }
        }
        rewrite(&res);
        crate::control::agent::shipped(&res).map_err(|e| format!("ls-control: {e}"))?;
        crate::voice::shipped(&res, "linux/ls-voice/ls-voice").map_err(|e| format!("ls-voice: {e}"))?;
        crate::voice::shipped(&res, "linux/ls-intent/ls-intent").map_err(|e| format!("ls-intent: {e}"))?;
        crate::voice::shipped(&res, "linux/ls-tts/ls-tts").map_err(|e| format!("ls-tts: {e}"))?;
        crate::voice::shipped(&res, "linux/ls-tts/ls-tts-vk").map_err(|e| format!("ls-tts-vk: {e}"))?;
        // and 7-Zip still comes as a program it runs (it isn't checked, only run)
        assert!(res.join("linux/7zip/7zzs").is_file());
        Ok(())
    }

    /// B2 (c12 Linux build): the AppImage's ls-tts and ls-tts-vk no longer matched their
    /// .sha256, so live lines for a Linux server failed with "doesn't match its checksum". Every
    /// program sent to a Linux server now passes its checksum after the packager has been
    /// through the bundle; the config from before the fix fails it.
    #[test]
    fn b2_linux_bundle_programs_pass_their_checksums_after_the_appimage_packager() {
        let root = std::env::temp_dir().join(format!("ls-b2-{}", std::process::id()));
        let now = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.linux.conf.json")).unwrap();
        bundle_then_ship(&root, &now).unwrap();
        // the c12 build's config: ls-tts shipped raw
        let before: Value = {
            let mut v: Value = serde_json::from_str(&now).unwrap();
            let r = v["bundle"]["resources"].as_object_mut().unwrap();
            r.retain(|k, _| !k.starts_with("resources/linux/ls-tts/"));
            v
        };
        let err = bundle_then_ship(&root, &before.to_string()).unwrap_err();
        assert!(err.starts_with("ls-tts:") && err.contains("checksum"), "{err}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Every program folder the bundle would ship raw on Linux is one build.rs gzips, and every
    /// gzipped one ships as its .gz and .sha256 only (a program added later can't slip by)
    #[test]
    fn linux_bundle_ships_no_server_program_raw() {
        let conf = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.linux.conf.json")).unwrap();
        let res = linux_resources(&conf);
        for (dir, name) in GZIPPED {
            assert!(!res.iter().any(|(f, _)| f == &format!("{dir}/") || f == &format!("{dir}/{name}")), "{dir}/{name} shipped raw");
            for ext in ["gz", "sha256"] {
                let from = format!("{dir}/{name}.{ext}");
                let to = format!("{}/{name}.{ext}", dir.trim_start_matches("resources/"));
                assert!(res.contains(&(from.clone(), to)), "{from} not shipped");
            }
        }
        let gz_dirs: Vec<String> = GZIPPED.iter().map(|(d, _)| format!("{d}/")).collect();
        for (from, _) in res.iter().filter(|(f, _)| f.starts_with("resources/linux/") && f.ends_with('/')) {
            assert!(from == "resources/linux/7zip/" || !gz_dirs.contains(from), "{from} shipped as a folder");
        }
    }

    /// The release's Linux job (c13 Arch bench, A1/A2): the AppImage packager needs the Vulkan loader on the
    /// runner to take the graphics card builds, the libstdc++ check covers every Linux helper the app ships,
    /// and the AUR package keeps the release's programs as built (makepkg strips them otherwise)
    #[test]
    fn linux_release_job_and_aur_package() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let yml = std::fs::read_to_string(root.join(".github/workflows/release.yml")).unwrap();
        let apt = yml.lines().find(|l| l.contains("apt-get install") && l.contains("libwebkit2gtk-4.1-dev")).expect("the Linux build tools step");
        assert!(apt.split_whitespace().any(|w| w == "libvulkan1"), "the Linux build tools don't install libvulkan1: {apt}");
        let lines: Vec<&str> = yml.lines().collect();
        let at = lines.iter().position(|l| l.contains("readelf -d \"$B/ls-$p-x86_64-unknown-linux-gnu\"")).expect("the libstdc++ check");
        let check = lines[at - 1].trim();
        let checked: Vec<&str> = check.trim_start_matches("for p in ").trim_end_matches("; do").split_whitespace().collect();
        for p in ["voice", "voice-vk", "intent", "intent-vk", "tts", "tts-vk"] {
            assert!(yml.contains(&format!("binaries/ls-{p}\"")), "ls-{p} isn't one of the release's programs");
            assert!(checked.contains(&p), "the libstdc++ check skips ls-{p}: {check}");
        }
        let pkg = std::fs::read_to_string(root.join("packaging/aur/PKGBUILD")).unwrap();
        let opts = pkg.lines().find(|l| l.starts_with("options=")).expect("PKGBUILD options");
        assert!(opts.contains("'!strip'") && opts.contains("'!debug'"), "{opts}");
    }
}
