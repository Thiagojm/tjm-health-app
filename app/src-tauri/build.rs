//! Tauri requires the validator sidecar (`bundle.externalBin`) to exist at
//! build time. `scripts/sidecar.mjs` puts the real binary there before
//! `tauri build`; for other builds (tests, `tauri dev`) an empty placeholder
//! is written, which the app ignores at run time.

use std::path::Path;

fn main() {
    let target = std::env::var("TARGET").unwrap();
    let ext = if target.contains("windows") {
        ".exe"
    } else {
        ""
    };
    let sidecar = format!("binaries/hr-validate-sidecar-{target}{ext}");
    let path = Path::new(&sidecar);
    let empty = std::fs::metadata(path).map_or(true, |m| m.len() == 0);
    if empty {
        if std::env::var("TAURI_ENV_PLATFORM").is_ok()
            && std::env::var("PROFILE").as_deref() == Ok("release")
        {
            panic!("{sidecar} is missing: run `node scripts/sidecar.mjs` (beforeBuildCommand)");
        }
        std::fs::create_dir_all("binaries").unwrap();
        if !path.exists() {
            std::fs::write(path, b"").unwrap();
        }
    }
    println!("cargo:rerun-if-changed={sidecar}");
    tauri_build::build()
}
