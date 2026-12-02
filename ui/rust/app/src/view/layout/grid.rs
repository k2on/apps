//! The `grid` primitive (ui/docs/primitives.md): Columns of equal cells, as many as fit.

use super::*;
use crate::view::View;

/// Its content in as many columns as fit at least `min` wide, `space-m`
/// apart and its rows `space-l` apart until told otherwise.
pub fn grid<M>(min: Measure, content: impl Into<View<M>>) -> Layout<M> {
    Layout::of(Prim::Grid {
        min,
        across: Space::M,
        down: Space::L,
        content: Box::new(content.into()),
    })
}
