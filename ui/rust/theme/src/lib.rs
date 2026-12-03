//! What a theme is: the vocabulary every Ark theme is written in, and the
//! [`Theme`] trait each implements. No theme lives here, and nothing is
//! written from here: the standard theme is its own crate
//! (themes/standard), any other a crate beside it, and ark-ui-gen writes
//! a theme's [`Tokens`] out for Swift, Kotlin, CSS and Pebble while the
//! desktop (arkui) and the web (arkui-web) read them as they are.
//!
//! Every colour is a [`Role`]: what it is for (text, a container, the
//! accent), never a hue. An app gives its theme one colour, its accent, and
//! the theme works the accent's five roles out from it ([`Theme::accent`]).
//! [`contrast`] is the rule every theme's colours are held to.

mod accent;
pub mod contrast;
mod layout;
mod motion;
mod pebble;
mod rgb;
mod role;

pub use accent::{Accent, AccentSide};
pub use layout::Layout;
pub use motion::{spring_samples, Motion};
pub use pebble::Pebble;
pub use rgb::Rgb;
pub use role::{Role, Side};

use serde::{Deserialize, Serialize};

/// A struct of values: what a theme gives a value for, each with its
/// sentence. Its `fields()` say each one's name, sentence and value, which
/// the generator writes out; and it makes an exported macro (`$accessors`)
/// that writes a function per value over a place that holds the struct,
/// which the desktop reads its tokens by (`arkui::layout_tokens`).
macro_rules! tokens {
    ($d:tt $(#[doc = $doc:literal])* $name:ident $accessors:ident {
        $($(#[doc = $fdoc:literal])* $(#[serde($s:meta)])? $field:ident: $ty:ty,)*
    }) => {
        $(#[doc = $doc])*
        #[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
        pub struct $name {
            $($(#[doc = $fdoc])* $(#[serde($s)])? pub $field: $ty,)*
        }

        impl $name {
            /// Every value, in the order they are written: its name, its sentence, its value.
            pub fn fields(&self) -> Vec<$crate::Field> {
                vec![$($crate::Field {
                    name: $crate::field_name(stringify!($field)),
                    doc: concat!($($fdoc),*),
                    value: $crate::Value::from(self.$field),
                    derived: false $(|| { let _ = stringify!($s); true })?,
                },)*]
            }
        }

        /// A function per value, each reading it from `$now` (an expression
        /// that is the struct): `layout_accessors!(crate::now().layout)`.
        #[macro_export]
        macro_rules! $accessors {
            ($d now:expr) => {
                $($(#[doc = $fdoc])* #[inline(always)] pub fn $field() -> $ty { ($d now).$field })*
            };
        }
    };
}
pub(crate) use tokens;

/// One value of a section, as the generator writes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Field {
    /// Its name, snake_case, as Rust and a theme's JSON name it: `space_xs`, `move`.
    pub name: &'static str,
    /// Its sentence.
    pub doc: &'static str,
    pub value: Value,
    /// Worked out from others, never given (a spring's response).
    pub derived: bool,
}

impl Field {
    /// Its sentence, trimmed.
    pub fn sentence(&self) -> &'static str {
        self.doc.trim()
    }

    /// Its name, kebab-case: `space-xs`.
    pub fn kebab(&self) -> String {
        self.name.replace('_', "-")
    }
}

/// A value: a measure or a count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    F32(f32),
    U64(u64),
}

impl From<f32> for Value {
    fn from(v: f32) -> Value {
        Value::F32(v)
    }
}

impl From<u64> for Value {
    fn from(v: u64) -> Value {
        Value::U64(v)
    }
}

impl Value {
    pub fn f32(self) -> f32 {
        match self {
            Value::F32(v) => v,
            Value::U64(v) => v as f32,
        }
    }
}

#[doc(hidden)]
pub const fn field_name(s: &'static str) -> &'static str {
    match s.as_bytes() {
        [b'r', b'#', ..] => s.split_at(2).1,
        _ => s,
    }
}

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

/// Every value a theme gives, as it gives them: what an app is drawn in.
/// The generator writes these out for Swift, Kotlin, CSS and Pebble, and
/// a dynamic theme is set from their JSON.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tokens {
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

impl Tokens {
    /// These tokens in an app's accent, worked out as `theme` works an accent out.
    pub fn accent(mut self, theme: &(impl Theme + ?Sized), color: Rgb) -> Tokens {
        let accent = theme.accent(color, &self);
        accent.apply(&mut self.colors);
        self.squares = accent.squares;
        self
    }

    /// A side's chart colours.
    pub fn chart(&self, dark: bool) -> &[Rgb; 6] {
        &self.chart[dark as usize]
    }

    /// Tokens from their JSON (`Tokens`' own serialisation): every value is
    /// checked, and the springs' responses worked out from their stiffness.
    pub fn from_json(json: &str) -> Result<Tokens, Refused> {
        let mut t: Tokens = serde_json::from_str(json).map_err(Refused::Json)?;
        t.motion.settle().map_err(Refused::Value)?;
        t.layout.check().map_err(Refused::Value)?;
        Ok(t)
    }

    /// The tokens as JSON, as [`Tokens::from_json`] reads them.
    pub fn json(&self) -> String {
        serde_json::to_string_pretty(self).expect("tokens are always JSON")
    }
}

/// A theme: what every Ark app may be drawn in. The standard one is
/// `ark_theme_standard::Standard` (themes/standard); another is a crate
/// beside it that gives its own [`Tokens`], usually the standard's with
/// what differs changed:
///
/// ```ignore
/// pub struct Square;
///
/// impl Theme for Square {
///     fn name(&self) -> &'static str {
///         "square"
///     }
///
///     fn tokens(&self) -> Tokens {
///         let mut t = Standard.tokens();
///         t.layout.corner = 0.0;
///         t.layout.card_corner = 0.0;
///         t
///     }
/// }
/// ```
///
/// A theme writes nothing: ark-ui-gen writes its tokens out, and the
/// desktop and the web read them as they are.
pub trait Theme {
    /// Its name, kebab-case: what an app names it by.
    fn name(&self) -> &'static str;

    /// Every value it gives, in its own accent (an app's replaces it).
    fn tokens(&self) -> Tokens;

    /// An app's accent in this theme, worked out from the one colour the
    /// app gives over these tokens' neutrals. By default the hue is kept
    /// and the lightness moved only as far as the contrast rule needs
    /// ([`Accent::derive`]); a theme that draws its accent otherwise (one
    /// colour only, say) says so here.
    fn accent(&self, color: Rgb, tokens: &Tokens) -> Accent {
        Accent::derive(color, tokens)
    }

    /// Its tokens in an app's accent: what the app is drawn in.
    fn with_accent(&self, color: Rgb) -> Tokens {
        self.tokens().accent(self, color)
    }
}

/// Why tokens could not be read.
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
            Refused::Json(e) => write!(f, "not a theme's tokens: {e}"),
            Refused::Value(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for Refused {}
