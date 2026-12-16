// (shared with the app's tests, which check what the Linux bundle ships: shippedgz.rs)
#[path = "src/shippedgz.rs"]
mod shippedgz;

fn main() {
    // the Linux bundle carries the programs it sends to Linux servers gzipped
    // (tauri.linux.conf.json: the AppImage's packager rewrites bundled programs, which would
    // break their checksums; sys::read_shipped unpacks them)
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        for (dir, name) in shippedgz::GZIPPED {
            let src = shippedgz::gzip_program(std::path::Path::new(dir), name);
            println!("cargo:rerun-if-changed={}", src.display());
        }
    }
    shipped_configs();
    // The Windows exe's version info says who makes it (CompanyName). tauri-build takes that from bundle >
    // publisher, but the NSIS installer also names its registry folder after the publisher (HKCU\Software\
    // <publisher>\Loner-Strike, where it keeps the install folder): every installer since 0.1 wrote that as
    // "lonerstrike", and an upgrade from 1.1.0 finds the old install there. So the publisher stays unset in
    // tauri.conf.json (the bundler's "lonerstrike"), and only this build script's own copy of the config gets
    // the maker's name, for the exe's version info (TAURI_CONFIG is merged in by tauri-build; the app's own
    // embedded config and the installer don't see it).
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut merge: serde_json::Value = std::env::var("TAURI_CONFIG").ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_else(|| serde_json::json!({}));
        if !merge.is_object() {
            merge = serde_json::json!({});
        }
        if !merge["bundle"].is_object() {
            merge["bundle"] = serde_json::json!({});
        }
        merge["bundle"]["publisher"] = serde_json::json!("Nanoshrine Interactive LLC");
        std::env::set_var("TAURI_CONFIG", merge.to_string());
    }
    tauri_build::build()
}

// The game config files this build ships (plugins/configs/gamemodes, as the bundle copies it): setup only
// lays these into a game. A file an older version shipped and left behind in the install folder (an NSIS
// upgrade doesn't remove what the new version no longer has) isn't carried into the game again.
fn shipped_configs() {
    let root = std::path::Path::new("../../plugins/configs/gamemodes");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut out = Vec::new();
    fn walk(d: &std::path::Path, root: &std::path::Path, out: &mut Vec<String>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                println!("cargo:rerun-if-changed={}", p.display());
                walk(&p, root, out);
            } else if p.file_name().and_then(|n| n.to_str()) != Some(".DS_Store") {
                if let Ok(rel) = p.strip_prefix(root) {
                    out.push(rel.to_string_lossy().replace('\\', "/"));
                }
            }
        }
    }
    walk(root, root, &mut out);
    out.sort();
    let body = format!("pub const SHIPPED_CONFIGS: &[&str] = &{:?};\n", out);
    let dest = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("shipped_configs.rs");
    std::fs::write(dest, body).unwrap();
}
