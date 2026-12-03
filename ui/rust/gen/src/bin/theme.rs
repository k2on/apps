//! `ark-theme write [ROOT]`: the standard theme written out for the
//! platforms that cannot read Rust, under ROOT (the working directory by
//! default: the repository's root). `ark-theme files` lists them.

use ark_theme_standard::Standard;
use ark_ui_gen::theme::{files, Set, ACCENTS};

fn main() {
    let set = Set::of(&Standard, &ACCENTS);
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["write"] | ["write", _] => {
            let root = std::path::PathBuf::from(args.get(1).map_or(".", String::as_str));
            for (path, text) in files(&set) {
                let full = root.join(path);
                std::fs::create_dir_all(full.parent().expect("a file is in a directory")).expect("the directory is made");
                std::fs::write(&full, text).expect("the file is written");
                println!("wrote {path}");
            }
        }
        ["files"] => files(&set).iter().for_each(|(p, _)| println!("{p}")),
        _ => {
            eprintln!("ark-theme write [ROOT] | files");
            std::process::exit(2);
        }
    }
}
