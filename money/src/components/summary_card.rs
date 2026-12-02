//! `summary_card`: a page's figure in a card, money's composition: its
//! label, the amount large in its tint, the two it is made of, and the
//! trend beside them where they fit, else under them.

use ark_app::view::*;

/// One of the two a summary is made of: its label quiet over its figure.
fn fact<M>(label: impl Into<Val<String>>, figure: impl Into<Val<String>>) -> View<M> {
    vstack((
        text(label).style(TextStyle::Caption).ink(Ink::Quiet).lines(1),
        text(figure).style(TextStyle::Subheadline).lines(1),
    ))
    .align(Align::Start)
    .into()
}

/// A page's figure: `label`, `amount` (said) in `tint` (`negative` below
/// nothing), `first` and `second` with their figures, and `trend` (oldest
/// first) as a sparkline: beside the two on a regular width, under them
/// when compact. Read as one.
#[allow(clippy::too_many_arguments)]
pub fn summary_card<M>(
    label: &'static str,
    amount: impl Into<Val<String>>,
    tint: impl Into<Val<String>>,
    first: &'static str,
    first_figure: impl Into<Val<String>>,
    second: &'static str,
    second_figure: impl Into<Val<String>>,
    trend: impl Into<Val<Vec<i64>>>,
) -> View<M> {
    let (first_figure, second_figure, trend) = (first_figure.into(), second_figure.into(), trend.into());
    let facts = || hstack((fact(first, first_figure.clone()), fact(second, second_figure.clone()))).spacing(Space::L);
    card_section(
        vstack((
            text(label).style(TextStyle::Subheadline).ink(Ink::Quiet),
            text(amount).style(TextStyle::Figure).ink(Ink::Figure(tint.into())).lines(1),
            adaptive(
                hstack((facts(), spacer_min(Space::S), hstack(sparkline(trend.clone())).width(Measure::Sparkline))).fill_width(),
                vstack((facts(), hstack(sparkline(trend)).fill_width()))
                    .spacing(Space::S)
                    .align(Align::Start),
            ),
        ))
        .spacing(Space::Xs)
        .align(Align::Start)
        .padding(Edges::Vertical, Space::Xs)
        .padding(Edges::Horizontal, Space::L)
        .fill_width()
        .combine(),
    )
    .into()
}
