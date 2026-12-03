//! A theme written in the phones' languages, as each app's build writes
//! it (ui/docs/app.md, "Generated, Not Committed"): nothing here is
//! committed, and there is no step of its own. Two halves:
//!
//! - [`library`]: a theme's tokens, what ArkUI's Swift (ArkUICore, ArkUI)
//!   and Kotlin (`dev.arkui`) are compiled against: the shared neutrals,
//!   signals and chart, the theme's own accent, the layout and the motion.
//!   The same for every app in that theme, so ArkUI is compiled once per
//!   theme.
//! - [`app`]: an app's accent in the theme, worked out from the one colour
//!   its crate gives (`HostedApp::ACCENT`, `Theme::with_accent`): `AccentSet.app` (Swift), `AppAccent` (Kotlin)
//!   and accent.json (what ui/prebuild.py makes the AccentColor and the
//!   splash of).
//!
//! An app's generator writes both beside its views (`<id>-gen write`,
//! [`written`]); the nix builds of ArkUI write the library half, and an app
//! with no crate the theme's own (the `ark-theme` binary). The
//! desktop and the web read the theme as it is, and the watch's tokens are
//! its crate's build script's ([`pebble`]).

use ark_theme::{Rgb, Theme, Tokens};

pub mod kotlin;
pub mod pebble;
pub mod swift;

/// What every written file says first.
pub const HEADER: &str = "Generated from the theme (themes/standard) as the build runs: never edit, never committed.";

/// A theme's tokens as ArkUI's sources, by their paths under the directory
/// they are written in: `swift/ArkUICore/…`, `swift/ArkUI/…`,
/// `kotlin/common/…`, and `kotlin/static/…` or `kotlin/dynamic/…` (an
/// app's build takes one of the two, ui/docs/theme.md).
pub fn library(t: &Tokens) -> Vec<(&'static str, String)> {
    vec![
        ("swift/ArkUICore/Tokens.swift", swift::core(t)),
        ("swift/ArkUICore/MotionTokens.swift", swift::motion(t)),
        ("swift/ArkUICore/LayoutTokens.swift", swift::layout(t)),
        ("swift/ArkUI/Colors.swift", swift::ui()),
        ("kotlin/common/dev/arkui/Tokens.kt", kotlin::colors(t)),
        ("kotlin/static/dev/arkui/MotionTokens.kt", kotlin::motion(t, false)),
        ("kotlin/static/dev/arkui/LayoutTokens.kt", kotlin::layout(t, false)),
        ("kotlin/dynamic/dev/arkui/MotionTokens.kt", kotlin::motion(t, true)),
        ("kotlin/dynamic/dev/arkui/LayoutTokens.kt", kotlin::layout(t, true)),
    ]
}

/// An app's accent, `t` being its theme's tokens in it: its Swift, its
/// Kotlin (in `package`), and its colours as JSON.
pub fn app(t: &Tokens, package: &str) -> Vec<(&'static str, String)> {
    vec![
        ("AppAccent.swift", swift::app(t)),
        ("AppAccent.kt", kotlin::app(t, package)),
        ("accent.json", serde_json::to_string_pretty(&t.colors).expect("colours are JSON") + "\n"),
    ]
}

/// `on-accent` → `onAccent`, `space_xs` → `spaceXs`.
pub fn camel(name: &str) -> String {
    let mut out = String::new();
    for (i, w) in name.split(['-', '_']).enumerate() {
        let mut cs = w.chars();
        if i > 0 {
            out.extend(cs.next().map(|c| c.to_ascii_uppercase()));
        }
        out.extend(cs);
    }
    out
}

/// `on-accent` → `OnAccent`.
pub fn pascal(name: &str) -> String {
    name.split(['-', '_'])
        .map(|w| {
            let mut cs = w.chars();
            cs.next().map(|c| c.to_ascii_uppercase().to_string() + cs.as_str()).unwrap_or_default()
        })
        .collect()
}

/// `on-accent` → `ON_ACCENT`.
pub fn screaming(name: &str) -> String {
    name.to_ascii_uppercase().replace('-', "_")
}

/// A value as it was written: the shortest decimal that is it (`16.0`, `0.0005`).
pub fn float(v: f32) -> String {
    format!("{v:?}")
}

/// A value at f64, as the decimal it was written as rather than the f32 nearest it.
pub fn wide(v: f32) -> f64 {
    float(v).parse().expect("a float reads back")
}

/// The side's name.
pub fn side(dark: bool) -> &'static str {
    if dark {
        "dark"
    } else {
        "light"
    }
}

/// What an app's build writes of its theme beside its views, `(path,
/// text)`: the theme's tokens ArkUI is compiled against ([`library`], under
/// theme/) and the app's accent in the theme ([`app`]), worked out from
/// its one colour (`None`: the theme's own). With no `package` (an app of
/// Kotlin alone, which draws nothing of ArkUI's) only accent.json, which
/// its splash and icon are coloured from.
pub fn written(accent: Option<Rgb>, package: Option<&str>) -> Vec<(String, String)> {
    let theme = ark_theme_standard::Standard;
    let own = theme.tokens();
    let tokens = accent.map_or(own, |c| theme.with_accent(c));
    let mut out: Vec<(String, String)> = library(&own).into_iter().map(|(p, t)| (format!("theme/{p}"), t)).collect();
    out.extend(
        app(&tokens, package.unwrap_or(""))
            .into_iter()
            .filter(|(p, _)| package.is_some() || *p == "accent.json")
            .map(|(p, t)| (p.to_string(), t)),
    );
    out
}

/// Each of [`written`]'s files under `dir`, its path printed.
pub fn write(dir: &std::path::Path, files: Vec<(String, String)>) {
    for (p, text) in files {
        let full = dir.join(&p);
        std::fs::create_dir_all(full.parent().expect("a file is in a directory")).expect("the directory is made");
        std::fs::write(full, text).expect("the file is written");
        println!("{p}");
    }
}
