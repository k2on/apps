//! `empty_state`: what an empty list says, a composition of the primitives.

use super::title_stack;
use crate::view::layout::*;
use crate::view::{Val, View};

/// What an empty list says (ui/docs/primitives.md, "empty state"): a quiet
/// glyph and what it is waiting for, centred — the iPhone's
/// `ContentUnavailableView`, Android's `Empty`. Harken's library, search
/// and queue; money's register, transactions and insights.
pub fn empty_state<M>(glyph_name: impl Into<Val<String>>, title: impl Into<Val<String>>) -> View<M> {
    vstack((
        glyph(glyph_name).style(TextStyle::LargeTitle).ink(Ink::Quiet),
        title_stack(title).large().centred(),
    ))
    .spacing(Space::L)
    .padding(Edges::Horizontal, Space::Xl)
    .padding(Edges::Vertical, Space::Xxl)
    .fill_width()
    .combine()
    .into()
}
