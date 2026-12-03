//! The standard theme: what every Ark app is drawn in unless it takes
//! another. A white page and a charcoal one, greys that are grey (no tint,
//! so the one colour on a screen is the app's accent), the signals and the
//! chart, and the system blue as the accent until an app gives its own.
//!
//! ```
//! use ark_theme::{Rgb, Role, Theme};
//! use ark_theme_standard::Standard;
//!
//! let money = Standard.with_accent(Rgb(0x17734A));
//! assert_eq!(money.colors.light.get(Role::Accent), Rgb(0x17734A));
//! ```
//!
//! Another theme starts from these tokens and changes what differs
//! ([`ark_theme::Theme`] shows one).

mod colors;
mod layout;
mod motion;
mod pebble;

use ark_theme::{Theme, Tokens};

/// The standard theme.
#[derive(Clone, Copy, Debug, Default)]
pub struct Standard;

impl Standard {
    /// Its tokens, as a constant: what a static theme folds in where a
    /// value is read.
    pub const TOKENS: Tokens = Tokens {
        colors: colors::COLORS,
        chart: colors::CHART,
        wash: colors::WASH,
        squares: colors::SQUARES,
        layout: layout::LAYOUT,
        motion: motion::MOTION,
        pebble: pebble::PEBBLE,
    };
}

impl Theme for Standard {
    fn name(&self) -> &'static str {
        "standard"
    }

    fn tokens(&self) -> Tokens {
        Self::TOKENS
    }
}
