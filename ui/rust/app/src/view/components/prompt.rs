//! `prompt`: a question with one text field, a composition of the primitives and
//! ArkUI's native parts (ui/docs/primitives.md, "Overlay and Button").

use crate::view::*;

/// A question with one text field: what is typed, `confirm` sending `ok`,
/// Cancel `cancel`.
pub fn prompt<M: Clone + 'static>(
    title: &'static str,
    text: impl Into<Val<String>>,
    typed: fn(String) -> M,
    confirm: &'static str,
    ok: M,
    cancel: M,
) -> View<M> {
    overlay(
        OverlayKind::Dialog,
        cancel.clone(),
        dialog_face(
            title,
            form(name_field(title, text, Val::Is(None), typed)),
            (
                button("Cancel", cancel).role(ButtonRole::Cancel).button_style(ButtonStyle::Borderless),
                button(confirm, ok).button_style(ButtonStyle::BorderedProminent),
            ),
        ),
    )
}
