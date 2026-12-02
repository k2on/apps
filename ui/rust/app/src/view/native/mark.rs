//! `mark`: an app's mark of a thing (a category's emoji or glyph) on its
//! chart colour, a leaf drawn from the theme (`Part::Mark`), as `swatch` is.

use crate::view::*;

/// `glyph` (an emoji, or a Lucide name) on a tile of the theme's chart
/// colour of `slot`, `tile-side` a side (the phones' `MarkTile`).
pub fn mark<M>(glyph: impl Into<Val<String>>, slot: impl Into<Val<i64>>) -> View<M> {
    Part::Mark {
        glyph: glyph.into(),
        slot: slot.into(),
    }
    .into()
}
