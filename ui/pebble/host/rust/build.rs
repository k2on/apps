//! The watch's tokens, written at build time from the standard theme
//! (themes/standard) by ark-ui-gen (ui/docs/pebble.md), into this build's
//! `OUT_DIR` for `src/lib.rs` to include. Nothing of it is committed.

fn main() {
    use ark_theme::Theme;
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR")).join("tokens.rs");
    let tokens = ark_ui_gen::theme::pebble::tokens(&ark_theme_standard::Standard.tokens());
    std::fs::write(&out, tokens).expect("the tokens are written");
    println!("cargo:rerun-if-changed=build.rs");
}
