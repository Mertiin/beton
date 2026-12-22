//! Emit `BETON_ABI` so editor and game plugins must match rustc / target / profile.

use std::env;
use std::process::Command;

fn main() {
    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".into());
    let target = env::var("TARGET").unwrap_or_else(|_| "unknown".into());
    let profile = env::var("PROFILE").unwrap_or_else(|_| "unknown".into());
    let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let rustc_v = Command::new(&rustc)
        .arg("--version")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .unwrap_or_else(|| "rustc-unknown".into());
    let rustc_v = rustc_v.trim().replace(' ', "_");
    let physics = env::var_os("CARGO_FEATURE_PHYSICS").is_some();
    let abi = format!("beton-{version}|{target}|{profile}|{rustc_v}|physics={physics}");
    println!("cargo:rustc-env=BETON_ABI={abi}");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=PROFILE");
    println!("cargo:rerun-if-env-changed=TARGET");
}
