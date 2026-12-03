//! How a window is laid out (the theme's `layout`, ui/docs/design.md): a
//! function per value, each the standard theme's (`DEFAULT`), folded in
//! where it is read, unless the app took the dynamic theme (arkui's
//! `dynamic-theme` feature), when it is the current theme's.

pub use ark_theme::Layout;

/// The standard theme's.
pub const DEFAULT: Layout = crate::tokens::STANDARD.layout;

#[cfg(not(feature = "dynamic-theme"))]
#[inline(always)]
fn now() -> &'static Layout {
    &DEFAULT
}

#[cfg(feature = "dynamic-theme")]
#[inline(always)]
fn now() -> &'static Layout {
    &crate::dynamic::current().layout
}

ark_theme::layout_accessors!(now());
