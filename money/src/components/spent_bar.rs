//! `spent_bar`: a group's spending as a bar, money's composition.

use ark_app::view::*;

/// A group's bar on Insights: its name, quiet, over the platform's bar
/// (`meter`) of its share of the most any group spent, the amount at its
/// end; read as one.
pub fn spent_bar<M>(label: impl Into<Val<String>>, fraction: impl Into<Val<f64>>, said: impl Into<Val<String>>) -> View<M> {
    vstack((
        text(label).style(TextStyle::Caption).ink(Ink::Quiet).lines(1).fill_width_at(Align::Start),
        hstack((
            hstack(meter(fraction, "accent")).grow(),
            text(said).style(TextStyle::Caption).ink(Ink::Quiet).lines(1),
        ))
        .spacing(Space::S),
    ))
    .spacing(Space::Xs)
    .align(Align::Start)
    .padding(Edges::Vertical, Space::Xs)
    .fill_width()
    .combine()
    .into()
}
