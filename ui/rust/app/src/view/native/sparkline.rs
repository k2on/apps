//! `sparkline`: a trend as a small line, a leaf drawn from the theme
//! (`Part::Sparkline`), as `swatch` is.

use crate::view::*;

/// `points` (oldest first) as a small line with no axes and no area, in the
/// chart's first colour, `sparkline-height` tall and as wide as it is given.
pub fn sparkline<M>(points: impl Into<Val<Vec<i64>>>) -> View<M> {
    Part::Sparkline { points: points.into() }.into()
}
