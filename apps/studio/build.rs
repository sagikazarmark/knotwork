//! Link setting for the route-split web release (docs/web-release.md,
//! "Route splitting").
//!
//! `dx build --wasm-split` (wasm-split-cli 0.7.10) zeroes, in the main
//! module, the bytes of every data symbol only a route module uses, and the
//! route module writes them back when it loads. It assumes data symbols never
//! overlap, but wasm-ld at `-O1` and above (rustc passes `-O2`) merges
//! NUL-terminated constants and lets a short one be the tail of a longer one:
//! `format!` templates (`core::fmt::Arguments` is a NUL-terminated byte code
//! since Rust 1.9x) and Dioxus template paths. Zeroing an Editor-only
//! template then also zeroes a start-up template that is its tail, so
//! `format!("{PREF_PREFIX}{key}")` returned `""` until the Editor module had
//! loaded (DioxusLabs/dioxus#5769). `-O0` (last `-O` wins) turns that merging
//! off, so no two data symbols share bytes; `examples/split_check.rs` fails
//! the release script if any still do.

fn main() {
    let wasm = std::env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|a| a == "wasm32");
    let split = std::env::var_os("CARGO_FEATURE_WASM_SPLIT").is_some();
    if wasm && split {
        println!("cargo:rustc-link-arg-bins=-O0");
    }
    println!("cargo:rerun-if-changed=build.rs");
}
