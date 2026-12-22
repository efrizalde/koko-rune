//! Stages the bundled kokod payload for `include_bytes!`
//! (src/bundle.rs). CI builds kokod from the pinned v1 rev
//! and sets `KOKOD_BUNDLE_PATH` to the binary; without it
//! (dev builds) the payload is empty and the app needs
//! `KOKO_RUNE_KOKOD` or a remote `KOKO_URL`/`KOKO_TOKEN`.
//! A set-but-missing path is a hard error: a packaged build
//! must never silently ship without its daemon.

use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-env-changed=KOKOD_BUNDLE_PATH");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_default()).join("kokod.payload");
    match std::env::var_os("KOKOD_BUNDLE_PATH").filter(|v| !v.is_empty()) {
        Some(path) => {
            println!("cargo:rerun-if-changed={}", PathBuf::from(&path).display());
            std::fs::copy(&path, &out)?;
        }
        None => std::fs::write(&out, [])?,
    }
    Ok(())
}
