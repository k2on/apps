//! `form_sheet`: a form's sheet, a composition of the primitives and
//! ArkUI's native parts (ui/docs/primitives.md, "Overlay and Button").

use crate::view::*;

/// What keeps a sheet: its title, whether it can yet, and its message.
#[derive(Clone, Debug)]
pub struct Confirm<M> {
    pub title: &'static str,
    pub enabled: Val<bool>,
    pub tap: M,
}

/// A sheet with a form in it, put away with `dismiss`. (`FormSheet` on the
/// phones: an app's own `Sheet` type would hide a part of that name.)
pub fn form_sheet<M>(title: &'static str, dismiss: M, content: impl Into<View<M>>) -> SheetBuilder<M> {
    SheetBuilder {
        title,
        dismiss,
        confirm: None,
        content: content.into(),
    }
}

pub struct SheetBuilder<M> {
    title: &'static str,
    dismiss: M,
    confirm: Option<Confirm<M>>,
    content: View<M>,
}

impl<M> SheetBuilder<M> {
    /// Kept with `title` while `enabled` holds, sending `tap`.
    pub fn confirm(mut self, title: &'static str, enabled: impl Into<Val<bool>>, tap: M) -> Self {
        self.confirm = Some(Confirm {
            title,
            enabled: enabled.into(),
            tap,
        });
        self
    }
}

impl<M: Clone> From<SheetBuilder<M>> for View<M> {
    /// The sheet's face, composed: its title, its fields in a [`form`], and
    /// at its foot Cancel and its confirming action, or Done alone.
    fn from(b: SheetBuilder<M>) -> View<M> {
        let actions: View<M> = match b.confirm {
            Some(Confirm { title, enabled, tap }) => (
                button("Cancel", b.dismiss.clone())
                    .role(ButtonRole::Cancel)
                    .button_style(ButtonStyle::Borderless),
                button(title, tap).button_style(ButtonStyle::BorderedProminent).enabled(enabled),
            )
                .into(),
            None => button("Done", b.dismiss.clone()).button_style(ButtonStyle::BorderedProminent).into(),
        };
        overlay(OverlayKind::Sheet, b.dismiss, dialog_face(b.title, form(b.content), actions))
    }
}
