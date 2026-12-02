//! `status_line`: what a page waits on and what went wrong, a composition of the primitives and
//! ArkUI's native parts (ui/docs/primitives.md, "Overlay and Button").

use crate::view::*;

/// What a page waits on, quietly, a spinner beside it while `busy`, and
/// what went wrong, in the error colour; either may be none. Composed: a
/// centred column of words and the platform's spinner.
pub fn status_line<M>(text: impl Into<Val<Option<String>>>, busy: impl Into<Val<bool>>, problem: impl Into<Val<Option<String>>>) -> View<M> {
    vstack((
        when_some(problem, "problem", |p| {
            layout::text(p).ink(Ink::Tint(Val::Is("negative".into()))).centred().into()
        }),
        hstack((
            when(busy, spinner()),
            when_some(text, "said", |t| {
                layout::text(t).style(TextStyle::Footnote).ink(Ink::Quiet).centred().into()
            }),
        ))
        .spacing(Space::S),
    ))
    .spacing(Space::S)
    .fill_width()
    .into()
}
