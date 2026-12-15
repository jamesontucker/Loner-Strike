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
    tauri_build::build()
}
