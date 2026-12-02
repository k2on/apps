//! `status_badge`: a composition of the primitives (ui/docs/primitives.md).

use crate::view::layout::*;
use crate::view::{Val, View};

/// A figure in a capsule of its tint, composed: the figure in its tint on
/// its tint's wash, one line.
pub fn status_badge<M>(figure: impl Into<Val<String>>, tint: impl Into<Val<String>>) -> View<M> {
    let tint = tint.into();
    text(figure)
        .style(TextStyle::Subheadline)
        .ink(Ink::Tint(tint.clone()))
        .lines(1)
        .padding(Edges::Horizontal, Space::S)
        .padding(Edges::Vertical, Space::Xs)
        .wash(tint)
        .corner(Corner::Circle)
        .into()
}
