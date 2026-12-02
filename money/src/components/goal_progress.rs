//! `goal_progress`: how far toward a goal, money's composition.

use ark_app::view::*;

/// How far toward a goal (`fraction`, 0 to 1), in `tint` (`neutral` the
/// positive's), `note` under it: the bar at a row's inset and the note
/// quiet under it.
pub fn goal_progress<M>(fraction: impl Into<Val<f64>>, tint: impl Into<Val<String>>, note: impl Into<Val<String>>) -> View<M> {
    vstack((meter(fraction, tint), text(note).style(TextStyle::Footnote).ink(Ink::Quiet)))
        .spacing(Space::Xs)
        .align(Align::Start)
        .padding(Edges::Horizontal, Space::L)
        .padding(Edges::Vertical, Space::M)
        .fill_width_at(Align::Start)
        .into()
}
