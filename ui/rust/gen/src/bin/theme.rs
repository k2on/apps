//! `ark-theme library DIR`: the standard theme's library half (the tokens
//! ArkUI's Swift and Kotlin are compiled against) written under DIR, as the
//! nix builds of ArkUI and the showcase run it; `ark-theme views DIR` what
//! an app with no crate (no generator) is given in place of its views, the
//! theme's own colours (accent.json); `ark-theme json` the tokens
//! themselves. Nothing it writes is committed.

use ark_theme::Theme;
use ark_theme_standard::Standard;
use ark_ui_gen::theme::{library, write, written};

fn main() {
    let tokens = Standard.tokens();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["library", dir] => write(
            std::path::Path::new(dir),
            library(&tokens).into_iter().map(|(p, t)| (p.to_string(), t)).collect(),
        ),
        ["views", dir] => write(std::path::Path::new(dir), written(None, None)),
        ["json"] => print!("{}", tokens.json()),
        _ => {
            eprintln!("ark-theme library DIR | views DIR | json");
            std::process::exit(2);
        }
    }
}
