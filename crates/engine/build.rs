//! Generate the FireBrowser version string embedded in `about:home`.
use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=RABBITHOLE_GIT_REV");
    let pkg_version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.6-beta".to_string());
    let rev = env::var("RABBITHOLE_GIT_REV").unwrap_or_default();
    let version_str = if rev.trim().is_empty() {
        pkg_version
    } else {
        format!("{pkg_version} ({})", rev.trim())
    };
    let out_dir = env::var_os("OUT_DIR").expect("OUT_DIR not set");
    fs::write(Path::new(&out_dir).join("home-version.txt"), version_str)
        .expect("failed to write home-version.txt");
}
