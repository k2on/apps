//! The theme every Ark app is drawn in, as data: no code is written from
//! here. ark-ui-gen reads a [`Theme`] and writes it out for Swift, Kotlin,
//! CSS and Pebble; the desktop (arkui) and the web (arkui-web) read it as
//! it is.
//!
//! An app's theme is the default one given the app's accent:
//!
//! ```
//! use ark_theme::{Rgb, Role, Theme};
//!
//! let money = Theme::default().accent(Rgb(0x17734A));
//! assert_eq!(money.colors.light.get(Role::Accent), Rgb(0x17734A));
//! ```
//!
//! Every colour is a [`Role`]: what it is for (text, a container, the
//! accent), never a hue. The accent's five roles are worked out from the one
//! colour an app gives, legible on both sides ([`accent`]).

mod accent;
mod defaults;
mod layout;
mod motion;
mod pebble;
mod rgb;
mod role;

pub use accent::Accent;
pub use layout::Layout;
pub use motion::Motion;
pub use pebble::Pebble;
pub use rgb::Rgb;
pub use role::{Role, Side};

use serde::{Deserialize, Serialize};

/// A struct of values each with its default, and `DEFAULT` holding them.
macro_rules! tokens {
    ($(#[$doc:meta])* $name:ident { $($(#[$fdoc:meta])* $field:ident: $ty:ty = $value:expr,)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
        pub struct $name {
            $($(#[$fdoc])* pub $field: $ty,)*
        }

        impl $name {
            /// The theme's own.
            pub const DEFAULT: Self = Self { $($field: $value,)* };
        }

        impl Default for $name {
            fn default() -> Self {
                Self::DEFAULT
            }
        }
    };
}
pub(crate) use tokens;

/// Every colour of both sides: the light theme's and the dark one's.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Colors {
    pub light: Side,
    pub dark: Side,
}

impl Colors {
    /// One side's colours.
    pub fn side(&self, dark: bool) -> &Side {
        if dark {
            &self.dark
        } else {
            &self.light
        }
    }
}

/// The behind of the full player: its cover blurred and laid over the page.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wash {
    /// A warm cream cover, the hardest kind for text over it in the light
    /// theme: what the contrast rule reads the player's text on.
    pub cover: Rgb,
    /// How much of the cover lies over the light page.
    pub light: f32,
    /// …and over the dark one.
    pub dark: f32,
}

impl Wash {
    /// The wash a side's text is read on: the cover over that side's page.
    pub fn over(&self, side: &Side, dark: bool) -> Rgb {
        self.cover.over(side.background, if dark { self.dark } else { self.light })
    }
}

/// How many derived squares a name picks from (`Art.pick`): every set of
/// them divides it.
pub const SQUARES: usize = 6;

/// The derived squares (a cover nobody drew): a gradient's two stops each,
/// for the light page and the dark one. Light ones stay pale enough that the
/// note drawn on them reads; dark ones fall to near the page.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Squares {
    pub light: [[Rgb; 2]; 3],
    pub dark: [[Rgb; 2]; 3],
}

/// Everything a theme says: what every Ark app is drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    /// Every colour, by its role, for each side.
    pub colors: Colors,
    /// A chart's colours, the largest part first, for each side.
    pub chart: [[Rgb; 6]; 2],
    /// The player's wash.
    pub wash: Wash,
    /// The derived squares.
    pub squares: Squares,
    /// Every gap, corner and measure.
    pub layout: Layout,
    /// Every spring, fade, flick and press.
    pub motion: Motion,
    /// The watch's own measures.
    pub pebble: Pebble,
}

impl Theme {
    /// The default theme: white and charcoal with grey greys, the shared
    /// signals and chart, and the system blue as its accent.
    pub const DEFAULT: Theme = Theme {
        colors: defaults::COLORS,
        chart: defaults::CHART,
        wash: defaults::WASH,
        squares: defaults::SQUARES,
        layout: Layout::DEFAULT,
        motion: Motion::DEFAULT,
        pebble: Pebble::DEFAULT,
    };

    /// This theme in an app's accent: its five accent roles on both sides
    /// and its squares, worked out from the one colour ([`Accent::of`]).
    pub fn accent(mut self, color: Rgb) -> Theme {
        let accent = Accent::of(color, &self.colors);
        accent.apply(&mut self.colors);
        self.squares = accent.squares;
        self
    }

    /// A side's chart colours.
    pub fn chart(&self, dark: bool) -> &[Rgb; 6] {
        &self.chart[dark as usize]
    }

    /// A theme from its JSON (`Theme`'s own serialisation): every value is
    /// checked, and the springs' responses worked out from their stiffness.
    pub fn from_json(json: &str) -> Result<Theme, Refused> {
        let mut t: Theme = serde_json::from_str(json).map_err(Refused::Json)?;
        t.motion.settle().map_err(Refused::Value)?;
        t.layout.check().map_err(Refused::Value)?;
        Ok(t)
    }

    /// The theme as JSON, as [`Theme::from_json`] reads it.
    pub fn json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a theme is always JSON")
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Why a theme could not be read.
#[derive(Debug)]
pub enum Refused {
    /// Not a theme's JSON.
    Json(serde_json::Error),
    /// A value no theme may have: which, and why.
    Value(&'static str),
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refused::Json(e) => write!(f, "not a theme: {e}"),
            Refused::Value(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for Refused {}
