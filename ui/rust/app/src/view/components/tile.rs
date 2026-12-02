//! `tile`: a composition of the primitives (ui/docs/primitives.md).

use crate::view::layout::*;
use crate::view::{Val, View};

/// A glyph on a rounded tile of its tint, composed: the glyph in its tint
/// on its tint's wash, `tile-side` a side, its corner the small one.
pub fn tile<M>(glyph_name: impl Into<Val<String>>, tint: impl Into<Val<String>>) -> View<M> {
    let tint = tint.into();
    glyph(glyph_name)
        .style(TextStyle::Headline)
        .ink(Ink::Tint(tint.clone()))
        .side(Measure::Tile)
        .wash(tint)
        .corner(Corner::Small)
        .into()
}
