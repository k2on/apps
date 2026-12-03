//! An app's accent, worked out from the one colour it gives: the accent on
//! each side, what is written on it, the accent as text, a quiet container
//! in it and what is written on that, and the derived squares in its hue.
//!
//! The hue is the app's own on both sides; only lightness and chroma move,
//! in OKLCH, and only as far as the contrast rule needs: on the light side
//! the colour given is kept if text in it reads on every light ground, and
//! darkened until it does if not; on the dark side it is lifted to a bright
//! one that reads on every dark ground.

use crate::rgb::Oklch;
use crate::{Colors, Rgb, Side, Squares, Tokens};

/// WCAG 2's ratio text needs on its ground.
pub(crate) const TEXT: f32 = 4.5;

/// The accent's five roles on one side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AccentSide {
    pub accent: Rgb,
    pub on_accent: Rgb,
    pub accent_text: Rgb,
    pub accent_container: Rgb,
    pub on_accent_container: Rgb,
}

/// An app's accent: both sides, and its squares.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accent {
    pub light: AccentSide,
    pub dark: AccentSide,
    pub squares: Squares,
}

/// Every ground text is drawn on: the page, the surface, every container,
/// glass, and the player's wash.
pub(crate) fn grounds(side: &Side, wash: Rgb) -> [Rgb; 9] {
    [
        side.background,
        side.surface,
        side.container_lowest,
        side.container_low,
        side.container,
        side.container_high,
        side.container_highest,
        side.glass,
        wash,
    ]
}

/// The least contrast a colour has on any of the grounds.
fn least(c: Rgb, grounds: &[Rgb]) -> f32 {
    grounds.iter().map(|g| c.contrast(*g)).fold(f32::INFINITY, f32::min)
}

/// `from`, its lightness moved a step at a time toward `toward` (0 or 1)
/// until it reads at `floor` on every ground: the nearest that does.
fn legible(from: Oklch, toward: f32, grounds: &[Rgb], floor: f32) -> Rgb {
    let mut c = from;
    for _ in 0..200 {
        let rgb = c.rgb();
        if least(rgb, grounds) >= floor {
            return rgb;
        }
        c.l += (toward - c.l).signum() * 0.005;
    }
    if toward > 0.5 {
        Rgb::WHITE
    } else {
        Rgb::BLACK
    }
}

impl Accent {
    /// The accent worked out from `color` over `tokens`' neutrals: the
    /// way a theme works an accent out unless it says otherwise.
    pub fn derive(color: Rgb, tokens: &Tokens) -> Accent {
        let colors = &tokens.colors;
        let given = color.oklch();
        let hue = |l: f32, c: f32| Oklch {
            l,
            c: c.min(given.c),
            h: given.h,
        };
        let wash = tokens.wash;

        let side = |s: &Side, dark: bool| -> AccentSide {
            let grounds = grounds(s, wash.over(s, dark));
            let (start, toward) = if dark {
                (
                    Oklch {
                        l: given.l.max(0.78),
                        c: (given.c * 1.4).min(0.14),
                        h: given.h,
                    },
                    1.0,
                )
            } else {
                (given, 0.0)
            };
            let accent = legible(start, toward, &grounds, TEXT);
            // White on the accent where it reads; otherwise the hue at its darkest.
            let on_accent = if Rgb::WHITE.contrast(accent) >= TEXT {
                Rgb::WHITE
            } else {
                legible(hue(0.24, 0.05), 0.0, &[accent], TEXT)
            };
            let accent_container = if dark { hue(0.36, 0.06) } else { hue(0.935, 0.035) }.rgb();
            // What is written on the container reads on it, and so do the accent as text and quiet text.
            let on_accent_container = legible(if dark { hue(0.90, 0.06) } else { hue(0.32, 0.065) }, toward, &[accent_container], TEXT);
            AccentSide {
                accent,
                on_accent,
                accent_text: accent,
                accent_container,
                on_accent_container,
            }
        };

        let light = side(&colors.light, false);
        let dark = side(&colors.dark, true);
        let neutral = tokens.squares;
        let pair = |a: (f32, f32), b: (f32, f32)| [hue(a.0, a.1).rgb(), hue(b.0, b.1).rgb()];
        let squares = Squares {
            light: [pair((0.88, 0.07), (0.76, 0.10)), pair((0.90, 0.035), (0.80, 0.06)), neutral.light[0]],
            dark: [pair((0.48, 0.09), (0.215, 0.03)), pair((0.45, 0.05), (0.21, 0.015)), neutral.dark[0]],
        };
        Accent { light, dark, squares }
    }

    /// Write the accent's roles into both sides.
    pub fn apply(&self, colors: &mut Colors) {
        for (side, a) in [(&mut colors.light, &self.light), (&mut colors.dark, &self.dark)] {
            side.accent = a.accent;
            side.on_accent = a.on_accent;
            side.accent_text = a.accent_text;
            side.accent_container = a.accent_container;
            side.on_accent_container = a.on_accent_container;
        }
    }
}
