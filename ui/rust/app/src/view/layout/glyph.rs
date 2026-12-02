//! The `glyph` primitive (ui/docs/primitives.md): A glyph by its Lucide name.

use super::*;
use crate::view::Val;

/// A glyph by its Lucide name, as large as the body's words.
pub fn glyph<M>(name: impl Into<Val<String>>) -> Layout<M> {
    Layout::of(Prim::Glyph {
        name: name.into(),
        style: TextStyle::Body,
        ink: Ink::Ink,
    })
}
