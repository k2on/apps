//! `dialog_face`: every overlay's face, a composition of the primitives and
//! ArkUI's native parts (ui/docs/primitives.md, "Overlay and Button").

use crate::view::*;

/// Every overlay's face, one composition on every toolkit: its title, what
/// it holds, and its actions in a row at its foot, at the trailing end.
pub fn dialog_face<M>(title: impl Into<Val<String>>, body: impl Into<View<M>>, actions: impl Into<View<M>>) -> View<M> {
    vstack((
        text(title).style(TextStyle::Title).fill_width_at(Align::Start),
        body.into(),
        hstack((spacer(), actions.into())).spacing(Space::S).fill_width(),
    ))
    .spacing(Space::L)
    .align(Align::Start)
    .padding(Edges::All, Space::Xl)
    .into()
}
