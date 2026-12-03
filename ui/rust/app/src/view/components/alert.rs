//! `alert`: something the person has to know, a composition of the primitives and
//! ArkUI's native parts (ui/docs/primitives.md, "Overlay and Button").

use crate::view::*;

/// Something the person has to know, and OK.
pub fn alert<M: Clone>(title: impl Into<Val<String>>, message: impl Into<Val<String>>, ok: M) -> View<M> {
    overlay(
        OverlayKind::Dialog,
        ok.clone(),
        dialog_face(
            title,
            text(message).ink(Ink::Quiet).if_any().fill_width_at(Align::Start),
            button("OK", ok).button_style(ButtonStyle::BorderedProminent),
        ),
    )
}
