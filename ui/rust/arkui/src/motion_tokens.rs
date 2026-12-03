//! How everything moves (the theme's `motion`, ui/docs/motion.md): a
//! function per value, each the standard theme's (`DEFAULT`), folded in
//! where it is read, unless the app took the dynamic theme (arkui's
//! `dynamic-theme` feature), when it is the current theme's.

pub use ark_theme::Motion;

/// The standard theme's.
pub const DEFAULT: Motion = crate::tokens::STANDARD.motion;

#[cfg(not(feature = "dynamic-theme"))]
#[inline(always)]
fn now() -> &'static Motion {
    &DEFAULT
}

#[cfg(feature = "dynamic-theme")]
#[inline(always)]
fn now() -> &'static Motion {
    &crate::dynamic::current().motion
}

ark_theme::motion_accessors!(now());
