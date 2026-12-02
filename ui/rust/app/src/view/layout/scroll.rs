//! The `scroll` primitive (ui/docs/primitives.md): What scrolls: down, or across.

use super::*;
use crate::view::View;

/// Its content, scrolling down.
pub fn scroll<M>(content: impl Into<View<M>>) -> Layout<M> {
    Layout::of(Prim::Scroll {
        axis: Axis::Vertical,
        content: Box::new(content.into()),
    })
}

/// Its content, scrolling sideways (a shelf).
pub fn scroll_across<M>(content: impl Into<View<M>>) -> Layout<M> {
    Layout::of(Prim::Scroll {
        axis: Axis::Horizontal,
        content: Box::new(content.into()),
    })
}
