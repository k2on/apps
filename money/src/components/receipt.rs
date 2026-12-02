//! `receipt_paper` and `receipt_line`: a receipt as it was printed,
//! money's composition: monospaced, dark on white paper whatever the
//! appearance.

use ark_app::view::*;

/// What a receipt's rules are printed as.
const RULE: &str = "----------------------------------------";

/// Words printed on the paper: monospaced, dark.
fn printed<M>(words: impl Into<Val<String>>, style: TextStyle) -> Layout<M> {
    text(words).style(style).ink(Ink::OnPaper)
}

/// A slip of paper: its heading bold and its date centred, a rule, its
/// `lines` ([`receipt_line`]s), a rule, and its total bold against the
/// right of TOTAL; read as one.
pub fn receipt_paper<M>(
    heading: impl Into<Val<String>>,
    date: impl Into<Val<String>>,
    lines: impl Into<View<M>>,
    total: impl Into<Val<String>>,
) -> View<M> {
    vstack((
        printed(heading, TextStyle::MonoBold).centred().fill_width(),
        printed(date, TextStyle::Mono).centred().fill_width(),
        printed(RULE, TextStyle::Mono).lines(1),
        lines.into(),
        printed(RULE, TextStyle::Mono).lines(1),
        hstack((printed("TOTAL", TextStyle::MonoBold), spacer(), printed(total, TextStyle::MonoBold))).fill_width(),
    ))
    .spacing(Space::Xs)
    .align(Align::Start)
    .padding(Edges::All, Space::L)
    .background(Surface::Paper)
    .corner(Corner::Small)
    .combine()
    .into()
}

/// One line of a receipt: what it was against its figure at the right, its
/// note (a quantity) indented under it while it has one.
pub fn receipt_line<M>(name: impl Into<Val<String>>, figure: impl Into<Val<String>>, note: impl Into<Val<Option<String>>>) -> View<M> {
    vstack((
        hstack((
            printed(name, TextStyle::Mono).lines(2).grow(),
            spacer_min(Space::M),
            printed(figure, TextStyle::Mono).lines(1),
        ))
        .fill_width(),
        when_some(note, "note", |n| printed(n, TextStyle::Mono).padding(Edges::Leading, Space::M).into()),
    ))
    .align(Align::Start)
    .fill_width()
    .into()
}
