//! The theme the desktop is drawn in: the standard theme (themes/standard),
//! read as it is. Nothing here is generated: a colour is a role of the
//! theme's tokens ([`STANDARD`]), an app's accent is worked out by the
//! theme from the one colour the app gives ([`crate::theme::Palette::of`]).

pub use ark_theme::{Rgb, Role, Side, Theme, Tokens};
pub use ark_theme_standard::Standard;
use iced::Color;

/// The standard theme's tokens, in its own accent (the system blue).
pub const STANDARD: Tokens = Standard::TOKENS;

/// A theme's colour as iced's.
pub const fn color(c: Rgb) -> Color {
    let [r, g, b] = c.channels();
    Color::from_rgb8(r, g, b)
}

/// The shared colours of one side, by role: for what is drawn on one side
/// whatever the theme, as a receipt's paper is.
pub const fn side(dark: bool) -> &'static Side {
    if dark {
        &STANDARD.colors.dark
    } else {
        &STANDARD.colors.light
    }
}

/// The tokens an app is drawn in: the standard theme in its accent, or the
/// theme's own where it gives none.
pub fn in_accent(accent: Option<Rgb>) -> Tokens {
    accent.map_or(STANDARD, |c| Standard.with_accent(c))
}
